"""Generate a small original silent MJPEG AVI of a rising tide marker."""
import argparse
import pathlib
import subprocess

def create(output):
    width,height,rate=160,90,12
    output.parent.mkdir(parents=True,exist_ok=True)
    frames=bytearray()
    for frame in range(24):
        level=72-frame*2
        for y in range(height):
            for x in range(width):
                color=(20,42,56) if y<level else (39,107,119)
                if 104<=x<=122 and 9<=y<=79: color=(219,199,151) if y%12<3 else (55,70,66)
                if 99<=x<=128 and abs(y-level)<2: color=(247,197,104)
                if y>=level and (x+frame*3)%40<10 and (y-level)%9==0:color=(82,156,158)
                frames.extend(color)
    subprocess.run(["ffmpeg","-hide_banner","-loglevel","error","-y","-f","rawvideo",
                    "-pixel_format","rgb24","-video_size",f"{width}x{height}","-framerate",str(rate),
                    "-i","-","-an","-c:v","mjpeg","-q:v","4","-threads","1",str(output)],
                   input=frames,check=True)
if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("output",type=pathlib.Path)
    create(parser.parse_args().output)
