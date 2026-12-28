// Boran, court space. +Y forward. The driver in boran.rs moves the root;
// feet and knuckles move backwards by exactly that distance during support.
import {add,sub,go,mag,unit,mix,at,orient,basis,blend,reject,clamp,ease,tau,X} from '../rig/math.mjs'
import {charge} from './storm.mjs'
const {cos,sin,PI,max,min,sqrt,acos,abs} = Math
export const clips = {
  idle: {n:120,fps:30,stride:0},
  walk: {n:60,fps:60,stride:68},
  run:  {n:36,fps:60,stride:132},
  drop: {n:15,fps:60,stride:0},
  // Each quarter-stride has its own recovery so releasing WASD doesn't
  // race through the remainder of an entire cycle or snap the feet home.
  settle: {n:13,fps:60,from:'walk'},
  brake:  {n:18,fps:60,from:'run'},
  bound:  {n:16,fps:60,from:'walk',to:'run'},
  rise:   {n:16,fps:60,from:'run',to:'walk'}
}
const wrap = f => f-Math.floor(f)
const lerp = (a,b,t)=>a+(b-a)*t
// Periodic Catmull-Rom, sampled at uniform time intervals.
function arc(u, ...pts){
  const n=pts.length, f=wrap(u)*n, i=Math.floor(f), t=f-i
  const a=pts[(i+n-1)%n],b=pts[i],c=pts[(i+1)%n],d=pts[(i+2)%n]
  return b+t*.5*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a)))
}
export function hinge(a,b,pole,upper,lower){
  const v=sub(b,a), z=unit(v), len=min(mag(v),upper+lower-.08)
  const reach=(upper*upper-lower*lower+len*len)/(2*len)
  // Small shoulder and hip translation is absorbed along the line of pull.
  return go(mix(a,b,reach/len),unit(reject(pole,z)),sqrt(max(0,upper*upper-reach*reach)))
}
export function spine(H, pitch, yaw, lean){
  return orient(go(H.p,orient(H.p,yaw*.45,pitch,lean*.6).z,27.3),yaw,pitch,lean)
}
export function upright(u,walking){
  const a=tau*u, w=walking?1:0, breathe=walking?sin(a-.8):sin(2*a-.22)+.23*sin(a+.4)
  const sway=walking?-sin(a+.04):sin(a-.65)
  const shift=walking?3.5*sway:1.55*sway
  const shrug=walking?0:ease(u,.54,.67)*(1-ease(u,.68,.85))
  const lift=walking?-1.27*cos(2*a-.33):.44*breathe
  const H=orient([shift,-4.2+.67*cos(a+.35),31.5+lift-w*.85],
    walking?-.135*cos(a):-.036*cos(a-.2),.065, .035*sway)
  const C=spine(H,.29+.05*w-.032*breathe+.032*w*cos(2*a-.6),
    walking?.176*cos(a-.38):.052*sin(a+.45),.048*sway)
  C.p[2]+=.46*breathe
  const gaze=walking?0:.19*sin(a-.45)+.052*sin(3*a+.7)-.087*shrug
  const head=orient(at(C,0,9.3,10.3),gaze+w*.038*cos(a),
    -.165+.022*sin(2*a-.8)+.06*w-.038*(1-w)*cos(a-.3),-.04*sway)
  const limbs=[-1,1].map(s=>{
    const f=wrap(u+(s===-1?0:.5)+.047)
    const hip=at(H,7.35*s,0,0)
    const shoulder=at(C,18.3*s,.35,1.05+.6*breathe+.64*s*sway+(s===-1?1.69:.38)*shrug)
    // Roll onto the heel, drive from the toe, then tuck the ankle on the return.
    const duty=.575, r=clamp((f-duty)/(1-duty)), step=sin(PI*r)
    const pitch=w*(.62*sin(tau*r)*step+.32*ease(f,.43,.575)*(1-ease(r,0,.4))
      -.23*(1-ease(f,0,.085))-.23*ease(r,.71,1))
    const ankle=walking?
      [s*(12.4+1.6*step),-3+68*(duty/2-f+ease(r)),5.2+6.6*step**1.55+max(0,sin(pitch))*9.1]:
      [s*15.3,-1.7+s*4.8,5.2]
    const arm=walking?-s*cos(a-.28):s*.08*sin(a-.98)
    const fist=add(shoulder,[s*(7.2+.9*breathe+1.6*arm*arm),
       10.1-19.4*arm+1.4*sin(2*a-1.1)+(s===-1?3:.1)*shrug,-42.4+4.4*arm*arm-2.7*arm+.68*sin(2*a-1.3+s*.3)])
    const axis=unit([-s*.21,.19-arm*.41,-1])
    const wrist=go(fist,axis,-5.7)
    return {s,hip,shoulder,ankle,pitch,footYaw:-s*(.23-.13*w),wrist,fist,
      pole:[.7*s,-1,.12],knuckle:false,planted:!walking||f<=duty}
  })
  return {H,C,head,limbs,breathe,blink:!walking&&abs(u-.636)<.015,
    wind:[1.2*sin(a-.56),1.2*w+.42*sin(2*a-1.5),-.78*sin(2*a-.94)-w*cos(2*a-1.38)],fold:0}
}
// A staggered gallop, with a gathered flight and an extended flight.
// The shoulder falls into the first knuckle contact while the pelvis is still
// rising. Then the hind legs fold under the rib cage and drive the takeoff.
export function gallop(u){
  const t=u*tau
  const h=arc(u,33,36,35,29.3,24,25.4,30.5,33.6)
  const z=arc(u,39.6,32.4,35,40.5,43,44.7,47,45)
  const H=orient([2.15*sin(t-.74),-12.5-2*cos(t-.65),h],.115*cos(t+.13),.44,.084*sin(t))
  const C=spine(H,acos(clamp((z-h)/27.3,-1,1)),.115*sin(t+1.14),.115*cos(t-.63))
  const head=orient(add(C.p,[.95*sin(t),12.8,5.1+1.55*cos(t+.8)]),
    .047*sin(t-.6),-.113+.112*sin(t+1.22),.048*cos(t-.7))
  const limbs=[-1,1].map(s=>{
    const f=wrap(u+(s===-1?.085:0)),g=wrap(u-(s===-1?.397:.482))
    const palm=.317, toe=.26, a=clamp((f-palm)/(1-palm)), b=clamp((g-toe)/(1-toe))
    const swing=sin(PI*a), push=sin(PI*b)
    const hip=at(H,7.1*s,0,0)
    const shoulder=at(C,s*18.7,0,1.1+1.5*cos(tau*f-.4))
    const ankle=[s*(10.3+1.4*push),-13+132*(toe/2-g+ease(b)),
      5.2+push**1.26*(14.2+3.1*cos(PI*b))+3*ease(g,.17,toe)*(1-ease(b,0,.21))]
    const fist=[s*(20.8+6.4*swing),15.75+132*(palm/2-f+ease(a)) + 6.4*ease(a,.35,.72)*(1-ease(a,.78,1)),
      5.92+swing**1.6*(15.9-2.9*cos(tau*a))]
    const axis=unit([-s*.11,.04-.6*sin(tau*(f-.03))+.53*swing,-1])
    const wrist=go(fist,axis,-5.7)
    return {s,hip,shoulder,ankle,wrist,fist,footYaw:-.12*s,
      pitch:.35*ease(g,.16,toe)*(1-ease(b,.5,.88))+push*(.62+.42*cos(PI*b)),
      pole:[.67*s,-1,.03],knuckle:f<=palm,planted:g<=toe}
  })
  return {H,C,head,limbs,breathe:sin(t-.8),blink:false,fold:1,
    wind:[2.1*sin(t-.98),4.6+.95*sin(t),arc(u,-2.5,4.4,-3.65,-4,1,1.9,1.4,2.1)]}
}
function lower(u){
  const p=upright(0,false),q=gallop(0)
  const t=ease(u,.1,1), gather=sin(PI*u)
  function turn(a,b,k){
    return basis(mix(a.p,b.p,k),mix(a.z,b.z,k),mix(a.x,b.x,k))
  }
  const H=turn(p.H,q.H,t),C=turn(p.C,q.C,t)
  const head=turn(p.head,q.head,ease(u,.04,1))
  H.p[2]-=5.1*gather
  C.p[2]-=3.1*gather
  head.p[2]-=1.8*gather
  const limbs=p.limbs.map((l,i)=>{
    const d=q.limbs[i], out={...l}
    for(const k of ['shoulder','hip'])out[k]=mix(l[k],d[k],t)
    const front=ease(u,.02,.94+i*.06),hind=ease(u,.25+i*.06,1)
    for(const k of ['fist','wrist']){
      out[k]=mix(l[k],d[k],front)
      out[k][1]+=6*gather
      out[k][2]+=3*gather
    }
    out.ankle=mix(l.ankle,d.ankle,hind)
    out.pitch=lerp(l.pitch,d.pitch,hind)
    out.footYaw=lerp(l.footYaw,d.footYaw,hind)
    out.pole=mix(l.pole,d.pole,t)
    out.planted=hind===0
    return out
  })
  return {H,C,head,limbs,fold:t,blink:false,breathe:lerp(p.breathe,q.breathe,t),
    wind:add(mix(p.wind,q.wind,t),[0,-gather,2.75*gather])}
}
function recover(kind,u,start){
  const {from,to,n,fps}=clips[kind],run=from==='run'
  // Carry both gaits forward through a change in speed. Sample the
  // destination backwards in time from the next quarter-stride so that
  // each loaded hand or foot is already travelling at the right velocity.
  const length=to?(n-1)/fps:0
  const gait=(run,phase,time)=>run?gallop(phase+time/.6):upright(phase+time,true)
  const a=gait(run,start,u*length)
  const b=to?gait(!run,start+.25,(u-1)*length):upright(0,false)
  const t=ease(u), v=ease(u,.065,1), weight=sin(PI*u)**2
  const H=blend(a.H,b.H,t),C=blend(a.C,b.C,v),head=blend(a.head,b.head,ease(u,.1,1))
  const dip=weight*(run?4.7:1.55)
  H.p[2]-=dip
  C.p[2]-=dip
  head.p[2]-=dip
  const limbs=a.limbs.map((l,i)=>{
    const goal=b.limbs[i], out={...l}
    out.hip=mix(l.hip,goal.hip,t)
    out.shoulder=mix(l.shoulder,goal.shoulder,v)
    out.hip[2]-=dip
    out.shoulder[2]-=dip
    const foot=to?ease(u,.07,.94):ease(u,l.planted?.17:0,l.planted?1:.83)
    out.ankle=mix(l.ankle,goal.ankle,foot)
    out.ankle[2]+=sin(PI*foot)*(to?1.2:run?3.9:1.75)
    for(const k of ['pitch','footYaw'])out[k]=lerp(l[k],goal[k],foot)
    const hand=to?ease(u,.035,.94):ease(u,l.knuckle?.12:0,1)
    for(const k of ['wrist','fist']){
      out[k]=mix(l[k],goal[k],hand)
      out[k][1]+=weight*(run?3.4:1.5)
    }
    out.pole=mix(l.pole,goal.pole,t)
    out.planted=foot===1&&goal.planted||foot===0&&l.planted
    out.knuckle=hand===1&&goal.knuckle||hand===0&&l.knuckle
    return out
  })
  return {H,C,head,limbs,blink:false,fold:lerp(a.fold,b.fold,t),
    breathe:lerp(a.breathe,b.breathe,t),wind:add(mix(a.wind,b.wind,v),[0,weight*3,-weight])}
}
export const transformations={awaken:{n:91,fps:60},release:{n:49,fps:60}}
export const entries={gather:{n:9,fps:60,target:'awaken'},relax:{n:9,fps:60,target:'release'}}
export const stances=12
export function pose(name,u,start=0,storm=false){
  const clip=clips[name]||transformations[name]
  const p=transformations[name]?upright(0,false):clip.from?recover(name,u,start):name==='drop'?lower(u):name==='run'?gallop(u):upright(u,name==='walk')
  if(storm)charge(p,name,clip,u,start)
  return solve(p)
}

// Keep the cast duration fixed. The first eight intervals follow the
// nearest idle stance into the main clip, with IK applied after blending.
export function entryPose({n,target},i,start){
  const on=target==='release',src=upright(start,false),p=upright(0,false)
  if(on)charge(src,'idle',clips.idle,start,0)
  const spec=transformations[target],w=ease(i/(n-1))
  charge(p,target,spec,i/(spec.n-1),0)
  for(const key of ['C','H','head'])p[key]=blend(src[key],p[key],w)
  for(const [j,l] of p.limbs.entries()){
    const a=src.limbs[j]
    for(const key of ['hip','shoulder','pole','ankle','wrist','fist'])l[key]=mix(a[key],l[key],w)
  }
  p.breathe=lerp(src.breathe,p.breathe,w)
  p.wind=mix(src.wind,p.wind,w)
  if(on)p.wave+=((src.wave-p.wave+.5)%1-.5)*(1-w)
  return solve(p)
}

export function solve(p){
  for(const l of p.limbs){
    const {s,hip,shoulder,ankle,wrist,fist}=l
    // Allow scapular protraction and shorten the reach in flight rather
    // than stretch the limbs or abruptly straighten a knee near extension.
    const soft=(n,start,span)=>n<=start?0:n-start-span*(1-Math.exp((start-n)/span))
    const reach=soft(mag(sub(shoulder,wrist)),40,2.1)
    l.shoulder=go(shoulder,unit(sub(wrist,shoulder)),reach)
    const stretch=soft(mag(sub(hip,ankle)),31.7,.74)
    if(l.planted)l.hip=go(hip,unit(sub(ankle,hip)),stretch)
    else l.ankle=go(ankle,unit(sub(hip,ankle)),stretch)
    l.knee=hinge(l.hip,l.ankle,[s*.7,1,.08],16.8,15.8)
    l.elbow=hinge(l.shoulder,wrist,l.pole,21.5,21)
    l.foot=orient(l.ankle,l.footYaw,l.pitch)
    l.hand=basis(fist,sub(wrist,fist),X)
    l.cuff=basis(go(wrist,unit(sub(l.elbow,wrist)),2.5),sub(l.elbow,wrist),X)
    l.pin=at(l.cuff,s*7.6,0,-.7)
  }
  return p
}
