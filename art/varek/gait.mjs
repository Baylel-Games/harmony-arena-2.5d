import {perform} from '../rig/perform.mjs'
import {sub,mix,unit,go,ease,bell} from '../rig/math.mjs'
import {join} from '../rig/skeleton.mjs'
import {pose as restPose} from './motion.mjs'
const {cos,sin,PI}=Math
export function lightWeapon(key,u){
 const a=perform('vigil',key,u)
 let wind={...a.wind,twist:0},q=a
 const t=u*Math.PI*2,run=key==='run',walk=key==='walk'
 if(walk||run){
   // The legs keep the original engine's foot contacts. Carry the grip
   // just outside the hip and let the forward arm swing freely.
   const swing=run?.44:.64,still=restPose(0)
   q={...a,limbs:a.limbs.map((l,i)=>{
     if(i!==0&&run)return l
     const hand=still.limbs[i]
     const upper=unit(mix(sub(hand.elbow,hand.shoulder),sub(l.elbow,l.shoulder),swing))
     const lower=unit(mix(sub(hand.wrist,hand.elbow),sub(l.wrist,l.elbow),swing))
     const elbow=go(l.shoulder,upper,13.81),wrist=go(elbow,lower,12.68)
     return {...l,elbow,wrist}
   })}
 }else{
   const weight=key==='knock'?1-ease(u,0,.18):key==='jump'?1-bell(u,0,.31,1,.75):
     key==='land'?ease(u,.25,1):ease(u,.75,1)
   q=join('vigil',a,restPose(0),weight)
 }
 const fall=key==='knock'?ease(u,.08,.51):key==='getup'?1-ease(u,.19,.76):0
 q.angle=unit(mix([-.36+.11*sin(t),run?-.58:.18+.18*cos(t),-.86],[-.72,-.44,-.06],fall))
 q.wind=wind;q.ground=a.ground
 return q
}
