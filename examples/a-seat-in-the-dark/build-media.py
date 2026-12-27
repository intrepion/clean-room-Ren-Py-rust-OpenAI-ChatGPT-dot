#!/usr/bin/env python3
"""Regenerate original vector art and its portable PNG renders.

Only the Python standard library and rsvg-convert are used. No external artwork.
"""
from pathlib import Path
import math
import subprocess

ROOT = Path(__file__).resolve().parent
ART = ROOT / "art"
MEDIA = ROOT / "media"
ART.mkdir(exist_ok=True)
MEDIA.mkdir(exist_ok=True)


def rect(x, y, w, h, color, extra=""):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{color}" {extra}/>'


def circle(x, y, r, color, extra=""):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{color}" {extra}/>'


def line(x, y, u, v, color, width=2):
    return f'<path d="M{x} {y}L{u} {v}" fill="none" stroke="{color}" stroke-width="{width}" stroke-linecap="round"/>'


def path(d, color, extra=""):
    return f'<path d="{d}" fill="{color}" {extra}/>'


def text(x, y, value, color, size=16, extra=""):
    return f'<text x="{x}" y="{y}" fill="{color}" font-size="{size}" font-family="serif" {extra}>{value}</text>'


def scene(name, shapes, view=(640, 360)):
    w, h = view
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">\n'
    svg += "\n".join(shapes) + "\n</svg>\n"
    (ART / f"{name}.svg").write_text(svg)
    subprocess.run(["rsvg-convert", str(ART / f"{name}.svg"), "-o", str(MEDIA / f"{name}.png")], check=True)


def sky(top, bottom):
    return [f'<defs><linearGradient id="sky" x2="0" y2="1"><stop stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient></defs>',
            rect(0, 0, 640, 360, "url(#sky)")]


def window(x, y, color="#d6a168", w=67, h=87):
    return [rect(x-4,y-4,w+8,h+8,"#302c36"), rect(x,y,w,h,color), line(x+w/2,y,x+w/2,y+h,"#54434c",4), line(x,y+h/2,x+w,y+h/2,"#54434c",3)]


def brick(x, y, w, h):
    return [line(x + (18 if i % 2 else 0), yy, x+w, yy, "#62454c", 1)
            for i, yy in enumerate(range(y+12, y+h, 16))]


def facade(name, lit=True):
    parts = sky("#485870" if lit else "#18283e", "#b77d79" if lit else "#3e536d")
    parts += [rect(0, 293, 640, 67, "#504950"), rect(0, 275, 640, 18, "#8a8179"),
              rect(18, 85, 102, 190, "#49414c"), rect(520, 100, 120, 175, "#564952"),
              rect(120, 40, 400, 244, "#80535c"), rect(136, 56, 368, 224, "#9e6868"),
              path("M102 41H538L520 23H120Z", "#603e4a"), rect(112, 43, 416, 9, "#b38a7a")]
    parts += brick(144, 66, 352, 203)
    for x in [162, 247, 332, 417]:
        parts += window(x, 72, "#dcb478" if lit else "#4b4855", 60, 44)
    parts += [rect(112, 126, 416, 63, "#53323d"), rect(123, 135, 394, 44, "#d7bba0" if lit else "#776d79"),
              text(320, 165, "R I A L T O", "#6c2838" if lit else "#3d3648", 26, 'text-anchor="middle" font-weight="bold"'),
              rect(125, 188, 390, 10, "#3b3540"), rect(231, 198, 177, 84, "#292630"),
              rect(240, 210, 75, 68, "#b49767" if lit else "#384659"), rect(324, 210, 75, 68, "#b49767" if lit else "#384659"),
              line(320, 208, 320, 282,"#171e2b",8), rect(170, 213, 38, 54, "#e6c6a3"),
              text(189,236,"LAST","#7b3f43",8,'text-anchor="middle"'), text(189,249,"SHOW","#7b3f43",8,'text-anchor="middle"'),
              rect(0, 317, 640, 3, "#b6ac96")]
    for x in range(132, 516, 18):
        parts += [circle(x, 190, 3, "#ffe5ae" if lit else "#454351")]
    for x in range(20, 640, 80):
        parts += [line(x, 293, x+30, 316, "#72666b", 1)]
    if not lit:
        parts += [rect(38, 173, 6, 119, "#242b3b"), path("M20 174H61L52 158H29Z", "#d8bb88"),
                  path("M27 177H54L100 293H-20Z", "#ffdaa1", 'opacity=".11"')]
    scene(name, parts)


facade("facade")
facade("nightstreet", False)

# Foyer: empty poster frames, geometric carpet and the confectionery counter.
parts = [rect(0,0,640,360,"#754451"), path("M0 240H640V360H0Z","#772f44")]
for x in range(-100,740,100):
    parts += [path(f"M{x} 240L{x+35} 240L{x+170} 360H{x+105}Z","#ad645c",'opacity=".45"')]
parts += [rect(0,0,640,58,"#452c3a"), rect(0,58,640,11,"#bc8970"),
          path("M0 80H126V247H0Z","#50333f"),rect(127,80,8,164,"#c18c68"),
          rect(155,111,75,113,"#ad846b"), rect(162,118,61,99,"#75505c"),
          rect(248,111,75,113,"#ad846b"), rect(255,118,61,99,"#75505c"),
          rect(347,170,293,100,"#69404a"),rect(347,164,293,12,"#dfb383"),
          rect(355,187,277,52,"#b97868"), rect(475,70,94,94,"#56414d"),
          rect(485,83,74,66,"#b8a288"),rect(492,115,60,33,"#e8c47f"),
          text(520,106,"POPCORN","#5c3440",11,'text-anchor="middle"'),
          path("M0 10L640 10L560 42H60Z","#533746")]
for x in [185,285,382,479]:
    parts += [line(x,0,x,29,"#49333d",3),circle(x,37,11,"#efc88f"),circle(x,37,20,"#f4d2a0",'opacity=".12"')]
scene("foyer",parts)

# Projection booth. Film reels are prominent graphic motifs.
parts=[rect(0,0,640,360,"#463b49"),rect(0,0,640,55,"#312c3d"),rect(30,58,220,132,"#a8b2ae", 'rx="9"'),rect(43,71,194,106,"#282938"),path("M43 177L237 72V177Z","#89959b",'opacity=".2"'),
       rect(0,246,640,114,"#6f4b4e"),rect(0,241,640,12,"#bc9478"),rect(348,127,172,116,"#222d39",'rx="12"'),rect(322,184,25,40,"#1b2430",'rx="6"'),rect(306,193,18,22,"#c8ae88")]
for x,y,r in [(385,108,43),(477,95,54)]:
    parts += [circle(x,y,r,"#a49890"),circle(x,y,r-6,"#51515a"),circle(x,y,10,"#d1bd98")]
    for i in range(5):
        a=i*math.tau/5
        parts += [circle(round(x+math.cos(a)*r*.55,2),round(y+math.sin(a)*r*.55,2),r*.16,"#202d39")]
parts += [line(385,151,433,199,"#302d37",4),line(477,149,433,199,"#302d37",4),rect(60,261,150,14,"#c1ad95",'rx="2"'),
          rect(81,248,40,13,"#425971"),rect(126,252,60,9,"#d8b66e"),
          path("M43 350V302Q43 289 60 289H143Q160 289 160 302V350Z","#784b58"),rect(47,334,110,19,"#b2786a",'rx="4"')]
scene("booth",parts)

# A real screening room with the last reel on the screen, and empty chairs.
parts=[rect(0,0,640,360,"#231e31"),path("M0 0H135L95 244H0Z","#572c42"),path("M640 0H505L545 244H640Z","#572c42"),
       rect(132,30,376,208,"#d6bca4",'rx="4"'), rect(142,40,356,188,"#bba48f"),
       path("M142 228L275 98L393 228Z","#6c626b"), circle(416,88,31,"#e8c992"),path("M166 204H470L440 176H196Z","#69544f"),text(320,147,"OUR TUESDAYS","#eadcc4",19,'text-anchor="middle" letter-spacing="2"')]
for i,y in enumerate([246,277,313]):
    width=48+i*12
    for x in range(i*11,640,width+8):
        parts += [rect(x,y,width,40,"#45283b",'rx="8"'),rect(x+5,y+3,width-10,32,"#8b4252",'rx="7"')]
scene("screening",parts)

def courtyard(name, lights):
    parts=sky("#343951" if lights else "#87909a","#9f696b" if lights else "#d7a285")
    parts += [rect(0,118,640,242,"#79605d"),rect(0,118,640,16,"#9f7b6b")]
    parts += brick(0,140,640,95)
    parts += [rect(0,250,640,110,"#87776f"),rect(464,139,125,112,"#4c4249"),rect(473,151,107,89,"#b6a68b")]
    for i in range(6):
        parts += [line(478+i*18,151,478+i*18,240,"#584a4b",4)]
    parts += [path("M44 256L134 214H323L390 256Z","#b38c70"),rect(56,257,320,11,"#6f4f50"),line(67,267,67,316,"#523c48",7),line(366,267,366,316,"#523c48",7),
              path("M359 300L429 265H568L603 300Z","#b39778"),line(373,300,373,349,"#58414c",6),line(592,300,592,349,"#58414c",6)]
    for x,y in [(125,239),(201,239),(272,241),(450,285),(527,286)]:
        parts += [path(f"M{x} {y}L{x+22} {y-7}L{x+43} {y}L{x+20} {y+7}Z","#ede0c0"),line(x+17,y-2,x+26,y-1,"#aa7870",1)]
    parts += [path("M0 15Q320 140 640 15","none",'stroke="#42404d" stroke-width="3"')]
    for x in range(20,640,50):
        y=round(15+125*2*(x/640)*(1-x/640))
        parts += [line(x,y,x,y+10,"#45414b",2),circle(x,y+16,8,"#ffd49a" if lights else "#e8b98b"),circle(x,y+16,17,"#f9c785",'opacity=".19"')]
    scene(name,parts)


courtyard("courtyard",False)
courtyard("lanterns",True)

# A tiny, warm café, with projector and chair rows instead of a theatre.
parts=[rect(0,0,640,360,"#d0a88d"),rect(0,251,640,109,"#8c665d"),rect(0,0,640,30,"#634447"),
       rect(245,48,348,165,"#ede0c4"),rect(20,49,178,175,"#645b5c"),rect(29,58,160,157,"#8eaea9"),
       line(109,58,109,215,"#544a50",6),line(29,137,189,137,"#544a50",6),
       rect(0,226,640,13,"#af7c62"),rect(73,208,98,14,"#5a5357"),rect(97,178,61,31,"#34404d",'rx="5"'),circle(151,195,7,"#e4bd81"),
       path("M158 188L592 48V213L158 200Z","#fff1b6",'opacity=".13"'),
       text(418,131,"SUNDAY FILM CLUB","#9d6859",18,'text-anchor="middle"')]
for i,y in enumerate([250,297]):
    for x in range(216-i*60,640,74):
        parts += [rect(x,y,49,27,"#b87a67",'rx="6"'),line(x+3,y+27,x+3,y+55,"#65484a",4),line(x+46,y+27,x+46,y+55,"#65484a",4)]
scene("cafe",parts)

# Small office: file shelving, packing boxes, framed photo and desk lamp.
parts=[rect(0,0,640,360,"#8d7773"),rect(0,244,640,116,"#6e5557"),rect(0,0,640,43,"#64535e"),
       rect(29,57,254,182,"#6c4f53")]
for y in [72,126,180]:
    parts += [rect(37,y,238,47,"#473d48"),rect(37,y+43,238,6,"#a78670")]
    x=42
    for i in range(9):
        w=16+((i*7+y)%12)
        parts += [rect(x,y+7,w,35,["#8f6560","#b69872","#556e72","#a67d67"][i%4]),
                  rect(x+3,y+13,w-6,5,"#dfcaa2")]
        x+=w+3
parts += window(450,62,"#818d91",147,112)
parts += [path("M305 233L382 197H598L640 233Z","#a47a65"),rect(308,233,332,12,"#5f4249"),
          line(326,245,326,335,"#513c48",8),line(604,245,604,335,"#513c48",8),
          path("M494 194Q510 115 540 130L566 181H510Z","#d5ae79"),circle(539,181,11,"#edc996"),
          path("M511 181L468 225H605L551 181Z","#ffdaa1",'opacity=".16"'),rect(387,215,65,9,"#ded0b8"),
          rect(47,258,116,83,"#bc9c75"),rect(42,253,126,14,"#c9ac82"),text(105,298,"KEEP","#65504a",12,'text-anchor="middle"'),
          rect(176,273,111,79,"#af875f"),rect(171,268,121,12,"#c3a273"),text(231,313,"ASK ALEX","#65504a",11,'text-anchor="middle"')]
scene("office",parts)

# A close-up of the hand-painted cinema sign and an old photograph.
parts=[rect(0,0,640,360,"#c09a79"),rect(0,263,640,97,"#936d5b"),
       '<g transform="translate(101 31) rotate(-4 220 133)">',rect(-10,-10,460,286,"#583e47",'rx="3"'),
       rect(0,0,440,266,"#f0dfbb"),rect(13,13,414,216,"#b59a85"),rect(13,13,414,51,"#775b60"),
       rect(24,20,391,35,"#c7ad8f"),text(220,45,"R I A L T O","#784751",22,'text-anchor="middle"'),
       rect(95,83,250,143,"#6c5c62")]
for x,coat,hair in [(180,"#526b76","#493b43"),(272,"#925959","#715043")]:
    parts += [path(f"M{x-47} 229V163Q{x-33} 142 {x} 143Q{x+33} 142 {x+47} 163V229Z",coat),
              circle(x,119,28,"#d0a684"),path(f"M{x-27} 123Q{x-44} 83 {x-8} 85Q{x+30} 77 {x+28} 121L{x+12} 103L{x-14} 107Z",hair),
              circle(x-9,119,2,"#5c4745"),circle(x+9,119,2,"#5c4745"),path(f"M{x-9} 132Q{x} 140 {x+9} 132","none",'stroke="#805650" stroke-width="2"')]
parts += [text(220,249,"First morning, 1991","#807064",12,'text-anchor="middle" font-style="italic"'),"</g>",
          path("M0 317H640V360H0Z","#5e434c"),rect(391,297,187,46,"#8e3f48",'rx="8"'),
          text(482,327,"OPEN","#eacaa5",21,'text-anchor="middle" letter-spacing="3"')]
scene("photograph",parts)

# A kitchen at dawn; quiet and distinct from the cinema's red and violet.
parts=sky("#a6bfc5","#f4d4a1")
parts += [rect(0,0,640,360,"#e0c6a9"),rect(0,232,640,128,"#9a997a"),
          rect(63,23,340,178,"#7a8e86"),rect(73,33,320,158,"#91b6b9"),
          path("M73 191V142Q129 120 180 146T280 131T393 146V191Z","#729c8a"),
          circle(330,73,30,"#f2dbb2"),line(233,33,233,191,"#d7c7a7",7),line(73,114,393,114,"#d7c7a7",7),
          rect(443,100,197,130,"#bd9979"),rect(431,98,209,12,"#694e4f"),
          rect(452,132,80,98,"#8c8075"),rect(541,132,82,98,"#8c8075"),
          circle(522,180,3,"#d6c2a2"),circle(550,180,3,"#d6c2a2"),
          path("M88 300L187 232H445L555 300V315H88Z","#a78d67"),rect(88,300,467,15,"#806950")]
for x in [195,387]:
    parts += [f'<ellipse cx="{x}" cy="275" rx="34" ry="14" fill="#eed8b5"/>',f'<ellipse cx="{x-5}" cy="273" rx="14" ry="8" fill="#fff1cf"/>',circle(x-6,273,5,"#dcad58"),rect(x+43,250,18,19,"#727e75",'rx="2"')]
scene("kitchen",parts)

# Original character portraits. Distinct features, silhouettes and attire, two
# expressions per person. Transparent background, not cropped by the stage.
def portrait(name, skin, hair, coat, accent, shape, smile=False):
    parts=[f'<ellipse cx="120" cy="392" rx="95" ry="8" fill="#201e30" opacity=".2"/>']
    if shape=="mae":
        parts += [path("M28 395L35 295Q45 244 94 229H147Q199 241 209 295L215 395Z",coat),
                  path("M93 227L120 258L150 227L143 395H99Z",accent),
                  path("M90 181H150V238Q120 261 90 238Z",skin),
                  path("M59 104Q52 59 76 42Q112 22 156 45Q190 60 181 122L169 193H73Z",hair)]
    elif shape=="kiran":
        parts += [path("M22 395L34 286Q41 246 95 229H145Q197 246 207 286L220 395Z",coat),
                  path("M90 227L120 262L151 227L157 395H83Z",accent),
                  path("M92 180H148V238Q120 257 92 238Z",skin)]
        for x,y,r in [(62,69,28),(90,49,30),(122,45,32),(151,55,29),(179,78,27),(55,106,23),(184,110,23)]:
            parts += [circle(x,y,r,hair)]
    else:
        parts += [path("M17 395L33 290Q42 251 89 231H151Q197 251 208 290L223 395Z",coat),
                  path("M95 231L120 251L145 231L157 395H83Z",accent),
                  path("M94 176H146V236Q120 259 94 236Z",skin),
                  path("M59 97Q54 38 116 35Q181 32 187 104L189 211Q164 230 151 206L88 208Q69 228 51 211Z",hair)]
    parts += [path("M71 104Q77 73 119 71Q164 73 169 105L164 164Q151 197 120 207Q89 197 76 164Z",skin),
              circle(71,137,9,skin),circle(169,137,9,skin)]
    if shape=="mae":
        parts += [path("M64 105Q48 72 73 52Q105 25 148 44Q188 57 181 108L169 97L152 76Q137 91 82 93L74 116Z",hair),
                  path("M80 63Q110 41 146 56","none",'stroke="#d3c7c4" stroke-width="5" opacity=".7"'),
                  rect(91,227,20,22,"none",'stroke="#d6c8ab" stroke-width="2" rx="4"'),rect(129,227,20,22,"none",'stroke="#d6c8ab" stroke-width="2" rx="4"'),line(111,236,129,236,"#d6c8ab",2)]
    elif shape=="kiran":
        parts += [circle(75,87,23,hair),circle(106,67,21,hair),circle(142,69,22,hair),circle(166,92,19,hair),circle(169,151,5,"#f0bd79")]
    else:
        parts += [path("M63 110Q53 75 78 55Q113 29 143 53Q179 64 181 107L161 95Q138 83 123 64Q114 93 75 104Z",hair),
                  path("M72 78Q85 54 115 51","none",'stroke="#c9adb0" stroke-width="4" opacity=".7"'),
                  circle(68,155,5,"#d8ba78"),circle(172,155,5,"#d8ba78")]
    parts += [path("M88 120Q99 114 109 120M131 120Q141 114 152 120","none",'stroke="#5c4248" stroke-width="3" stroke-linecap="round"'),
              circle(99,132,4,"#322b3c"),circle(141,132,4,"#322b3c"),circle(100,131,1,"#f4dcb4"),circle(142,131,1,"#f4dcb4"),
              path("M119 136L114 153L124 153","none",'stroke="#a5705d" stroke-width="2" stroke-linecap="round"'),
              path("M106 165Q120 179 134 165" if smile else "M109 168Q120 165 131 168","none",'stroke="#874951" stroke-width="3.5" stroke-linecap="round"')]
    if shape=="ruth":
        parts += [path("M82 143l5 3m68-3-5 3M100 178l4 3m36-3-4 3","none",'stroke="#9e6c60" stroke-width="1.5"')]
    parts += [line(47,304,47,391,"#453a49",2),line(193,304,193,391,"#453a49",2)]
    scene(name,parts,(240,400))


for pose in ["neutral","smile"]:
    portrait("mae-"+pose,"#d5a98b","#8c8489","#3e6174","#dbb17c","mae",pose=="smile")
    portrait("kiran-"+pose,"#b87d5c","#39313c","#6d7770","#e0b17d","kiran",pose=="smile")
    if pose=="neutral": portrait("ruth-"+pose,"#d5a588","#90777e","#975d65","#eed7b4","ruth",pose=="smile")
