// Run from the repository root with node art/varek/bake.mjs.
// Uses the same humanoid IK, mesh lighting and indexed 3D slice format
// as the rest of AFOR. No preview renders are used to rebuild the pack.
import fs from 'node:fs'
import path from 'node:path'
import {sculpt,swatch,dz} from '../volume.mjs'
import {raster,seal,colorTable} from '../surface.mjs'
import {add,mag,sub} from '../rig/math.mjs'
import {costume,boots} from './costume.mjs'
import {footwork} from './footwork.mjs'
import {palette} from './shape.mjs'
import {pose} from './motion.mjs'
import {lightWeapon} from './gait.mjs'
import {flail} from './chain.mjs'
import {vow} from './judgment-pose.mjs'
import hang from './judgment-chain.cjs'
import {move as pitch} from './water-pose.mjs'
import flight from './water-flight.cjs'
import cut from './water-chain.cjs'
import {move,rotate,local,spike} from './stake-pose.mjs'
import {drape} from './stake-chain.mjs'
import {tether} from './tether.mjs'
import {vault} from './vault.mjs'
import {bellPose,bellChain} from './bell.mjs'
import {transitions,duration,motion,recover,check,checkLinks} from './recovery.mjs'
import {equipment} from './gear.mjs'
import {varekEffects} from '../varek_fx.mjs'

const {round,min,max,abs,floor}=Math
const preview=process.argv.includes('--preview')
const root=path.resolve(preview?'out/Varek-II/build/stake/pack-check':'assets/varek')
const out=path.join(root,'sheets')
fs.mkdirSync(out,{recursive:true})
const {refs,background}=JSON.parse(fs.readFileSync('assets/meadow/objects.json'))
const objects=[],tracks={},gear={},chains={},layers=[]
const nearest=colorTable(swatch(palette))
const short=v=>v.map(t=>round(t*1000)/1000)
const clips=[
  // name, half-size-independent stack bounds, samples, dense time ranges
  ['idle',60,50,60,60],['walk',62,78,64,32],['run',62,78,64,32],
  ['jump',62,78,64,33],['land',62,78,64,13],
  ['knock',92,100,64,31],['getup',92,100,64,23],
  ['swing',110,140,67,253,[[16,28],[39,53],[62,96]]],
  ...transitions.map(id=>[id,118,144,72,duration(id)*2+1,[[0,duration(id)]]]),
  ['judgment',120,146,78,193,[[16,34]]],
  ['water-cut',120,154,78,241,[[11,28],[30,55]]],
  ['water-toss',120,154,78,241,[[11,28],[30,55]]],
  ['stake',102,142,64,101,[[12,29]]],
  ['flip',102,122,64,177,[[12,73]]],
  ['snare',102,162,68,109,[[2,24],[26,38]]],
  ['snare-miss',102,162,68,41,[[0,10]]],
  ['pursuit',112,148,62,53,[[0,23]]],
  ['vault',116,154,78,53,[[0,26]]],
  ['doom',120,160,78,121,[[4,14],[16,47],[49,56]]]
]
function rig(key,f,u) {
  switch(key){
  case 'doom':return bellPose(f)
  case 'vault':return vault(f)
  case 'snare':case 'pursuit':return tether(key,f)
  case 'snare-miss':return tether(key,f+14)
  case 'swing':return pose(f)
  case 'idle':return pose(f,true)
  case 'judgment':return vow(f)
  case 'water-cut':return pitch(f,true)
  case 'water-toss':return check(f)
  case 'flip':case 'stake':return move(f,key==='flip')
  default:return transitions.includes(key)?motion(key,f):lightWeapon(key,u)
  }
}
function links(key,frames){
 const rest=chains.idle?.[0]
 if(key==='idle'||key==='swing')return frames.map(row=>flail(row,key==='idle'))
 if(key==='doom')return frames.map(bellChain)
 if(key==='judgment')return hang(frames,rest)
 if(key==='water-cut')return cut(frames,rest,flight.cast(frames[44]).impact)
 if(key==='water-toss')return checkLinks(frames,chains['water-cut'],hang(frames,rest))
 if(transitions.includes(key))return recover(key,frames,rest,chains.swing)
 return drape(frames,rest,key)
}
function keep(key,i,n,dense) {
 if(key==='idle')return i%2===0
 if(!dense)return true
 if(i%2!==0)return false
 return !i||i===n-1||i%4===0||dense.some(([a,b])=>2*a<=i&&i<=2*b)
}
function draw(key,w,h,count,n,dense){
 const gait=key.startsWith('step-'), lower=gait||key==='air-legs'
 const separate=key==='swing'||transitions.includes(key)||key.startsWith('water-')
 const id='varek-'+key, cyclic=gait||['idle','run','walk'].includes(key)
 const stake=key==='stake'||key==='flip'
 const size={w,h,count},col=new Uint32Array(w*h*count)
 const vox={size,col,score:new Float32Array(col.length)}
 const unit=sculpt(w,h,count,vox)
 const marks=[],sheets=[],keys=[],frames=[],torso=[]
 for(let i=0;i<n;i++){
   const f=key==='idle'?i*2:dense?i/2:i,u=i/(cyclic?n:n-1)
   const p=gait?footwork(+key.slice(5),u):rig(lower?'jump':key,f,u)
   const m=lower?boots(p):costume(p),rot=stake?rotate(p):v=>v
   const low=m.points.reduce((lo,v)=>min(lo,rot(v)[2]),Infinity)
   const lift=p.ground==='ground'?.25-low:p.ground==='run'?max(.15,min(2.6,.15-low)):
     p.roll>0&&p.roll<6.28?max(.15,.16-low):.15
   const map=v=>{const [x,y,z]=rot(v);return [x,y,max(.01,z+lift)]}
   const foot=p.limbs.map(l=>short((stake||!dense)?map(l.shoe.p):l.shoe.p))
   const row={marks:m.marks.map(v=>short(map(v))),foot,f}
   if(stake){
     const hit=key==='flip',off=local(f,hit)
     row.offset=off
     row.blade=spike(f,add(row.marks[1],off),hit,f>22&&hit?frames[44].blade.pos:null)
   }
   frames.push(row)
   if(!keep(key,i,n,dense))continue
   const file='sheets/'+id+'-'+i+'.png'
   keys.push(i);marks.push(row.marks);sheets.push(file)
   const save=(part,target)=>{
     const pts=part.points.map(map)
     for(const [x,y,z] of pts)if(abs(x)>=w/2||abs(y)>=h/2||round(z/dz)>=count)
       throw Error('Volume overflow '+[key,i,x,y,z])
     vox.score.fill(0);col.fill(0)
     raster(vox,[part,pts],size,nearest);seal(vox)
     for(const [v,c] of part.features){
       const [x,y,z]=map(v)
       col[(round(z/dz)*h+floor(y)+h/2)*w+floor(x)+w/2]=c
     }
     unit.png(path.join(root,target))
   }
   save(m,file)
   if(separate){
     const top='sheets/'+id+'-upper-'+i+'.png'
     save(costume(p,false),top)
     torso.push(top)
   }
 }
 const layer=(name,files)=>{
   tracks[name]={marks,cyclic}
   return {id:name,w,h,count,indexed:true,paletteBank:14,view:256,pos:[128,180],shadowSlice:1,
     lightScale:1,loop:keys.length/24,fps:24,rate:120,solid:10,parts:[],paints:[{emissive:[],blink:[],frames:files,parts:[]}]}
 }
 if(separate)layers.push(layer(id+'-upper',torso))
 if(lower){layers.push(layer(id,sheets));return}
 const chain=chains[key]=links(key,frames)
 const parts=frames.map((row,i)=>{
    const b=row.blade
    // First 23 points are the ends of the 22 links, followed by the
    // free hand, blade angles and scale, toe and blade tip in local space.
    const sockets=[...chain[i],row.marks[1],b?[b.az,b.e,b.size]:[0,0,0],row.marks[3],
      b?sub(b.tip,row.offset):[0,0,0]].map(short)
    if(sockets.length!==27||!sockets.flat().every(Number.isFinite))throw Error('Non-finite socket '+key+' '+i)
    if(mag(sub(row.marks[6],sockets[0]))>.03)throw Error('Broken grip '+key+' '+i)
    return sockets
 })
 gear[id]={keys,parts}
 objects.push(layer(id,sheets))
 console.log(id,keys.length,'poses,',parts.length,'gear samples')
}
for(const clip of clips)draw(...clip)
for(const direction of [0,1,2,-1])draw('step-'+direction,64,80,40,20)
draw('air-legs',74,96,44,25)
objects.push(...layers)
for(const o of equipment(out+path.sep)){
  o.id='fx-'+o.id
  o.indexed=true;o.paletteBank=14
  o.paints[0].frames=o.paints[0].frames.map(it=>{
    // Keep a single namespace for generated accessory sheets.
    fs.renameSync(path.join(out,it),path.join(out,'fx-'+it))
    return 'sheets/fx-'+it
  })
  objects.push(o)
}
objects.push(...varekEffects(root).map(o=>({...o,indexed:true,paletteBank:14})))
for(const [file,data] of Object.entries({tracks,gear,objects:{refs,background,objects}}))
 fs.writeFileSync(path.join(root,file+'.json'),JSON.stringify(data))
