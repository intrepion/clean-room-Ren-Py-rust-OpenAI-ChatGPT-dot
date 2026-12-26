#!/usr/bin/env python3
"""Prepare one validated, offline standalone mobile game's unsigned resources.

This creates a fresh directory and never signs, uploads, or installs an app.
Android and iOS build scripts consume the same validated metadata and game.
"""
import argparse
import hashlib
import json
import pathlib
import plistlib
import re
import struct
import subprocess
import tempfile
import zlib
import xml.etree.ElementTree as ET

ROOT=pathlib.Path(__file__).resolve().parents[1]
ANDROID="http://schemas.android.com/apk/res/android"
ET.register_namespace("android",ANDROID)

def validate_metadata(title, app_id, version, build):
    if not title.strip() or len(title)>80 or any(ord(c)<32 for c in title):
        raise ValueError("title must be 1–80 printable characters")
    if not re.fullmatch(r"[a-z][a-z0-9]*(?:\.[a-z][a-z0-9]*){2,7}",app_id) or len(app_id)>120:
        raise ValueError("use a lowercase reverse-DNS identifier with at least three components")
    if not re.fullmatch(r"(?:0|[1-9][0-9]{0,3})\.(?:0|[1-9][0-9]{0,3})\.(?:0|[1-9][0-9]{0,3})",version):
        raise ValueError("version must be three bounded numeric components")
    if not isinstance(build,int) or isinstance(build,bool) or not 1<=build<=999999:
        raise ValueError("build number must be 1–999999")

def chunk(name,data):
    return struct.pack(">I",len(data))+name+data+struct.pack(">I",zlib.crc32(name+data)&0xffffffff)

def icon(size, accent):
    """Original lighthouse/ledger emblem; four-sample antialiasing on small icons."""
    rows=[]
    for y in range(size):
        row=bytearray()
        for x in range(size):
            colors=[]
            for dx,dy in ((.25,.25),(.75,.25),(.25,.75),(.75,.75)):
                u=(x+dx)/size;v=(y+dy)/size
                # Full-bleed dark ocean with warm page and stylized beam.
                base=(12+int(17*v),31+int(36*v),43+int(40*v))
                wave=abs(v-(.77+.04*((u*6)%1-.5)))<.012
                page=.22<u<.78 and .27<v<.74 and v>.24+(u-.5)**2*.4
                spine=abs(u-.5)<.015 and .3<v<.74
                tower=.45<u<.55 and .22<v<.6
                beam=abs(v-.24)<.055 and abs(u-.5)<.23
                color=accent if (tower or beam or wave) else (228,213,171) if page and not spine else base
                colors.append(color)
            row.extend(sum(c[i] for c in colors)//4 for i in range(3))
        rows.append(b"\0"+row)
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",size,size,8,2,0,0,0))+chunk(b"IDAT",zlib.compress(b"".join(rows),9))+chunk(b"IEND",b"")

def prepare(project, output, title, app_id, version, build, accent="#D6A354"):
    validate_metadata(title,app_id,version,build)
    if not re.fullmatch(r"#[0-9a-fA-F]{6}",accent):raise ValueError("accent must be #RRGGBB")
    output=output.absolute()
    if output.exists() or output.is_symlink():raise ValueError("output must not exist")
    project=project.resolve(strict=True)
    with project.open("rb") as source:
        media=source.read(4)==b"SLB1";source.seek(0)
        limit=256*1024*1024 if media else 4*1024*1024
        content=source.read(limit+1)
    if len(content)>limit:raise ValueError("project exceeds limit")
    output.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="storyloom-mobile-",dir=output.parent) as temp:
        directory=pathlib.Path(temp)/"prepared";directory.mkdir()
        game="game.slb" if media else "game.json"
        (directory/game).write_bytes(content)
        subprocess.run(["cargo","run","--locked","--release","-p","storyloom","--","validate-bundle" if media else "validate-project",str(directory/game)],cwd=ROOT,check=True)
        metadata={"format":"storyloom-mobile-game-v1","title":title,"identifier":app_id,"version":version,"build":build,"game":game,"sha256":hashlib.sha256(content).hexdigest()}
        (directory/"game-info.json").write_text(json.dumps(metadata,ensure_ascii=False,sort_keys=True,indent=2)+"\n",encoding="utf8")
        manifest=ET.parse(ROOT/"mobile/android/AndroidManifest.xml")
        root=manifest.getroot();a=lambda k:"{"+ANDROID+"}"+k
        root.set("package",app_id);root.set(a("versionCode"),str(build));root.set(a("versionName"),version)
        app=root.find("application");app.set(a("label"),title);app.set(a("icon"),"@mipmap/ic_launcher")
        app.find("activity").set(a("name"),"com.intrepion.storyloom.StoryActivity")
        manifest.write(directory/"AndroidManifest.xml",encoding="utf-8",xml_declaration=True)
        color=tuple(bytes.fromhex(accent[1:]))
        for density,size in [("mdpi",48),("hdpi",72),("xhdpi",96),("xxhdpi",144),("xxxhdpi",192)]:
            path=directory/"res"/("mipmap-"+density);path.mkdir(parents=True);(path/"ic_launcher.png").write_bytes(icon(size,color))
        icons=directory/"Assets.xcassets"/"AppIcon.appiconset";icons.mkdir(parents=True)
        (icons/"AppIcon.png").write_bytes(icon(1024,color))
        (icons/"Contents.json").write_text(json.dumps({"images":[{"filename":"AppIcon.png","idiom":"universal","platform":"ios","size":"1024x1024"}],"info":{"author":"xcode","version":1}}))
        (icons.parent/"Contents.json").write_text(json.dumps({"info":{"author":"xcode","version":1}}))
        plist={"CFBundleIdentifier":app_id,"CFBundleName":title,"CFBundleDisplayName":title,"CFBundleExecutable":"Storyloom","CFBundlePackageType":"APPL","CFBundleShortVersionString":version,"CFBundleVersion":str(build),"MinimumOSVersion":"18.0","UIDeviceFamily":[1,2],"UILaunchScreen":{},"CFBundleIcons":{"CFBundlePrimaryIcon":{"CFBundleIconName":"AppIcon"}}}
        (directory/"Info.plist").write_bytes(plistlib.dumps(plist,sort_keys=True))
        (directory/"LICENSE").write_bytes((ROOT/"LICENSE").read_bytes())
        if output.exists() or output.is_symlink():raise ValueError("output already exists")
        directory.rename(output)
    return metadata

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project",type=pathlib.Path,required=True);parser.add_argument("--out",type=pathlib.Path,required=True)
    parser.add_argument("--title",required=True);parser.add_argument("--id",required=True);parser.add_argument("--version",default="0.1.0")
    parser.add_argument("--build",type=int,default=1);parser.add_argument("--accent",default="#D6A354")
    args=parser.parse_args()
    print(json.dumps(prepare(args.project,args.out,args.title,args.id,args.version,args.build,args.accent),ensure_ascii=False))
