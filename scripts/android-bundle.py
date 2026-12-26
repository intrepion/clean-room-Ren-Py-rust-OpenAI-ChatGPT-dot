#!/usr/bin/env python3
"""Build/validate an unsigned AAB using pinned official build-only tools.

Run on x86_64 Linux with Android SDK, Java, and compiled Storyloom APK inputs.
No production signing, store upload, installation or system-wide changes.
"""
import argparse
import hashlib
import json
import pathlib
import platform
import shutil
import subprocess
import tempfile
import urllib.request
import zipfile
import xml.etree.ElementTree as ET

BUNDLETOOL=("https://github.com/google/bundletool/releases/download/1.18.3/bundletool-all-1.18.3.jar","a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29")
AAPT2=("https://dl.google.com/dl/android/maven2/com/android/tools/build/aapt2/9.5.3-16666295/aapt2-9.5.3-16666295-linux.jar","fa1014cb1431622d292ef55ba870e75882ea19987bec541698b912f446a2d08f")
LIMIT=64*1024*1024

def digest(path):
    with path.open("rb") as stream:return hashlib.file_digest(stream,"sha256").hexdigest()

def fetch(directory, descriptor):
    url,sha=descriptor
    target=directory/url.rsplit("/",1)[1]
    if target.is_file():
        if digest(target)!=sha:raise ValueError("cached build tool checksum mismatch")
        return target
    directory.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=directory,prefix="fetch-") as temp:
        pending=pathlib.Path(temp)/target.name
        with urllib.request.urlopen(url,timeout=45) as response,pending.open("wb") as output:
            size=0
            while data:=response.read(1024*1024):
                size+=len(data)
                if size>LIMIT:raise ValueError("build tool download exceeds limit")
                output.write(data)
        if digest(pending)!=sha:raise ValueError("downloaded build tool checksum mismatch")
        pending.rename(target)
    return target

def assemble(proto, module, dex, lib):
    """Transform AAPT2 protobuf APK into a deterministic base module."""
    with zipfile.ZipFile(proto) as source,zipfile.ZipFile(module,"x",zipfile.ZIP_DEFLATED,compresslevel=6) as dest:
        names=source.namelist()
        if names.count("AndroidManifest.xml")!=1 or names.count("resources.pb")!=1:raise ValueError("missing protobuf manifest/resource table")
        def put(name, data):
            info=zipfile.ZipInfo(name,date_time=(1980,1,1,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED
            dest.writestr(info,data)
        for name in sorted(names):
            if name.endswith("/"):continue
            if name=="AndroidManifest.xml":put("manifest/AndroidManifest.xml",source.read(name))
            elif name=="resources.pb" or name.startswith(("res/","assets/")):
                if pathlib.PurePosixPath(name).is_absolute() or ".." in pathlib.PurePosixPath(name).parts:raise ValueError("unsafe resource path")
                put(name,source.read(name))
        classes=sorted(dex.glob("classes*.dex"))
        if not classes:raise ValueError("missing compiled classes")
        for path in classes:put("dex/"+path.name,path.read_bytes())
        for abi in ("arm64-v8a","x86_64"):
            path=lib/abi/"libstoryloom_jni.so"
            put("lib/"+abi+"/"+path.name,path.read_bytes())

def check_game(archive, prefix, prepared):
    meta=json.loads((prepared/"game-info.json").read_text())
    name=meta["game"]
    if name not in ("game.json","game.slb"):raise ValueError("invalid packaged game name")
    with zipfile.ZipFile(archive) as z:
        if json.loads(z.read(prefix+"assets/game-info.json"))!=meta:raise ValueError("packaged metadata mismatch")
        with z.open(prefix+"assets/"+name) as stream:
            if hashlib.file_digest(stream,"sha256").hexdigest()!=meta["sha256"]:raise ValueError("packaged game digest mismatch")
        for abi in ("arm64-v8a","x86_64"):
            if prefix+"lib/"+abi+"/libstoryloom_jni.so" not in z.namelist():raise ValueError("missing native ABI")

def run(*args,capture=False):
    return subprocess.run([str(a) for a in args],check=True,text=True,capture_output=capture).stdout

def build(prepared,out,platform_jar,tools,zipalign):
    if platform.system()!="Linux" or platform.machine()!="x86_64":raise ValueError("official Google Linux AAPT2 is x86_64; use the hosted Linux SDK builder")
    tools.mkdir(parents=True,exist_ok=True)
    bundletool=fetch(tools,BUNDLETOOL);aaptjar=fetch(tools,AAPT2)
    with tempfile.TemporaryDirectory(prefix="aab-",dir=out) as name:
        work=pathlib.Path(name)
        aapt=work/"aapt2"
        with zipfile.ZipFile(aaptjar) as z:aapt.write_bytes(z.read("aapt2"))
        aapt.chmod(0o755)
        compiled=work/"compiled.zip";proto=work/"proto.apk";module=work/"base.zip"
        run(aapt,"compile","--dir",prepared/"res","-o",compiled)
        run(aapt,"link","--proto-format","-I",platform_jar,"--manifest",prepared/"AndroidManifest.xml","-A",out/"assets","-o",proto,compiled)
        assemble(proto,module,out/"dex",out/"lib")
        config=work/"BundleConfig.json"
        config.write_text(json.dumps({"optimizations":{"uncompressNativeLibraries":{"enabled":True,"alignment":"PAGE_ALIGNMENT_16K"}}}))
        aab=out/"storyloom-unsigned.aab"
        run("java","-jar",bundletool,"build-bundle","--modules="+str(module),"--output="+str(aab),"--config="+str(config))
        run("java","-jar",bundletool,"validate","--bundle="+str(aab))
        alignment=run("java","-jar",bundletool,"dump","config","--bundle="+str(aab),capture=True)
        if "PAGE_ALIGNMENT_16K" not in alignment:raise ValueError("AAB native alignment is not 16 KiB")
        check_game(aab,"base/",prepared)
        meta=json.loads((prepared/"game-info.json").read_text())
        manifest=ET.fromstring(run("java","-jar",bundletool,"dump","manifest","--bundle="+str(aab),"--module=base",capture=True))
        android="{http://schemas.android.com/apk/res/android}"
        if manifest.attrib.get("package")!=meta["identifier"] or manifest.attrib.get(android+"versionCode")!=str(meta["build"]) or manifest.attrib.get(android+"versionName")!=meta["version"]:
            raise ValueError("AAB manifest metadata mismatch")
        # Build a local universal development APK from the unsigned bundle and verify actual alignment.
        apks=work/"qa.apks"
        run("java","-jar",bundletool,"build-apks","--bundle="+str(aab),"--output="+str(apks),"--mode=universal",
            "--ks="+str(out/"debug.keystore"),"--ks-pass=pass:android","--ks-key-alias=storyloom","--key-pass=pass:android")
        apk=work/"universal.apk"
        with zipfile.ZipFile(apks) as z,apk.open("wb") as stream:
            with z.open("universal.apk") as member:shutil.copyfileobj(member,stream)
        run(zipalign,"-c","-P","16","4",apk)
        check_game(apk,"",prepared)
        # Exercise the ABI-specific delivery path as well as the universal QA APK.
        spec=work/"arm64-device.json"
        spec.write_text(json.dumps({"supportedAbis":["arm64-v8a"],"supportedLocales":["en"],"screenDensity":440,"sdkVersion":37}))
        arm64=work/"arm64.apks"
        run("java","-jar",bundletool,"build-apks","--bundle="+str(aab),"--output="+str(arm64),"--device-spec="+str(spec),
            "--ks="+str(out/"debug.keystore"),"--ks-pass=pass:android","--ks-key-alias=storyloom","--key-pass=pass:android")
        native_seen=0;game_seen=0;meta_seen=0
        with zipfile.ZipFile(arm64) as splits:
            for i,entry in enumerate(sorted(splits.namelist())):
                if not entry.endswith(".apk"):continue
                split=work/f"split-{i}.apk"
                with splits.open(entry) as member,split.open("wb") as stream:shutil.copyfileobj(member,stream)
                run(zipalign,"-c","-P","16","4",split)
                with zipfile.ZipFile(split) as z:
                    entries=set(z.namelist())
                    if "lib/x86_64/libstoryloom_jni.so" in entries:raise ValueError("x86 library in arm64-targeted APK")
                    native="lib/arm64-v8a/libstoryloom_jni.so"
                    if native in entries:
                        native_seen+=1
                        with z.open(native) as stream:
                            if hashlib.file_digest(stream,"sha256").hexdigest()!=digest(out/native):raise ValueError("delivered arm64 library differs")
                    game="assets/"+meta["game"]
                    if game in entries:
                        game_seen+=1
                        with z.open(game) as stream:
                            if hashlib.file_digest(stream,"sha256").hexdigest()!=meta["sha256"]:raise ValueError("delivered game differs")
                    if "assets/game-info.json" in entries:
                        meta_seen+=1
                        if json.loads(z.read("assets/game-info.json"))!=meta:raise ValueError("delivered game metadata differs")
        if (native_seen,game_seen,meta_seen)!=(1,1,1):raise ValueError("arm64 targeted delivery missing or duplicated game/native resources")
        print("Verified unsigned AAB + universal and arm64-targeted development APKs: ",aab.stat().st_size,"bytes",digest(aab))

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    for arg in ("prepared","out","platform-jar","tools","zipalign"):parser.add_argument("--"+arg,type=pathlib.Path,required=True)
    options=parser.parse_args()
    build(options.prepared,options.out,options.platform_jar,options.tools,options.zipalign)
