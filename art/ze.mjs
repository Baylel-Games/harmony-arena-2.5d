// Run node art/ze.mjs at the repository root to rebuild Ze's practice pack.
import {mkdirSync,writeFileSync} from 'node:fs'
import {sculpt} from './volume.mjs'
import {clips} from './ze/pose.mjs'
import {frame,emissive} from './ze/sculpt.mjs'
const root='assets/ze/'
mkdirSync(root+'sheets',{recursive:true})
const lights=emissive.map(c=>[c>>16,(c>>8)&255,c&255])

// Crop symmetrically around the same ground pivot over a full clip.
function bake([name,duration,n]) {
  const id='ze-'+name, poses=[]
  let w=0,h=0,count=0
  for(let j=0;j<n;j++){
    const f=frame(name,j/(n-1))
    poses.push(f)
    for(let i=0;i<f.col.length;i++){
      if(!f.col[i])continue
      w=Math.max(w,2*(Math.abs(i%f.w-f.w/2)+2))
      h=Math.max(h,2*(Math.abs(Math.floor(i/f.w)%f.h-f.h/2)+2))
      count=Math.max(count,Math.floor(i/(f.w*f.h))+1)
    }
  }
  if(!count||w*count>16384||w>poses[0].w||h>poses[0].h)throw Error(id+' sheet bounds')
  const col=new Uint32Array(w*h*count)
  const writer=sculpt(w,h,count,{col,size:{w,h,count}})
  const frames=poses.map((f,j)=>{
    const path='sheets/'+id+'-'+j+'.png'
    for(let k=0;k<count;k++)for(let row=0;row<h;row++){
      const start=(k*f.h+row+(f.h-h)/2)*f.w+(f.w-w)/2
      col.set(f.col.subarray(start,start+w),(k*h+row)*w)
    }
    writer.png(root+path)
    return path
  })
  console.log(id,n,w,h,count)
  return {id,w,h,count,indexed:true,paletteBank:15,view:256,pos:[128,180],shadowSlice:1,
    lightScale:1,loop:duration,fps:n/duration,rate:120,solid:10,parts:[],
    paints:[{emissive:lights,blink:[],parts:[],frames}]}
}
const objects=clips.map(bake)
const refs=[{turn:35,t:1.3},{turn:200,t:2.7},{turn:0,t:0}]
writeFileSync(root+'objects.json',JSON.stringify({refs,background:[26,31,39],objects},null,1)+'\n')
