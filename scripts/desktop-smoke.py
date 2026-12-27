"""Exercise actual native PNG composition using original generated fixtures."""
import base64
import json
from pathlib import Path
import struct
import subprocess
import tempfile
import zlib

def png(rgba):
    def chunk(name,data):
        return struct.pack(">I",len(data))+name+data+struct.pack(">I",zlib.crc32(name+data))
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",2,2,8,6,0,0,0))+chunk(b"IDAT",zlib.compress((b"\0"+bytes(rgba)*2)*2))+chunk(b"IEND",b"")
def asset(id,rgba,kind="background",pose=""):
    return {"kind":kind,"id":id,"pose":pose,"data":base64.b64encode(png(rgba)).decode()}
source="scene start|harbor\nsay Mira|First.\nshow mira|neutral|left\nsay Mira|Second.\nchoice Go|tower\nscene tower|tower\nsay Mira|Third.\nend"
assets=[asset("harbor",[198,46,115,255]),asset("tower",[45,175,82,255]),asset("mira",[210,200,54,255],"sprite","neutral")]
binary=Path("target/release/storyloom-desktop")
with tempfile.TemporaryDirectory(prefix="storyloom-desktop-fixture-") as directory:
    path=Path(directory)
    project=path/"project.json";project.write_text(json.dumps({"format":"storyloom-project-v3","title":"Native fixture","files":[{"name":"story.loom","source":source}],"activeFile":"story.loom","assets":assets}))
    result=subprocess.run([str(binary),"--project",str(project),"--render-smoke"],check=True,capture_output=True,text=True)
    print(result.stdout,end="")
    if "INITIAL CORNER [198, 46, 115, 255]" not in result.stdout:raise SystemExit("custom background was not rendered")
    if "ADVANCED SPRITE PROBE [210, 200, 54, 255]" not in result.stdout:raise SystemExit("custom sprite was not rendered")
    fingerprint=0xcbf29ce484222325
    for byte in source.encode():fingerprint=((fingerprint^byte)*0x100000001b3)&0xffffffffffffffff
    checkpoint=path/"checkpoint.json";checkpoint.write_text(json.dumps({"format":"storyloom-checkpoint-v1","source":source,"save":f"SL1:{fingerprint:016x}:aaA","assets":assets}))
    result=subprocess.run([str(binary),"--checkpoint",str(checkpoint),"--render-smoke"],check=True,capture_output=True,text=True)
    print(result.stdout,end="")
    if "INITIAL CORNER [45, 175, 82, 255]" not in result.stdout:raise SystemExit("checkpoint artwork was not rendered")
    gallery_source=source.replace("scene tower|tower\n","scene tower|tower\nset unlock_m|yes\n")
    gallery_project=path/"gallery.json"
    gallery_project.write_text(json.dumps({"format":"storyloom-project-v3","title":"Native gallery fixture","files":[{"name":"story.loom","source":gallery_source}],"activeFile":"story.loom","assets":assets,"gallery":[{"id":"m","title":"Tower memory","description":"Remember the tower.","background":"tower","unlock":"unlock_m","scene":"tower"}]}))
    result=subprocess.run([str(binary),"--project",str(gallery_project),"--render-replay"],check=True,capture_output=True,text=True)
    print(result.stdout,end="")
    if "GALLERY RENDER PASS" not in result.stdout:raise SystemExit("gallery did not render and restore the exact ending")
