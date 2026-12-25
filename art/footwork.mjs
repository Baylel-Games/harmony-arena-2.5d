// Moving fire combo. Give the original montage its own clock above the
// hips and plant the sandals using the distance covered on the ground.
import { writeFileSync } from 'node:fs'
import { attacks, attackSize, segment } from './attack.mjs'
const {cos,sin,PI,hypot,sqrt,min,max}=Math
const TAU=2*PI, scale=.56, stance=.56, stride=54, count=24
const add=(a,b)=>a.map((v,i)=>v+b[i])
const sub=(a,b)=>a.map((v,i)=>v-b[i])
const mul=(a,t)=>a.map(v=>v*t)
const unit=a=>mul(a,1/hypot(...a))
const dot=(a,b)=>a.reduce((n,x,i)=>n+x*b[i],0)
const right=t=>[cos(t),sin(t),0], front=t=>[-sin(t),cos(t),0]
const leg=name=>['foot','shin','thigh'].includes(name)

function hips(t){
  return [1.9*sin(t+.4),0,61-2.8*cos(2*t-.38)]
}

function step(s,t,heading){
  // Turn the hips part way into a sidestep. Staggered feet clear each
  // other when crossing the line of fire. +Y remains the attack axis.
  const q=(t/TAU+(s<0?.5:0))%1
  const toe=heading*.52
  const across=right(toe), move=front(heading)
  const reach=stride*stance/(2*scale)
  let travel=reach-q*stride/scale, lift=0, pitch=0
  if(q>stance){
    const u=(q-stance)/(1-stance)
    travel=reach*(2*u*u*(3-2*u)-1)-5*sin(TAU*u)
    lift=sin(PI*u)*(1+.25*sin(TAU*u))
    pitch=-.50*lift
  }
  const hip=add(hips(t),mul(right(heading*.32+.14*cos(t)),s*10))
  const ankle=add(mul(across,s*12),mul(move,travel))
  ankle[2]=5+13*lift
  // Intersect the two leg lengths, then bend the knee toward the toes.
  const offset=sub(ankle,hip), axis=unit(offset)
  const len=min(hypot(...offset),64.8)
  const along=(len*len+36*36-29*29)/(2*len)
  const bend=unit(sub(front(toe),mul(axis,dot(front(toe),axis))))
  const knee=add(add(hip,mul(axis,along)),mul(bend,sqrt(max(0,36*36-along*along))))
  const y=2.7*s, k=[s*16,y+1,32], a=[18*s,y,5]
  return {
    thigh:segment([9*s,y*.35,67],k,hip,knee,across),
    shin:segment(k,a,knee,ankle,across),
    foot(x,Y,z){
      const dy=Y-y,dz=z-5
      const p=add(add(ankle,mul(across,x-a[0])),mul(front(toe),dy*cos(pitch)-dz*sin(pitch)))
      p[2]+=dy*sin(pitch)+dz*cos(pitch)
      return p
    }
  }
}

export function footwork(root,objects,figure){
  const base=objects[0]
  const pivots=attacks.map(({frames,name},hit)=>{
    const original=objects[hit].paints[0]
    const anchors=[]
    const files=original.frames.map((file,i)=>{
      // Use the entire kicking pose from take-off through touchdown.
      if((hit===1&&i>=17&&i<=33)||(hit===2&&i<=18)){
        anchors.push(null)
        return file
      }
      const {bone}=frames[i*2]
      anchors.push(mul(bone('belt')(0,0,67),scale))
      const upper=(part,s)=>leg(part)?null:bone(part,s)
      return figure(i,'moving-'+name,original.frames.length,{size:attackSize,bone:upper})
    })
    objects.push({...objects[hit],id:'scorch-moving-'+name,paints:[{...original,frames:files}]})
    return anchors
  })
  // Each of the four travel axes also plays in reverse for backpedalling.
  const size={w:88,h:88,count:29}
  for(const [i,angle] of [0,PI/4,PI/2,-PI/4].entries()){
    const name='footwork-'+i
    const frames=Array.from({length:count},(_,j)=>{
      const t=TAU*j/count
      const legs=[step(-1,t,angle),step(1,t,angle)]
      return figure(j,name,count,{size,bone:(part,s)=>leg(part)?legs[+(s>0)][part]:null})
    })
    objects.push({...base,...size,id:'scorch-'+name,fps:count,loop:1,
      paints:[{...base.paints[0],frames}]})
  }
  const gait=Array.from({length:count},(_,j)=>mul(hips(TAU*j/count),scale))
  writeFileSync(root+'/footwork.json',JSON.stringify({stride,pivots,gait},
    (_,v)=>typeof v==='number'?+v.toFixed(5):v)+'\n')
}
