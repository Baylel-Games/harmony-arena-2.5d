// Run from the repository root with node art/boran/bake.mjs.
// Use the same lighting, rasterization, subpixel seam repair and Susuki
// stack format as Varek. Only the baked 3D poses ship with the game.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {sculpt,swatch,dz} from '../volume.mjs'
import {raster,seal,colorTable} from '../surface.mjs'
import {pose,clips,transformations,entries,entryPose,stances} from './motion.mjs'
import {plasma} from './storm.mjs'
import {body} from './body.mjs'
import {chains,simulate} from './chain.mjs'
import {fists} from './fists.mjs'
import {clap} from './clap.mjs'
import {primal} from './primal.mjs'
import {cry} from './cry.mjs'
import {grab} from './grab.mjs'
import {rampage} from './rampage.mjs'
import {brace} from './brace.mjs'

const palette=swatch([
  '090918 111022 16172a 1c1d32 23243c 2c2d49 343758 3d4266 4c5076 5a6386 767ca1',
  '131426 1c2035 242940 2c324c 353f5c 434e6c 51597e 696d92 7e83a6 949abe',
  '454962 626887 747b96 868ea9 969ebb acb1d0 b9c1de c6ccea d6daf2 e4ebff f7f7ff',
  '21111a 2a1823 39232b 402b32 4d333a 573a40 65444a 734d50 855b58 90645c ae7f68 c09176',
  '1f131d 2d1f2c 3c2833 4a303e 5d3d4c 72515e 895b6c 946573 a67781 b9828e',
  '382023 4e3026 664326 855026 a26532 be8137 d49743 eca342 f9b446 ffc562 ffd477 ffe69d fff1c5',
  '231c46 36265e 483384 5935a0 6038c6 7544e4 8451ef 9257ff a67aff b291ff ccadff ddcaff f4e7ff'
].join(' '))
const nearest=colorTable(palette)
const lightning=colorTable([...palette,...swatch('0c0921 120e31 171337 21184c 2b2462 362f7c 443993 5547b2 6855cb 8671e1 9986ed 9c9bfe b1aeff c5caff d3ddff e2eeff f3faff edffff')])
export const dims={idle:[104,72,65],walk:[108,96,65],run:[116,110,56],drop:[110,100,65],
  settle:[110,100,65],brake:[116,110,65],bound:[116,110,65],rise:[116,110,65]}
export const stormDims={idle:[132,106,82],walk:[136,112,82],run:[120,120,72],drop:[132,120,84],
  settle:[136,112,82],brake:[132,120,84],bound:[136,120,84],rise:[136,120,84],
  awaken:[150,144,90],release:[132,110,84],gather:[108,86,66],relax:[136,110,82]}
export function motion(storm=false,normal=null){
  const data={}
  for(const [name,{n,fps,from,to}] of Object.entries(clips)){
    if(from){
      const poses=[],links=[]
      for(let j=0;j<4;j++){
        const segment=Array.from({length:n},(_,i)=>pose(name,i/(n-1),j/4,storm))
        const src=data[from].links,dest=data[to||'idle'].links
        poses.push(...segment)
        links.push(...simulate(segment,fps,false,{
          start:src[j*src.length/4],end:dest[to?(j+1)%4*dest.length/4:0]
        }))
      }
      data[name]={poses,links}
      continue
    }
    const loop=name!=='drop'
    const poses=Array.from({length:n},(_,i)=>pose(name,i/(loop?n:n-1),0,storm))
    const match=loop?{}:{start:data.idle.links[0],end:data.run.links[0]}
    data[name]={poses,links:simulate(poses,fps,loop,match)}
  }
  if(storm){
    const idle=(normal||motion()).idle,base=idle.links[0],charged=data.idle.links[0]
    for(const [name,{n,fps}] of Object.entries(transformations)){
      const poses=Array.from({length:n},(_,i)=>pose(name,i/(n-1),0,true))
      const ends=name==='awaken'?{start:base,end:charged}:{start:charged,end:base}
      data[name]={poses,links:simulate(poses,fps,false,ends)}
    }
    for(const [name,spec] of Object.entries(entries)){
      const {n,fps,target}=spec,poses=[],links=[]
      const src=target==='awaken'?idle:data.idle
      for(let j=1;j<stances;j++){
        const segment=Array.from({length:n},(_,i)=>entryPose(spec,i,j/stances))
        poses.push(...segment)
        links.push(...simulate(segment,fps,false,{
          start:src.links[j*src.links.length/stances],end:data[target].links[n-1]
        }))
      }
      data[name]={poses,links}
    }
  }
  return data
}
export function frame(name,clip,i,storm=false){
  const [w,h,count]=clip.bounds||(storm?stormDims:dims)[name],size={w,h,count}
  const col=new Uint32Array(w*h*count),vox={size,col,score:new Float32Array(col.length)}
  const m=body(clip.poses[i])
  chains(m,clip.links[i],clip.poses[i])
  // Keep the horizontal stride in court units. Reserve half a slice at
  // floor level to avoid z-fighting where the weight rolls onto a fist.
  function map([x,y,z]){
    z=Math.max(.02,z*1.1+.19)
    if(!Number.isFinite(x+y+z)||Math.abs(x)>=w/2||Math.abs(y)>=h/2||Math.round(z/dz)>=count)
      throw Error('Boran '+name+' '+i+' exceeds volume: '+[x,y,z])
    return [x,y,z]
  }
  raster(vox,[m,m.points.map(map)],size,storm&&clip.poses[i].power>0?lightning:nearest)
  seal(vox)
  for(const [v,c] of m.features){
    const [x,y,z]=map(v)
    col[(Math.round(z/dz)*h+Math.floor(y)+h/2)*w+Math.floor(x)+w/2]=c
  }
  return vox
}
const root='assets/boran'
function sheets(data,storm,destination=root){
  const objects=[]
  const emissive=storm?plasma.map(c=>[c>>16,(c>>8)&255,c&255]):[]
  for(const [name,clip] of Object.entries(data)){
    const n=clip.poses.length,{fps}=clips[name]||transformations[name]||entries[name]||clip
    const id=(storm?'boran-storm-':'boran-')+name,[w,h,count]=clip.bounds||(storm?stormDims:dims)[name]
    const frames=Array.from({length:n},(_,i)=>{
      const vox=frame(name,clip,i,storm), file='sheets/'+id+'-'+i+'.png'
      sculpt(w,h,count,vox).png(path.join(destination,file))
      return file
    })
    // Both forms share bank 5 with Sand. The full court uses 12 and 13
    // for Siege, Grove and Ghoul, leaving too little room for storm poses.
    objects.push({id,w,h,count,indexed:true,paletteBank:5,view:256,pos:[128,180],shadowSlice:1,
      lightScale:1,loop:n/fps,fps,rate:120,solid:10,parts:[],paints:[{emissive,blink:[],frames,parts:[]}]})
    console.log(id,frames.length,'poses')
  }
  return objects
}
// Fit each attack independently. Short entry clips never need space for
// the opposite end of the swing or for both fists raised overhead.
function measure(clip){
  let w=0,h=0,count=0
  for(const [i,p] of clip.poses.entries()){
    const m=body(p)
    chains(m,clip.links[i],p)
    for(const [x,y,z] of m.points.concat(m.features.map(([q])=>q))){
      w=Math.max(w,Math.abs(x))
      h=Math.max(h,Math.abs(y))
      count=Math.max(count,(1.1*z+.19)/dz)
    }
  }
  return [2*Math.ceil(w+1),2*Math.ceil(h+1),Math.ceil(count)+1]
}
function bakeFists(){
  const destination='assets/boran_fists'
  fs.mkdirSync(destination+'/sheets',{recursive:true})
  const {refs,background}=JSON.parse(fs.readFileSync(root+'/objects.json'))
  const subset=process.argv.includes('--brace')?brace:process.argv.includes('--rampage')?rampage:
    process.argv.includes('--carry')?storm=>({carry:grab(storm).carry}):
    process.argv.includes('--grab')?grab:process.argv.includes('--cry')?cry:null
  const attacks=[false,true].map(storm=>subset?subset(storm):
    {...fists(storm),...clap(storm),...primal(storm),...cry(storm),...grab(storm),...rampage(storm),...brace(storm)})
  const marks=subset?JSON.parse(fs.readFileSync(destination+'/marks.json')):{}
  const update=new Set(attacks.flatMap((data,i)=>Object.keys(data).map(name=>(i?'boran-storm-':'boran-')+name)))
  const objects=subset?JSON.parse(fs.readFileSync(destination+'/objects.json')).objects
    .filter(o=>!update.has(o.id)):[]
  for(const [storm,data] of attacks.entries())for(const [name,clip] of Object.entries(data)){
    const id=(storm?'boran-storm-':'boran-')+name
    marks[id]=clip.poses.map(p=>p.limbs.map(({fist:[x,y,z]})=>
      [x,y,1.1*z+.19].map(v=>+v.toFixed(3))))
  }
  fs.writeFileSync(destination+'/marks.json',JSON.stringify(marks))
  for(const [storm,data] of attacks.entries()){
    for(const clip of Object.values(data))clip.bounds=measure(clip)
    objects.push(...sheets(data,!!storm,destination))
  }
  fs.writeFileSync(destination+'/objects.json',JSON.stringify({refs,background,objects}))
}
function bake(){
  if(process.argv.includes('--fists'))return bakeFists()
  fs.mkdirSync(root+'/sheets',{recursive:true})
  const {refs,background}=JSON.parse(fs.readFileSync('assets/meadow/objects.json'))
  const normal=motion()
  const base=process.argv.includes('--storm')?
    JSON.parse(fs.readFileSync(root+'/objects.json')).objects.filter(o=>!o.id.startsWith('boran-storm-')):
    sheets(normal,false)
  const objects=base.concat(sheets(motion(true,normal),true))
  fs.writeFileSync(root+'/objects.json',JSON.stringify({refs,background,objects}))
}
if(path.resolve(process.argv[1]||'')===fileURLToPath(import.meta.url))bake()
