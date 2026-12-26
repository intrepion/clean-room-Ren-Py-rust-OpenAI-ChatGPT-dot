#!/usr/bin/env python3
"""Build reproducible local QA archives and verify extracted native executables.

No publishing, signing, installation, or user data transfer occurs.
"""
import argparse
import gzip
import hashlib
import io
import json
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
COMPONENTS = {"cli": "storyloom", "desktop": "storyloom-desktop", "sync": "storyloom-sync"}
NOTICE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")

def require(condition, message):
    if not condition:
        raise ValueError(message)

def sha(data):
    return hashlib.sha256(data).hexdigest()

def command(*args, **kwargs):
    return subprocess.run(args, cwd=ROOT, check=True, **kwargs)

def metadata():
    host = next(line.split(": ",1)[1] for line in command("rustc","-vV",capture_output=True,text=True).stdout.splitlines() if line.startswith("host: "))
    doc=json.loads(command("cargo","metadata","--locked","--format-version","1","--filter-platform",host,
                           "--features","storyloom-desktop/native",capture_output=True,text=True).stdout)
    return host,doc

def closure(doc, package):
    packages={p["id"]:p for p in doc["packages"]}
    nodes={n["id"]:n for n in doc["resolve"]["nodes"]}
    todo=[next(p["id"] for p in packages.values() if p["name"]==package and p["source"] is None)]
    visited=set()
    while todo:
        key=todo.pop()
        if key in visited:
            continue
        visited.add(key)
        for dep in nodes[key]["deps"]:
            if any(k["kind"] in (None,"build") for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    return sorted((packages[key] for key in visited),key=lambda p:(p["name"],p["version"]))

def notice_files(package):
    base=pathlib.Path(package["manifest_path"]).parent.resolve()
    files=set(p for p in base.iterdir() if p.is_file() and p.name.upper().startswith(NOTICE_PREFIXES))
    for directory in ("LICENSES","licenses"):
        folder=base/directory
        if folder.is_dir():
            files.update(p for p in folder.rglob("*") if p.is_file())
    if package.get("license_file"):
        path=base/package["license_file"]
        if path.is_file():
            files.add(path)
    for path in files:
        if not path.resolve().is_relative_to(base):
            raise ValueError(f"unexpected license file outside crate: {package['name']}")
    if files:
        return [(str(p.relative_to(base)).replace(os.sep,"/"),p.read_bytes()) for p in sorted(files)]
    backup=ROOT/"licenses/upstream"/f"{package['name']}-{package['version']}"
    if backup.is_dir():
        base=backup.parent
        expected=dict((name,digest) for digest,name in (line.split("  ",1) for line in (base/"SHA256SUMS").read_text().splitlines()))
        result=[]
        for p in sorted(backup.iterdir()):
            if p.is_file():
                data=p.read_bytes()
                if expected.get(p.relative_to(base).as_posix())!=sha(data):
                    raise ValueError(f"unverified pinned upstream notice: {p.name}")
                result.append((p.name,data))
        if result:
            return result
    raise ValueError(f"unresolved upstream license text: {package['name']} {package['version']}")

def package_contents(component, binary, doc, project=None):
    package=COMPONENTS[component]
    files={binary.name:binary.read_bytes(),"LICENSE":(ROOT/"LICENSE").read_bytes(),
           "The-Glass-Lantern.loom":(ROOT/"examples/glass-lantern-stage.loom").read_bytes()}
    if project is not None:
        require(component=="desktop","standalone project requires the desktop player")
        files.pop("The-Glass-Lantern.loom")
        filename="storyloom-game.slb" if project.startswith(b"SLB1") else "storyloom-game.json"
        files[filename]=project
        files["README.txt"]=(f"Portable Storyloom game. Run {binary.name} from this extracted folder.\n"
                             f"Keep {filename} beside the executable.\n"
                             "F5/F9 save/load in this folder; keep it writable.\n"
                             "No installer or production signing. Do not publish without rights and platform review.\n").encode()
    else:
        files["README.txt"]=(f"Storyloom {component} development QA package. Not a public release.\n"
                             "No installer or production signing.\n"
                             "See the repository README for commands and limitations.\n").encode()
    entries=[]
    for p in closure(doc,package):
        if p["source"] is None:
            continue
        licenses=[]
        for name,data in notice_files(p):
            target=f"notices/{p['name']}-{p['version']}/{name}"
            files[target]=data
            licenses.append({"file":target,"sha256":sha(data)})
        entries.append({"name":p["name"],"version":p["version"],"license":p["license"],
                        "source":p["repository"] or p["source"],"files":licenses,
                        "release_review_required":any(x["file"].endswith("/REVIEW-REQUIRED.txt") for x in licenses)})
    files["THIRD-PARTY.json"]=(json.dumps(entries,indent=2,sort_keys=True)+"\n").encode()
    if component=="desktop":
        for font_license in ("Liberation-Sans-OFL.txt","Noto-fonts-LICENSE.txt","StoryloomJP-OFL.txt","Font-Provenance.txt"):
            files["notices/"+font_license]=(ROOT/"crates/storyloom-desktop/assets"/font_license).read_bytes()
    return files,entries

def archive_bytes(files, executable):
    buffer=io.BytesIO()
    with gzip.GzipFile(fileobj=buffer,mode="wb",mtime=0,filename="") as stream:
        with tarfile.open(fileobj=stream,mode="w",format=tarfile.PAX_FORMAT) as archive:
            for name,data in sorted(files.items()):
                entry=tarfile.TarInfo(name)
                entry.size=len(data); entry.mtime=0
                entry.mode=0o755 if name==executable else 0o644
                entry.uid=entry.gid=0; entry.uname=entry.gname=""
                archive.addfile(entry,io.BytesIO(data))
    return buffer.getvalue()

def verify(data, executable, component, original):
    with tarfile.open(fileobj=io.BytesIO(data),mode="r:gz") as archive:
        members=archive.getmembers()
        require(len({m.name for m in members})==len(members),"duplicate archive member")
        require(all(m.isfile() and not pathlib.PurePosixPath(m.name).is_absolute()
                   and ".." not in pathlib.PurePosixPath(m.name).parts and "\\" not in m.name and ":" not in m.name
                   for m in members),"unsafe archive member")
        manifest=json.load(archive.extractfile("MANIFEST.json"))
        expected=manifest["files"]
        require(set(expected)|{"MANIFEST.json"}=={m.name for m in members},"archive inventory mismatch")
        for name,digest in expected.items():
            require(sha(archive.extractfile(name).read())==digest,"digest mismatch: "+name)
        require(expected[executable]==sha(original.read_bytes()),"executable differs from original")
        with tempfile.TemporaryDirectory(prefix="storyloom-package-") as tempdir:
            tmp=pathlib.Path(tempdir)
            path=tmp/executable
            path.write_bytes(archive.extractfile(executable).read())
            path.chmod(0o755)
            game_files=[name for name in ("storyloom-game.json","storyloom-game.slb") if name in expected]
            require(len(game_files)<=1,"ambiguous bundled game")
            if game_files:
                require(component=="desktop","bundled game requires desktop executable")
                project=tmp/game_files[0]
                project.write_bytes(archive.extractfile(project.name).read())
                other=tmp/"different-cwd"
                other.mkdir()
                # Verify a double-click-style launch resolves the project beside
                # the binary, not from the caller's working directory.
                explicit=subprocess.run([str(path),"--bundle" if project.suffix==".slb" else "--project",str(project),"--validate"],cwd=other,capture_output=True,text=True,timeout=30)
                result=subprocess.run([str(path),"--validate"],cwd=other,capture_output=True,text=True,timeout=30)
                require(explicit.returncode==0 and explicit.stdout.startswith("PROJECT VALID SL1:"),"explicit game validation failed: "+explicit.stdout+explicit.stderr)
                require(result.returncode==0 and result.stdout==explicit.stdout,"automatic bundled game validation differs")
            else:
                story=tmp/"The-Glass-Lantern.loom"
                story.write_bytes(archive.extractfile(story.name).read())
                if component=="desktop":
                    args=["--story",str(story),"--headless-replay"]
                elif component=="cli":
                    args=["validate",str(story)]
                else:
                    args=[]
                result=subprocess.run([str(path),*args],cwd=tmp,capture_output=True,text=True,timeout=30)
            if component=="sync":
                require(result.returncode!=0 and "usage: storyloom-sync" in result.stderr,"sync executable did not report expected usage")
            else:
                require(result.returncode==0,"extracted smoke failed: "+result.stdout+result.stderr)
            if component=="sync" and sys.platform.startswith("linux"):
                command(sys.executable,"scripts/sync-smoke.py",
                        env={**os.environ,"STORYLOOM_SYNC_BINARY":str(path)})

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--component",choices=COMPONENTS,required=True)
    parser.add_argument("--binary",type=pathlib.Path)
    parser.add_argument("--project",type=pathlib.Path,help="Embed a validated standalone game alongside the native desktop player")
    parser.add_argument("--out",type=pathlib.Path,default=ROOT/"target/packages")
    args=parser.parse_args()
    project=None
    if args.project:
        require(args.component=="desktop","--project requires --component desktop")
        with args.project.open("rb") as stream:
            limit=256*1024*1024 if stream.read(4)==b"SLB1" else 4*1024*1024
            stream.seek(0)
            project=stream.read(limit+1)
        require(len(project)<=limit,"project exceeds size limit")
    host,doc=metadata()
    binary=args.binary or ROOT/"target/release"/(COMPONENTS[args.component]+(".exe" if os.name=="nt" else ""))
    binary=binary.resolve()
    files,entries=package_contents(args.component,binary,doc,project)
    manifest={"format":"storyloom-native-game-v1" if project is not None else "storyloom-qa-package-v1","component":args.component,"target":host,
              "files":{key:sha(value) for key,value in sorted(files.items())},
              "release_review_required":[p["name"]+" "+p["version"] for p in entries if p["release_review_required"]]}
    files["MANIFEST.json"]=(json.dumps(manifest,indent=2,sort_keys=True)+"\n").encode()
    data=archive_bytes(files,binary.name)
    require(data==archive_bytes(files,binary.name),"archive is not repeatable for exact input bytes")
    verify(data,binary.name,args.component,binary)
    args.out.mkdir(parents=True,exist_ok=True)
    suffix=f"game-{sha(project)[:12]}" if project is not None else "qa"
    destination=args.out/f"storyloom-{args.component}-{host}-{suffix}.tar.gz"
    if project is not None and destination.exists():
        require(destination.read_bytes()==data,"existing standalone export differs; choose a fresh output folder")
    else:
        destination.write_bytes(data)
    if manifest["release_review_required"]:
        print("Unresolved public release notice: "+", ".join(manifest["release_review_required"]))
    print(f"{'Standalone game' if project is not None else 'QA'} package verified: {destination.name}; {len(data)} bytes, {len(entries)} third-party entries; sha256 {sha(data)}")

if __name__=="__main__":
    main()
