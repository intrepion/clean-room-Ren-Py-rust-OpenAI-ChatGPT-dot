"""Measure per-crate authored Rust files with LLVM branch coverage."""
import json, os, pathlib, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "target" / "coverage"
OUT.mkdir(parents=True, exist_ok=True)
for profile in OUT.glob("*.profraw"):
    profile.unlink()
TOOLCHAIN = "nightly-2026-12-16"
def run(args, **kwargs):
    return subprocess.run(args, cwd=ROOT, check=True, **kwargs)
sysroot = pathlib.Path(run(["rustc", "+"+TOOLCHAIN, "--print", "sysroot"], capture_output=True, text=True).stdout.strip())
host = next(line.split(": ")[1] for line in run(["rustc", "+"+TOOLCHAIN, "-vV"], capture_output=True, text=True).stdout.splitlines() if line.startswith("host: "))
llvm = sysroot / "lib" / "rustlib" / host / "bin"
env = {**os.environ, "CARGO_TARGET_DIR": str(OUT / "build"), "RUSTFLAGS": "-C instrument-coverage -Z coverage-options=branch", "LLVM_PROFILE_FILE": str(OUT / "%p-%m.profraw")}
result = run(["cargo", "+"+TOOLCHAIN, "test", "--locked", "--workspace", "--message-format=json"], env=env, capture_output=True, text=True)
# Exercise the actual server process with a synthetic loopback-only fixture; graceful
# shutdown flushes the instrumented executable's profile before the merge.
sync_binary = OUT / "build" / "debug" / "storyloom-sync"
if (ROOT / "crates/storyloom-sync").is_dir():
    run([sys.executable, "scripts/sync-smoke.py"], env={**env, "STORYLOOM_SYNC_BINARY": str(sync_binary)})
objects = set()
for line in result.stdout.splitlines():
    if line.startswith("{"):
        item = json.loads(line)
        if item.get("reason") == "compiler-artifact" and item.get("executable"):
            objects.add(item["executable"])
run([str(llvm/"llvm-profdata"), "merge", "-sparse", *map(str, OUT.glob("*.profraw")), "-o", str(OUT/"merged.profdata")])
objects = sorted(objects)
report = run([str(llvm/"llvm-cov"), "export", "--instr-profile="+str(OUT/"merged.profdata"), objects[0], *[arg for obj in objects[1:] for arg in ["--object",obj]]], capture_output=True, text=True)
(OUT/"report.json").write_text(report.stdout)
data=json.loads(report.stdout)["data"]
counts={}
for part in data:
    for file in part["files"]:
        path=pathlib.Path(file["filename"])
        try:
            rel=path.relative_to(ROOT)
        except ValueError:
            continue
        if len(rel.parts)<4 or rel.parts[0]!="crates" or rel.parts[2]!="src":
            continue
        crate=rel.parts[1]
        c=counts.setdefault(crate,{"lines":[0,0],"branches":[0,0]})
        for kind in c:
            c[kind][0]+=file["summary"][kind]["covered"]
            c[kind][1]+=file["summary"][kind]["count"]
print(json.dumps(counts, indent=2))
if "--report-only" not in sys.argv:
    baseline=json.loads((ROOT/"docs/coverage-baseline.json").read_text())
    for crate, minimum in baseline.items():
        for kind, threshold in minimum.items():
            covered,total=counts[crate][kind]
            if not total or covered*100/total+1e-8 < threshold:
                raise SystemExit(f"{crate} {kind} below {threshold}%: {covered}/{total}")
