"""Launch a development app on one hosted simulator and require a completed Metal frame."""
import json, pathlib, subprocess, time

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = ROOT / "target/ios-simulator/Storyloom.app"
BUNDLE = "com.intrepion.storyloom"

def run(*args, timeout=30):
    return subprocess.run(["xcrun", "simctl", *args], check=True, text=True,
                          capture_output=True, timeout=timeout).stdout.strip()

devices = json.loads(run("list", "devices", "available", "-j"))["devices"]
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
    run("install", udid, str(APP), timeout=90)
    container = pathlib.Path(run("get_app_container", udid, BUNDLE, "data"))
    receipt = container / "Documents" / "metal-smoke.txt"
    receipt.unlink(missing_ok=True)
    print(run("launch", udid, BUNDLE, "--storyloom-ci-smoke", timeout=90), flush=True)
    deadline = time.monotonic() + 45
    while time.monotonic() < deadline:
        if receipt.exists() and receipt.read_text() == "metal-frame-completed":
            print("iOS simulator: actual MTKView command buffer completed")
            break
        time.sleep(0.5)
    else:
        raise SystemExit("No verified Metal frame from installed simulator application")
finally:
    try:
        run("terminate", udid, BUNDLE)
    except subprocess.SubprocessError:
        pass
    if booted_here:
        run("shutdown", udid, timeout=90)
