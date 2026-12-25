"""Reject unsafe output/input before invoking any build."""
import importlib.util
import pathlib
import tempfile
import unittest
from unittest.mock import patch

spec=importlib.util.spec_from_file_location("export_web_game",pathlib.Path(__file__).with_name("export-web-game.py"))
exporter=importlib.util.module_from_spec(spec)
spec.loader.exec_module(exporter)

class ExportTests(unittest.TestCase):
    def test_does_not_overwrite_existing_output(self):
        with tempfile.TemporaryDirectory() as temp:
            root=pathlib.Path(temp)
            project=root/"project.json"
            project.write_text("{}")
            out=root/"out"
            out.mkdir()
            sentinel=out/"keep"
            sentinel.write_text("unchanged")
            with patch.object(exporter.subprocess,"run") as run:
                with self.assertRaisesRegex(ValueError,"new directory"):
                    exporter.export(project,out,"/")
                run.assert_not_called()
            self.assertEqual(sentinel.read_text(),"unchanged")

    def test_rejects_empty_or_traversing_base_before_build(self):
        with tempfile.TemporaryDirectory() as temp:
            root=pathlib.Path(temp)
            project=root/"project.json"
            project.write_text("{}")
            with patch.object(exporter.subprocess,"run") as run:
                for base in ("","relative/","/../","/foo","https://invalid/"):
                    with self.assertRaisesRegex(ValueError,"site path"):
                        exporter.export(project,root/"out",base)
                run.assert_not_called()

    def test_rejects_oversized_project_before_build(self):
        with tempfile.TemporaryDirectory() as temp:
            root=pathlib.Path(temp)
            project=root/"project.json"
            project.write_bytes(b"x"*(exporter.LIMIT+1))
            with patch.object(exporter.subprocess,"run") as run:
                with self.assertRaisesRegex(ValueError,"size limit"):
                    exporter.export(project,root/"out","/")
                run.assert_not_called()
            self.assertFalse((root/"out").exists())

if __name__=="__main__":
    unittest.main()
