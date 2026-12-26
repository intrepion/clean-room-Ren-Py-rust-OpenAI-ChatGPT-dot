"""Generate original deterministic PCM library fixtures (silent except tiny tag samples)."""
import argparse
import base64
import hashlib
import json
import pathlib
import struct

def create(path: pathlib.Path, count: int = 17) -> str:
    if not 1 <= count <= 32:
        raise ValueError("fixture track count must be 1–32")
    blobs = []
    for i in range(count):
        data = bytes(1024 * 1024 - 2) + struct.pack("<h", i)
        blobs.append(b"RIFF" + struct.pack("<I", len(data) + 36) + b"WAVEfmt "
                     + struct.pack("<IHHIIHH", 16, 1, 1, 22050, 44100, 2, 16)
                     + b"data" + struct.pack("<I", len(data)) + data)
    blobs.append(base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGOYGWr8HwAEzQIhqMNeiAAAAABJRU5ErkJggg=="))
    descriptors = [{"sha256": hashlib.sha256(blob).hexdigest(), "size": len(blob)} for blob in blobs]
    manifest = {"format": "storyloom-media-v1",
                "project": {"format": "storyloom-project-v2", "title": "Library fixture",
                            "activeFile": "start.loom", "files": [{"name": "start.loom",
                              "source": "scene start|room\nplay music|track0\nsay Ada|Media library\nsay Ada|Second\nend"}]},
                "blobs": descriptors,
                "assets": [{"kind": "audio", "id": f"track{i}", "pose": "", "sha256": descriptor["sha256"]}
                           for i, descriptor in enumerate(descriptors[:-1])] + [{"kind":"background","id":"room","pose":"","sha256":descriptors[-1]["sha256"]}]}
    raw = json.dumps(manifest, separators=(",", ":")).encode()
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("wb") as output:
        output.write(b"SLB1" + struct.pack(">I", len(raw)) + raw)
        for blob in blobs:
            output.write(blob)
    return hashlib.sha256(raw).hexdigest()

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=pathlib.Path)
    parser.add_argument("--tracks", type=int, default=17)
    args = parser.parse_args()
    print(create(args.output, args.tracks))
