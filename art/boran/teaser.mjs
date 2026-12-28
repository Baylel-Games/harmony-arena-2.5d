// From the repo root, after cargo build --release --bin field:
// node art/boran/teaser.mjs "path/to/L-Side & GQ - Zaga Dan (Official Video).mp3"
// Pass --finish after the filename to remix the existing lossless capture.
import {execFileSync} from 'node:child_process'
import {mkdirSync,writeFileSync} from 'node:fs'
import {resolve} from 'node:path'

const [, , source, mode] = process.argv
if(!source) throw Error('Pass the local soundtrack as the first argument')
const out='out/boran/'
mkdirSync(out,{recursive:true})
const run=(bin,args)=>execFileSync(bin,args,{stdio:'inherit',windowsHide:true,
  env:{...process.env,Path:resolve('out')+';'+process.env.Path}})
const render=(name,...args)=>run(process.execPath,['art/boran/'+name+'.mjs',...args])
const ff=(...args)=>run('out/ffmpeg.exe',['-hide_banner','-y','-v','error','-nostdin',...args])
const shot=out+'teaser'
if(mode!=='--finish') {
  render('leap')
  // Susuki crops the one-pixel guard around the film to 960 x 540.
  run('target/release/field.exe',['--bench','--scene','boran-teaser','--size','962x542',
      '--frames','1800','--wav',shot+'.wav','--video',shot+'.mkv'])
}
render('cut',source)
render('title')
const cues=[]
function mark(frame,cue,gain=1,pan=0){ cues.push({frame:Math.round(frame),cue,gain,pan}) }
mark(2,'growl',.84)
mark(11,'crackle',.72,-.21)
mark(42,'chain',1.22,.19)
mark(70,'scrape',.76)
mark(164,'swoosh',.42,.24)
mark(207,'swoosh',.69,-.32)
for (const [a,b,steps] of [[84,251,4],[558,670,3],[879,1046,5],[1228,1380,5]]) {
  const period=(b-a)/steps
  for(let i=0;i<steps;i++){
    const f=a+i*period
    mark(f,'step',.97,-.12)
    mark(f+period*.45,'step',.52,.11)
    if(i%2===0) mark(f+period*.59,'chain',.48,.15)
  }
  mark(b,'scrape',.93)
}
for (const [start,hit] of [[286,377],[1081,1172],[1415,1507]]) {
  mark(start-7,'chain',.84)
  mark(start,'takeoff',1.2)
  mark(start+17,'swoosh',.62,-.25)
  if(hit>1000)mark(start+40,'crackle',1.04,.32)
  mark(hit-15,'swoosh',1.12,.12)
  mark(hit,'slam',hit===1507?1.39:1.16)
  mark(hit+3,'thunder',hit===377?.61:.91,-.12)
}
for(let i=0;i<4;i++) mark(435+i*31.25,'step',.8,i%2?.13:-.13)
mark(480,'chain',.64,-.25)
mark(515,'growl',.56)
mark(627,'swoosh',.79,.32)
mark(698,'growl',1.08)
mark(733,'crackle',.79,-.3)
mark(754,'thunder',.86)
mark(806,'growl',.96)
mark(880,'crackle',.8,.24)
mark(958,'swoosh',.79,-.44)
mark(1297,'swoosh',.88,.34)
mark(1462,'swoosh',.83)
mark(1591,'thunder',.47,.16)
mark(1591,'chain',.78)
mark(1654,'crackle',.53,.39)
writeFileSync(out+'cues.json',JSON.stringify(cues.sort((a,b)=>a.frame-b.frame),null,2))
render('foley',out+'cues.json',out+'foley.wav')
ff('-i',out+'track.wav','-i',out+'foley.wav','-i',shot+'.wav',
  '-filter_complex',[
    '[0:a]volume=0.85[music]',
    '[1:a]volume=0.54,afade=t=out:st=28.7:d=1.27[fx]',
    '[2:a]aresample=48000,volume=0.58[game]',
    '[music][fx][game]amix=inputs=3:duration=first:normalize=0,alimiter=limit=0.89:attack=4:release=70:level=false:latency=true[a]'
  ].join(';'),'-map','[a]','-c:a','pcm_s24le',out+'mix.wav')
ff('-i',shot+'.mkv','-framerate','60','-loop','1','-t','3.5','-i',out+'title.png','-i',out+'mix.wav',
  '-filter_complex',[
    '[0:v]settb=1/60,setpts=N,scale=1920:1080:flags=neighbor,setsar=1,format=gbrp[film]',
    '[1:v]format=rgba,fade=t=in:s=0:n=9:alpha=1,settb=1/60,setpts=N+1591[title]',
    "[film][title]overlay=x='-72*pow(1-clip((t-26.516667)/0.31,0,1),3)':y=0:format=rgb:eof_action=pass,"+
    'fade=t=out:s=1770:n=29,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p[v]'
  ].join(';'),'-map','[v]','-map','2:a','-t','30','-r','60',
  '-c:v','libx264','-preset','fast','-crf','16','-profile:v','high',
  '-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709',
  '-c:a','aac','-b:a','256k','-ar','48000','-movflags','+faststart',
  '-metadata','title=AFOR | Boran - Fırtına Hükümdarı',out+'Boran-Tanitim.mp4')
