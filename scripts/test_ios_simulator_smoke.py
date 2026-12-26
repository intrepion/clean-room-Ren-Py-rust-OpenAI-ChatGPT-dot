"""Exercise bounded simulator discovery without requiring an Apple runner."""
import hashlib
import importlib.util
import json
import struct
import pathlib
import subprocess
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location(
    "ios_smoke", pathlib.Path(__file__).with_name("ios-simulator-smoke.py"))
SMOKE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SMOKE)


class DiscoveryTests(unittest.TestCase):
    def test_timeout_then_success(self):
        timeout = subprocess.TimeoutExpired("simctl", 90)
        with patch.object(SMOKE, "run", side_effect=[timeout, '{"devices": {"runtime": []}}']) as run:
            with patch.object(SMOKE.time, "sleep") as sleep:
                self.assertEqual(SMOKE.discover_devices(), {"runtime": []})
                self.assertEqual(run.call_count, 2)
                run.assert_called_with("list", "devices", "available", "-j", timeout=90)
                sleep.assert_called_once_with(2)

    def test_timeouts_fail_after_three_attempts(self):
        with patch.object(SMOKE, "run", side_effect=subprocess.TimeoutExpired("simctl", 90)) as run:
            with patch.object(SMOKE.time, "sleep") as sleep:
                with self.assertRaises(subprocess.TimeoutExpired):
                    SMOKE.discover_devices()
                self.assertEqual(run.call_count, 3)
                self.assertEqual(sleep.call_count, 2)

    def test_command_error_fails_immediately(self):
        with patch.object(SMOKE, "run", side_effect=subprocess.CalledProcessError(1, "simctl")) as run:
            with self.assertRaises(subprocess.CalledProcessError):
                SMOKE.discover_devices()
            self.assertEqual(run.call_count, 1)

    def test_no_phones_remains_failure(self):
        with patch.object(SMOKE, "discover_devices", return_value={}):
            with self.assertRaisesRegex(SystemExit, "No available iPhone"):
                SMOKE.main()


    def test_no_metal_receipt_fails(self):
        device = {"name": "iPhone Test", "isAvailable": True, "udid": "test", "state": "Booted"}
        with tempfile.TemporaryDirectory() as directory:
            def run(command, *args, **kwargs):
                return directory if command == "get_app_container" else ""
            with patch.object(SMOKE, "discover_devices", return_value={"runtime": [device]}):
                with patch.object(SMOKE, "run", side_effect=run) as commands:
                    with patch.object(SMOKE.time, "monotonic", side_effect=[0, 46]):
                        with self.assertRaisesRegex(SystemExit, "No verified Metal frame"):
                            SMOKE.main()
                    self.assertIn(("launch", "test", SMOKE.BUNDLE, "--storyloom-ci-smoke"),
                                  [call.args for call in commands.call_args_list])


    def test_packaged_media_first_launch_is_revision_bound(self):
        with tempfile.TemporaryDirectory() as directory:
            root=pathlib.Path(directory);prepared=root/"prepared";prepared.mkdir()
            docs=root/"Documents";docs.mkdir()
            raw=b'{"format":"storyloom-media-v1"}'
            (prepared/"game.slb").write_bytes(b"SLB1"+struct.pack(">I",len(raw))+raw)
            (prepared/"game-info.json").write_text(json.dumps({"game":"game.slb"}))
            save=docs/"storyloom-checkpoint.json"
            checkpoint={"format":"storyloom-media-checkpoint-v1","revision":hashlib.sha256(raw).hexdigest(),"save":"SL1:test"}
            save.write_text(json.dumps(checkpoint))
            SMOKE.verify_packaged_checkpoint(root,prepared)
            checkpoint["revision"]="wrong"
            save.write_text(json.dumps(checkpoint))
            with self.assertRaisesRegex(ValueError,"exact packaged media"):
                SMOKE.verify_packaged_checkpoint(root,prepared)

    def test_packaged_json_first_launch_is_source_bound(self):
        with tempfile.TemporaryDirectory() as directory:
            root=pathlib.Path(directory);prepared=root/"prepared";prepared.mkdir()
            docs=root/"Documents";docs.mkdir()
            (prepared/"game-info.json").write_text(json.dumps({"game":"game.json"}))
            (prepared/"game.json").write_text(json.dumps({"source":"scene start|room\nend"}))
            save=docs/"storyloom-checkpoint.json"
            save.write_text(json.dumps({"source":"scene start|room\nend","save":"SL1:test"}))
            SMOKE.verify_packaged_checkpoint(root,prepared)
            save.write_text(json.dumps({"source":"unrelated","save":"SL1:test"}))
            with self.assertRaisesRegex(ValueError,"exact packaged story"):
                SMOKE.verify_packaged_checkpoint(root,prepared)


if __name__ == "__main__":
    unittest.main()
