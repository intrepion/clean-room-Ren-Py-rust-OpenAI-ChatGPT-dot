"""App-only idle benchmark on an isolated Linux software Wayland compositor."""
import os
import pathlib
import queue
import shutil
import subprocess
import tempfile
import threading
import time

ROOT=pathlib.Path(__file__).resolve().parent.parent
BINARY=ROOT/"target/release/storyloom-desktop"
if not shutil.which("sway"):
    raise SystemExit("This optional local test requires an existing Sway installation")

def cpu_ticks(pid):
    stat=pathlib.Path(f"/proc/{pid}/stat").read_text().rsplit(")",1)[1].split()
    return int(stat[11])+int(stat[12])

def rss(pid):
    return next(line for line in pathlib.Path(f"/proc/{pid}/status").read_text().splitlines() if line.startswith("VmRSS:"))

with tempfile.TemporaryDirectory(prefix="storyloom-idle-") as directory:
    runtime=pathlib.Path(directory)
    runtime.chmod(0o700)
    conf=runtime/"sway.conf"
    conf.write_text("output HEADLESS-1 resolution 1280x720\nseat * hide_cursor 3000\n")
    env={k:v for k,v in os.environ.items() if k not in ("DISPLAY","WAYLAND_DISPLAY","SWAYSOCK")}
    env.update(XDG_RUNTIME_DIR=str(runtime),WLR_BACKENDS="headless",WLR_RENDERER="pixman",WLR_LIBINPUT_NO_DEVICES="1",WLR_HEADLESS_OUTPUTS="1")
    with (runtime/"sway.log").open("w") as log:
        compositor=subprocess.Popen(["sway","--unsupported-gpu","-c",str(conf)],env=env,stdout=log,stderr=log)
        try:
            deadline=time.monotonic()+10
            while time.monotonic()<deadline:
                sockets=[p for p in runtime.glob("wayland-*") if p.is_socket()]
                if sockets:
                    break
                if compositor.poll() is not None:
                    raise RuntimeError("isolated compositor exited")
                time.sleep(.05)
            else:
                raise RuntimeError("isolated Wayland socket unavailable")
            env.update(WAYLAND_DISPLAY=sockets[0].name,WGPU_BACKEND="gl",LIBGL_ALWAYS_SOFTWARE="1")
            for run in range(3):
                p=subprocess.Popen([str(BINARY),"--idle-smoke"],env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
                lines=queue.Queue()
                def read():
                    for line in p.stdout:lines.put(line.strip())
                    lines.put(None)
                reader=threading.Thread(target=read,daemon=True)
                reader.start()
                try:
                    while True:
                        line=lines.get(timeout=15)
                        if line is None:raise RuntimeError("player exited before idle sampling")
                        print(line)
                        if line=="IDLE_SAMPLE_READY":break
                    start=time.monotonic()
                    a=cpu_ticks(p.pid)
                    memory=rss(p.pid)
                    time.sleep(.8)
                    b=cpu_ticks(p.pid)
                    elapsed=time.monotonic()-start
                    cpu=100*(b-a)/os.sysconf("SC_CLK_TCK")/elapsed
                    print(f"Run {run+1}: {cpu:.2f}% of one CPU core during {elapsed:.3f}s; {memory}")
                    result=lines.get(timeout=5)
                    if result!="IDLE SMOKE PASS: zero additional redraws in one second":
                        raise RuntimeError(f"idle verification failed: {result}")
                    print(result)
                    if p.wait(timeout=5)!=0:
                        raise RuntimeError(p.stderr.read())
                finally:
                    if p.poll() is None:
                        p.kill()
                        p.wait(timeout=5)
                reader.join(timeout=1)
        finally:
            compositor.terminate()
            try:compositor.wait(timeout=5)
            except subprocess.TimeoutExpired:
                compositor.kill();compositor.wait(timeout=5)
