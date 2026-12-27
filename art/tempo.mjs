// One complete 60 Hz simulation. Keep the 500 consecutive frames for each
// fighter and add lossless chapter markers at the actual hero changes.
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdirSync,writeFileSync} from 'node:fs'

const args=process.argv.slice(2)
const exe=args.find(a=>a.toLowerCase().endsWith('.exe'))||'target/release/field.exe'
const work='out/tempo/result'
mkdirSync(work,{recursive:true})
mkdirSync('preview',{recursive:true})
const run=(bin,args)=>execFileSync(bin,args,{windowsHide:true,stdio:'inherit'})
const movie=work+'/flow.mkv'
const scenes=['Colossus','Scorch','Kumbaba','Abaraku','Bekonto','Star Boy','Elder','Saya','Varek','Master Ghoul']
const duration=500
const frames=scenes.length*duration
if(!args.includes('--edit-only')){
  run(exe,['--bench','--scene','flow','--size','802x452','--ui','keys','--frames',String(frames),'--video',movie,'--shot-scale','1'])
}

const metadata=work+'/chapters.txt'
const output=work+'/tempo.mp4'
const lines=[';FFMETADATA1','title=Harmony Arena · Susuki']
for(const [i,name] of scenes.entries()){
  lines.push('[CHAPTER]','TIMEBASE=1/60','START='+i*duration,'END='+(i+1)*duration,'title='+name)
}
writeFileSync(metadata,lines.join('\n')+'\n')
run('ffmpeg',['-hide_banner','-v','error','-y','-i',movie,'-f','ffmetadata','-i',metadata,'-map','0:v',
  '-map_metadata','1','-map_chapters','1','-vf','scale=1600:900:flags=neighbor:out_color_matrix=bt709,format=yuv420p',
  '-c:v','libx264','-preset','medium','-crf','17','-an','-movflags','+faststart',
  '-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-r','60',output])
function publish(file,destination){
  const log=execFileSync('ffmpeg',['-v','error','-xerror','-nostats','-progress','pipe:1','-i',file,
    '-map','0:v:0','-f','null','-'],{windowsHide:true,encoding:'utf8'})
  const actual=Number([...log.matchAll(/^frame=(\d+)\s*$/gm)].at(-1)?.[1])
  if(actual!==frames)throw new Error('Expected '+frames+' frames, decoded '+actual)
  copyFileSync(file,destination)
  console.log('Verified',destination,actual,'frames at 60 fps,',actual/60,'seconds,',scenes.length,'heroes')
}
publish(output,'preview/Harmony-Arena-Tempo.mp4')
if(args.includes('--mobile')){
  // Encode the native pixel grid directly, preserving all frames and chapters.
  const stream=work+'/tempo-mobile.mp4'
  const options=['-v','error','-y','-i',movie,'-f','ffmetadata','-i',metadata,'-map','0:v:0',
    '-map_metadata','1','-map_chapters','1','-vf','scale=800:450:flags=neighbor:out_color_matrix=bt709,setsar=1,format=yuv420p',
    '-c:v','libx264','-preset','slow','-b:v','2350k','-maxrate','5500k','-bufsize','9500k',
    '-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-r','60','-an',
    '-passlogfile',work+'/mobile-rate']
  run('ffmpeg',[...options,'-pass','1','-f','null','-'])
  run('ffmpeg',[...options,'-pass','2','-movflags','+faststart',stream])
  publish(stream,'preview/Harmony-Arena-Tempo-Mobil.mp4')
}
const samples=[245,651,1327,1946,2357,2987,3202,3838,4238]
if(samples.length!==scenes.length || samples.some((n,i)=>Math.floor(n/duration)!==i))throw Error('Expected one sample per hero')
const select=samples.map(n=>'eq(n,'+n+')').join('+')
run('ffmpeg',['-v','error','-y','-i',movie,'-vf',"select='"+select+"',tile=3x3:padding=4:color=0x0C121E",'-frames:v','1','preview/Sahada-Tempo.png'])
