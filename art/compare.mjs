// Match the fixed-camera input drills on a pre-change and a current field
// build. Both executables must contain src/bin/field/timing.rs. The editor
// only trims the tails. Each input frame remains one output frame.
import {execFileSync} from 'node:child_process'
import {mkdirSync,writeFileSync,copyFileSync,existsSync} from 'node:fs'
import {join} from 'node:path'

const args=process.argv.slice(2)
const output='out/tempo'
const source=output+'/result'
const work=output+'/edit'
for(const dir of [source,work,'preview'])mkdirSync(dir,{recursive:true})
const run=(bin,args)=>execFileSync(bin,args,{windowsHide:true,stdio:'inherit'})
const font=join(process.env.WINDIR||'C:/Windows','Fonts')
for(const name of ['segoeuib','segoeui','consolab']){
  copyFileSync(join(font,name+'.ttf'),work+'/'+name+'.ttf')
}

const clips=[
  ['fault','Colossus','Fault Line','R','Buz hattının genişliği 120 birimden 270 birime çıktı.',180],
  ['inferno','Scorch','Inferno Fist','R','Yumruk aynı sürede 2,25 kat uzağa gidiyor.',180],
  ['run','Scorch','Koşu ve atılma','D + SHIFT','Koşu hızı saniyede 164 birimden 240 birime çıktı.',180],
  ['lava','Scorch','Lava Wave','E','Lav dalgası %37 daha hızlı ilerliyor.',144],
  ['mirage','Kumbaba','Mirage','E','Kopyanın koşu hızı iki katını geçti.',144],
]
const file=(side,name)=>source+'/'+side+'-'+name+'.mkv'
const capture=(side,exe)=>{
  for (const [name] of clips)run(exe,['--bench','--ui','keys','--scene','measure-'+name,'--size','802x452','--video',file(side,name),'--shot-scale','1'])
}
const old=args.find(a=>a.startsWith('--baseline='))
if(old)capture('old',old.slice('--baseline='.length))
if(!args.includes('--edit-only'))capture('new',args.find(a=>a.toLowerCase().endsWith('.exe')&&!a.startsWith('--'))||'target/release/field.exe')
const edited=[]
let total=0
for(const [scene,hero,name,key,summary,frames] of clips){
  const before=file('old',scene),after=file('new',scene)
  if(!existsSync(before)||!existsSync(after))throw new Error('Missing matching drill for '+scene)
  // Use UTF-8 text files so the captions survive the local shell code page.
  let serial=0
  function text(value,x,y,sz,colour,face='segoeuib'){
    const path=work+'/'+scene+'-'+(serial++)+'.txt'
    writeFileSync(path,value)
    return 'drawtext=fontfile='+work+'/'+face+'.ttf:textfile='+path+':expansion=none:fontsize='+sz+':fontcolor=0x'+colour+':x='+x+':y='+y+'-text_h/2'
  }
  const shade='0x0C121E'
  const box=(x,y,w,h,c)=>'drawbox=x='+x+':y='+y+':w='+w+':h='+h+':c=0x'+c+':t=fill'
  const label=[
    box(0,0,10,100,'8691A6'),box(0,1000,10,100,'54E3BD'),
    box(205,27,2,46,'3A475A'),box(205,1027,2,46,'3A475A'),
    text('ÖNCE',44,48,40,'C0CBDB'),text('ŞİMDİ',44,1048,40,'61EBCA'),
    text(hero+'   /   '+name,249,48,45,'F3F4F7'),
    text(summary,249,1048,39,'F0F5F7','segoeui'),
    text('1×     60 FPS',1307,1049,31,'90A1BA','consolab'),
    box(1325,21,229,58,'202C3F'),text(key,'1440-text_w/2',49,33,'FFD28F','consolab')
  ]
  const step=i=>'['+i+':v]trim=end_frame='+frames+',settb=1/60,setpts=N,setsar=1,scale=1600:900:flags=neighbor:out_color_matrix=bt709,format=yuv420p,pad=1600:1000:0:100:'+shade+'[panel'+i+']'
  const graph=[step(0),step(1),'[panel0][panel1]vstack=shortest=1,'+label.join(',')+'[out]']
  const chapter=work+'/compare-'+scene+'.mp4'
  run('ffmpeg',['-hide_banner','-v','error','-y','-i',before,'-i',after,
    '-filter_complex',graph.join(';'),'-map','[out]','-c:v','libx264','-preset','fast','-crf','16',
    '-r','60','-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-an',chapter])
  total+=frames
  edited.push("file 'compare-"+scene+".mp4'")
}
const list=work+'/compare.txt'
writeFileSync(list,edited.join('\n')+'\n')
run('ffmpeg',['-v','error','-y','-f','concat','-safe','0','-i',list,'-c','copy','-movflags','+faststart',work+'/comparison.mp4'])
const log=execFileSync('ffmpeg',['-v','error','-xerror','-nostats','-progress','pipe:1',
  '-i',work+'/comparison.mp4','-map','0:v:0','-f','null','-'],{windowsHide:true,encoding:'utf8'})
const actual=Number([...log.matchAll(/^frame=(\d+)\s*$/gm)].at(-1)?.[1])
if(actual!==total)throw new Error('Expected '+total+' frames, decoded '+actual)
copyFileSync(work+'/comparison.mp4','preview/Once-Sonra.mp4')
console.log('Verified comparison',actual,'frames at 60 fps')
