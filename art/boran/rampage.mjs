// Rampage. A short four-point load, three bounds on the right lead and a
// hard catch on the knuckles. The court advances +Y from frame 10 to 49.
import {add,sub,go,mix,unit,at,orient,blend,spline,rot,ease,bell,mag,tau} from '../rig/math.mjs'
import {spine,hinge} from './motion.mjs'
import {gait} from './fists.mjs'
import {cast} from './cast.mjs'
import {settle} from './chain.mjs'

// Three 192-unit bounds and a 24-unit skid. Match rampage.rs at each support.
const start=10,brake=49,end=61,period=13,step=192/period,coast=24
const {sin,cos,min,max}=Math
const ready=[-1,-3.6,31.4,-.04,.29,.02,-.03,-.17]
// Hip XYZ, pelvic yaw, chest pitch/yaw/bank, gaze. The right shoulder
// takes the load before the hips tip over the forearms. During the
// airborne phase the hips lead the twist back into the next landing.
const strike=[-1,-13,30,.09,1.42,-.64,-.29,-.12]
const load=[
  [0,...ready],[2,-3,-5,24,.23,.7,.33,-.14,.11],
  [4,-6,-10,19,.35,1.08,.44,-.23,.24],
  [6,-4,-14,14,.22,1.24,.05,-.3,.06],
  [7,-3,-13,14,.11,1.29,-.2,-.37,-.13],
  [8,-1,-10,19,-.03,1.21,-.44,-.4,-.23],
  [9,0,-10,26,.02,1.29,-.64,-.36,-.21],[10,...strike]
]
const stride=[
  [0,...strike],[2,-3,-14,35,.23,1.85,-.56,-.32,.15],
  [3,-4,-15,34,.21,1.75,-.41,-.26,.19],
  [5,-3,-16,26,.02,1.19,-.33,-.16,-.02],
  [7,1,-14,19,-.22,.96,-.41,-.11,-.19],
  [8,2,-12,20,-.26,.92,-.53,-.14,-.24],
  [10,3,-11,28,-.15,1.07,-.77,-.27,-.28],
  [11,2,-11,31,-.04,1.18,-.82,-.32,-.21],[13,...strike]
]
const stop=[
  [49,...strike],[51,-5,-11,26,.21,1.55,-.49,-.19,.25],
  [53,-3,-6,16,.22,1.49,-.28,-.12,.47],
  [54,-1,-6,14,.04,1.45,-.04,.01,.36],
  [56,3,-10,22,-.16,.93,.25,.19,-.02],
  [58,2,-7,31,-.12,.37,.18,.13,-.29],
  [59,0,-4,33,.01,.18,.03,.03,-.27],[61,...ready]
]

function hind(l,f,t){
  const {s}=l,d=(t+period-(s<0?6:7))%period
  // Hold the ball of the foot still on push-off. Fold the heel behind
  // the knee, then gather both feet under the passing rib cage.
  const pivot=(pitch,yaw,base)=>sub(rot([0,9.3,-5.15],base),at(orient([0,0,0],yaw,pitch),0,9.3,-5.15))
  const rest=[s*15.3,-1.7+s*4.8,5.2]
  const [y,z,pitch]=d<=2?[1.4-step*d,5.2,d===2?.35:0]:
    spline(d,[[2,1.4-step*2,8,.35],[3,-37,15,.88],[5,-41,24,1.18],[6,-37,27,1.16],
      [8,-22,21,.78],[10,1,14,.29],[11,6,10,.06],[12,5,7,-.15]])
  const tuck=bell(d,2,6,12,8),yaw=-s*(.14+.24*tuck)
  let ankle=[s*(11+3.1*tuck),y,z]
  if(d<=2)ankle=add(ankle,pivot(pitch,yaw,-s*.14))
  l.ankle=ankle
  l.footYaw=yaw
  l.pitch=pitch
  l.planted=d<=2
  if(f<start){
    const toe=.74*ease(f,4,8),u=ease(f,7,10)
    l.pitch=toe+(pitch-toe)*u
    l.footYaw=-s*.23+(yaw+s*.23)*u
    const launch=[s*14.1,s<0?-30.5:-37,s<0?24.8:27]
    l.ankle=mix(add(rest,pivot(toe,-s*.23,-s*.23)),launch,u)
    l.planted=!u
  }else if(f>brake){
    const u=ease(f,49,s<0?53:54)
    l.pitch*=1-u
    l.footYaw+=(-s*.23-yaw)*u
    l.ankle=mix(ankle,rest,u)
    l.planted=u===1
  }
}

function fore(l,f,t,k){
  const {s,shoulder}=l,right=s<0,d=(t+period-(right?0:1))%period
  const x=20.7+2.3*k,landing=right?46:29
  let [wide,y,z]=d<=3?[x,landing-step*d,5.86]:spline(d,[
    [3,x,landing-step*3,5.86],[4,x+2,landing-53,8.6],[5,x+6,landing-56,13],
    [7,x+12,landing-38,22],[9,x+9,landing-10,23],[11,x+3,landing+8,15.2],
    [12,x+.5,landing+7,9.3]])
  l.knuckle=d<=3
  if(f<start){
    const set=right?4:5,back=right?22:31
    ;[wide,y,z]=spline(f,[[0,26,13,15],[2,34,14,17],[set,x+3,back,5.86],
      [7,x+3,back,5.86],[8,x+6,back+2,9],[9,x+4,landing-7,15],
      [10,x,landing,5.86]])
    l.knuckle=f>=set&&f<=7
  }else if(f>=brake+(right?0:1)){
    // The last knuckle plants at speed. Cancel the final 24 units of
    // root travel using the same quadratic coast as the controller.
    const skid=coast*(1-(max(0,53-f)/4)**2),heel=(right?46:38)-coast,up=right?56:55
    ;[wide,y,z]=spline(f,[[49,x,heel,5.86],[up,x,heel,5.86],
      [58,32,21,12],[59,31,15,17],[61,26,13,15]])
    y+=coast-skid
    l.knuckle=f<=up
  }
  const line=sub([wide*s,y,z],shoulder)
  l.fist=go(shoulder,unit(line),min(47.2,mag(line)))
  l.pole=[s*(right?1.12:.9),-.87,.04+.42*bell(f,2,6,9,7)]
  const elbow=hinge(shoulder,l.fist,l.pole,21.5,26.7)
  const grip=mix([-.08*s,.045,-1],unit(sub(l.fist,elbow)),.71*ease(z,6,24))
  l.wrist=go(l.fist,unit(grip),-5.7)
}

function action(f,storm){
  const p=gait(storm)
  if(!f||f===end)return p
  const t=(f-start+period)%period,a=t*tau/period
  const weight=bell(f,0,3,end,58),drive=bell(f,7,10,55,49)
  const [x,y,z,hip,pitch,turn,roll,gaze]=f<start?spline(f,load):f<brake?spline(t,stride):spline(f,stop)
  const surge=bell(f,10,29,49)
  const yaw=turn-.12*surge
  const H=orient([x,y,z],hip,.36*pitch,-roll*.29)
  const C=spine(H,pitch,yaw,roll)
  const fold=ease(pitch,.29,1.1)
  const chin=add(C.p,rot([0,10.2+3.6*fold,10.7-7.15*fold],yaw*.21))
  p.H=blend(p.H,H,weight)
  p.C=blend(p.C,C,weight)
  p.head=blend(p.head,orient(chin,yaw*.13,gaze,-roll*.47),weight)
  p.fold=fold*weight
  p.blink=f===4||f===53||f===54
  p.roar=bell(f,6,10,56,49)*(.72+.18*cos(a-1)+.14*surge)
  p.breathe+=-1.1*bell(f,0,6,10)+drive*.83*sin(a-1)-.91*bell(f,49,54,58)
  p.wave=weight*(f-start)/period
  p.wind=add(p.wind,add([drive*2.7*sin(a),drive*(8+2.4*sin(a-.8)),drive*4.5*sin(a+.18)],
    spline(f,[[0,0,0,0],[4,2,1,3],[7,2,-1,-2],[10,0,0,0],[49,0,0,0],
      [51,-3,-6,3],[54,-1,-9,4],[57,4,0,-4],[59,1,2,-2],[61,0,0,0]])))
  for(const l of p.limbs){
    const {s}=l,rest={...l}
    l.hip=at(H,7.35*s)
    const advance=s<0?drive:0
    l.shoulder=add(at(C,s*(18.35+2.3*storm),.7,1.5),[0,7.5*advance,1.8*drive-7*advance])
    hind(l,f,t)
    fore(l,f,t,+storm)
    for(const key of ['hip','shoulder','pole','wrist','fist'])l[key]=mix(rest[key],l[key],weight)
    l.wrist=go(l.fist,unit(sub(l.wrist,l.fist)),5.7)
  }
  return p
}

export function rampage(storm=false){
  const out=cast('rampage',storm,end,7,action)
  const {poses,links}=out.rampage
  // The longer skid traps the last links between the cuff and the floor.
  // Give the constraints more iterations while the hands brake.
  for(let i=1;i<end;i++)for(const [j,l] of poses[i].limbs.entries())
    for(let n=0;n<(i>=brake?8:3);n++)settle(links[i][j].joints,[l.pin,l.wrist,l.fist],[])
  return out
}
