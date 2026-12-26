"""Create a bounded, renamed Japanese typeface from Noto Sans CJK JP (OFL).
Run: uv run --isolated --no-project --with fonttools==4.69.1 python scripts/subset-japanese-font.py /path/NotoSansCJK-Regular.ttc
Uses JIS X 0208 level-1 kanji + kana and common punctuation; not full CJK.
"""
import sys,pathlib,hashlib
from fontTools import subset
from fontTools.ttLib import TTFont
src=pathlib.Path(sys.argv[1])
print("Source SHA256:",hashlib.sha256(src.read_bytes()).hexdigest())
font=TTFont(src,fontNumber=0,recalcTimestamp=False)
# Standard JIS rows 16–47 (level-one kanji) and rows 1–8 (symbols/kana).
characters=set()
for first in (*range(0x21,0x29),*range(0x30,0x50)):
    for last in range(0x21,0x7f):
        try: characters.update(bytes([first+0x80,last+0x80]).decode("euc_jp"))
        except UnicodeDecodeError: pass
characters.update("潮汐記録海洋図書館風水月灯紙船時刻灯台")
options=subset.Options()
options.layout_features=["*"]
options.name_IDs=["*"]
options.name_legacy=True
sub=subset.Subsetter(options=options)
sub.populate(text="".join(sorted(characters)));sub.subset(font)
# OFL derivative uses a distinct family and PostScript name.
for n in font["name"].names:
    values={1:"Storyloom JP",2:"Regular",3:"Storyloom JP Regular 1.0",4:"Storyloom JP Regular",6:"StoryloomJP-Regular",16:"Storyloom JP",17:"Regular",21:"Storyloom JP",22:"Regular"}
    if n.nameID in values:
        n.string=values[n.nameID].encode(n.getEncoding(),errors="replace")
if "CFF " in font:
    cff=font["CFF "].cff
    cff.fontNames=["StoryloomJP-Regular"]
    top=cff.topDictIndex[0]
    top.FamilyName="Storyloom JP";top.FullName="Storyloom JP Regular"
dest=pathlib.Path(__file__).resolve().parents[1]/"crates/storyloom-desktop/assets/StoryloomJP-Regular.otf"
font.save(dest,reorderTables=True)
print("Output SHA256:",hashlib.sha256(dest.read_bytes()).hexdigest(),dest.stat().st_size)
