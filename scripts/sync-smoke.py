"""Uninstrumented localhost-only release smoke. Uses synthetic story/checkpoint data."""
import concurrent.futures
import json
import os
import pathlib
import queue
import secrets
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.request
import resource

ROOT = pathlib.Path(__file__).resolve().parent.parent
BINARY = pathlib.Path(os.environ.get("STORYLOOM_SYNC_BINARY", ROOT / "target/release/storyloom-sync"))
TOKEN = secrets.token_hex(32)
SOURCE = "scene start|room\nsay A|Hello\nend"
# Same public FNV-1a story source fingerprint as the engine, not a credential.
def fingerprint(source):
    value = 0xcbf29ce484222325
    for byte in source.encode():
        value = ((value ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    return f"{value:016x}"
CHECKPOINT = json.dumps({"format": "storyloom-checkpoint-v1", "source": SOURCE,
                         "save": f"SL1:{fingerprint(SOURCE)}:", "assets": []},
                        separators=(",", ":"), ensure_ascii=False)

def start(db):
    before = time.monotonic()
    p = subprocess.Popen([str(BINARY), str(db), "0"], env={**os.environ, "STORYLOOM_SYNC_TOKEN": TOKEN},
                         stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    lines = queue.Queue()
    threading.Thread(target=lambda: lines.put(p.stdout.readline()), daemon=True).start()
    try:
        line = lines.get(timeout=10).strip()
        assert line.startswith("Storyloom local sync: 127.0.0.1:"), line
        return p, "http://" + line.split()[-1], (time.monotonic() - before) * 1000
    except BaseException:
        p.kill()
        p.wait(timeout=5)
        raise

def stop(p):
    p.send_signal(signal.SIGINT)
    try:
        p.wait(timeout=10)
    except subprocess.TimeoutExpired:
        p.kill()
        p.wait(timeout=5)
        raise
    assert p.returncode == 0, p.stderr.read()

def rpc(base, method, payload, token=TOKEN):
    request = urllib.request.Request(
        f"{base}/storyloom.sync.v1.CheckpointService/{method}",
        data=json.dumps(payload).encode(),
        headers={"content-type": "application/json", "connect-protocol-version": "1",
                 "authorization": "Bearer " + token},
    )
    try:
        with urllib.request.urlopen(request, timeout=10) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as error:
        return error.code, json.load(error)

with tempfile.TemporaryDirectory(prefix="storyloom-sync-smoke-") as temp:
    db = pathlib.Path(temp) / "checkpoints.sqlite"
    def rejects(args, token):
        env = dict(os.environ)
        env.pop("STORYLOOM_SYNC_TOKEN", None)
        if token is not None:
            env["STORYLOOM_SYNC_TOKEN"] = token
        result = subprocess.run([str(BINARY), *args], env=env, capture_output=True, timeout=10)
        assert result.returncode != 0
    rejects([], TOKEN)
    rejects([str(db), "invalid"], TOKEN)
    rejects([str(db), "0", "extra"], TOKEN)
    rejects([str(db), "0"], None)
    rejects([str(db), "0"], "invalid")
    rejects([str(db), "0"], "z"*64)
    rejects([str(pathlib.Path(temp)), "0"], TOKEN)
    with socket.socket() as occupied:
        occupied.bind(("127.0.0.1", 0))
        occupied.listen()
        rejects([str(db), str(occupied.getsockname()[1])], TOKEN)
    p, base, startup = start(db)
    try:
        assert rpc(base, "Get", {"slot": "demo"}, token="wrong")[0] == 401
        assert rpc(base, "Get", {"slot": "demo"})[0] == 404
        payload = {"slot":"demo", "expectedRevision":"0", "checkpointJson":CHECKPOINT}
        status, first = rpc(base,"Put",payload)
        assert status == 200, first
        assert first["checkpointJson"] == CHECKPOINT
        assert first["revision"] == "1"
        payload["expectedRevision"] = "1"
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
            statuses=list(pool.map(lambda _:rpc(base,"Put",payload)[0],range(2)))
        assert sorted(statuses)==[200,409], statuses
        assert rpc(base,"Put",{"slot":"demo","expectedRevision":"2","checkpointJson":"{}"})[0]==400
        saved = rpc(base,"Get",{"slot":"demo"})[1]
        assert saved["revision"]=="2"
        assert saved["checkpointJson"]==CHECKPOINT
        # Exercise the user-facing file transfer script through the actual server.
        existing=pathlib.Path(temp)/"input.json"
        existing.write_text(CHECKPOINT)
        recovered=pathlib.Path(temp)/"recovered.json"
        cli=[sys.executable, str(ROOT/"scripts/sync-client.py"), "--port", base.rsplit(":",1)[1]]
        cli_env={**os.environ, "STORYLOOM_SYNC_TOKEN":TOKEN}
        subprocess.run([*cli,"put","portable","0",str(existing)], env=cli_env, check=True, timeout=10)
        subprocess.run([*cli,"get","portable",str(recovered)], env=cli_env, check=True, timeout=10)
        assert recovered.read_bytes()==existing.read_bytes()
        collision=subprocess.run([*cli,"get","portable",str(existing)], env=cli_env, capture_output=True, timeout=10)
        assert collision.returncode!=0 and existing.read_text()==CHECKPOINT
        times=[]
        for _ in range(3):
            t=time.monotonic()
            for i in range(100):
                response=rpc(base,"Get",{"slot":"demo"})
                assert response==(200,saved)
            times.append(round((time.monotonic()-t)*1000,3))
    finally:
        stop(p)
    p, base, restart = start(db)
    try:
        assert rpc(base,"Get",{"slot":"demo"})==(200,saved)
    finally:
        stop(p)
    print("SYNC SMOKE PASS: auth, conflict, invalid write, exact restart")
    print("Startup ms:",round(startup,3), "restart ms:",round(restart,3))
    print("100 serial HTTP reads ms:",times,"peak child RSS:",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
