"""Create small original geometric paper-familiar layers, without external assets."""
import argparse
import base64
import json
import pathlib
import struct
import zlib

ROOT = pathlib.Path(__file__).resolve().parent.parent

def png(width, height, pixel):
    def chunk(kind, data):
        return struct.pack(">I", len(data))+kind+data+struct.pack(">I", zlib.crc32(kind+data))
    raw=b"".join(b"\0"+bytes(c for x in range(width) for c in pixel(x,y)) for y in range(height))
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",width,height,8,6,0,0,0))+chunk(b"IDAT",zlib.compress(raw,9))+chunk(b"IEND",b"")

def body(x,y):
    if abs(x-32) > 12+y//3 or y<4 or y>59:
        return (0,0,0,0)
    if abs(x-32)<2 or abs(x-y)<2:
        return (75,116,120,255)
    return (234,207,153,255) if x<32 else (175,148,113,255)

def face(x,y):
    if ((x-20)**2+(y-25)**2<18) or ((x-44)**2+(y-25)**2<18):
        return (33,64,66,255)
    if 27<=x<=37 and 36<=y<=38:
        return (95,77,63,255)
    return (0,0,0,0)

def create(output):
    assets=[{"kind":"sprite","id":"familiar","pose":pose,"data":base64.b64encode(png(64,64,pixel)).decode()}
            for pose,pixel in [("body",body),("face",face)]]
    project={"format":"storyloom-project-v3","title":"Paper familiar fixture","activeFile":"rig.loom",
             "files":[{"name":"rig.loom","source":(ROOT/"examples/rig-fixture.loom").read_text()}],"assets":assets}
    output.parent.mkdir(parents=True,exist_ok=True)
    output.write_text(json.dumps(project,separators=(",",":")),encoding="utf8")

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output",type=pathlib.Path)
    create(parser.parse_args().output)
