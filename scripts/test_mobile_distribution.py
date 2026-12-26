"""Test module and Xcode project staging without a platform SDK."""
import hashlib,importlib.util,json,pathlib,plistlib,tempfile,unittest,zipfile
from unittest.mock import patch

ROOT=pathlib.Path(__file__).resolve().parent
def module(name):
    spec=importlib.util.spec_from_file_location(name,ROOT/(name+".py"))
    m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);return m
android=module("android-bundle");ios=module("generate-ios-project");prepare=module("prepare-mobile-game")

class DistributionTests(unittest.TestCase):
    def test_deterministic_base_module(self):
        with tempfile.TemporaryDirectory() as name:
            root=pathlib.Path(name);proto=root/"proto.apk";dex=root/"dex";lib=root/"lib"
            dex.mkdir();(dex/"classes.dex").write_bytes(b"test-dex")
            for abi in ("arm64-v8a","x86_64"):
                (lib/abi).mkdir(parents=True);(lib/abi/"libstoryloom_jni.so").write_bytes(abi.encode())
            with zipfile.ZipFile(proto,"w") as zip:
                zip.writestr("AndroidManifest.xml",b"manifest")
                zip.writestr("resources.pb",b"resources")
                zip.writestr("res/mipmap/icon.png",b"icon")
                zip.writestr("assets/game.json",b"game")
                zip.writestr("assets/game-info.json",b"metadata")
                zip.writestr("META-INF/ignored",b"not module material")
            dest=root/"base.zip";again=root/"again.zip"
            android.assemble(proto,dest,dex,lib);android.assemble(proto,again,dex,lib)
            self.assertEqual(dest.read_bytes(),again.read_bytes())
            with zipfile.ZipFile(dest) as zip:
                self.assertEqual(zip.read('manifest/AndroidManifest.xml'),b"manifest")
                self.assertEqual(zip.read('dex/classes.dex'),b"test-dex")
                self.assertNotIn('META-INF/ignored',zip.namelist())
                self.assertEqual(zip.read("lib/arm64-v8a/libstoryloom_jni.so"),b"arm64-v8a")
            with self.assertRaises(FileExistsError):android.assemble(proto,dest,dex,lib)

    def test_xcode_project_references_exact_resources(self):
        with tempfile.TemporaryDirectory() as name:
            root=pathlib.Path(name);game=root/"source.json";game.write_bytes(b"{}")
            prepared=root/"prepared";out=root/"xcode"
            with patch.object(prepare.subprocess,"run"),patch.object(prepare,"icon",return_value=b"PNG"):
                info=prepare.prepare(game,prepared,"Demo & Test","com.example.adventure","2.1.0",8)
            project=ios.generate(prepared,out)
            self.assertEqual((out/"game.json").read_bytes(),game.read_bytes())
            self.assertEqual(json.loads((out/"game-info.json").read_text()),info)
            self.assertEqual(plistlib.loads((out/"Info.plist").read_bytes())["CFBundleIdentifier"],"com.example.adventure")
            p=(project/"project.pbxproj").read_text()
            for required in ('Sources/StoryloomApp.swift','Assets.xcassets','game.json','game-info.json','"PRODUCT_BUNDLE_IDENTIFIER" = "com.example.adventure"','"CODE_SIGNING_ALLOWED" = "NO"'):
                self.assertIn(required,p)
            self.assertTrue((project/"xcshareddata/xcschemes/Storyloom.xcscheme").is_file())
            self.assertTrue((out/"RustHeaders/module.modulemap").is_file())
            with self.assertRaises(ValueError):ios.generate(prepared,out)
            (prepared/"game.json").write_bytes(b"wrong")
            with self.assertRaises(ValueError):ios.generate(prepared,root/"bad")
            self.assertFalse((root/"bad").exists())

    def test_hash_check_and_path_rejection(self):
        with tempfile.TemporaryDirectory() as name:
            root=pathlib.Path(name);prepared=root/"prepared";prepared.mkdir()
            meta={"game":"game.json","sha256":hashlib.sha256(b"ok").hexdigest()}
            (prepared/"game-info.json").write_text(json.dumps(meta))
            apk=root/"a.apk"
            with zipfile.ZipFile(apk,"w") as z:
                z.writestr("base/assets/game-info.json",json.dumps(meta))
                z.writestr("base/assets/game.json",b"bad")
            with self.assertRaisesRegex(ValueError,"digest mismatch"):android.check_game(apk,"base/",prepared)

if __name__=="__main__":unittest.main()
