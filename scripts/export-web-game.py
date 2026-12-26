#!/usr/bin/env python3
"""Export one validated Storyloom project into a fresh, private static web directory.

The regular workbench build (web/dist) is never replaced. No deployment occurs.
"""
import argparse
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
LIMIT = 4 * 1024 * 1024
BUNDLE_LIMIT = 256 * 1024 * 1024

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def export(project, output, base):
    project = project.resolve(strict=True)
    output = output.absolute()
    if output.exists() or output.is_symlink():
        raise ValueError("output must be a new directory")
    if not re.fullmatch(r"/(?:[A-Za-z0-9_-]+/)*", base):
        raise ValueError("base must be / or an absolute slash-terminated site path")
    if not project.is_file():
        raise ValueError("project must be a file")
    with project.open("rb") as stream:
        media=stream.read(4)==b"SLB1"
        stream.seek(0)
        limit=BUNDLE_LIMIT if media else LIMIT
        contents = stream.read(limit + 1)
    if len(contents) > limit:
        raise ValueError("project exceeds size limit")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="storyloom-web-export-", dir=output.parent) as directory:
        stage = pathlib.Path(directory)
        snapshot = stage / ("project.slb" if media else "project.json")
        snapshot.write_bytes(contents)
        subprocess.run(["cargo", "run", "--locked", "--release", "-p", "storyloom", "--",
                        "validate-bundle" if media else "validate-project", str(snapshot)], cwd=ROOT, check=True)
        site = stage / "site"
        env = {**os.environ, "STORYLOOM_GAME":str(snapshot), "STORYLOOM_OUT_DIR":str(site), "STORYLOOM_BASE":base}
        npm = shutil.which("npm") or shutil.which("npm.cmd")
        if not npm:
            raise ValueError("npm not found")
        subprocess.run([npm, "run", "build"], cwd=ROOT/"web", env=env, check=True)
        # The standalone HTML embeds only the elected game. Leave the engine's
        # normal generated public directory untouched and remove the demo from
        # the private export, then rebuild its own offline asset inventory.
        (site/"generated/sample.loom").unlink(missing_ok=True)
        if media: shutil.copyfile(snapshot,site/"generated/game.slb")
        shutil.copyfile(ROOT/"LICENSE", site/"LICENSE")
        subprocess.run(["node", "scripts/offline.mjs"], cwd=ROOT/"web", env=env, check=True)
        files = {p.relative_to(site).as_posix():digest(p) for p in sorted(site.rglob("*")) if p.is_file()}
        manifest = {"format":"storyloom-web-game-v1", "base":base,
                    "project_sha256":hashlib.sha256(contents).hexdigest(), "files":files}
        (site/"MANIFEST.json").write_text(json.dumps(manifest,sort_keys=True,indent=2)+"\n", encoding="utf8")
        if output.exists() or output.is_symlink():
            raise ValueError("output appeared during export")
        site.rename(output)
    print(f"Private web game exported: {output} ({len(files)} verified asset digests)")

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--project", required=True, type=pathlib.Path)
    p.add_argument("--out", required=True, type=pathlib.Path)
    p.add_argument("--base", default="/")
    args=p.parse_args()
    export(args.project,args.out,args.base)

if __name__=="__main__":
    main()
