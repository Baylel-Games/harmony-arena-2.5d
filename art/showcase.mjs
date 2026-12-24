// Cut one 60 Hz preview from the playable field's deterministic input runs.
// Run from the repo root after building field. All images are game captures.
import { execFileSync } from 'node:child_process'
import { mkdirSync, copyFileSync } from 'node:fs'
const root=process.cwd()
mkdirSync('out',{recursive:true})
mkdirSync('preview',{recursive:true})
const segments={
  kumbaba:[[84,211],[247,317],[368,431],[606,817]],
  skills:[[16,74],[126,191],[372,448],[593,687],[743,858]],
  abaraku:[[83,145],[201,325],[553,808]],
  breach:[[12,151]],
  colossus:[[18,146],[208,352],[386,454],[794,919]],
  bekonto:[[10,102],[118,160],[177,300],[309,391],[551,866]],
  starboy:[[10,91],[222,497],[539,599],[724,885]],
}
const run=(bin,args)=>execFileSync(bin,args,{cwd:root,windowsHide:true,stdio:'inherit'})
const movie=name=>'out/review-'+name+'.mkv'
const scenes=Object.keys(segments)
if(!process.argv.includes('--edit-only')){
  const exe=process.argv.slice(2).find(a=>a.toLowerCase().endsWith('.exe'))||'target/release/field.exe'
  for(const name of scenes)run(exe,['--bench','--ui','keys','--scene',name,'--size','802x452','--video',movie(name),'--shot-scale','1'])
  run(exe,['--bench','--ui','keys','--scene','roster','--size','800x450','--frames','3','--shot','out/roster-live.png'])
}
const input=['-v','error','-y','-loop','1','-framerate','60','-t','1.5','-i','out/roster-live.png',...scenes.flatMap(name=>['-i',movie(name)])]
let count=90
const filters=['[0:v]format=gbrp,setsar=1,settb=1/60,setpts=N[v0]']
scenes.forEach((name,i)=>{
  const frames=segments[name].reduce((n,[a,b])=>n+b-a,0)
  const keep=segments[name].map(([a,b])=>'between(n,'+a+','+(b-1)+')').join('+')
  // Only short fades between heroes, never during the action.
  const fadeIn=name==='colossus'?'':',fade=in:s=0:n=6'
  const fadeOut=name==='breach'?'':',fade=out:s='+(frames-7)+':n=7'
  filters.push('['+(i+1)+":v]select='"+keep+"',format=gbrp,setsar=1,settb=1/60,setpts=N"+fadeIn+fadeOut+'[v'+(i+1)+']')
  count+=frames
})
filters.push(Array.from({length:1+scenes.length},(_,i)=>'[v'+i+']').join('')+'concat=n='+(1+scenes.length)+':v=1:a=0,scale=1600:900:flags=neighbor:out_color_matrix=bt709,format=yuv420p[out]')
run('ffmpeg',[...input,'-filter_complex',filters.join(';'),'-map','[out]','-c:v','libx264','-preset','fast','-crf','16','-r','60','-an','-movflags','+faststart','-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','out/gameplay-ready.mp4'])
run('ffmpeg',['-v','error','-xerror','-i','out/gameplay-ready.mp4','-f','null','-'])
copyFileSync('out/gameplay-ready.mp4','preview/Harmony-Arena-6.mp4')
run('ffmpeg',['-v','error','-y','-i','out/roster-live.png','-vf','scale=1600:900:flags=neighbor','-frames:v','1','preview/Kahramanlar.png'])
console.log('Preview',count,'frames',count/60,'seconds')
