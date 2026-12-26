"""Launch a development app on one hosted simulator and require a completed Metal frame."""
import argparse, hashlib, json, pathlib, struct, subprocess, time

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = ROOT / "target/ios-simulator/Storyloom.app"
BUNDLE = "com.intrepion.storyloom"

def run(*args, timeout=30):
    print(f"simctl {args[0]} (timeout {timeout}s)", flush=True)
    try:
        return subprocess.run(["xcrun", "simctl", *args], check=True, text=True,
                              capture_output=True, timeout=timeout).stdout.strip()
    except subprocess.SubprocessError as error:
        print(f"simctl {args[0]} failed: {error}", flush=True)
        if error.stderr:
            print(error.stderr, flush=True)
        raise


def discover_devices():
    # CoreSimulatorService may take longer to initialize on a fresh hosted runner.
    # Retry only the read-only discovery timeout, never a failed app assertion.
    for attempt in range(1, 4):
        try:
            return json.loads(run("list", "devices", "available", "-j", timeout=90))["devices"]
        except subprocess.TimeoutExpired:
            if attempt == 3:
                raise
            print(f"Simulator discovery timed out (attempt {attempt}/3); retrying", flush=True)
            time.sleep(2)


def verify_packaged_checkpoint(container, prepared):
    meta=json.loads((prepared/"game-info.json").read_text())
    checkpoint=json.loads((container/"Documents"/"storyloom-checkpoint.json").read_text())
    if meta["game"]=="game.slb":
        with (prepared/"game.slb").open("rb") as stream:
            header=stream.read(8)
            assert header[:4]==b"SLB1"
            manifest=stream.read(struct.unpack(">I",header[4:])[0])
        expected=hashlib.sha256(manifest).hexdigest()
        if checkpoint.get("format")!="storyloom-media-checkpoint-v1" or checkpoint.get("revision")!=expected:
            raise ValueError("installed app did not load the exact packaged media story")
    else:
        project=json.loads((prepared/"game.json").read_text())
        expected=project["source"] if "source" in project else "\n".join(f["source"] for f in project["files"])
        if checkpoint.get("source")!=expected:raise ValueError("installed app did not load the exact packaged story")
    if not checkpoint.get("save","").startswith("SL1:"):raise ValueError("missing valid initial checkpoint")
    print("iOS simulator: exact packaged game first-launch checkpoint verified")

def main(app=APP,bundle=BUNDLE,prepared=None):
    devices = discover_devices()
    phones = [d for runtime in sorted(devices, reverse=True) for d in devices[runtime]
              if d["name"].startswith("iPhone") and d["isAvailable"]]
    if not phones:
        raise SystemExit("No available iPhone simulator")
    device = phones[0]
    udid = device["udid"]
    booted_here = device["state"] != "Booted"
    try:
        if booted_here:
            run("boot", udid, timeout=120)
        run("bootstatus", udid, "-b", timeout=240)
        run("install", udid, str(app), timeout=90)
        container = pathlib.Path(run("get_app_container", udid, bundle, "data"))
        receipt = container / "Documents" / "metal-smoke.txt"
        receipt.unlink(missing_ok=True)
        print(run("launch", udid, bundle, "--storyloom-ci-smoke", timeout=90), flush=True)
        deadline = time.monotonic() + 45
        while time.monotonic() < deadline:
            if receipt.exists() and receipt.read_text() == "metal-frame-completed":
                print("iOS simulator: actual MTKView command buffer completed")
                if prepared is not None:verify_packaged_checkpoint(container,prepared)
                break
            time.sleep(0.5)
        else:
            raise SystemExit("No verified Metal frame from installed simulator application")
    finally:
        try:
            run("terminate", udid, bundle)
        except subprocess.SubprocessError:
            pass
        if booted_here:
            run("shutdown", udid, timeout=90)


if __name__ == "__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--app",type=pathlib.Path,default=APP);parser.add_argument("--bundle",default=BUNDLE)
    parser.add_argument("--prepared",type=pathlib.Path)
    options=parser.parse_args();main(options.app,options.bundle,options.prepared)
