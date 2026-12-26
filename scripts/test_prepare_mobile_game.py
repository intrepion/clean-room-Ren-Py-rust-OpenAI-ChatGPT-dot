"""Pure metadata/packaging tests without SDK, network or signing."""
import hashlib
import importlib.util
import json
import pathlib
import plistlib
import struct
import tempfile
import unittest
from unittest.mock import patch
import xml.etree.ElementTree as ET

spec=importlib.util.spec_from_file_location("mobile_game",pathlib.Path(__file__).with_name("prepare-mobile-game.py"))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)

class PrepareMobileGameTest(unittest.TestCase):
    def test_invalid_metadata(self):
        for args in [
            ("","com.example.game","1.2.3",1),
            ("a\nb","com.example.game","1.2.3",1),
            ("Game","bad/id","1.2.3",1),
            ("Game","com.example.game","1.2",1),
            ("Game","com.example.game","01.2.3",1),
            ("Game","com.example.game","1.2.3",0),
            ("Game","com.example.game","1.2.3",1000000),
        ]:
            with self.subTest(args=args),self.assertRaises(ValueError):m.validate_metadata(*args)

    def test_original_png(self):
        data=m.icon(48,(214,163,84))
        self.assertEqual(data[:8],b"\x89PNG\r\n\x1a\n")
        self.assertEqual(struct.unpack(">II",data[16:24]),(48,48))
        self.assertEqual(data,m.icon(48,(214,163,84)))

    def test_metadata_consistent_and_output_not_replaced(self):
        with tempfile.TemporaryDirectory() as path:
            root=pathlib.Path(path);project=root/"source.json";project.write_bytes(b"{}")
            out=root/"export"
            # The real Rust project validator is independently run by CI's fixture export.
            # Replace only the expensive icon raster for this metadata test.
            with patch.object(m.subprocess,"run") as run,patch.object(m,"icon",return_value=b"test image"):
                result=m.prepare(project,out,"A & B","com.example.adventure","1.2.3",7)
                run.assert_called_once()
                self.assertIn("validate-project",run.call_args.args[0])
            self.assertEqual(result["sha256"],hashlib.sha256(b"{}").hexdigest())
            self.assertEqual((out/"game.json").read_bytes(),b"{}")
            self.assertEqual(json.loads((out/"game-info.json").read_text()),result)
            plist=plistlib.loads((out/"Info.plist").read_bytes())
            self.assertEqual(plist["CFBundleIdentifier"],"com.example.adventure")
            self.assertEqual(plist["CFBundleDisplayName"],"A & B")
            self.assertEqual(plist["CFBundleVersion"],"7")
            manifest=ET.parse(out/"AndroidManifest.xml").getroot()
            self.assertEqual(manifest.attrib["package"],"com.example.adventure")
            self.assertEqual(manifest.find("application").get("{"+m.ANDROID+"}label"),"A & B")
            self.assertEqual(manifest.find("application/activity").get("{"+m.ANDROID+"}name"),"com.intrepion.storyloom.StoryActivity")
            with self.assertRaises(ValueError):m.prepare(project,out,"Game","com.example.game","1.2.3",1)

    def test_invalid_project_leaves_no_output(self):
        with tempfile.TemporaryDirectory() as path:
            root=pathlib.Path(path);project=root/"source.slb";project.write_bytes(b"SLB1bad");out=root/"bad"
            with patch.object(m.subprocess,"run",side_effect=RuntimeError("invalid")) as run:
                with self.assertRaises(RuntimeError):m.prepare(project,out,"Game","com.example.game","1.2.3",1)
                self.assertIn("validate-bundle",run.call_args.args[0])
            self.assertFalse(out.exists())

if __name__=="__main__":unittest.main()
