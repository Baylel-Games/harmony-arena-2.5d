// Build the field's single UI sheet. Requires ffmpeg on PATH and sharp for PNG.
//   node art/crest.mjs <path to HarmonyArena>
import {execFileSync} from "node:child_process";
import {createRequire} from "node:module";
import fs from "node:fs";
import path from "node:path";
if (!process.argv[2]) throw Error("Provide the path to the Unreal project");
const source=path.resolve(process.argv[2],"Content/UI/Portraits");
const heroes=["Kumbaba","Scorch","Abaraku","Colossus","Bekonto","RadiantStarcaster","Elder"];
const local=["saya","varek","ghoul","nikas"];
const width=(heroes.length+local.length)*144,height=168+64+40;
const atlas=Buffer.alloc(width*height*4);
function stamp(x,y,w,h,px){
  if(px.length!==4*w*h)throw Error("Unexpected UI tile size");
  for(let j=0;j<h;j++) px.copy(atlas,4*((j+y)*width+x),4*j*w,4*(j+1)*w);
}
function copy(x,y,w,h,src,filter){
  const file=path.isAbsolute(src)?src:path.join(source,src+".png");
  stamp(x,y,w,h,execFileSync("ffmpeg",["-v","error","-i",file,"-filter_threads","1","-vf",filter+",scale="+w+":"+h+":flags=area","-pix_fmt","rgba","-frames:v","1","-f","rawvideo","-"]));
}
for (const [i,h] of heroes.entries()){
  const x=i*144;
  copy(x,0,144,168,h+"_Card",i===5?"crop=346:404:113:7":"crop=342:400:129:0");
  copy(x,168,128,64,h+"_Ivory","crop=iw:ih*2/3:0:0");
  if(i===0) copy(40,232,32,32,h+"_Ivory","crop=iw/4:ih/3:0:ih*2/3");
  copy(x,232,40,40,h+"_Face",i===5?"crop=iw*0.68:ih*0.68:iw*0.16:ih*0.22":"null");
}
const sharp=createRequire(import.meta.url)("sharp");
// Authored portrait, badge and input cells. Unsupported inputs are transparent.
for(const [i,name] of local.entries())
  stamp((heroes.length+i)*144,0,144,272,await sharp("art/"+name+"_ui.png").ensureAlpha().raw().toBuffer());
fs.mkdirSync("assets/crest",{recursive:true});
fs.writeFileSync("assets/crest/arena.rgba",atlas);
console.log("UI sheet",width,height,atlas.length);
