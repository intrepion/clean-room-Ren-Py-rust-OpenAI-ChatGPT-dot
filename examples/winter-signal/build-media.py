#!/usr/bin/env python3
"""Regenerate the original geometric watercolor-inspired SVG/PNG art and PCM sound.

Uses rsvg-convert for rasterization and Python's standard library for audio.
This is an optional authoring tool; the checked-in PNG/WAV assets are portable.
"""
from pathlib import Path
import math, random, struct, subprocess, wave

ROOT = Path(__file__).resolve().parent
ART = ROOT / "art"
MEDIA = ROOT / "media"
ART.mkdir(exist_ok=True)
MEDIA.mkdir(exist_ok=True)
W, H = 640, 360
NAVY = "#172a3e"
GOLD = "#f3c789"


def svg(body, w=W, h=H):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>'


def rect(x,y,w,h,fill,extra=""):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{fill}" {extra}/>'


def path(d,fill,extra=""):
    return f'<path d="{d}" fill="{fill}" {extra}/>'


def ellipse(x,y,rx,ry,fill,extra=""):
    return f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{fill}" {extra}/>'


def line(x,y,a,b,color,width=2):
    return f'<path d="M{x} {y}L{a} {b}" stroke="{color}" stroke-width="{width}" stroke-linecap="round"/>'


def make(name, body, w=W, h=H):
    source = ART / f"{name}.svg"
    source.write_text(svg(body,w,h),encoding="utf-8")
    subprocess.run(["rsvg-convert",str(source),"-o",str(MEDIA/f"{name}.png")],check=True)


def snow(seed, top=0, count=110):
    rng=random.Random(seed)
    return ''.join(ellipse(rng.randrange(640),top+rng.randrange(360-top),rng.choice([0.5,0.8,1.3]),rng.choice([0.5,0.8,1.1]),"#e9f5fc",'opacity=".65"') for _ in range(count))


def hills(day=False):
    sky="#a8c8dc" if day else "#192c4b"
    return rect(0,0,640,360,sky)+ellipse(520,61,26,26,"#fff0bd" if day else "#cfdeed")+path("M0 153 92 87 183 140 268 73 379 150 470 95 640 160V360H0Z","#627e92" if day else "#35526a")+path("M0 181 75 140 170 195 270 134 360 187 506 147 640 196V360H0Z","#9badbd" if day else "#41637a")+path("M0 238 Q190 205 350 241T640 230V360H0Z","#e1eced" if day else "#819cac")


def clock(x,y,r):
    out=ellipse(x,y,r,r,"#d4c2a0",f'stroke="{NAVY}" stroke-width="3"')
    for i in range(12):
        a=i*math.tau/12
        out+=line(round(x+math.sin(a)*r*.72,1),round(y-math.cos(a)*r*.72,1),round(x+math.sin(a)*r*.86,1),round(y-math.cos(a)*r*.86,1),NAVY,1.4)
    return out+line(x,y,x-5,y-r*.43,NAVY,2)+line(x,y,x-r*.65,y-5,NAVY,2)


def station(day=False):
    s=hills(day)
    s+=path("M67 139 306 53 559 135 559 244 67 244Z","#8b6459")
    s+=path("M47 140 306 35 579 138 559 151 306 72 67 153Z",NAVY)
    s+=path("M47 140 306 35 579 138 560 139 306 57 70 143Z","#dbe9ec")
    s+=rect(91,146,433,102,"#554d59")
    for x in (112,206,380,474):
        s+=rect(x,163,42,57,"#182a3a",'rx="2"')+rect(x+4,167,34,49,GOLD)
        s+=line(x+21,166,x+21,216,"#654644",3)+line(x+4,190,x+38,190,"#654644",3)
    s+=rect(270,132,74,115,"#483e4b")+rect(284,143,46,104,"#26394b")
    s+=clock(307,114,25)
    s+=path("M40 247 568 247 640 282 0 282Z","#a4b5bf")+path("M0 282H640V360H0Z","#e5eef0" if day else "#8097ad")
    s+=path("M291 249 336 249 405 360 193 360Z","#cfdbde" if day else "#9cb1c2")
    s+=line(55,267,55,192,NAVY,4)+ellipse(55,190,17,6,GOLD)
    s+=line(584,267,584,192,NAVY,4)+ellipse(584,190,17,6,GOLD)
    return s+(snow(110) if not day else snow(111,count=20))


def room(wall="#354c60",floor="#3b3540"):
    return rect(0,0,640,360,wall)+path("M0 258 640 258 640 360 0 360Z",floor)+line(0,258,640,258,"#aa8063",4)


def window(x,y,w,h):
    return rect(x-6,y-6,w+12,h+12,"#172a3e",'rx="3"')+rect(x,y,w,h,"#759db9")+path(f"M{x} {y+h*.7} Q{x+w*.3} {y+h*.45} {x+w} {y+h*.8} V{y+h}H{x}Z","#d4e4e9")+line(x+w/2,y,x+w/2,y+h,"#253a4c",5)+line(x,y+h/2,x+w,y+h/2,"#253a4c",5)


make("outside",station())
make("dawn",station(True))
s=room("#58474e","#574348")+window(45,48,130,126)+window(484,48,114,126)
s+=rect(219,46,200,68,"#233848",'rx="4"')+clock(319,81,25)
s+=rect(102,174,442,18,"#d6a477")+rect(112,192,422,93,"#906b53")
for x in range(126,520,70): s+=rect(x,208,52,60,"#a77b5c",'rx="3"')
s+=path("M332 177 349 141 370 141 390 177Z",GOLD)+line(360,144,360,106,"#b9946d",3)+ellipse(360,140,37,8,"#f3d3a1")
s+=rect(151,161,24,14,"#c3d2d5",'rx="3"')+ellipse(163,161,12,3,"#462d2f")+rect(180,158,29,16,"#b1c6d0",'rx="3"')
make("office",s)
s=room("#42556b","#594b50")+path("M0 70 320 7 640 70V0H0Z","#24394c")
s+=ellipse(322,85,54,54,NAVY)+ellipse(322,85,45,45,"#91b3c8")+line(277,85,367,85,NAVY,4)+line(322,40,322,130,NAVY,4)
for x in (28,410):
    s+=rect(x,93,202,178,"#253747")
    for row in range(3):
        y=101+row*55
        for i in range(3):
            col=["#ae7f64","#d0ae84","#9c9ca0"][ (i+row)%3]
            s+=rect(x+8+i*62,y,53,39,col,'rx="2"')+rect(x+22+i*62,y+6,26,12,"#e2d5b9")
        s+=rect(x,y+42,202,6,"#916c57")
s+=path("M178 210 468 210 516 242 126 242Z","#ba916f")+rect(142,240,14,75,"#805e52")+rect(486,240,14,75,"#805e52")+path("M245 217 309 215 321 235 253 235Z","#f1d8b2")+line(276,220,300,222,"#926b53",2)
make("archive",s)
s=room("#2f4356","#4f4650")+window(34,44,112,115)+window(503,44,101,115)
s+=rect(176,42,285,150,"#74594d",'rx="6"')+rect(188,54,261,126,"#a88366",'rx="3"')
for x,col in [(233,"#b6c9e6"),(319,"#e5e5e7"),(404,"#f1c477")]:
    s+=ellipse(x,106,28,28,"#28394a")+ellipse(x,106,21,21,col)+ellipse(x-6,99,7,5,"#ffffff",'opacity=".55"')
    s+=rect(x-25,140,50,15,"#dfc1a0",'rx="3"')
s+=rect(98,205,444,14,"#c59b76")+rect(117,219,405,55,"#805f52")
s+=rect(228,189,47,15,"#d1b17b",'rx="4"')+rect(367,190,47,12,"#d1b17b",'rx="4"')
make("shed",s)
s=hills()+path("M0 0 640 0 640 55 0 90Z",NAVY)+path("M0 95 640 60 640 76 0 111Z","#9fc3d4")
for x in (35,170,515,615): s+=rect(x,70,9,216,NAVY)+ellipse(x+5,83,20,8,GOLD)
s+=path("M0 250 640 230 640 360 0 360Z","#c1d1d9")+path("M0 295 640 269 640 283 0 318Z","#486079")+line(0,301,640,275,"#eff0ea",2)
for x in range(20,640,56): s+=line(x,257,x+26,300,"#617582",4)
s+=rect(220,211,155,12,"#b28a6c")+rect(234,223,10,48,NAVY)+rect(355,223,10,48,NAVY)+rect(217,191,160,13,"#98705e")
make("platform",s+snow(222,count=55))

# Distinct hand-authored portrait silhouettes. Transparent canvas, no generic
# recolored default sprite; facial expressions are drawn per pose.
def portrait(name,pose):
    styles={
        "nessa":("#879aa8","#b3654f","#234a69","#c5d7d7","#d5a478","short"),
        "eli":("#433c47","#426f6f","#556d5a","#e7b77c","#a76e54","curl"),
        "ruth":("#694654","#72374c","#512c46","#c2a3b6","#e6b28a","bob"),
    }
    hair,scarf,coat,shirt,skin,style=styles[name]
    s=ellipse(120,348,104,11,"#16283b",'opacity=".32"')
    s+=path("M23 351Q26 251 43 221Q64 197 104 196H136Q176 198 198 221Q215 251 218 351Z",coat+'',f'stroke="{NAVY}" stroke-width="4"')
    s+=path("M92 199 120 224 148 199 156 350H83Z",shirt)
    s+=path("M77 205 50 229 93 269 79 286 110 350Z",coat,f'stroke="{NAVY}" stroke-width="3"')+path("M163 205 190 229 147 269 161 286 130 350Z",coat,f'stroke="{NAVY}" stroke-width="3"')
    s+=rect(101,167,38,45,skin,'rx="9"')
    s+=ellipse(120,109,62,79,hair,f'stroke="{NAVY}" stroke-width="3"')+ellipse(120,120,48,64,skin,f'stroke="{NAVY}" stroke-width="2"')
    if style=="short":
        s+=path("M56 107 58 77Q61 35 105 34Q151 19 180 69L176 109 160 83Q137 70 107 88L82 99 68 119Z",hair)
        s+=path("M61 76Q85 37 127 44L150 57 101 67 69 95Z","#becbd0")
        s+=rect(60,66,119,27,coat,'rx="9"')+rect(76,41,87,28,coat,'rx="10"')+ellipse(119,65,8,8,GOLD)
    elif style=="curl":
        for x,y,r in [(69,79,21),(90,51,23),(124,44,25),(152,57,22),(172,84,19)]:
            s+=ellipse(x,y,r,r,hair)
        s+=path("M67 90Q82 55 123 68Q151 72 174 104L154 84 112 84 85 102Z",hair)
    else:
        s+=path("M57 90Q59 36 120 35Q179 35 184 98L181 171 159 185 159 99Q127 68 94 94L77 124 80 174 58 152Z",hair)
        s+=path("M72 70Q109 42 145 60L104 68 80 90Z","#886275")
    s+=ellipse(72,122,7,13,skin)+ellipse(168,122,7,13,skin)
    s+=path("M84 111q12-6 23 0m26 0q12-6 23 0","none",'stroke="#503b38" stroke-width="2.5" stroke-linecap="round"')
    for x in (97,143):
        s+=ellipse(x,123,4.5,6,NAVY)+ellipse(x+1,121,1.4,1.4,"#fff4df")
    s+=path("M120 128l-4 16 9 1","none",'stroke="#986c52" stroke-width="2" stroke-linecap="round"')
    mouth={"neutral":"M108 161q12 3 24 0","smile":"M105 157q15 14 30 0","thoughtful":"M109 163q11-5 22 0"}[pose]
    s+=path(mouth,"none",'stroke="#6e4540" stroke-width="3" stroke-linecap="round"')
    s+=path("M93 193Q120 211 148 193L156 211 145 229 102 224 82 208Z",scarf,f'stroke="{NAVY}" stroke-width="2"')
    s+=path("M126 221 147 221 160 301 141 295Z",scarf)
    for y in (271,303,334): s+=ellipse(121,y,4,4,GOLD)
    return s

for name,poses in [("nessa",["neutral","smile","thoughtful"]),("eli",["neutral","smile","thoughtful"]),("ruth",["neutral"])]:
    for pose in poses:
        make(f"{name}-{pose}",portrait(name,pose),240,360)

# Original synthesized ambient loop and small foley cues, not based on existing music.
# Low-pass seeded noise approximates a soft winter wind; click/paper and chime
# are isolated effects, not a melody. All output uses canonical PCM16 mono.
RATE=16000
def wav(name,values):
    with wave.open(str(MEDIA/f"{name}.wav"),"wb") as f:
        f.setnchannels(1); f.setsampwidth(2); f.setframerate(RATE)
        f.writeframes(b"".join(struct.pack("<h",max(-32768,min(32767,round(v*32767)))) for v in values))
rng=random.Random(4827)
n=RATE*12
noise=0.0
amb=[]
for i in range(n):
    noise=.985*noise+.015*rng.uniform(-1,1)
    t=i/RATE
    # Circular envelope avoids harsh loop seam.
    env=(.65+.20*math.sin(math.tau*t/6))*(.5-.5*math.cos(math.tau*t/12))
    amb.append(noise*env*.35)
wav("snow_drift",amb)
for name,duration,kind in [("door",.7,"door"),("click",.18,"click"),("paper",.45,"paper"),("chime",.8,"chime")]:
    arr=[]
    for i in range(round(RATE*duration)):
        t=i/RATE
        if kind=="chime":
            v=(math.sin(math.tau*783*t)+.3*math.sin(math.tau*1391*t))*math.exp(-t*8)*.19
        elif kind=="paper":
            v=rng.uniform(-1,1)*math.sin(math.pi*t/duration)**2*.09
        elif kind=="door":
            v=(math.sin(math.tau*112*t)*.10+rng.uniform(-1,1)*.07)*math.exp(-t*7)
        else:
            v=rng.uniform(-1,1)*math.exp(-t*43)*.18
        arr.append(v*min(1,t/.008)*min(1,(duration-t)/.02))
    wav(name,arr)
