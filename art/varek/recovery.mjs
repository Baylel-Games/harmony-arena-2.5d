// Links must remain on the same hand when the next input is optional.
// Bridge only the uncommitted beats. The three attack contacts stay intact.
import {pose} from './motion.mjs'
import {move as pitch} from './water-pose.mjs'
import {join,solve,anatomy} from '../rig/skeleton.mjs'
import {unit,sub,mag,mix,ease,bell,go,spline} from '../rig/math.mjs'
import water from './water-chain.cjs'
const {sin,PI,min,max}=Math
function blend(a,b,t){
  const rig=join('vigil',a,b,t)
  const wind=Object.fromEntries(['back','side','twist','flick'].map(k=>[k,(1-t)*(a.wind[k]||0)+t*(b.wind[k]||0)]))
  return {...rig,angle:unit(mix(a.angle,b.angle,t)),wind}
}
// On the ground branch his wrist checks the windup before it reaches
// the bottle. Both branches share the complete player decision window.
export function check(f){
  if(f<=39)return pitch(f,true)
  if(f>=61)return pitch(f,false)
  const turn=39+Math.min(1.33,(f-39)*.84)
  const p=blend(pitch(turn,true),pitch(f,false),ease(f,39,61))
  p.wind.back+=.24*bell(f,39,43,59)
  p.wind.flick+=.29*bell(f,39,49,61)
  return p
}
const poses={
  rest1:[32,22,false],rest2:[58,26,false],
  lead2:[32,11,true],lead3:[58,11,true]
}
export const transitions=Object.keys(poses)
export function duration(id){return poses[id][1]}
export function motion(key,f){
  const [cut,n,lead]=poses[key],u=f/n
  const p=lead?blend(pose(0),pose(cut+f),ease(u,0,.98)):
    blend(pose(cut+min(f,3.8)*.72),pose(0),ease(u,.02,.94))
  // The farther heel leaves the paving first. Re-solve a short ankle
  // lift instead of sliding both boots back across the arena.
  const lift=sin(PI*u)**2
  if(u>0&&u<1)for(let j=0;j<2;j++){
    const leg=p.limbs[j], size=anatomy.vigil
    const h=(j===0?bell(u,.04,.32,.61):bell(u,.42,.71,.99))*4.3
    if(h===0)continue
    const [knee,ankle]=solve(leg.hip,go(leg.shoe.p,[0,0,1],h),sub(leg.knee,leg.hip),size.thigh,size.shin)
    leg.knee=knee;leg.shoe.p=ankle
  }
  p.wind.flick+=.43*lift
  p.wind.side+=(key==='rest2'?-.33:.27)*lift
  return p
}
// Low-amplitude torsion and gravity pull the slack away from the torso.
// Pin both end points before projecting back onto fixed-length links.
function bridge(shape,hand,weight){
  const p=shape.map(q=>q.slice())
  const d=mag(sub(weight,hand))
  p[0]=hand.slice()
  p[22]=d>164.9?mix(hand,weight,164.9/d):weight.slice()
  return water.fit(p)
}
const tips={
 rest1:[[0,30,146,10.7],[4,53,112,11.3],[9,72,49,13.3],[14,55,-12,10.7],[18,37,-12,10.7],[22,40,7,10.7]],
 rest2:[[0,-44,4,223],[3,-68,-57,194],[7,-76,-96,123],[11,-42,-113,61],
   [16,8,-89,13.5],[21,39,-42,10.7],[26,40,7,10.7]],
 lead2:[[0,40,7,10.7],[4,51,11,10.7],[8,77,29,10.7],[11,70,4,10.7]],
 lead3:[[0,40,7,10.7],[4,54,-38,10.7],[7,62,-99,17.4],[9,35,-139,33],[11,-15,-159,49]]
}
export function recover(key,frames,base,swing){
 const [cut,n,lead]=poses[key],from=swing[cut*2]
 return frames.map(({f,marks},i)=>{
    const to=swing[(cut+f)*2],u=f/n
    if(i===0)return lead?base:from
    if(i===frames.length-1)return lead?to:base
    const a=lead?base:from,b=lead?to:base
    const t=ease(u)
    const shape=a.map((v,j)=>{
      const q=mix(v,b[j],t)
      const bow=sin(PI*u)*sin(PI*j/22)
      q[0]+=(key==='rest1'||key==='lead2'?34:-32)*bow
      q[1]-=28*bow
      q[2]=max(1.7,q[2]-16*bow)
      return q
    })
    return bridge(shape,marks[6],spline(f,tips[key]))
 })
}
export function checkLinks(frames,air,ground){
 const guide=[[39,...air[78][22]],[40,-78,154,106],[43,-83,150,87],[47,-118,109,48],
             [51,-138,52,21],[54,-129,-11,11],[57,-91,-67,10.7],[60,-21,-77,10.7],
             [64,27,-41,10.7],[69,40,7,10.7]]
 return frames.map(({f,marks},i)=>{
   if(f<=39)return air[i]
   if(f>=69)return ground[i]
   const u=ease(f,39,69),end=spline(f,guide)
   const shape=air[78].map((v,j)=>{
     const p=mix(v,ground[i][j],u)
     const r=j/22,a=sin(PI*r)*sin(PI*u)
     p[0]+=r*(end[0]-mix(air[78][22],ground[i][22],u)[0])-23*a
     p[1]+=r*(end[1]-mix(air[78][22],ground[i][22],u)[1])-39*a
     p[2]+=r*(end[2]-mix(air[78][22],ground[i][22],u)[2])-17*a
     p[2]=max(1.7,p[2])
     return p
   })
   return bridge(shape,marks[6],end)
 })
}
