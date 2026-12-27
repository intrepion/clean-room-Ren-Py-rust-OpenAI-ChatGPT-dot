#!/usr/bin/env python3
"""Original, regenerable artwork, original loop compositions and expressive cues.

Python standard library + rsvg-convert (authoring only). Shipped PNG/WAV files
work offline on the existing Storyloom hosts. No external artwork, recordings,
music, speech model, samples, or sound library.
"""
from array import array
from pathlib import Path
import math
import random
import subprocess
import struct
import sys
import wave

ROOT = Path(__file__).resolve().parent
ART = ROOT / "art"
MEDIA = ROOT / "media"
ART.mkdir(exist_ok=True)
MEDIA.mkdir(exist_ok=True)


def rect(x, y, w, h, c, extra=""):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{c}" {extra}/>'


def ellipse(x, y, rx, ry, c, extra=""):
    return f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{c}" {extra}/>'


def circle(x, y, r, c, extra=""):
    return ellipse(x,y,r,r,c,extra)


def path(d,c,extra=""):
    return f'<path d="{d}" fill="{c}" {extra}/>'


def line(x,y,u,v,c,w=2):
    return path(f"M{x} {y}L{u} {v}", "none", f'stroke="{c}" stroke-width="{w}" stroke-linecap="round"')


def label(x,y,value,c,size=14,extra=""):
    return f'<text x="{x}" y="{y}" fill="{c}" font-size="{size}" font-family="serif" {extra}>{value}</text>'


def svg(name, shapes, w=640,h=360):
    file=ART/f"{name}.svg"
    file.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">\n'+"\n".join(shapes)+"\n</svg>\n")
    subprocess.run(["rsvg-convert", str(file),"-o",str(MEDIA/f"{name}.png")],check=True)


def gradient(a,b,id="sky"):
    return [f'<defs><linearGradient id="{id}" x2="0" y2="1"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient></defs>',rect(0,0,640,360,f"url(#{id})")]


def window(x,y,w,h,glass="#a7c8c2"):
    return [rect(x-5,y-5,w+10,h+10,"#655864",'rx="5"'),rect(x,y,w,h,glass),
            line(x+w/2,y,x+w/2,y+h,"#e4c9ad",4),line(x,y+h/2,x+w,y+h/2,"#e4c9ad",4)]


def plant(x,y,s=1):
    return [f'<g transform="translate({x} {y}) scale({s})">',
            path("M-20 0H20L14 32H-14Z","#bf806f"),
            path("M0 0Q-32-49-53-43Q-38-8 0-2Z","#649580"),
            path("M0 0Q-2-58 23-68Q32-34 2-2Z","#4f8275"),
            path("M0 0Q25-39 50-24Q27 2 0 0Z","#91ad81"),line(0,0,17,-59,"#467461",2),"</g>"]


# Foxglove Street: soft, varied houses and shopfronts.
p=gradient("#b3d2cc","#f0c9a9")
p += [circle(530,48,25,"#ffe6b8"),rect(0,275,640,85,"#847c83"),rect(0,260,640,16,"#bba79b")]
for i,(x,w,h,c) in enumerate([(0,121,177,"#c38a89"),(121,111,190,"#e6c7a0"),(232,186,205,"#89a89e"),(418,109,175,"#caaebb"),(527,113,163,"#d49a82")]):
    y=260-h
    p+=[rect(x,y,w,h,c),path(f"M{x-5} {y}L{x+w/2} {y-30}L{x+w+5} {y}Z","#6b6472"),
        rect(x+9,y+12,w-18,7,"#f3d9ba")]
    if i==2:
        p += [rect(x+12,172,w-24,78,"#475c68"),rect(x+17,178,88,66,"#c5bb95"),
              rect(x+113,178,43,70,"#5f7778"),rect(x+12,150,w-24,23,"#bc806e"),label(x+w/2,166,"TEO'S BAKERY","#fff0d2",11,'text-anchor="middle" font-weight="bold"')]
    else:
        p += window(x+18,y+30,w-36,45,"#d3dec5")
        p += [rect(x+w/2-19,207,38,53,"#756477"),circle(x+w/2+10,235,2,"#e5caa1")]
for x in [42,211,453,598]:
    p += [rect(x-2,214,4,47,"#686b68"),ellipse(x,200,19,23,"#7fa18a"),ellipse(x+10,189,15,16,"#a3b59a")]
p += [line(30,305,147,305,"#c5beb3",3),line(215,305,329,305,"#c5beb3",3),line(410,305,545,305,"#c5beb3",3)]
svg("street",p)

# Rowan's flat: sunlight, table, tea, half-open boxes.
p=[rect(0,0,640,360,"#e8d1bb"),rect(0,244,640,116,"#b69b8d"),
   path("M0 244H640V360H0Z","#c4a48b")]
for y in (267,298,335):p+=[line(0,y,640,y,"#ae907d",1)]
p+=window(58,44,209,158,"#b6d3c8")
p += [path("M63 184L129 103L262 201Z","#d7e0c2",'opacity=".65"'),rect(47,198,237,10,"#917b71"),
      rect(359,59,100,83,"#816e78"),rect(365,65,88,71,"#dfbb9e"),
      circle(417,93,12,"#edddbb"),path("M366 134L398 99L433 134Z","#8f9f94"),rect(488,191,91,70,"#c59d79"),
      rect(482,183,103,14,"#d4b08a"),label(530,227,"BOOKS","#896e63",13,'text-anchor="middle"'),
      path("M137 284L181 231H422L475 284Z","#a28870"),rect(137,284,338,9,"#7e6b62"),
      line(156,291,156,352,"#74665f",7),line(455,291,455,352,"#74665f",7),
      rect(207,245,92,34,"#617b82",'rx="3"'),rect(214,250,78,22,"#bad2c4"),rect(374,258,21,19,"#dfb899",'rx="3"')]
p+=plant(235,165,.75)
svg("apartment",p)

def garland(y=40):
    parts=[path(f"M0 {y}Q320 {y+68} 640 {y}","none",'stroke="#8c746e" stroke-width="2"')]
    for i,x in enumerate(range(15,640,40)):
        z=y+round(136*(x/640)*(1-x/640))
        parts += [path(f"M{x} {z}L{x+30} {z+8}L{x+16} {z+35}Z",["#ce8a89","#ecd3a5","#85ac95"][i%3])]
    return parts


# Hall: communal tables, placards and chairs, wide airy composition.
p=[rect(0,0,640,360,"#e6cdb4"),rect(0,244,640,116,"#a59592")]
p+=window(18,76,132,131,"#b3cdc1")+window(488,76,132,131,"#b3cdc1")
p += [rect(206,99,230,101,"#a1a59c",'rx="4"'),rect(212,105,218,89,"#4e6867",'rx="2"'),
      label(321,143,"FOXGLOVE SUPPER","#f5e3c1",18,'text-anchor="middle" font-weight="bold"'),
      label(321,169,"EVERYONE WELCOME","#e9d6b7",11,'text-anchor="middle" letter-spacing="1"')]
p+=garland(30)
for i,(x,y,w) in enumerate([(20,235,247),(355,235,247),(149,289,330)]):
    p+=[path(f"M{x} {y+24}L{x+35} {y-7}H{x+w-35}L{x+w} {y+24}Z",["#c99b88","#c3b298","#a5b5a4"][i]),
        rect(x,y+24,w,11,"#8d776f")]
    for j in range(4):
        xx=x+24+j*(w-40)/3
        p+=[ellipse(xx,y+7,14,7,"#f3e3c8"),circle(xx,y+7,3,"#dfb79a")]
    p += [line(x+10,y+35,x+10,y+64,"#776963",5),line(x+w-10,y+35,x+w-10,y+64,"#776963",5)]
svg("hall",p)

# Courtyard and garden use shared physical layout but deliberately different light.
def courtyard(name,evening):
    p=gradient("#6f7896" if evening else "#b0c7c2","#c5a6b0" if evening else "#e7d4b3")
    p += [rect(0,122,640,238,"#a89595" if evening else "#c1ada0"),rect(0,252,640,108,"#93858c" if evening else "#b7aea1")]
    for y in range(139,243,16):
        p += [line(0,y,640,y,"#ac9692",1)]
    p+= [rect(459,153,109,100,"#6d737a"),rect(467,160,93,87,"#b2c0ad")]
    for x in range(477,558,16):p+=[line(x,160,x,247,"#74857e",3)]
    p+=[path("M41 244L147 189H317L416 244Z","#a88b72"),rect(41,244,375,12,"#897068"),
        line(59,256,59,320,"#746259",7),line(401,256,401,320,"#746259",7),
        rect(185,213,40,22,"#546d79",'rx="3"'),circle(193,213,8,"#464f60"),
        rect(255,219,30,17,"#dfd6bb",'rx="2"'),line(256,226,284,226,"#9e867e")]
    for x,y in [(73,222),(348,223),(118,243)]:
        p += [rect(x,y,19,18,"#ead4a8",'rx="3"'),ellipse(x+21,y+7,5,5,"none",'stroke="#e9d7ad" stroke-width="2"')]
    p+= plant(470,303,1.10)+plant(605,270,1.6)+plant(24,293,.9)
    if evening:
        p += [path("M0 22Q320 140 640 22","none",'stroke="#796f83" stroke-width="2"')]
        for x in range(20,640,65):
            y=round(22+236*(x/640)*(1-x/640))
            p += [circle(x,y,16,"#ffdb9c",'opacity=".18"'),circle(x,y,6,"#ffe5ae")]
    svg(name,p)


courtyard("garden",False)
courtyard("courtyard",True)

# Bakery kitchen, jars, crockery and two differently-colored containers.
p=[rect(0,0,640,360,"#e5cdb2"),rect(0,212,640,148,"#b7b4a3"),rect(0,0,640,50,"#a89385")]
for x in range(0,640,46):
    p += [line(x,50,x,212,"#d6baa7",1)]
for y in range(67,212,35):
    p += [line(0,y,640,y,"#d6baa7",1)]
p+=window(57,62,138,105,"#b5cdbb")
p += [rect(280,80,248,8,"#8e796e")]
for i,x in enumerate(range(294,508,42)):
    p += [rect(x,45,26,35,["#a5a98d","#c99580","#8ba5a5","#d6b886","#c6b4a0"][i%5],'rx="4"'),rect(x-1,42,28,7,"#927971")]
p += [rect(0,220,640,105,"#93a497"),rect(0,209,640,15,"#c4a583"),
      rect(22,240,94,73,"#83958c"),rect(124,240,94,73,"#83958c"),rect(424,230,120,92,"#676d72"),
      rect(433,252,103,57,"#454b59"),rect(435,243,99,10,"#d0baa3")]
p += [ellipse(277,195,69,14,"#587f94"),path("M209 195Q219 225 277 226Q333 225 345 195Z","#7c9dae"),
      ellipse(276,191,54,11,"#c7b598")]
for i,x in enumerate([243,266,290,311]):
    p += [ellipse(x,186,13,7,"#e0b681"),line(x-5,184,x+4,182,"#a77d5f",1)]
p += [ellipse(382,197,30,9,"#d8ad66"),path("M352 197Q355 219 382 220Q410 219 412 197Z","#e1c181")]
for x in [367,382,395]:p += [ellipse(x,193,7,4,"#f7df85")]
svg("kitchen",p)

# Art workshop, folding papers and place card map.
p=[rect(0,0,640,360,"#e3c9ba"),rect(0,238,640,122,"#aaa0a0"),rect(43,57,244,134,"#9eafb0")]
p += window(52,66,226,116,"#b7d4c6")
p += [rect(342,51,238,142,"#a68f83"),rect(352,61,218,122,"#d8c2a8")]
for i,x in enumerate([364,409,457,509]):
    p += [rect(x,78,38,55,["#d4a099","#b2c3af","#d9c7a4","#a9b7bc"][i]),circle(x+20,99,10,"#d7ded0"),line(x+9,115,x+29,115,"#a58d82",2)]
p += garland(15)
p += [path("M38 267L122 210H523L604 267Z","#c0ac91"),rect(38,267,566,14,"#9b8274"),
      line(50,281,50,344,"#756664",8),line(590,281,590,344,"#756664",8)]
for i,x in enumerate([166,245,326,414]):
    y=232+i%2*8
    p += [path(f"M{x} {y}l32 -7 26 10 -30 8Z",["#d29090","#e3cc9c","#9eb6a0","#dbd2b4"][i])]
p += [circle(197,241,8,"#f1ddad"),rect(283,235,15,15,"#c68d8d"),
      path("M433 237Q454 222 465 240Q451 253 433 237Z","#87a88a"),rect(525,219,34,13,"#7b7f8c")]
svg("studio",p)

# Riverside at evening: warm lamplight, willow silhouettes and gentle water.
p=gradient("#717c9f","#d4b2bb")
p += [circle(518,88,37,"#f6d8b0"),path("M0 194L92 142L167 177L248 132L337 183L450 145L640 193V360H0Z","#8d99a2"),
      path("M0 223Q130 194 296 221T640 207V360H0Z","#779b9f"),path("M0 255Q175 235 310 262T640 250","none",'stroke="#cad5c5" stroke-width="3"')]
for i in range(14):
    x=(i*67)%640;y=242+(i*11)%99
    p += [line(x,y,min(640,x+36+(i%3)*12),y,"#a9c3bd",2)]
p += [path("M0 273L250 206L640 260V285L250 228L0 301Z","#815f65"),
      path("M0 260L250 194L640 248V260L250 206L0 273Z","#bd9686")]
for x,y in [(29,258),(131,228),(236,200),(341,215),(446,229),(551,244)]:
    p += [rect(x,y-43,5,45,"#695b66"),circle(x+3,y-44,5,"#e6c49c")]
p += [path("M250 224L250 147M445 245L445 168","none",'stroke="#615d71" stroke-width="5"'),
      circle(250,146,18,"#ffe1ae",'opacity=".22"'),circle(250,146,6,"#ffdda4"),
      circle(445,168,18,"#ffe1ae",'opacity=".22"'),circle(445,168,6,"#ffdda4"),
      path("M0 0H70Q99 75 43 155L0 182Z","#688e89"),path("M640 0H569Q537 91 596 169L640 213Z","#688e89")]
svg("riverside",p)

# Café window, cake plate and little round tables.
p=[rect(0,0,640,360,"#d6b8a5"),rect(0,237,640,123,"#9d928d"),rect(0,0,640,43,"#987d83")]
p += window(23,61,298,159,"#b5ceca")
p += [path("M28 214L66 146L120 173L174 121L315 214Z","#94ada6"),
      rect(351,89,243,118,"#9e8a81"),rect(360,98,225,100,"#f1d7b5"),
      label(472,141,"TEA &amp; CAKE","#916a72",21,'text-anchor="middle"'),label(472,164,"TAKE YOUR TIME","#a08278",11,'text-anchor="middle"')]
for x,y in [(166,257),(355,273),(528,245)]:
    p += [ellipse(x,y,72,22,"#cda48a"),rect(x-5,y+12,10,73,"#84706f")]
    p += [ellipse(x-16,y-4,21,8,"#f4e0c3"),path(f"M{x-28} {y-6}L{x-17} {y-18}L{x-4} {y-7}Z","#ba7e84"),rect(x+23,y-19,18,20,"#788b8b",'rx="4"')]
p += plant(586,230,.8)
svg("cafe",p)

# Three adult portrait designs, with distinct silhouettes/accessories.
def portrait(name, person, smile):
    skin,hair,jacket,shirt={
        'amara':("#ad745b","#493b48","#876d92","#e7bb91"),
        'teo':("#d4ae85","#54474d","#7d9b8c","#f0cfaa"),
        'lin':("#c99985","#847461","#b37e86","#e6c8ad")
    }[person]
    p=[ellipse(120,392,94,8,"#594856",'opacity=".25"')]
    if person=="amara":
        p += [path("M25 394L32 290Q44 249 92 229H148Q194 243 205 284L217 394Z",jacket),
              path("M88 230L120 263L152 230L156 394H84Z",shirt),
              path("M57 50Q115 20 170 62Q196 82 180 205L154 234H69L49 194Z",hair),
              path("M95 180H145V234Q120 251 95 234Z",skin)]
    elif person=="teo":
        p += [path("M17 394L34 286Q42 244 93 221H147Q198 246 209 286L223 394Z",jacket),
              path("M90 224L120 247L151 224L158 394H83Z",shirt),
              path("M94 180H146V230Q120 254 94 230Z",skin),
              path("M59 100Q51 59 88 44Q136 20 174 53Q192 76 180 122Z",hair)]
    else:
        p += [path("M21 394L37 290Q49 250 94 228H146Q194 250 207 290L219 394Z",jacket),
              path("M93 228L120 253L148 228L162 394H80Z",shirt),
              path("M57 110Q48 61 85 40Q147 10 183 62L186 193L165 215H63Z",hair),
              path("M95 180H145V235Q120 254 95 235Z",skin)]
    p += [path("M71 102Q76 72 118 69Q161 72 169 103L164 166Q153 196 120 205Q86 195 76 166Z",skin),
          circle(72,139,8,skin),circle(168,139,8,skin)]
    if person=="amara":
        for x,y,r in [(68,72,26),(87,52,25),(115,45,27),(143,50,26),(166,68,28),(53,98,21),(184,101,22),(57,137,17),(183,137,17)]:
            p += [circle(x,y,r,hair)]
        p += [circle(72,157,7,"none",'stroke="#e6ba85" stroke-width="3"'),circle(168,157,7,"none",'stroke="#e6ba85" stroke-width="3"')]
    elif person=="teo":
        p += [path("M62 102Q44 72 75 51Q110 22 152 43Q180 49 184 90L169 102L154 80Q128 94 94 82L78 110Z",hair),
              path("M92 172Q119 190 148 172L144 193Q120 205 96 192Z","#947461",'opacity=".55"')]
        p += [rect(83,235,74,70,"#d4c1a0",'rx="4"'),line(87,235,64,264,"#a99b82",6),line(153,235,176,264,"#a99b82",6)]
    else:
        p += [path("M64 116Q49 77 71 56Q110 23 147 43Q184 58 182 100L167 91L144 64Q116 106 76 100Z",hair),
              path("M60 145Q54 175 71 197L83 191L80 147Z",hair),circle(167,151,4,"#ddbe88")]
    p += [path("M86 118Q98 112 109 119M130 119Q142 113 154 119","none",'stroke="#59434b" stroke-width="3" stroke-linecap="round"'),
          ellipse(98,132,4.6,5.4,"#362f3d"),ellipse(142,132,4.6,5.4,"#362f3d"),circle(100,130,1.5,"#f6dfbe"),circle(144,130,1.5,"#f6dfbe"),
          path("M118 137L114 153L124 153","none",'stroke="#9c7468" stroke-width="2.4" stroke-linecap="round"'),
          path("M106 165Q120 179 134 165" if smile else "M108 168Q119 165 132 168","none",'stroke="#844c52" stroke-width="3.4" stroke-linecap="round"')]
    if person=="lin":
        p += [rect(83,121,31,23,"none",'stroke="#675968" stroke-width="2.5" rx="5"'),rect(126,121,31,23,"none",'stroke="#675968" stroke-width="2.5" rx="5"'),line(114,130,126,130,"#675968",2.5),
              path("M58 255L89 240L78 274L60 272Z","#e4a17b")]
    p += [line(49,305,49,389,"#695966",2),line(191,305,191,389,"#695966",2)]
    svg(name,p,240,400)


for person in ["amara","teo","lin"]:
    for pose in ["neutral","smile"]:
        portrait(person+"-"+pose,person,pose=="smile")

# AUDIO — original patterns written specifically for this story, not a
# reconstruction or style imitation of any named song. 12-second, 80 BPM,
# four-bar loops with low-amplitude soft keys, bass and tiny brushed accents.
RATE=16000
BEAT=.75


def hz(note):return 440*2**((note-69)/12)


def wav(name,data):
    # Pure PCM16, one host-portable channel; avoid clipping; stable byte order.
    samples=array("h",(round(max(-.8,min(.8,x))*32767) for x in data))
    if sys.byteorder!="little":samples.byteswap()
    with wave.open(str(MEDIA/f"{name}.wav"),"wb") as target:
        target.setnchannels(1);target.setsampwidth(2);target.setframerate(RATE)
        target.writeframes(samples.tobytes())


def tone_track(name,chords,melody,brightness,velocity):
    duration=16*BEAT
    length=round(duration*RATE);buf=[0.0]*length
    rng=random.Random(72493+sum(map(ord,name)))
    def note(pitch,start,ticks,level,bass=False):
        n=int(ticks*BEAT*RATE);f=hz(pitch);offset=round(start*BEAT*RATE)
        for i in range(n):
            t=i/RATE
            edge=min(1,t/.025,(n-i)/RATE/.08)
            envelope=edge*math.exp(-t*(1.6 if bass else 3.2))
            wavevalue=math.sin(math.tau*f*t)
            wavevalue+=brightness*.35*math.sin(math.tau*2*f*t+.2)
            wavevalue+=brightness*.11*math.sin(math.tau*3*f*t+.1)
            buf[(offset+i)%length]+=level*envelope*wavevalue
    for bar,(bass,chord) in enumerate(chords):
        t=bar*4
        note(bass,t,2.7,velocity*.17,True)
        note(bass,t+2.5,1.3,velocity*.09,True)
        # Staggered voicings; no borrowed melody.
        for idx,pitch in enumerate(chord):
            note(pitch,t+idx*.37,2.55,velocity*.055)
            if idx!=1:note(pitch,t+2.5+idx*.15,1.35,velocity*.023)
        for step in (0,2.5):
            start=round((t+step)*BEAT*RATE)
            for i in range(600):
                e=math.exp(-i/120)*min(1,i/18)
                buf[(start+i)%length]+=rng.uniform(-1,1)*velocity*.009*e
    for start,pitch,ticks in melody:
        note(pitch,start,ticks,velocity*.085)
    wav(name,buf)


tone_track("morning",[(48,[60,64,69]),(43,[59,62,67]),(45,[60,65,69]),(46,[60,63,65])],
    [(1.0,72,1.4),(3.0,74,1.1),(5.5,71,1.3),(7,69,1.5),(10.0,76,1.4),(11.75,72,1.25),(14.25,70,1.6)],.42,.85)
tone_track("busy",[(45,[60,64,67]),(50,[62,65,69]),(47,[59,62,66]),(43,[59,64,69])],
    [(0.6,69,.6),(1.5,72,.7),(3.0,76,.6),(4.4,74,1),(6.25,77,.65),(8.6,71,.7),(10,74,.7),(12.5,76,.8),(14.0,69,1.0)],.65,.9)
tone_track("quiet",[(50,[60,65,69]),(45,[60,64,67]),(46,[57,62,65]),(48,[60,64,67])],
    [(1.25,74,1.75),(4,72,1.5),(7.3,69,1.7),(10.3,65,1.3),(13.2,67,2.1)],.22,.66)
tone_track("evening",[(46,[57,62,65]),(48,[55,60,64]),(45,[60,64,69]),(43,[59,62,65])],
    [(0.5,69,1.9),(3,70,1.45),(5,72,2.0),(9,76,1.5),(11,74,1.1),(14,67,1.8)],.25,.73)

# Soft, original nonmusical cues. No player decision is ever signalled only by
# audio; the next line always provides equivalent information.
def effect(name,duration,fn):
    rnd=random.Random(937+sum(map(ord,name)))
    wav(name,[fn(i/RATE,rnd)*min(1,i/100,(round(duration*RATE)-i)/100)
              for i in range(round(duration*RATE))])


effect("knock",.48,lambda t,r:sum(.20*math.exp(-35*(t-at))*math.sin(math.tau*122*(t-at))+.06*math.exp(-50*(t-at))*r.uniform(-1,1) for at in (.03,.23) if t>=at))
effect("chime",.55,lambda t,r:.10*math.exp(-8*t)*(math.sin(math.tau*784*t)+.38*math.sin(math.tau*1176*t)))
effect("kettle",1.15,lambda t,r:.035*r.uniform(-1,1)*min(1,t*2)*math.exp(-.8*t)+.015*math.sin(math.tau*(690*t+50*t*t))*min(1,t*1.5))
effect("paper",.4,lambda t,r:.052*r.uniform(-1,1)*(math.sin(math.pi*t/.4)**2)*(1+.5*math.sin(math.tau*25*t)))

# Quiet, stylized nonverbal hums — synthetic additive nasal resonances,
# no recording, voice cloning or named-person imitation. Deliberately brief.
def hum(name,duration,base,contour):
    samples=[]
    phase=0.0
    rnd=random.Random(191+int(base))
    n=round(duration*RATE)
    for i in range(n):
        t=i/RATE;x=t/duration
        pitch=base*(1+contour*math.sin(math.pi*x)+.012*math.sin(math.tau*4.2*t))
        phase+=math.tau*pitch/RATE
        e=math.sin(math.pi*x)**1.2*min(1,t/.075,(duration-t)/.09)
        # Nasal M vowel: strong fundamental, first few damped harmonics.
        v=math.sin(phase)+.37*math.sin(2*phase+.25)+.12*math.sin(3*phase+.6)+.045*math.sin(4*phase)
        samples.append(.095*e*v+.008*e*rnd.uniform(-1,1))
    wav(name,samples)


hum("thoughtful",.64,163,-.13)
hum("pleased",.54,181,.09)
