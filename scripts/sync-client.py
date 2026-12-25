#!/usr/bin/env python3
"""Explicit, local-only portable checkpoint transfer (never runs in the background)."""
import argparse
import http.client
import json
import os
import pathlib
import sys
import tempfile

FILE_LIMIT = 4 * 1024 * 1024
WIRE_LIMIT = 2 * FILE_LIMIT + 4096

def call(port, method, payload, token):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
    try:
        connection.request("POST", f"/storyloom.sync.v1.CheckpointService/{method}",
                     json.dumps(payload).encode(), {
                         "content-type": "application/json",
                         "connect-protocol-version": "1",
                         "authorization": "Bearer " + token,
                     })
        response = connection.getresponse()
        body = response.read(WIRE_LIMIT + 1)
        if len(body) > WIRE_LIMIT:
            raise ValueError("sync response exceeds size limit")
        data = json.loads(body)
        if response.status != 200:
            raise ValueError(f"sync request failed: {response.status} {data.get('code', '')}")
        return data
    finally:
        connection.close()

def read_file(path):
    with path.open("rb") as file:
        data = file.read(FILE_LIMIT + 1)
    if len(data) > FILE_LIMIT:
        raise ValueError("checkpoint file exceeds size limit")
    return data.decode("utf-8")

def new_file(path, data):
    """Commit exclusively to a new path, preserving any existing file."""
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as temporary:
        temp = pathlib.Path(temporary.name)
    try:
        with temp.open("wb") as output:
            output.write(data)
            output.flush()
            os.fsync(output.fileno())
        os.link(temp, path)  # atomically fails rather than overwriting existing data
    finally:
        temp.unlink(missing_ok=True)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8467)
    commands = parser.add_subparsers(dest="command", required=True)
    push = commands.add_parser("put")
    push.add_argument("slot")
    push.add_argument("revision", type=int)
    push.add_argument("file", type=pathlib.Path)
    pull = commands.add_parser("get")
    pull.add_argument("slot")
    pull.add_argument("file", type=pathlib.Path)
    args = parser.parse_args()
    if not 1 <= args.port <= 65535:
        parser.error("invalid port")
    token = os.environ.get("STORYLOOM_SYNC_TOKEN", "")
    if len(token) != 64 or any(c not in "0123456789abcdefABCDEF" for c in token):
        parser.error("set STORYLOOM_SYNC_TOKEN to the local server token")
    try:
        if args.command == "put":
            if not 0 <= args.revision < 2**63 - 1:
                raise ValueError("invalid expected revision")
            record = call(args.port, "Put", {"slot":args.slot,
                          "expectedRevision":str(args.revision),
                          "checkpointJson":read_file(args.file)}, token)
        else:
            if args.file.exists():
                raise FileExistsError("destination already exists; choose a new file")
            record = call(args.port, "Get", {"slot":args.slot}, token)
            data = record["checkpointJson"].encode()
            if len(data) > FILE_LIMIT:
                raise ValueError("checkpoint exceeds size limit")
            new_file(args.file, data)
        print(f"Slot {args.slot}: revision {record['revision']}")
    except (OSError, ValueError, KeyError, http.client.HTTPException) as error:
        print(str(error), file=sys.stderr)
        return 1
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
