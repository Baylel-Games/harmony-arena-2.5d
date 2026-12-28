// Playable Primal Leap. Unlike the cinematic take the leap has its own
// four-point load, a fixed flight interval and a short playable recovery.
// At 60 Hz toes leave on 13, hands land on 45, hips bottom out on 50.
import {add,sub,go,mix,unit,at,orient,blend,spline,curve,rot,ease,bell,mag} from '../rig/math.mjs'
import {spine,hinge} from './motion.mjs'
import {gait} from './fists.mjs'
import {cast} from './cast.mjs'

const launch=13,land=45,last=64
// Hips XYZ and yaw, then sternum pitch, yaw and roll. The lead shoulder
// switches on the way up. The spine unwinds before the arms on the dive.
const torso=[
  [0,-1,-3.6,31.4,-.04,.29,.02,-.03],
  [3,-3,-5,25,.03,.68,.18,-.12],
  [5,-3,-9,21,.14,1.04,.26,-.13],
  [8,-1,-14,14.4,.15,1.24,.13,-.04],
  [9,0,-13.7,14,.12,1.25,.09,-.02],
  [11,1,-7,22,.03,1.11,-.04,.02],
  [13,2,4,34,-.16,.83,-.27,.13],
  [16,3,7,37,-.29,.94,-.44,.2],
  [19,3.8,5,34,-.32,1.02,-.42,.19],
  [23,1,-1,31,-.23,.54,-.16,.09],
  [28,-3,-5,27,-.11,-.12,.22,-.13],
  [32,-4,-4,26,-.08,-.42,.32,-.21],
  [35,-3,-1,29,-.06,-.48,.29,-.18],
  [38,-1,3,33,.02,-.24,.14,-.07],
  [41,1,3,34,.1,.25,-.08,.04],
  [43,1,1,31,.1,.7,-.2,.09],
  [45,1,-4,23.5,.04,.99,-.14,.055],
  [47,1.4,-3,19,.01,1.19,-.04,.02],
  [50,2,-4,13.2,-.08,1.38,.13,.06],
  [52,1,-6,15,-.11,1.26,.17,.08],
  [55,-1,-10,21,-.15,.98,.14,.01],
  [57,-2,-9,23,-.1,.89,.06,-.08],
  [61,-2,-5,30,-.04,.39,-.06,-.05],
  [63,-1,-3.5,31.8,-.04,.27,.005,-.03],
  [64,-1,-3.6,31.4,-.04,.29,.02,-.03]
]
// The wrists lag the chest as the shoulders drag the hands off the floor.
// Reach, gather and raise the arms before the accelerated downstroke.
const flight=[
  [11,24,29,5.86],[12,26,29,9],[13,30,31,15],
  [15,39,48,28],[18,33,69,42],[20,27,64,52],
  [23,38,43,65],[26,50,12,74],[29,43,-17,84],
  [33,30,-33,94],[35,22,-33,99],[37,19,-22,102],
  [39,18,4,105],[41,19,39,92],[42,20,53,75],
  [43,22,57,51],[44,23,51,28],[45,22,39,5.86],[46,21,26,-19]
]
function forelimb(l,f,k){
  const {s,shoulder}=l
  const lag=s*bell(f,11,18,44,37)
  let [x,y,z]=spline(Math.min(land,f-1.23*lag),flight)
  if(f<5){
    ;[x,y,z]=spline(f-.45*s*bell(f,0,2,5),[[0,26,12,15],[2,31,22,11],[5,24,29,5.86]])
  }else if(f>54){
    ;[x,y,z]=spline(f+s*.65*bell(f,54,58,last),[
      [54,22,39,5.86],[57,27,33,8],[60,33,21,16],[63,26,13,16],[64,26,12,15]
    ])
  }
  const push=bell(f,12,17,26,21),rise=bell(f,21,29,43,38)
  const offset=add([s*(x+k),y,z],[lag*5,-lag*6,lag*3.4])
  const v=sub(offset,shoulder)
  l.fist=go(shoulder,unit(v),Math.min(47.1,mag(v)))
  l.pole=[s*(1.07+.42*rise),-.92+1.6*rise,.08-.66*push-.57*rise]
  const elbow=hinge(shoulder,l.fist,l.pole,21.5,26.7)
  const down=1-bell(f,12,17,45,41)
  const grip=unit(mix(unit(sub(l.fist,elbow)),[-s*.03,.08,-1],down))
  l.wrist=go(l.fist,grip,-5.7)
  l.knuckle=(f>=5&&f<=11)||(f>=land&&f<=54)
}
function hindlimb(l,f){
  const {s}=l
  // Drive off stationary toes. Both legs trail the hips, then one knee
  // pulls to the chest as the opposite leg loads for the landing.
  const air=bell(f,launch,18,s<0?48:49,42)
  const coil=bell(f,19,29,43,35)
  const toe=bell(f,9,13,23,17)
  const pitch=.69*toe+air*(.34+.42*coil+.13*s)
  const yaw=-.23*s-.15*s*air-.22*toe
  const axis=[0,9.3,-5.15]
  const pivot=sub(rot(axis,-.23*s),at(orient([0,0,0],yaw,pitch),...axis))
  const ground=add([s*15.3,-1.7+s*4.8,5.2],pivot)
  const flying=[s*(12+6*coil+2.7*s*air),-18-3*s+coil*(15+14*s),
    23+4*s+coil*(1-9*s)+4*bell(f,14,18,24)]
  l.ankle=mix(ground,flying,air)
  l.pitch=pitch
  l.footYaw=yaw
  l.planted=air===0
}
function action(f,storm){
  const p=gait(storm),k=+storm
  if(!f||f===last)return p
  const w=bell(f,0,3,last,61)
  const [x,y,z,hip,pitch,yaw,roll]=spline(f,torso)
  const H=orient([x,y,z],hip,.31*pitch,-roll*.43)
  const C=spine(H,pitch,yaw,roll)
  const fold=ease(pitch,.24,1.22)
  const chin=add(C.p,rot([0,10+4.4*fold,10.4-8.5*fold],yaw*.52))
  const gaze=curve(f,[0,-.17],[5,.02],[9,-.22],[14,-.36],[20,-.11],
    [28,.02],[36,-.09],[41,.26],[46,.54],[50,.78],[55,.06],[61,-.23],[64,-.17])
  const head=orient(chin,yaw*.28,gaze,-roll*.72)
  for(const l of p.limbs){
    const {s}=l,rest={...l}
    l.hip=at(H,7.35*s)
    const lift=3.9*bell(f,24,32,44,39)
    l.shoulder=at(C,(18.25+2.4*k)*s,.42,1.1+lift+s*roll*4)
    hindlimb(l,f)
    forelimb(l,f,k)
    for(const key of ['hip','shoulder','pole','wrist','fist'])l[key]=mix(rest[key],l[key],w)
    l.wrist=go(l.fist,unit(sub(l.wrist,l.fist)),5.7)
  }
  p.H=blend(p.H,H,w)
  p.C=blend(p.C,C,w)
  p.head=blend(p.head,head,w)
  p.fold=fold*w
  p.roar=.81*bell(f,10,14,24,17)+bell(f,26,34,53,45)
  p.blink=f>=46&&f<=49
  p.breathe+=1.24*bell(f,12,30,46,37)-.7*bell(f,0,9,13)-.82*bell(f,43,49,58)
  p.wave=2*f/last
  p.wind=add(p.wind,spline(f,[
    [0,0,0,0],[6,1,3,3],[10,-1,1,2],[14,2,10,-8],[20,3,12,-4],
    [29,-5,10,-2],[36,-1,9,1],[42,4,10,7],[45,2,11,12],[48,0,2,4],
    [51,-2,-3,-4],[56,-2,2,1],[61,1,1,-2],[64,0,0,0]
  ]))
  return p
}
export function primal(storm=false){
  return cast('primal',storm,last,7,action)
}
