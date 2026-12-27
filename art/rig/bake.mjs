import {sculpt,dz,swatch} from '../volume.mjs'
import {colorTable,raster,seal} from '../surface.mjs'
import {dress} from './costume.mjs'
const {abs,min,max,ceil,round,floor}=Math
// Use the original bronze, skin, steel, indigo and warm ivory ramps, plus
// extra samples for deep silk and sea green. Leave space in each actor's
// palette bank for unmodified projectiles, crests and luminous details.
const nearest=colorTable(swatch(
  '090b19 111628 161b2d 22213a 2c2d45 3c3a54 5b5e74 717984 a6afbc b4cbd8 c8dae2 e3edf1 fff9e7 ffffff '+
  '130f1d 201824 26212a 312831 433741 675453 80746a 968a7e 97918e b4aba8 c8c7c3 dedbd5 e8e4de 182030 252938 33394b 3f4457 555972 666879 787987 908d9f a198a8 b6b1c1 e0d5da 142040 1e2c47 2e4361 486180 596c84 8695a3 '+
  '180f19 23131e 35181b 401b20 522126 66332b 79372b 914634 a95b3d bf6942 dc8550 f8a568 fdc497 fedaaf fff1ca '+
  '2a161a 452628 5b3632 734947 815447 99675a b97e65 db9073 dda48f fdc6a5 ffdfc3 fff1d9 fffff2 36160f 692614 8d2912 b83a0e e65610 ff7618 ff9036 ffc257 ffea7a '+
  '271918 33231e 47342d 533e35 6b5144 826657 987566 b99a7c c1a891 d3bcac ecd6bd fae6d3 fff6ed '+
  '402315 643621 784a23 915020 99581e ae6a28 c48135 dc9242 f4ab4e fbc56e ffdd94 ffe8b4 fff3d4 '+
  '230e1d 37131f 481523 571722 641827 781b27 8a1726 a41e2b b8262b ca2f31 e23a31 ef4c38 f7744b ff9961 ffc77b ffe2b2 '+
  '091326 0a213c 102e55 133c72 16468c 205aa2 2778cc 498ee6 6cacf8 96c9ff c6e5ff d9f9ff '+
  '102337 1f364b 27485f 385b70 4e778b 6994a9 77b2be a2cfdc c9fbff 0d2430 11313e 153f42 1c5555 236461 287879 348d85 40a292 61bab1 7dd2bf b3e0ce e2f0d8'))
const root='assets/roster/'
export function build(hero,key,n,pose,{proof,stamp,objects,tracks,seconds=n/24}){
  const loop=['idle','run','walk'].includes(key)
  const id=hero+'-'+key,marks=[],frames=[]
  let w=0,h=0,count=0
  const indices=proof?[0,.17,.33,.49,.65,.82,1]:Array.from({length:n},(_,i)=>i/(loop?n:n-1))
  const rows=indices.map(u=>{
    const row=pose(hero,key,u),m=dress(hero,row)
    const zMin=m.points.reduce((low,p)=>min(low,p[2]),Infinity)
    const lift=row.ground==='ground'?.25-zMin:
      row.ground==='run'?max(.15,min(2.6,.15-zMin)):.15
    // The animation may leave the floor (running flight, a hop or a
    // tucked leg). Only remove authored root motion for ground reactions.
    const move=p=>[p[0],p[1],max(-.12,p[2]+lift)]
    m.points=m.points.map(move)
    m.features=m.features.map(([p,c])=>[move(p),c])
    m.marks=m.marks.map(v=>move(v).map(x=>round(100*x)/100))
    marks.push(m.marks)
    for(const [x,y,z] of m.points){
      w=max(w,abs(x));h=max(h,abs(y));count=max(count,z/dz)
    }
    return m
  })
  w=2*ceil(w+1);h=2*ceil(h+1);count=ceil(count)+1
  const size={w,h,count}
  if(!w||!h||!count||w*h*count>4500000)throw Error('Invalid volume '+id+' '+JSON.stringify(size))
  const col=new Uint32Array(w*h*count),score=new Float32Array(col.length)
  const vox={size,col,score},sprite=sculpt(w,h,count,vox)
  for(const [i,row] of rows.entries()){
    score.fill(0);col.fill(0)
    raster(vox,[row,row.points],size,nearest)
    seal(vox)
    for(const [[x,y,z],c] of row.features){
      const ix=(round(z/dz)*h+floor(y)+h/2)*w+floor(x)+w/2
      if(ix>=0&&ix<col.length)col[ix]=c
    }
    if(proof){
      const points=[]
      for(let j=0;j<col.length;j++)if(col[j])
        points.push([j%w-w/2,floor(j/w)%h-h/2,floor(j/(w*h)),col[j]])
      stamp({points},i,key)
      continue
    }
    const path='sheets/'+id+'-'+i+'.png'
    sprite.png(root+path)
    frames.push(path)
  }
  console.log(id,n,w,h,count)
  if(proof)return
  tracks[id]={duration:seconds,marks,...(loop?{cyclic:true}:{})}
  objects.push({id,...size,indexed:true,paletteBank:hero==='saya'?15:14,
    view:256,pos:[128,180],shadowSlice:1,lightScale:1,loop:n/24,fps:24,rate:120,solid:10,parts:[],
    paints:[{emissive:hero==='saya'?[]:[[83,255,241]],blink:[],frames,parts:[]}]})
}
