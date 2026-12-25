"""Regression tests for archive integrity without running any foreign binary."""
import importlib.util
import json
import pathlib
import tempfile
import unittest

spec=importlib.util.spec_from_file_location("package_native",pathlib.Path(__file__).with_name("package-native.py"))
pkg=importlib.util.module_from_spec(spec)
spec.loader.exec_module(pkg)

class PackageTests(unittest.TestCase):
    def test_order_and_gzip_metadata_are_deterministic(self):
        a={"b":b"two","a":b"one"}
        self.assertEqual(pkg.archive_bytes(a,"a"),pkg.archive_bytes(dict(reversed(list(a.items()))),"a"))
    def test_manifest_mismatch_is_rejected_before_execution(self):
        with tempfile.TemporaryDirectory() as directory:
            binary=pathlib.Path(directory)/"fake"
            binary.write_bytes(b"original")
            files={"fake":b"modified","MANIFEST.json":json.dumps({"files":{"fake":pkg.sha(b"original")}}).encode()}
            with self.assertRaisesRegex(ValueError,"digest mismatch"):
                pkg.verify(pkg.archive_bytes(files,"fake"),"fake","cli",binary)
    def test_unsafe_path_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            binary=pathlib.Path(directory)/"fake"
            binary.write_bytes(b"x")
            with self.assertRaisesRegex(ValueError,"unsafe archive member"):
                pkg.verify(pkg.archive_bytes({"../outside":b"x"},"fake"),"fake","cli",binary)
    def test_missing_license_is_not_guessed(self):
        with tempfile.TemporaryDirectory() as directory:
            descriptor={"manifest_path":str(pathlib.Path(directory)/"Cargo.toml"),"license_file":None,"name":"nonexistent-fake-fixture","version":"0.0.0"}
            with self.assertRaisesRegex(ValueError,"unresolved upstream license text"):
                pkg.notice_files(descriptor)

if __name__=="__main__":
    unittest.main()
