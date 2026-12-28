// From the repository root: node art/wind.mjs. No mesh or external art tools.
// All game art, socket paths and the HUD tiles come from the same posed volumes.
import {mkdirSync,writeFileSync} from 'node:fs'
import {sculpt,dz} from './volume.mjs'
import {frame,emissive} from './wind/sculpt.mjs'
import {beats,returns,crescent,sphere,pirouette,updraft,jete,tempest} from './wind/pose.mjs'
import {windSphere} from './wind/sphere.mjs'
import {steamBlast,wisp} from './wind/air-wave.mjs'
import {halfWidth,pressureWave,slipstream} from './wind/crescent.mjs'
import {card} from './wind/card.mjs'
const root='assets/wind/'
mkdirSync(root+'sheets',{recursive:true})
const {PI,sin,cos,round,min,max,abs}=Math
const objects=[], tracks={}
function entry(id,w,h,count,frames,lights=emissive){
  // Share bank 10 with the meadow props. Bank 13 now holds Grove and Ghoul.
  objects.push({id,w,h,count,indexed:true,paletteBank:10,view:256,pos:[128,180],shadowSlice:1,lightScale:1,
    loop:frames.length/24,fps:24,rate:120,solid:id.startsWith('fx-')?0:10,parts:[],
    paints:[{emissive:lights.map(c=>[c>>16,(c>>8)&255,c&255]),blink:[],parts:[],frames}]})
}

// Trim the entire clip symmetrically around the root. This avoids empty
// margins in the packed PNGs while keeping all frames the same size.
function clip(id,n,part='full'){
  const name=part==='full'?id:id+'-'+part
  const frames=[],marks=[],files=[]
  let x=0,y=0,count=0
  for(let j=0;j<n;j++){
    const f=frame(id,j/(n-1),part)
    if(id==='wind-idle'&&j===0)card(f)
    frames.push(f)
    marks.push(f.marks.map(v=>v.map(q=>round(q*100)/100)))
    for(let i=0;i<f.col.length;i++){
      if(!f.col[i])continue
      x=max(x,abs(i%f.w-f.w/2))
      y=max(y,abs(Math.floor(i/f.w)%f.h-f.h/2))
      count=max(count,Math.floor(i/(f.w*f.h))+1)
    }
  }
  const w=2*(x+2),h=2*(y+2)
  if(w*count>16384||frames.some(f=>w>f.w||h>f.h))throw Error('Oversize sheet '+name)
  const col=new Uint32Array(w*h*count)
  const v=sculpt(w,h,count,{col,size:{w,h,count}})
  for(const [j,f] of frames.entries()){
    const file='sheets/'+name+'-'+j+'.png'
    for(let k=0;k<count;k++)for(let row=0;row<h;row++){
      const start=(k*f.h+row+(f.h-h)/2)*f.w+(f.w-w)/2
      col.set(f.col.subarray(start,start+w),(k*h+row)*w)
    }
    files.push(file)
    v.png(root+file)
  }
  tracks[name]={marks}
  entry(name,w,h,count,files)
  console.log(name,n,w,h,count)
}
clip('wind-idle',21)
for(const id of ['wind-walk','wind-run']){
  clip(id,17)
  clip(id,17,'feet')
}
for(const beat of [...beats,...returns,...crescent,sphere,updraft]){
  clip(beat.id,beat.frames)
  clip(beat.id,beat.frames,'upper')
}
clip(pirouette.id,pirouette.frames)
clip(jete.id,jete.frames)
clip('wind-knock',11)
clip('wind-getup',10)
clip(tempest.id,tempest.frames)
clip(tempest.id,tempest.frames,'upper')

// The wind sphere, casting arc, and pressure wave all
// share a raspberry shadow and a pearlescent windward edge. +Y is forward.
const cream=0xfff2df, peach=0xffb1c3, pink=0xff689e, white=0xfff3f6
const rose=0xf53684, berry=0xb82063, blush=0xff8db5
function effect(id,w,h,count,draw,n=1,lights=[cream,peach,pink,white,rose,berry,blush]){
  const files=[]
  for(let i=0;i<n;i++){
    const v=sculpt(w,h,count),file='sheets/'+id+(i?'-'+i:'')+'.png'
    draw(v,i/n)
    v.png(root+file)
    files.push(file)
  }
  entry('fx-'+id,w,h,count,files,lights)
}
function strand(v,n,fn,c){
  v.chain(Array.from({length:n+1},(_,i)=>fn(i/n)),c)
}
effect('wind-curl',52,52,5,v=>{
  for(const s of [-1,1]){
    strand(v,52,t=>{
      const a=PI*t*1.84,r=4+17*t
      return [s*r*cos(a),s*r*sin(a),3+.92*sin(a),.55+1.22*sin(PI*t)]
    },s<0?peach:cream)
    strand(v,25,t=>{
      const a=PI*t*.74+.91
      return [s*22*cos(a),s*22*sin(a),3.1,.52+.57*sin(PI*t)]
    },s<0?cream:pink)
  }
})
windSphere(effect,strand,{cream,peach,pink,white,rose,blush})
// The leading cloud and its jet use the same pink and pearl as the wand.
const wavePalette={rose,pink,blush,peach,white}
steamBlast(effect,strand,wavePalette)
effect('wind-wisp',26,68,7,v=>wisp(v,strand,wavePalette),1,[pink,blush,peach,white])
// Adjacent samples of the pirouette trail overlap at the soft ends.
// A pearl thread follows one edge of the pink silk as it curls upward.
effect('wind-ribbon',16,34,9,v=>{
  for(const [x,z,r,c] of [[0,0,4.3,rose],[.6,.9,3.6,pink],[1,1.5,2.6,peach],
    [1.6,2.5,1.22,white],[-3.3,.9,.84,blush]]){
    strand(v,24,t=>[x+.5*sin(PI*t),24*t-12,4*dz+z,.55+r*(.51+.49*sin(PI*t))],c)
  }
})
// A spreading ring at the site of a ricochet.
effect('wind-bloom',60,60,11,v=>{
  for(const s of [-1,1]){
    const arc=(t,offset=0,high=0)=>{
      const a=PI*1.56*t+.23,r=2.6+21*t+offset
      return [s*r*cos(a),s*r*sin(a),6+2.8*t+high+1.4*sin(a*2)]
    }
    strand(v,46,t=>[...arc(t),1.3+3.3*sin(PI*t)],rose)
    strand(v,46,t=>[...arc(t,.9,1.8),1+2.35*sin(PI*t)],blush)
    strand(v,46,t=>[...arc(t,1.7,3.3),.45+1.1*sin(PI*t)],cream)
    strand(v,34,t=>{
      const a=t*2.54+.92, r=19+6*t
      return [s*r*cos(a),s*r*sin(a),6+2.5*t,.72+1.18*sin(PI*t)]
    },s<0?peach:pink)
  }
  v.ball(0,0,7,6,6,4,pink)
  v.ball(0,0,9.5,3.43,3.43,3.7,white)
})

// A short stroke built for chaining between consecutive wand samples.
// The broad outer edge survives the arena camera and distance downsampling.
effect('wind-stroke',14,36,9,v=>{
  v.rod([0,-12,dz*4],[0,12,dz*4],3.8,4.1,rose)
  v.rod([0,-12,dz*4+1],[0,12,dz*4+1],2.9,3.3,blush)
  v.rod([0,-12,dz*4+2],[0,12,dz*4+2],1.46,1.98,white)
})

// A broad, convex gust with a hollow belly. The thicker centre is the
// damage volume, the two curling ends and the split wake feather away.
effect('wind-gust',84,80,25,v=>{
  const z=dz*12
  const wave=(t,y,h)=>[36*t,16-29*t*t+y,z+3*sin(PI*t)+h]
  for(const [dy,dh,r,col] of [[-2,-2,10,berry],[-3,0,9,rose],[0,2,8,pink],
      [1,4,6,blush],[4,5,4,peach],[6,6,2.2,white]]){
    strand(v,68,u=>{
      const t=2*u-1
      return [...wave(t,dy,dh),.5+r*(1-t*t)]
    },col)
  }
  for(const s of [-1,1]){
    // The horns roll inward like a breaking wave.
    for(const [h,r,c] of [[-1,3.9,rose],[1,3.3,pink],[3,1.33,peach]]){
      strand(v,42,t=>{
        const a=5.46*t,rad=10.9-7.6*t
        return [s*(23+rad*sin(a)),-9+rad*cos(a),z+h-4*sin(a),.6+r*(1-t)]
      },c)
    }
    // Swept wisps, with gaps between them that stay readable in flight.
    for(const [i,c] of [rose,peach,pink].entries()){
      strand(v,40,t=>[s*(3+6*i+12*t+4*sin(PI*1.5*t)),12-t*(47-4*i),
        z+(5-6*i)*sin(t*PI)+3*sin(t*PI*2+s),.54+(1-t)*(4-.55*i)],c)
    }
    strand(v,37,t=>[s*(1+t*35),30-25*t*t,z+2-6*t,.72+1.28*sin(PI*t)],peach)
  }
})

// Every cast opens to the same span. The centre and tips share the
// collision curve in wind/crescent.rs, including during the opening.
effect('wind-crescent',2*halfWidth+16,224,29,(v,u)=>pressureWave(v,u,
  {cream,peach,pink,white,rose,berry,blush}),8)
effect('wind-stream',44,122,11,(v,u)=>slipstream(v,u,{peach,pink,blush}),8)

const manifest={refs:[{turn:35,t:1.3},{turn:200,t:2.7},{turn:0,t:0}],background:[26,31,39],objects}
writeFileSync(root+'objects.json',JSON.stringify(manifest,null,1)+'\n')
writeFileSync(root+'tracks.json',JSON.stringify(tracks)+'\n')
