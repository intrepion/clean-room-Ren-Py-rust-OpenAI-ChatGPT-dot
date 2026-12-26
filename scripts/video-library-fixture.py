"""Generate a small original video library for native replay and render smoke."""
import base64,hashlib,json,pathlib,struct,sys
video=pathlib.Path(__file__).resolve().parents[1]/"examples/video-fixture.avi"
blobs=[video.read_bytes(),base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGOYGWr8HwAEzQIhqMNeiAAAAABJRU5ErkJggg==")]
descs=[{"sha256":hashlib.sha256(b).hexdigest(),"size":len(b)} for b in blobs]
manifest={"format":"storyloom-media-v1","project":{"format":"storyloom-project-v2","title":"Tide footage fixture","activeFile":"start.loom","files":[{"name":"start.loom","source":"scene start|room\nsay Clerk|Ready\nvideo tide|chart|Tide rises in the footage.|once\nsay Clerk|The written record says the tide rises.\nsay Clerk|Done\nend"}]},"blobs":descs,"assets":[{"kind":kind,"id":id,"pose":"","sha256":d["sha256"]} for (kind,id),d in zip([("video","tide"),("background","chart")],descs)]}
raw=json.dumps(manifest,separators=(",",":")).encode()
pathlib.Path(sys.argv[1]).write_bytes(b"SLB1"+struct.pack(">I",len(raw))+raw+b"".join(blobs))
