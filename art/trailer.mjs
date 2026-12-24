// From the project root after cargo build --release --locked --bin field.
// Susuki draws the gameplay, camera cuts, titles and particles. It also
// prints the stereo sequence score at the same fixed 60 Hz. FFmpeg only
// packages the capture, with chapters in the full-size copy.
import {execFileSync} from "node:child_process";
import {copyFileSync,mkdirSync,statSync,writeFileSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {strict as assert} from "node:assert";

const args=process.argv.slice(2);
const exe=args.find(x=>x.toLowerCase().endsWith(".exe"))??"target/release/field.exe";
const vertical=args.includes("--vertical");
const snare=args.includes("--snare");
assert.ok(!snare || !vertical,"The net close-up is a landscape capture.");
const seconds=snare?5:40, frames=seconds*60;
const directory="out/online/result";
mkdirSync(directory,{recursive:true});
mkdirSync("preview",{recursive:true});
const run=(bin,args)=>execFileSync(bin,args,{windowsHide:true,stdio:"inherit"});
const media=extension=>join(directory,(snare?"bekonto.":vertical?"trailer-vertical.":"trailer.")+extension);
const ff=(args)=>run("ffmpeg",["-nostdin","-hide_banner","-v","error","-y",...args]);
const video=media("mkv"), audio=media("wav"), chapters=media("ffmeta");
if(!args.includes("--encode-only")){
  run(exe,["--bench","--scene",snare?"snare":"trailer",...(snare?["--tilt","27"]:[]),"--size",vertical?"542x962":"962x542","--frames",String(frames),"--shot-scale","1","--video",video,"--wav",audio]);
}
const chapterList=snare?[[0,"Bekonto"]]:[[0,"Harmony Arena"],[2,"Scorch"],[7,"Colossus"],[12,"Kumbaba"],[17,"Bekonto"],
                   [22,"Abar'aku"],[27,"Star Boy"],[32,"Duel"],[37,"Harmony Arena"]];
const lines=[";FFMETADATA1","title=Harmony Arena","artist=Baylel Games"];
for (const [i,[start,title]] of chapterList.entries()){
  lines.push("[CHAPTER]","TIMEBASE=1/60","START="+(start*60),"END="+((chapterList[i+1]?.[0]??seconds)*60),"title="+title);
}
writeFileSync(chapters,lines.join("\n")+"\n");
const wave=readFileSync(audio);
assert.equal(wave.toString("ascii",0,4),"RIFF");
const fmt=wave.indexOf("fmt ")+8;
assert.equal(wave.readUInt16LE(fmt+2),2);
assert.equal(wave.readUInt32LE(fmt+4),44100);
assert.equal(wave.readUInt16LE(fmt+14),16);
assert.equal(wave.readUInt32LE(wave.indexOf("data")+4),seconds*44100*4);
for (const mobile of snare?[false]:vertical?[true]:[false,true]){
  const target=media(mobile?"mobile.mp4":"1080.mp4");
  const width=vertical?540:mobile?960:1920,height=vertical?960:mobile?540:1080;
  const filter="scale="+width+":"+height+":flags=neighbor:out_color_matrix=bt709,format=yuv420p";
  const picture=["-vf",filter,"-c:v","libx264","-pix_fmt","yuv420p","-preset","medium","-threads","10",
                 "-colorspace","bt709","-color_primaries","bt709","-color_trc","bt709","-g","120","-r","60"];
  const pass=["-b:v","2620k","-passlogfile",media("pass")];
  if(mobile){
    ff(["-i",video,"-map","0:v:0",...picture,...pass,"-pass","1","-an","-f","null","-"]);
  }
  ff(["-i",video,"-i",audio,"-f","ffmetadata","-i",chapters,"-map","0:v:0","-map","1:a:0","-map_metadata","2",
      "-map_chapters",mobile?"-1":"2",...picture,...(mobile?[...pass,"-pass","2"]:["-crf","15"]),
      "-c:a","aac","-b:a",mobile?"144k":"256k","-movflags","+faststart",target]);
  // Use the same FFmpeg as Susuki. A separate ffprobe is not needed.
  const metrics=execFileSync("ffmpeg",["-nostdin","-v","error","-nostats","-xerror","-i",target,"-map","0:v:0","-map","0:a:0","-progress","pipe:1","-f","null","-"],{encoding:"utf8",windowsHide:true});
  const finalValue=key=>Number(metrics.split(/\r?\n/).filter(s=>s.startsWith(key+"=")).at(-1).split("=")[1]);
  assert.equal(finalValue("frame"),frames);
  assert.ok(Math.abs(finalValue("out_time_us")-seconds*1_000_000)<55_000);
  if(mobile) assert.ok(statSync(target).size<16_000_000);
  const dest=snare?"preview/Harmony-Arena-Bekonto.mp4":"preview/Harmony-Arena-Tanitim"+(vertical?"-Dikey":mobile?"-Mobil":"")+".mp4";
  copyFileSync(target,dest);
  console.log(dest,statSync(dest).size+" bytes",width+"x"+height,"60 fps, "+frames+" frames, stereo");
}
