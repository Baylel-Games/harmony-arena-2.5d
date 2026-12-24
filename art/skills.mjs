// Resample Harmony Arena montage time, including the entry trims and rate.
// Pixel sheets, flame sockets and release events use one clock.
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs'
import {sample} from './attack.mjs'
import {skillEffects} from './skill_fx.mjs'
const data=JSON.parse(readFileSync(new URL('./skills.json',import.meta.url)))
const {min,max,ceil}=Math
const smooth=x=>{x=max(0,min(1,x));return x*x*(3-2*x)}
const root='assets/skills/'
export function buildSkills(figure, manifest){
  mkdirSync(root+'sheets',{recursive:true})
  const base=manifest.objects[0], tracks={}
  manifest.objects=[]
  function make(name,duration,poses,release=0,cooldown=0,cancel=duration){
    const fps=24,size={w:160,h:160,count:78}
    const n=poses.length
    const frames=poses.map(({bone},i)=>figure(i,name,n,{size,bone,root}))
    manifest.objects.push({...base,...size,id:'scorch-'+name,fps,loop:n/fps,solid:10,
      paints:[{...base.paints[0],frames}]})
    tracks[name]={duration,release,cooldown,cancel,sockets:poses.map(p=>p.sockets)}
    console.log(name,n,'poses')
  }
  function motion(name,slot,montage,trim=0,limit=0){
    const row=data.rows[slot], rate=row?.play_rate??1, m=data.montages[montage??row.montage]
    const start=trim||row?.start_time||0
    const c=m.clips[0], duration=limit||row?.max_duration||(m.duration-start)/rate
    const evt=kind=>m.events.find(e=>e.kind===kind)?.at
    const release=(evt('SwordBombardmentNotify')??evt('SwordLavaWaveNotify')??0)/rate
    const cancel=(evt('SwordCancelWindowNotifyState')??(duration*rate))/rate
    const n=ceil(duration*24)+1
    const poses=Array.from({length:n},(_,i)=>{
      const time=duration*i/(n-1)
      const idx=(c.anim_start_time+(start+time*rate)*c.anim_play_rate)*data.fps
      const a=c.poses[Math.floor(idx)],b=c.poses[Math.ceil(idx)]??a
      const row=a.map((p,j)=>p.map((x,k)=>x+(b[j][k]-x)*(idx%1)))
      // Dash translation is handled by the swept circle, not the pelvis.
      if(slot==='Dash'){
        const [x,y]=row[1]
        for(const p of row.slice(1)){p[0]-=x*.85;p[1]-=y*.85}
      }
      const mix=smooth(time/(limit ? .06:.11))*smooth((duration-time)/(limit ? .09:.18))
      return sample({poses:[row],duration},0,mix)
    })
    make(name,duration,poses,release,row?.cooldown??0,cancel)
  }
  motion('shower','SpecialQ')
  motion('lava','SpecialE')
  // AS_Scorch_InfernoFist, sampled at 24 Hz, same order as combo.json.
  const fist=JSON.parse(readFileSync(new URL('./inferno.json',import.meta.url)))
  const poses=fist.poses.map((_,i)=>{
    const t=i/24
    return sample(fist,i,smooth(t/.11)*smooth((fist.duration-t)/.18))
  })
  make('inferno',fist.duration,poses,41/60,20)
  const d=data.rows.Dash
  for(const [name,side] of [['dash',''],['dash-l','_left'],['dash-r','_right']])
    motion(name,'Dash',d['montage'+side],d['start_time'+side],d.dash_duration)
  motion('jump',null,'AM_Sword_DoubleJump',0,.80)
  for(const [k,row] of Object.entries(data.jet)){
    const poses=Array.from({length:5},(_,i)=>sample({poses:[row],duration:.4},0,i/4))
    make('jet-'+k,.4,poses)
  }
  manifest.objects.push(...skillEffects(root))
  for(const item of manifest.objects) item.indexed=true
  writeFileSync(root+'objects.json',JSON.stringify(manifest,null,2)+'\n')
  writeFileSync(root+'tracks.json',JSON.stringify(tracks,(_,v)=>typeof v==='number'?+v.toFixed(5):v)+'\n')
}
