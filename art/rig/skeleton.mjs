import {readFileSync} from 'node:fs'
import {X,Y,Z,O,at,add,sub,mul,mag,unit,cross,go,rot,mix,reject,clamp,basis,orient,blend,sample} from './math.mjs'
const motion=JSON.parse(readFileSync(new URL('motion.json',import.meta.url)))
const {max,sqrt,cos}=Math
export const sides=[-1,1]
export const anatomy={
  saya:{hip:4.6,shoulder:9.1,back:23.1,neck:9.12,thigh:20.55,shin:20.45,bicep:13.05,forearm:11.9},
}
// Clamp to a real reach, using a moving pole for the knee or elbow.
// The actual end position (not the unattainable goal) carries the socket.
export function solve(start,target,pole,a,b){
  const v=sub(target,start),axis=unit(v),l=clamp(mag(v),Math.abs(a-b)+.2,a+b-.028)
  const advance=(a*a+l*l-b*b)/(2*l),off=sqrt(max(0,a*a-advance*advance))
  const bend=unit(reject(pole,axis),unit(reject(Y,axis),X))
  return [go(go(start,axis,advance),bend,off),go(start,axis,l)]
}
// Pitch leans towards +Y; yaw turns around Z. The hip and shoulder girdles
// may rotate in opposition. Head and eyes are free to track a target.
export function stance(hero,{hips,body,look,feet,hands,turn=0}){
  const a=anatomy[hero]
  const [x,y,z,hy,hp=0,hr=0]=hips
  const H=orient(rot([x,y,z],turn),hy+turn,hp,hr)
  const [sy,sp,sr=0]=body
  const center=go(H.p,rot(orient(O,0,sp,sr).z,turn),a.back)
  const C=orient(center,sy+turn,sp*.72,sr*.8)
  const [dy,dp=.08,dr=0]=look
  const neck=unit(add(mul(C.z,.57),mul(orient(O,dy+turn,dp,dr).z,.43)))
  const D=orient(go(go(C.p,neck,a.neck),C.y,1.08),dy+turn,dp,dr)
  const limbs=sides.map((s,i)=>{
    const hip=at(H,s*a.hip),shoulder=at(C,s*a.shoulder,0,.1)
    const [foot,yaw,pitch,roll=0,pole=[s*.36,1,.04]]=feet[i]
    const [knee,ankle]=solve(hip,rot(foot,turn),rot(pole,turn),a.thigh,a.shin)
    const shoe=orient(ankle,yaw+turn,pitch,roll)
    const [w,p=[s*.38,-.48,-1]]=hands[i]
    const [elbow,wrist]=solve(shoulder,add(C.p,rot(w,turn)),rot(p,turn),a.bicep,a.forearm)
    return {hip,knee,shoe,shoulder,elbow,wrist}
  })
  return {H,C,D,limbs}
}
// Expand a compact Harmony trajectory to a rig of fixed proportions.
// Keep pelvis travel, bank, torso twist, foot pitch and the elbow/knee
// planes. Retarget bone vectors, never the source character's outfit.
export function take(hero,name,frame){
  const a=anatomy[hero],run=name==='stride',jump=name==='leap',air=name==='aerial'
  const f=sample(motion[name].data,frame,run)
  const joint=Object.fromEntries(motion.joints.map((n,i)=>[n,f[i]]))
  const {head,neck_01:neck}=joint
  const get=(k,s)=>joint[k+(s<0?'_r':'_l')]
  const span=k=>sub(get(k,1),get(k,-1)),mid=k=>mix(get(k,-1),get(k,1),.5)
  const h=mid('thigh'),c=mid('upperarm')
  const spine=unit(sub(c,h)),dx=span('thigh'),sx=span('upperarm')
  let lift=0
  if(jump)lift=40-h[2]+2.1*cos(frame*.33)
  if(air)lift=(50-h[2])*.34
  let root=go(h,Z,lift)
  const B=basis(root,spine,dx),upper=unit(sub(head,mid('thigh')))
  const H=basis(root,mix(spine,B.z,.5),dx)
  const C=basis(go(root,spine,a.back),spine,sx)
  const dir=unit(sub(head,c),upper)
  const headUp=run||jump?unit(mix(upper,Z,.92)):unit(mix(dir,upper,.62))
  const D=basis(go(C.p,dir,a.neck),headUp,mix(sx,X,run||jump?.60:.08))
  const limbs=sides.map(s=>{
    const v=(p,q)=>unit(sub(get(q,s),get(p,s)))
    const hip=at(H,s*a.hip), shoulder=at(C,s*a.shoulder)
    const knee=go(hip,v('thigh','calf'),a.thigh)
    const ankle=go(knee,v('calf','foot'),a.shin)
    // The UE joint called ball sits below the ankle even when the sole is
    // level. Remove the bind pitch before constructing the shoe basis.
    const toe=v('foot','ball')
    const axis=unit(cross(v('calf','foot'),toe),B.x)
    const ahead=unit(go(mul(toe,.81),cross(axis,toe),.586))
    const shoe=basis(ankle,cross(axis,ahead),axis)
    let upper=v('upperarm','lowerarm'),lower=v('lowerarm','hand')
    if(run){
      // A closer guard than a caster's sprint; still use the captured
      // shoulder motion, elbow swing, hand height and opposite leg timing.
      const lead=clamp((lower[2]+.45)*.86)
      upper=unit([upper[0]*.85,upper[1],upper[2]])
      if(hero==='saya')lower=unit([lower[0]-.12*s,lower[1]+.08,lower[2]+.27+.26*lead])
      else if(s<0)lower=unit([-.23,lower[1]-.12,lower[2]-.16])
    }else if(jump){
      upper=unit(go(upper,X,s*.17))
      lower=unit(go(lower,Z,.18))
    }
    const elbow=go(shoulder,upper,a.bicep),wrist=go(elbow,lower,a.forearm)
    return {hip,knee,shoe,shoulder,elbow,wrist}
  })
  return {H,C,D,limbs}
}
// A brief join between a hand-authored stance and a retargeted take.
// Reproject segments after interpolation so arms/legs don't shrink.
export function join(hero,a,b,t){
  if(t<=0)return a
  if(t>=1)return b
  const size=anatomy[hero],H=blend(a.H,b.H,t),C=blend(a.C,b.C,t),D=blend(a.D,b.D,t)
  C.p=go(H.p,unit(sub(C.p,H.p)),size.back)
  D.p=go(C.p,unit(sub(D.p,C.p)),size.neck)
  const limbs=sides.map((s,i)=>{
    const p=a.limbs[i],q=b.limbs[i]
    const hip=at(H,s*size.hip), shoulder=at(C,s*size.shoulder)
    const shoe=blend(p.shoe,q.shoe,t)
    const [knee,ankle]=solve(hip,shoe.p,sub(mix(p.knee,q.knee,t),hip),size.thigh,size.shin)
    shoe.p=ankle
    const [elbow,wrist]=solve(shoulder,mix(p.wrist,q.wrist,t),sub(mix(p.elbow,q.elbow,t),shoulder),size.bicep,size.forearm)
    return {hip,knee,shoe,shoulder,elbow,wrist}
  })
  return {H,C,D,limbs}
}
export function rotatePose(pose,c,pitch,roll=0,translation=O){
  const frame=orient(O,0,pitch,roll)
  const axis=v=>at(frame,...v)
  const pt=v=>add(add(c,translation),axis(sub(v,c)))
  const tr=f=>({p:pt(f.p),x:axis(f.x),y:axis(f.y),z:axis(f.z)})
  const {H,C,D,limbs}=pose
  return {H:tr(H),C:tr(C),D:tr(D),limbs:limbs.map(l=>({
    hip:pt(l.hip),knee:pt(l.knee),shoe:tr(l.shoe),
    shoulder:pt(l.shoulder),elbow:pt(l.elbow),wrist:pt(l.wrist)
  }))}
}
