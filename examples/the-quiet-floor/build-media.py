#!/usr/bin/env python3
"""Regenerate original illustrations and atmospheric PCM assets.

No external image, recording, sound library, or model is used. Python stdlib
and rsvg-convert are optional authoring tools; the resulting assets are bundled.
"""
from pathlib import Path
from array import array
import math
import random
import subprocess
import sys
import wave

ROOT = Path(__file__).resolve().parent
ART = ROOT / "art"
MEDIA = ROOT / "media"
ART.mkdir(exist_ok=True)
MEDIA.mkdir(exist_ok=True)


def rect(x,y,w,h,c,extra=""):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{c}" {extra}/>'


def ellipse(x,y,rx,ry,c,extra=""):
    return f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{c}" {extra}/>'


def circle(x,y,r,c,extra=""):
    return ellipse(x,y,r,r,c,extra)


def path(d,c,extra=""):
    return f'<path d="{d}" fill="{c}" {extra}/>'


def line(x,y,u,v,c,w=2):
    return path(f"M{x} {y}L{u} {v}","none",f'stroke="{c}" stroke-width="{w}" stroke-linecap="round"')


def label(x,y,value,c,size=14,extra=""):
    return f'<text x="{x}" y="{y}" fill="{c}" font-size="{size}" font-family="serif" {extra}>{value}</text>'


def gradient(id,a,b,x2="0",y2="1"):
    return f'<linearGradient id="{id}" x2="{x2}" y2="{y2}"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>'


def base(a,b):
    return ['<defs>'+gradient("atmos",a,b)+
            '<radialGradient id="vignette"><stop offset=".35" stop-color="#080b13" stop-opacity="0"/><stop offset="1" stop-color="#090b14" stop-opacity=".45"/></radialGradient></defs>',
            rect(0,0,640,360,"url(#atmos)")]


def background(name,shapes,vignette=True):
    if vignette:shapes=shapes+[rect(0,0,640,360,"url(#vignette)")]
    svg(name,shapes)


def svg(name,shapes,w=640,h=360):
    f=ART/f"{name}.svg"
    f.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">\n'+"\n".join(shapes)+"\n</svg>\n")
    size = [] if w != 640 else ["--width", "480", "--height", "270"]
    subprocess.run(["rsvg-convert",*size,str(f),"-o",str(MEDIA/f"{name}.png")],check=True)


def window(x,y,w,h,glass="#526a77"):
    return [rect(x-4,y-4,w+8,h+8,"#252933"),rect(x,y,w,h,glass),
            line(x+w/2,y,x+w/2,y+h,"#817e79",3),line(x,y+h/2,x+w,y+h/2,"#817e79",3)]


def lamp(x,y,scale=1):
    return [f'<g transform="translate({x} {y}) scale({scale})">',
            circle(0,0,64,"#eec89b",'opacity=".07"'),
            circle(0,0,37,"#efceab",'opacity=".08"'),
            path("M-28 0L-16 -31H16L28 0Z","#d5b188"),
            rect(-2,0,4,28,"#aa9581"),ellipse(0,29,15,3,"#9e8371"),"</g>"]


def hotel(name,dawn):
    parts=base("#9aa9af","#e8c7ae" if dawn else "#243345")
    parts += [rect(0,275,640,85,"#77797a" if dawn else "#343845"),rect(0,263,640,12,"#b4a69d" if dawn else "#6c6c70"),
              rect(0,154,104,109,"#53616a"),rect(550,167,90,96,"#525866"),
              rect(102,25,448,245,"#745457"),rect(118,36,416,228,"#9e6f69" if dawn else "#6b4b53"),
              path("M88 25H564L541 7H111Z","#463943"),rect(97,27,456,7,"#9e7c75")]
    for i,y in enumerate(range(43,260,13)):
        parts += [line(124+(i%2)*8,y,528,y,"#5d4851",.7)]
    for floor in range(5):
        y=46+floor*35
        for n,x in enumerate([145,217,289,361,433,489]):
            w=29 if n==5 else 36
            parts+=window(x,y,w,22,"#d2b78c" if dawn or (floor,n)==(2,5) else "#455464")
    parts += [rect(102,216,448,16,"#4f3d48"),rect(125,220,266,21,"#9c8f87" if dawn else "#5a4e58"),
              label(258,236,"A L D E R  H O U S E","#e5cba9" if dawn else "#8c7c79",15,'text-anchor="middle" letter-spacing="1"'),
              rect(404,216,94,48,"#242d3b"),rect(418,223,30,42,"#b7a18a" if dawn else "#766c6c"),rect(453,223,30,42,"#b7a18a" if dawn else "#766c6c"),
              rect(325,231,56,33,"#343c45"),rect(334,235,38,19,"#d2bda0"),
              label(353,248,"SIDE","#61535a",9,'text-anchor="middle"'),
              rect(76,168,6,99,"#4b4a55"),circle(80,166,8,"#e8cf9d")]
    if not dawn:
        parts += [path("M73 174H85L135 275H20Z","#e8c99e",'opacity=".10"')]
        for x in range(6,640,41):
            parts += [line(x,78+(x%4)*14,x+8,100+(x%4)*14,"#a4b6c6",.8)]
        for i in range(7):
            x=(i*113)%630;y=300+(i*11)%55
            parts += [line(x,y,min(640,x+55),y,"#9a9da7",1)]
    else:
        parts += [circle(49,59,22,"#fcdfaf")]
        for i in range(9):
            x=(i*77)%630;y=307+(i*11)%52
            parts += [line(x,y,min(640,x+40),y,"#b0aaa1",1)]
    background(name,parts)


hotel("facade",False)
hotel("dawn",True)

# Lobby, reception arch and disconnected telephone: amber pockets in a dark hall.
p=base("#35404c","#2a2634")
p += [path("M0 220L247 168L640 222V360H0Z","#685c60"),
      path("M0 220L247 168L640 222V230L247 178L0 231Z","#a18e7f")]
for x in range(-150,740,80):
    p += [path(f"M{x} 360L{x+38} 360L247 168L237 168Z","#9c7b6f",'opacity=".16"')]
p += [rect(28,52,175,177,"#484454"),path("M44 229V99Q118 36 187 99V229Z","#232a38"),
      rect(48,199,135,29,"#373747"),rect(218,81,390,147,"#6d5655"),
      rect(209,132,411,106,"#70575a"),rect(209,124,411,10,"#a18977"),
      rect(229,156,372,54,"#886b63"),rect(245,213,134,18,"#5a454e"),rect(398,213,185,18,"#5a454e"),
      rect(280,57,93,59,"#443943"),rect(286,63,81,47,"#87796e"),label(327,91,"RECEPTION","#e0c5a1",10,'text-anchor="middle"')]
p += lamp(534,120,.95)
p += [rect(382,110,56,17,"#333440",'rx="4"'),circle(409,116,8,"#4d4e58"),path("M378 111Q400 98 441 111L437 117H382Z","#1b202d"),rect(339,113,28,12,"#d6c4a5"),
      line(440,122,454,139,"#302f38",2), line(454,139,467,127,"#302f38",2)]
background("lobby",p)

# Office: register, old framed picture, archive shelves, a solitary desk lamp.
p=base("#4f4957","#3f343e")
p += [rect(0,244,640,116,"#59494f"),rect(17,42,224,192,"#55434e")]
for y in [54,113,173]:
    p += [rect(24,y,210,51,"#322d3b"),rect(24,y+48,210,6,"#897466")]
    for i in range(7):
        x=32+i*28;h=32+(i*5+y)%14
        p += [rect(x,y+48-h,20,h,["#84645f","#7a8584","#65596e","#a3927b"][i%4]),rect(x+4,y+43-h,12,5,"#c3ad94")]
p += [rect(421,43,143,88,"#8b796d"),rect(427,49,131,76,"#b4a18b")]
for j in range(4):
    x=448+j*24
    p += [circle(x,75,8,"#c8ad93"),path(f"M{x-11} 111V91Q{x} 84 {x+11} 91V111Z","#675e68")]
p += [path("M257 256L333 210H581L640 256Z","#947e6d"),rect(257,256,383,12,"#5f494e"),line(271,268,271,348,"#493e4c",8),
      path("M362 237L395 220L463 236L425 251Z","#c2aa90"),line(395,220,425,251,"#817561",2),line(401,226,449,238,"#937f6d",.9),
      rect(458,204,55,18,"#596173")]
p += lamp(540,202,1.1)
background("office",p)

# Basement exchange: cabinet, labelled cards and a small demonstration recorder.
p=base("#38424c","#2f303f")
p += [rect(0,245,640,115,"#5b565f"),rect(28,28,280,218,"#565b66",'rx="7"'),
      rect(41,41,254,192,"#303845",'rx="3"'),rect(52,51,232,17,"#696d76"),label(168,64,"RECORD CABINET","#d1c8b4",11,'text-anchor="middle"')]
for y in range(85,225,34):
    for i,x in enumerate(range(67,280,39)):
        p += [rect(x-10,y-8,22,19,"#4c5665",'rx="3"'),circle(x+1,y+1,6,"#171f2b"),circle(x+1,y+1,3,"#68727a"),
              rect(x-9,y+13,20,5,"#c0b4a0")]
p += [rect(330,235,310,18,"#9b8777"),rect(330,253,310,11,"#594758"),line(347,264,347,345,"#41404c",8),
      rect(368,185,98,50,"#28313f",'rx="7"'),rect(374,193,86,19,"#7b8d86"),circle(450,227,4,"#a6b69a"),
      path("M376 204L389 199L399 208L411 197L425 204L437 201L453 204","none",'stroke="#d1ddbd" stroke-width="1.7"'),
      rect(495,214,65,20,"#d6c4a6"),line(502,221,553,221,"#887e70",1)]
p += lamp(590,227,.8)+window(430,43,154,95,"#56606c")
background("exchange",p)

# Service wing and map symbols.
p=base("#505459","#383e4b")
p += [path("M0 0L276 134H364L640 0Z","#424957"),path("M0 360L276 220H364L640 360Z","#67616c"),
      path("M0 0L276 134V220L0 360Z","#6c6870"),path("M640 0L364 134V220L640 360Z","#53535e"),
      rect(276,134,88,86,"#4b4c58"),line(276,134,276,220,"#999087",1),line(364,134,364,220,"#999087",1)]
for x,y,w,h,c in [(42,84,96,204,"#6f6a72"),(164,120,65,139,"#7e7375"),(465,84,105,204,"#707783")]:
    p += [path(f"M{x} {y}L{x+w} {y+18}V{y+h-18}L{x} {y+h}Z",c),circle(x+w-18,y+h*.58,4,"#c8b28b")]
p += [circle(92,144,8,"#d8caa5"),rect(193,159,15,15,"#d8caa5"),path("M507 144Q524 125 540 149Q525 163 507 144Z","#c9d4ae")]
p += [path("M0 29L276 148L364 148L640 29","none",'stroke="#9e8c7b" stroke-width="5"'),
      path("M276 220L364 220","none",'stroke="#9d877b" stroke-width="2"')]
for x,y in [(320,72),(320,116)]:
    p += [ellipse(x,y,38-y*.16,7,"#d9c3ac"),ellipse(x,y,60-y*.19,20,"#dfc8a9",'opacity=".10"')]
p += [rect(419,162,23,35,"#a8a49b"),rect(416,196,29,6,"#80695e"),rect(423,179,14,12,"#bd8f75"),
      path("M430 180Q413 154 409 163Q417 178 430 180Z","#788e77"),path("M430 180Q439 151 448 158Q445 173 430 180Z","#899984")]
background("service",p)

# Threshold corridor: wrong vanishing point and an impossible illuminated doorway.
p=base("#323646","#1d2635")
p += [path("M0 0L250 118H400L640 0Z","#363444"),path("M0 360L250 238H400L640 360Z","#5a505d"),
      path("M0 0L250 118V238L0 360Z","#484453"),path("M640 0L400 118V238L640 360Z","#454252"),
      rect(250,118,150,120,"#30313e")]
for i in range(7):
    x=40+i*86
    p += [line(x,360,325,238,"#8d746b",1)]
for x,y,w,h in [(32,65,94,233),(156,109,59,147),(455,102,88,190)]:
    p += [path(f"M{x} {y}L{x+w} {y+17}V{y+h-17}L{x} {y+h}Z","#544d59"),circle(x+w-16,y+h*.56,4,"#ae927a")]
p += [circle(81,131,8,"#aeb3a2"),rect(179,146,13,13,"#aeb3a2"),path("M491 153Q511 126 524 153Q512 166 491 153Z","#aeb3a2"),
      rect(292,131,66,105,"#3d3544"),path("M298 134H356V236H298Z","#2b2436"),
      path("M356 136L361 236H353V136Z","#dfc297"),rect(300,139,53,5,"#87758b"),label(328,154,"314","#cbab8f",10,'text-anchor="middle"'),
      path("M353 236L361 236L405 330L343 330Z","#d2b28e",'opacity=".15"')]
p += [ellipse(325,72,48,13,"#dfc9a9",'opacity=".08"'),ellipse(325,72,22,5,"#a59c95"),
      path("M35 265L87 232H146L175 266Z","#978170"),rect(35,266,140,8,"#5e4d55"),line(45,274,45,318,"#53464d",5),
      path("M99 251L127 242L146 254L118 262Z","#c3aa91")]
background("corridor",p)

# Staff room, empty mugs and keys.
p=base("#57535d","#3e3a46")
p += [rect(0,243,640,117,"#6c6063")]+window(53,43,178,128,"#526673")
p += [rect(382,61,196,105,"#71665e"),rect(391,70,178,87,"#9e927e"),label(480,100,"NIGHT STAFF","#4e444b",13,'text-anchor="middle"'),
      line(412,114,549,114,"#817363",2),line(412,126,549,126,"#817363",2),
      path("M83 277L177 216H464L554 277Z","#aa9380"),rect(83,277,471,12,"#69565a")]
for i,x in enumerate([204,263,344,401]):
    y=238+i%2*7
    p += [rect(x,y,23,19,"#d4c4aa",'rx="4"'),ellipse(x+25,y+8,8,7,"none",'stroke="#d4c4aa" stroke-width="3"')]
p += [rect(445,197,32,22,"#757985",'rx="6"'),circle(490,211,8,"#a8987e"),line(491,211,518,214,"#b6a489",4)]
background("staffroom",p)

# Casey's flat, neutral daylight against the uncanny hotel interiors.
p=base("#8b8d91","#655e67")
p += [rect(0,243,640,117,"#9b897e")]+window(54,35,240,162,"#c7c7bb")
p += [path("M60 192L154 75L287 192Z","#a8b7b9"),rect(49,195,250,10,"#9f8f84"),
      path("M155 277L213 222H420L479 277Z","#b29a85"),rect(155,277,324,10,"#806c67"),
      line(167,287,167,350,"#76696a",7),line(465,287,465,350,"#76696a",7),
      rect(275,239,25,19,"#687783",'rx="3"'),ellipse(304,247,5,7,"none",'stroke="#687783" stroke-width="3"'),
      path("M342 247L387 239L400 254L354 260Z","#cebea7"),rect(420,81,118,101,"#796b6f"),
      rect(425,87,107,91,"#af9d8e"),circle(480,118,18,"#bfc3ac"),path("M426 177L457 134L495 177Z","#717d7c")]
p += lamp(575,236,.75)
background("apartment",p)

# Impossible quiet floor: multiple dioramas with house lights and a faceless
# seated silhouette. No gore; perspective impossible from the corridor.
p=base("#273041","#211f2d")
p += [path("M0 360L270 132H370L640 360Z","#3f3947"),
      path("M0 0L270 132H370L640 0Z","#332d3d"),
      path("M270 132H370V230H270Z","#312a3b")]
for i,(x,y,w,h) in enumerate([(18,32,122,121),(154,56,95,100),(414,59,91,94),(521,36,101,120),(248,107,57,80),(336,109,57,78)]):
    p += [rect(x,y,w,h,"#594d5a",'rx="2"'),rect(x+3,y+3,w-6,h-6,"#927563" if i%2 else "#796568"),
          rect(x+6,y+h*.70,w-12,h*.25,"#5a4650")]
    s=min(.7,w/145)
    p+=lamp(x+w*.68,y+h*.70,s)
    p += [path(f"M{x+8} {y+h*.85}L{x+20} {y+h*.65}H{x+w*.44}L{x+w*.55} {y+h*.85}Z","#6b5054")]
p += [path("M70 314L157 237H426L492 314Z","#8c695b"),rect(70,314,422,11,"#5b414e"),line(84,325,84,360,"#443341",7),
      rect(249,257,25,20,"#58758e",'rx="4"'),ellipse(278,267,6,6,"none",'stroke="#58758e" stroke-width="3"'),
      path("M315 244L324 188Q347 154 383 161Q411 172 420 223V245Z","#463b4a"),ellipse(370,140,29,35,"#b49a89"),
      path("M340 140Q333 98 370 102Q404 102 400 141L390 125L350 125Z","#50414f")]
p += lamp(179,242,1.45)
background("quietroom",p)

# Adult characters and anxious variants; transparent backgrounds. Skin tones,
# hair, build and clothing are distinct; neither pose includes visible injury.
def portrait(person,uneasy):
    skin,hair,coat,inner={
      'iris':("#d0a98f","#817b83","#705f72","#ad9383"),
      'jonah':("#ad795f","#322d38","#536c76","#c3a58b"),
      'rhea':("#d4b098","#705445","#766c5b","#c7b597")
    }[person]
    p=[ellipse(120,392,90,7,"#202431",'opacity=".22"')]
    if person=="iris":
        p += [path("M24 394L39 290Q50 244 93 225H148Q196 244 207 286L219 394Z",coat),
              path("M90 226L121 256L150 226L155 394H85Z",inner),
              path("M59 121Q49 54 107 40Q167 25 185 82L184 185Q169 217 144 211H81Q55 195 59 121Z",hair),
              path("M92 181H148V232Q120 255 92 232Z",skin)]
    elif person=="jonah":
        p += [path("M19 394L35 291Q43 244 91 226H148Q198 245 210 290L223 394Z",coat),
              path("M90 224L120 252L151 224L155 394H85Z",inner),
              path("M57 105Q51 66 80 41Q125 19 167 48Q190 66 182 111Z",hair),
              path("M94 182H146V232Q120 255 94 232Z",skin)]
    else:
        p += [path("M19 394L36 289Q46 245 95 229H147Q196 247 207 285L221 394Z",coat),
              path("M93 229L120 251L148 229L156 394H84Z",inner),
              path("M53 116Q47 62 85 39Q133 22 169 45Q189 65 185 115L185 209H65L55 172Z",hair),
              path("M94 181H146V234Q120 257 94 234Z",skin)]
    p += [path("M72 103Q77 71 120 70Q163 71 168 104L165 166Q152 196 120 205Q85 196 76 166Z",skin),
          circle(72,140,8,skin),circle(168,140,8,skin)]
    if person=="iris":
        p += [path("M63 110Q49 72 78 50Q111 27 149 47Q183 61 182 104L169 92L154 69Q132 99 77 94Z",hair),
              path("M82 65Q102 43 140 52","none",'stroke="#b8a7a3" stroke-width="5" opacity=".7"'),
              rect(146,259,38,18,"#b4a28f",'rx="2"'),label(165,272,"IRIS","#55464c",8,'text-anchor="middle"')]
    elif person=="jonah":
        p += [path("M63 104Q49 71 77 50Q115 22 150 43Q184 47 185 101L171 101L153 76Q121 93 82 87Z",hair),
              path("M92 174Q120 188 149 174L143 192Q120 205 96 192Z","#574148",'opacity=".38"'),
              rect(91,235,23,20,"none",'stroke="#c3b7a6" stroke-width="2" rx="3"'),rect(126,235,23,20,"none",'stroke="#c3b7a6" stroke-width="2" rx="3"'),line(114,244,126,244,"#c3b7a6",2)]
    else:
        p += [path("M65 106Q55 67 81 48Q116 23 149 45Q181 54 183 96L165 91L147 67Q132 92 83 94L77 112Z",hair),
              path("M59 151Q55 190 76 214L94 202L80 151Z",hair),line(137,113,143,106,"#975e61",1.8),
              path("M102 232L118 287L138 232","none",'stroke="#638098" stroke-width="5"'),rect(108,283,24,20,"#a9947c",'rx="2"')]
    if uneasy:
        p += [path("M86 118L109 111M131 111L154 118","none",'stroke="#58434b" stroke-width="3.3" stroke-linecap="round"'),
              ellipse(98,132,4.8,7.0,"#342b38"),ellipse(142,132,4.8,7.0,"#342b38")]
    else:
        p += [path("M86 118Q98 113 109 119M131 119Q142 113 154 118","none",'stroke="#58434b" stroke-width="3" stroke-linecap="round"'),
              ellipse(98,132,4.6,5.4,"#342b38"),ellipse(142,132,4.6,5.4,"#342b38")]
    p += [circle(100,130,1.2,"#f1dab9"),circle(144,130,1.2,"#f1dab9"),path("M118 137L114 153L124 153","none",'stroke="#9f7366" stroke-width="2.3" stroke-linecap="round"'),
          path("M112 169Q120 162 129 169" if uneasy else "M108 168Q120 166 132 168","none",'stroke="#825055" stroke-width="3.2" stroke-linecap="round"'),
          line(48,305,48,389,"#4d434e",2),line(192,305,192,389,"#4d434e",2)]
    svg(person+("-uneasy" if uneasy else "-neutral"),p,240,400)


for person in ["iris","jonah","rhea"]:
    portrait(person,False)
    portrait(person,True)

# Original non-reconstructive music: sparse low bowed-like additive timbres,
# small dissonant original motifs, no named-song reference or external samples.
# Rates and duration permit ordinary standalone JSON and native PCM playback.
RATE=16000
DURATION=10.0
N=int(RATE*DURATION)


def wav(name,values):
    pcm=array("h",(round(max(-.75,min(.75,x))*32767) for x in values))
    if sys.byteorder!="little":pcm.byteswap()
    with wave.open(str(MEDIA/f"{name}.wav"),"wb") as f:
        f.setnchannels(1);f.setsampwidth(2);f.setframerate(RATE);f.writeframes(pcm.tobytes())


def hz(note):return 440*2**((note-69)/12)


def score(name,tones,events,buzz):
    # A cyclic modulation at integral cycles per loop keeps the sustained
    # textures continuous. The frequency is snapped to an exact loop phase.
    buf=[]
    for i in range(N):
        t=i/RATE
        v=0.
        for j,(pitch,amplitude) in enumerate(tones):
            f=round(hz(pitch)*DURATION)/DURATION
            envelope=.68+.22*math.sin(math.tau*((j+1)*t/DURATION)+j*.8)
            v+=amplitude*envelope*(math.sin(math.tau*f*t+j*.7)+buzz*.13*math.sin(math.tau*2*f*t+j*.3))
        buf.append(v)
    for start,pitch,length,amplitude in events:
        total=round(length*RATE);offset=round(start*RATE);f=hz(pitch)
        for i in range(total):
            t=i/RATE
            env=min(1,t/.09,(total-i)/RATE/.24)*math.exp(-t*.95)
            signal=math.sin(math.tau*f*t)+.22*math.sin(math.tau*2*f*t+.2)+.10*math.sin(math.tau*3*f*t)
            buf[(offset+i)%N]+=signal*env*amplitude
    wav(name,buf)


score("arrival",[(38,.037),(45,.022),(52,.009)],[(1.1,65,.9,.045),(3.5,60,1.7,.045),(7.0,62,1.2,.032)],.6)
score("quiet",[(43,.021),(50,.017),(57,.009)],[(2,63,1.8,.028),(6.9,67,1.5,.026)],.25)
score("unease",[(37,.045),(43,.023),(49,.007)],[(.7,61,1.1,.043),(5.3,66,.9,.036),(8.8,61,1.45,.025)],.85)
score("threshold",[(35,.043),(42,.032),(48,.01),(49,.009)],[(1.3,59,1.4,.034),(4.9,62,1.7,.039),(8,56,1.2,.029)],.72)
score("dawn",[(43,.021),(50,.014),(55,.012)],[(.8,67,1.5,.032),(4.2,69,1.1,.029),(7,64,1.6,.032)],.3)

# Gentle bounded sound effects: a fictional ring pattern, latch, paper,
# acknowledgment click, kettle and unvoiced breath-like sound. No jump scare.
def effect(name,seconds,fn):
    rnd=random.Random(301+sum(map(ord,name)))
    n=round(seconds*RATE)
    wav(name,[fn(i/RATE,rnd)*min(1,i/120,(n-i)/120) for i in range(n)])


def phone(t,_):
    starts=[.03,.28,.53,1.14]
    v=0
    for at in starts:
        q=t-at
        if 0<=q<.16:
            v+=.085*math.sin(math.pi*q/.16)**2*(math.sin(math.tau*604*q)+.45*math.sin(math.tau*773*q))
    return v


effect("ring",1.42,phone)
effect("click",.22,lambda t,r:.065*r.uniform(-1,1)*math.exp(-t*26)+.035*math.sin(math.tau*227*t)*math.exp(-t*21))
effect("latch",.62,lambda t,r:sum(.085*math.sin(math.tau*98*(t-a))*math.exp(-21*(t-a))+.03*r.uniform(-1,1)*math.exp(-29*(t-a)) for a in (.05,.39) if t>=a))
effect("paper",.53,lambda t,r:.043*r.uniform(-1,1)*math.sin(math.pi*t/.53)**2*(.7+.3*math.sin(math.tau*31*t)))
effect("kettle",1.05,lambda t,r:.026*r.uniform(-1,1)*math.sin(math.pi*t/1.05)**2)
effect("whisper",.75,lambda t,r:.034*r.uniform(-1,1)*math.sin(math.pi*t/.75)**2*(.55+.45*math.sin(math.tau*5*t)))
# Stylized synthetic, nonverbal reactions — not an imitation or voice clone.
def hum(name,duration,base,contour):
    samples=[];phase=0.0;rnd=random.Random(129+int(base))
    for i in range(round(duration*RATE)):
        t=i/RATE;x=t/duration
        f=base*(1+contour*math.sin(math.pi*x)+.01*math.sin(math.tau*4.1*t))
        phase+=math.tau*f/RATE
        env=math.sin(math.pi*x)**1.4*min(1,t/.08,(duration-t)/.09)
        v=math.sin(phase)+.30*math.sin(2*phase+.3)+.095*math.sin(3*phase+.8)
        samples.append(.072*env*v+.009*env*rnd.uniform(-1,1))
    wav(name,samples)


hum("low",.57,146,-.10)
hum("breath",.48,168,-.08)
