#!/usr/bin/env python3
"""Create a standalone Xcode project for a prepared Storyloom game.

The user can later configure their own signing/provisioning in Xcode.
No signing identity or team is read, chosen, or uploaded by this script.
"""
import argparse,hashlib,json,pathlib,shutil,plistlib
ROOT=pathlib.Path(__file__).resolve().parent.parent

def quoted(value):
    return json.dumps(str(value),ensure_ascii=False)

def generate(prepared,out):
    prepared=prepared.resolve(strict=True);out=out.absolute()
    if out.exists() or out.is_symlink():raise ValueError("choose a new Xcode project directory")
    info=json.loads((prepared/"game-info.json").read_text())
    name=info["game"]
    if name not in ("game.json","game.slb"):raise ValueError("invalid bundled game filename")
    with (prepared/name).open("rb") as stream:
        if hashlib.file_digest(stream,"sha256").hexdigest()!=info["sha256"]:raise ValueError("bundled game digest mismatch")
    plist=plistlib.loads((prepared/"Info.plist").read_bytes())
    if plist["CFBundleIdentifier"]!=info["identifier"]:raise ValueError("bundle identifier mismatch")
    out.mkdir(parents=True)
    (out/"Sources").mkdir()
    for f in ("StoryEngine.swift","MetalStage.swift","StoryloomApp.swift"):shutil.copyfile(ROOT/"mobile/ios"/f,out/"Sources"/f)
    shutil.copytree(ROOT/"crates/storyloom-mobile/include",out/"RustHeaders")
    for f in (name,"game-info.json","Info.plist","LICENSE"):shutil.copyfile(prepared/f,out/f)
    shutil.copytree(prepared/"Assets.xcassets",out/"Assets.xcassets")
    for folder in ("RustDevice","RustSimulator"):(out/folder).mkdir()
    # Stable identifiers and explicit source/resource membership.
    def oid(n):return f"{n:024X}"
    objects=[]
    def obj(n,body):objects.append(f"{oid(n)} = {{ {body} }};")
    def refs(ids):return "(" + ",".join(oid(i) for i in ids)+",)"
    files=[
        (10,"Sources/StoryEngine.swift","sourcecode.swift",20),
        (11,"Sources/MetalStage.swift","sourcecode.swift",21),
        (12,"Sources/StoryloomApp.swift","sourcecode.swift",22),
        (13,"Assets.xcassets","folder.assetcatalog",23),
        (14,name,"file",24),
        (15,"game-info.json","text.json",25),
        (16,"LICENSE","text",26),
        (17,"Info.plist","text.plist.xml",None),
    ]
    for n,path,kind,build in files:
        obj(n,f"isa = PBXFileReference; lastKnownFileType = {kind}; path = {quoted(path)}; sourceTree = \"<group>\";")
        if build:obj(build,f"isa = PBXBuildFile; fileRef = {oid(n)};")
    obj(18,"isa = PBXFileReference; explicitFileType = wrapper.application; path = Storyloom.app; sourceTree = BUILT_PRODUCTS_DIR;")
    obj(4,f"isa = PBXGroup; children = {refs([n for n,_,_,_ in files]+[5])}; sourceTree = \"<group>\";")
    obj(5,f"isa = PBXGroup; children = {refs([18])}; name = Products; sourceTree = \"<group>\";")
    obj(6,f"isa = PBXSourcesBuildPhase; buildActionMask = 2147483647; files = {refs([20,21,22])}; runOnlyForDeploymentPostprocessing = 0;")
    obj(7,f"isa = PBXResourcesBuildPhase; buildActionMask = 2147483647; files = {refs([23,24,25,26])}; runOnlyForDeploymentPostprocessing = 0;")
    obj(8,"isa = PBXFrameworksBuildPhase; buildActionMask = 2147483647; files = (); runOnlyForDeploymentPostprocessing = 0;")
    obj(3,f"isa = PBXNativeTarget; buildConfigurationList = {oid(31)}; buildPhases = {refs([6,8,7])}; buildRules = (); dependencies = (); name = Storyloom; productName = Storyloom; productReference = {oid(18)}; productType = \"com.apple.product-type.application\";")
    obj(1,f"isa = PBXProject; attributes = {{ LastUpgradeCheck = 2700; }}; buildConfigurationList = {oid(30)}; compatibilityVersion = \"Xcode 14.0\"; developmentRegion = en; hasScannedForEncodings = 0; knownRegions = (en,Base,); mainGroup = {oid(4)}; productRefGroup = {oid(5)}; projectDirPath = \"\"; projectRoot = \"\"; targets = {refs([3])};")
    obj(30,f"isa = XCConfigurationList; buildConfigurations = {refs([32])}; defaultConfigurationIsVisible = 0; defaultConfigurationName = Release;")
    obj(31,f"isa = XCConfigurationList; buildConfigurations = {refs([33])}; defaultConfigurationIsVisible = 0; defaultConfigurationName = Release;")
    obj(32,"isa = XCBuildConfiguration; buildSettings = { SDKROOT = iphoneos; IPHONEOS_DEPLOYMENT_TARGET = 18.0; }; name = Release;")
    settings={
        "PRODUCT_NAME":"Storyloom","PRODUCT_BUNDLE_IDENTIFIER":info["identifier"],"INFOPLIST_FILE":"Info.plist",
        "GENERATE_INFOPLIST_FILE":"NO","SWIFT_VERSION":"5.0","SWIFT_OPTIMIZATION_LEVEL":"-O",
        "SWIFT_INCLUDE_PATHS":"$(SRCROOT)/RustHeaders","OTHER_LDFLAGS":"-lstoryloom_mobile",
        "LIBRARY_SEARCH_PATHS[sdk=iphoneos*]":"$(SRCROOT)/RustDevice",
        "LIBRARY_SEARCH_PATHS[sdk=iphonesimulator*]":"$(SRCROOT)/RustSimulator",
        "ASSETCATALOG_COMPILER_APPICON_NAME":"AppIcon","TARGETED_DEVICE_FAMILY":"1,2",
        "IPHONEOS_DEPLOYMENT_TARGET":"18.0","ARCHS":"arm64","SUPPORTED_PLATFORMS":"iphoneos iphonesimulator",
        "SKIP_INSTALL":"NO","CODE_SIGNING_ALLOWED":"NO","CODE_SIGNING_REQUIRED":"NO",
        "CURRENT_PROJECT_VERSION":info["build"],"MARKETING_VERSION":info["version"],
    }
    obj(33,"isa = XCBuildConfiguration; buildSettings = { "+" ".join(f"{quoted(k)} = {quoted(v)};" for k,v in settings.items())+" }; name = Release;")
    project=out/"Storyloom.xcodeproj";project.mkdir()
    (project/"project.pbxproj").write_text("// !$*UTF8*$!\n{ archiveVersion = 1; classes = {}; objectVersion = 56; objects = {\n"+"\n".join(objects)+f"\n}}; rootObject = {oid(1)}; }}\n")
    schemes=project/"xcshareddata"/"xcschemes";schemes.mkdir(parents=True)
    (schemes/"Storyloom.xcscheme").write_text(f'''<?xml version="1.0" encoding="UTF-8"?>
<Scheme LastUpgradeVersion="2700" version="1.7">
 <BuildAction parallelizeBuildables="YES" buildImplicitDependencies="YES">
  <BuildActionEntries><BuildActionEntry buildForTesting="YES" buildForRunning="YES" buildForProfiling="YES" buildForArchiving="YES" buildForAnalyzing="YES">
   <BuildableReference BuildableIdentifier="primary" BlueprintIdentifier="{oid(3)}" BuildableName="Storyloom.app" BlueprintName="Storyloom" ReferencedContainer="container:Storyloom.xcodeproj"/>
  </BuildActionEntry></BuildActionEntries>
 </BuildAction>
 <ArchiveAction buildConfiguration="Release" revealArchiveInOrganizer="NO"/>
</Scheme>
''')
    return project

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prepared",required=True,type=pathlib.Path);parser.add_argument("--out",required=True,type=pathlib.Path)
    options=parser.parse_args();print(generate(options.prepared,options.out))
