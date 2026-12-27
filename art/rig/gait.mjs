import {O,at,add,tau,spline,curve,ease} from './math.mjs'
import {stance,join,take,rotatePose} from './skeleton.mjs'
const {cos,sin,min,max}=Math

// Ctrl footwork is a short, guarded step instead of a slow-motion run.
// On the supporting half, stride = slope of the foot curve, in world units.
export function step(hero,r,u){
  const saya=hero==='saya',t=u*tau
  const hips=[1.54*sin(t),1.01*cos(t*2),42.44-1.42*cos(t*2),.16+.2*cos(t),.056,-.066*sin(t)]
  const body=[.31-.23*cos(t-.26),saya?.133:.092,.04*sin(t+.43)]
  const look=[-.016+.038*cos(t),-.056+.027*sin(2*t-.44),-.036*sin(t)]
  const feet=[-1,1].map(s=>{
    const f=(u+(s<0?.5:0))%1
    const [y,z,pitch]=f<.5?[14-56*f,4.52,0]:
      spline(f,[[.5,-14,4.52,0],[.59,-16,6.51,.45],[.72,-3.85,10.07,.42],
        [.816,8.35,8.64,.15],[.93,15.91,5.55,-.26],[1,14,4.52,0]])
    return [[5.84*s,y,z],s<0?.41:-.1,pitch,0,[.26*s,1,0]]
  })
  const hands=r.hands.map(([w,pole],i)=>{
    const swing=(i?-1:1)*cos(t-.22)
    const v=saya?[.72*swing,4.51*swing,1.34*swing]:[1.16*swing,7.17*swing,3.8*swing]
    return [add(w,v),pole]
  })
  return stance(hero,{hips,body,look,feet,hands})
}
export function touch(hero,r){
  const saya=hero==='saya'
  return stance(hero,{...r,hips:[-.9,-1.66,37.83,.41,.13,.04],body:[.4,.33,.09],look:[.04,.04,.034],
    hands:saya?[[[-15.1,8.92,-7.77],[-1,-1,-1]],[[15.42,14.4,-5.7],[.7,-1,-1]]]:r.hands})
}
export function descend(hero,r,u){
  const upper=stance(hero,{...r,hips:[-.61,-1.11,44.11,.58,.03,-.034],body:[.56,.089,-.05]})
  const press=stance(hero,{...r,hips:[-.65,-2.15,33.69,.48,.21,.06],body:[.45,.49,.11],look:[.046,.13,.051],
    hands:hero==='saya'?[[[-16.35,7.97,-10.59],[-1,-1,-1]],[[14.36,15.22,-7.42],[.73,-1,-1]]]:r.hands})
  if(u<.19)return join(hero,touch(hero,r),press,ease(u,0,.19))
  if(u<.76)return join(hero,press,upper,ease(u,.19,.76))
  return join(hero,upper,stance(hero,r),ease(u,.76,1))
}
export function leap(hero,r,u){
  const f=curve(u,[0,3.5],[.22,7.75],[.49,11.67],[.72,16.9],[1,21])
  const p=take(hero,'leap',f)
  // Remove penetration of the pointed toe at launch. This motion is
  // relative to the game's ballistic height, not a second jump.
  const floor=Math.min(...p.limbs.flatMap(({shoe})=>[
    at(shoe,0,7.88,-3.86)[2],at(shoe,0,-2.62,-4.52)[2]
  ]))
  const grounded=rotatePose(p,O,0,0,[0,0,Math.max(0,-floor)])
  // Toe extension, then the Harmony airborne motion and a two-foot
  // receiving pose. The last sample also opens the landing clip.
  if(u<.167)return join(hero,stance(hero,r),grounded,ease(u,0,.167))
  if(u<.741)return grounded
  return join(hero,grounded,touch(hero,r),ease(u,.741,1))
}
