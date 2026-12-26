"""Original geometric coastal art and nonmusical ambience, reproducibly generated."""
from pathlib import Path
import random,struct,subprocess,wave,sys,tempfile
ROOT=Path(__file__).resolve().parent;ART=ROOT/"art";MEDIA=ROOT/"media"
ART.mkdir(exist_ok=True);MEDIA.mkdir(exist_ok=True)
def svg(name,body,w=960,h=540):
    p=ART/(name+".svg")
    p.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>\n')
    subprocess.run(["rsvg-convert",str(p),"-o",str(MEDIA/(name+".png"))],check=True)
def rect(x,y,w,h,c,extra=""):return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{c}" {extra}/>'
def path(d,c,extra=""):return f'<path d="{d}" fill="{c}" {extra}/>'
def line(x,y,a,b,c,width=3):return f'<path d="M{x} {y}L{a} {b}" stroke="{c}" stroke-width="{width}" stroke-linecap="round"/>'
def circle(x,y,r,c):return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{c}"/>'
SEA="#245a66";INK="#152c3a";PAPER="#e7d6ac";GOLD="#d9a458"
def water(y,dawn=False):
    s=rect(0,y,960,540-y,"#548b91" if dawn else SEA)
    rng=random.Random(8090+y)
    for i in range(70):
        x=rng.randrange(0,960);yy=rng.randrange(y,540);s+=line(x,yy,min(960,x+rng.randrange(18,120)),yy,"#6b9c9b" if dawn else "#377784",1)
    return s
def window(x,y,w,h):
    return rect(x-9,y-9,w+18,h+18,GOLD)+rect(x,y,w,h,"#89a9ad")+rect(x,y+h*.5,w,h*.5,SEA)+line(x,y+h/2,x+w,y+h/2,INK,8)+line(x+w/2,y,x+w/2,y+h,INK,8)
def room(name,details,base="#243944"):
    s=rect(0,0,960,540,base)+path("M0 0L960 0 820 85 140 85Z","#162e38")+path("M0 540L960 540 820 400 140 400Z","#886b52")
    for x in range(-200,1000,150):s+=line(x,540,480+(x-480)*.45,400,"#574c42",2)
    s+=rect(0,78,960,7,GOLD)+window(684,92,220,250)+details
    s+=rect(0,400,960,7,"#1d2225")
    svg(name,s)
s=""
for x in (40,230,420):
 s+=rect(x,96,155,300,"#573f35")+rect(x+10,110,135,273,"#152b36")
 for y in range(122,370,58):
  s+=rect(x+6,y+43,143,5,GOLD)
  for j in range(7):s+=rect(x+13+j*18,y+(j%3)*5,14,40-(j%3)*5,["#647b78","#ca9a63","#a27061","#d9c49b"][j%4])
s+=path("M325 350L635 350 705 435 255 435Z","#c09969")+rect(270,435,420,58,"#503f34")
s+=rect(410,365,110,55,PAPER)+line(458,366,458,415,"#876e52",2)+circle(615,370,16,GOLD)+circle(615,370,10,INK)
room("archive",s)
s=rect(58,95,510,280,"#35505b")+circle(310,210,104,"#cfab6d")+circle(310,210,83,"#5b4740")+circle(310,210,68,"#b98148")
for x in (200,310,420):s+=path(f"M{x-38} 190Q{x} 150 {x+38} 190L{x+58} 260H{x-58}Z",GOLD)+circle(x,263,8,"#493e36")+line(x,267,x,379,PAPER,5)
s+=rect(535,225,110,128,PAPER)+line(549,250,635,250,INK)+line(549,272,635,272,INK)
room("bellroom",s)
s=rect(30,100,580,300,"#658f94")+rect(40,120,560,270,SEA)+rect(420,130,76,244,PAPER)
for y in range(145,371,24):s+=line(424,y,486,y,INK)
s+=line(410,238,506,238,"#c95a44",8)+path("M40 249Q140 238 240 250T440 246T600 249L600 390H40Z","#3d8b92", 'opacity=".8"')
s+=rect(110,136,100,62,INK)+rect(120,146,80,42,GOLD)
room("gauge",s)
s=rect(90,105,530,280,"#6d5140")
for row in range(5):
 for col in range(6):
  x=100+col*85;y=114+row*52;s+=rect(x,y,78,44,"#947258")+rect(x+29,y+13,20,10,GOLD)
s+=path("M250 340H680L750 445H195Z","#ba9269")+rect(352,354,165,65,PAPER)+line(365,370,505,370,INK)+line(365,390,505,390,INK)+rect(465,391,38,22,"#ac5a47")
room("ledger",s)
s=rect(0,0,960,540,"#e7b786")+circle(700,145,65,"#fff3c7")+path("M0 250L220 170 400 230 585 172 960 280V540H0Z","#7d999a")+water(270,True)
s+=path("M65 430L510 300 640 320 155 500Z","#bba27c")+rect(95,175,215,140,INK)+path("M70 180L205 104 335 180Z","#405862")+window(140,195,95,70)
svg("dawn",s)
# Original illustrated close-ups. All information also in story text.
def chart(name,symbol,color,lines):
 s=rect(0,0,640,360,"#173443")+rect(45,36,550,285,PAPER,'rx="13"')+rect(65,56,510,245,"#f1e5c7")
 for y in (105,150,195,240):s+=line(90,y,550,y,"#c2b58d",2)
 s+=rect(88,72,112,180,color,'rx="9"')+symbol
 for i,n in enumerate(lines):s+=f'<text x="235" y="{110+i*54}" font-size="26" fill="{INK}" font-family="sans-serif">{n}</text>'
 svg(name,s,640,360)
chart("bellchart",path("M110 165Q144 102 178 165L194 205H94Z",GOLD)+circle(144,212,8,INK),"#6f6756",["07:10","WATCH OPENED","Below red line"])
chart("gaugechart",rect(130,96,26,135,INK)+line(103,153,183,153,"#ad5145",8)+rect(111,151,64,80,"#428c91"),"#96b9b5",["07:20","WARNING MARK","Red line crossed"])
chart("ledgerchart",rect(111,101,70,120,PAPER)+rect(122,181,48,27,"#ac5a47"),"#634c42",["07:30","DEPARTURES HELD","Seal applied"])
# Layered paper bird and human character; transparent sprite sheets.
svg("iona-neutral",circle(130,85,51,"#b87c63")+path("M81 83Q58 13 135 21Q210 22 182 91L171 62Q143 46 85 72Z","#28333e")+path("M64 155Q130 113 195 155L225 315H35Z","#426a72")+path("M92 143L130 220 169 143Z","#d6b482")+circle(110,85,4,INK)+circle(151,85,4,INK)+line(120,111,141,110,"#7d4f45",3),260,330)
svg("fold-body",path("M180 24L330 168 251 440 180 520 109 440 30 168Z",PAPER)+path("M180 24L330 168 251 440 180 520Z","#bca57a")+line(180,33,180,505,"#8e795a",5)+path("M30 168L180 310 330 168 180 24Z","#f2dfb4"),360,550)
svg("fold-eyes",circle(52,50,13,INK)+circle(142,50,13,INK)+circle(57,45,4,"#fff9e2")+circle(147,45,4,"#fff9e2")+path("M83 102L99 119 116 102Z","#b58248"),195,150)
svg("fold-wing",path("M170 160L8 30 20 190 160 275Z","#eadcbb")+path("M190 160L352 30 340 190 200 275Z","#bfa67c")+line(20,190,170,160,"#a38b69",3)+line(340,190,190,160,"#927b59",3),360,300)
# Three original, nonmusical ambient textures. No melodic or rhythmic music.
def ambience(name,seed,level,decay):
 rng=random.Random(seed);state=0.;data=bytearray();count=44_100*30
 for i in range(count):
  state=state*decay+(rng.random()*2-1)*(1-decay)
  envelope=min(1,i/4410,(count-i)/4410)
  sample=int(max(-32767,min(32767,state*level*envelope)))
  data.extend(struct.pack("<h",sample))
 with wave.open(str(MEDIA/(name+".wav")),"wb") as w:w.setnchannels(1);w.setsampwidth(2);w.setframerate(44100);w.writeframes(data)
ambience("archive-air",971,2800,.995);ambience("wind",123,6800,.985);ambience("water",466,5200,.96)
# A brief original paper handling effect using shaped, filtered noise.
def paper_effect():
    rng=random.Random(81);state=0.;data=bytearray();rate=22050
    for i in range(rate//2):
        t=i/rate;state=.4*state+.6*(rng.random()*2-1)
        envelope=max(0,1-abs(t-.09)/.09)*.8+max(0,1-abs(t-.27)/.13)*.5
        data.extend(struct.pack("<h",int(state*envelope*7200)))
    with wave.open(str(MEDIA/"paper.wav"),"wb") as w:
        w.setnchannels(1);w.setsampwidth(2);w.setframerate(rate);w.writeframes(data)
paper_effect()
# Existing original silent clip, not external footage.
(MEDIA/"tide.avi").write_bytes((ROOT.parent/"video-fixture.avi").read_bytes())

# Optional authoring-time speech synthesis; the checked-in canonical PCM
# asset is sufficient for normal builds. No Flite runtime is distributed.
if "--voice" in sys.argv:
    with tempfile.TemporaryDirectory() as tmp:
        raw=Path(tmp)/"fold.wav"
        subprocess.run(["flite","-voice","kal16","-t","Fold.","-o",str(raw)],check=True)
        with wave.open(str(raw),"rb") as source:
            params=source.getparams(); data=source.readframes(source.getnframes())
        with wave.open(str(MEDIA/"fold-name.wav"),"wb") as target:
            target.setparams(params); target.writeframes(data)
