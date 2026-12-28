// Thunderclap. The rear toe stays planted while the lead leg lifts,
// stamps out and catches the advancing torso. Frame 19 is the contact.
import {add,sub,mix,at,orient,basis,blend,rot,mag,go,unit,ease,bell,spline,curve} from '../rig/math.mjs'
import {spine,solve} from './motion.mjs'
import {gait} from './fists.mjs'
import {cast} from './cast.mjs'

const last=48
// Pelvis position, pelvis heading, chest pitch, yaw, bank.
// Start by drawing in low, expand up over the supporting leg, then throw
// the sternum past the hips. The shoulders keep moving after palms meet.
const spineKeys=[
  [0,-1,-3.6,31.4,-.04,.29,.02,-.03],
  [4,-4,-7,21,.18,.79,.29,-.13],
  [6,-7,-9,20,.36,.78,.42,-.19],
  [9,-9,-10,26,.42,.18,.44,-.15],
  [12,-9,-9,31,.27,-.32,.27,-.1],
  [14,-7,-7,30,.09,-.36,.2,-.08],
  [16,-3,-1,28,-.19,-.07,.1,-.05],
  [18,1,6,25,-.33,.44,-.04,.035],
  [19,2,8,24,-.35,.67,-.08,.06],
  [20,2.4,8.6,23.5,-.35,.72,-.09,.07],
  [23,4,10,19,-.32,.98,-.16,.11],
  [25,4,10,18,-.3,1.04,-.2,.1],
  [28,3,7,20,-.26,.9,-.17,.08],
  [33,-1,2,25,-.13,.37,-.08,-.01],
  [36,-3,-2,28,-.04,.22,.02,-.04],
  [41,-4,-6,26,.06,.48,.13,-.09],
  [46,-1.7,-4,31.7,-.02,.27,.04,-.04],
  [48,-1,-3.6,31.4,-.04,.29,.02,-.03]
]
// Palm centre followed by the direction of the fingertips. Rotate the
// hand with the sweep so the palms face one another on the closing arc.
const sweep=[
  [0,26,13,15,-.18,.18,-1],
  [3,20,31,17,-.65,.53,-.56],
  [5,13,37,22,-.86,.42,-.23],
  [7,24,34,32,-.05,.95,-.22],
  [9,50,12,48,.85,.35,-.3],
  [11,60,-18,62,1,-.15,.07],
  [14,56,-42,73,.83,-.47,.36],
  [15,56,-42,74,.86,-.41,.4],
  [16,61,-22,73,.97,-.19,.25],
  [17,62,10,68,.93,.35,.19],
  [18,43,48,59,.55,.84,.18],
  [19,3.04,65,51,0,1,.3],
  [20,3.04,66,50.5,0,1,.3],
  [22,3.04,67,46,0,1,.28],
  [24,5.4,65,39,-.07,1,.28],
  [27,18,57,31,-.23,.99,.14],
  [31,39,42,27,-.05,.84,-.58],
  [35,47,19,29,.28,.45,-.91],
  [39,40,7,19,.17,.13,-1],
  [43,27,11,12,-.16,.26,-1],
  [46,25,15,16,-.23,.24,-1],
  [48,26,13,15,-.18,.18,-1]
]
function leg(l,f){
  const front=l.s>0,raise=bell(f,6,12,16,13),back=bell(f,34,39,44)
  const reach=bell(f,7,16,44,34)
  const toe=front?0:bell(f,13,20,34,25)
  const pitch=front?.47*raise-.24*bell(f,13,15,17)+.25*back:.78*toe
  const base=front?-.23-.19*reach:.23
  const yaw=base-.38*toe,anchor=[0,9.3,-5.15]
  const flat=rot(anchor,base),pivot=at(orient([0,0,0],yaw,pitch),...anchor)
  const pos=front?[15.3+5.4*reach,3.1+20*reach,5.2+15*raise+6*back]:[-15.3,-6.5,5.2]
  l.ankle=add(pos,sub(flat,pivot))
  l.footYaw=yaw
  l.pitch=pitch
  l.planted=!front||(raise===0&&back===0)
}
function action(f,storm){
  const p=gait(storm)
  if(f===0||f===last)return p
  const w=bell(f,0,3,last,43)
  const [x,y,z,hip,pitch,yaw,roll]=spline(f,spineKeys)
  const H=orient([x,y,z],hip,pitch*.23,-roll*.36)
  const C=spine(H,pitch,yaw,roll)
  const fold=ease(pitch,.29,1.19)
  const chin=add(C.p,rot([0,10+5*fold,10.6-8*fold],yaw*.6))
  const gaze=curve(f,[0,-.17],[5,.03],[11,-.34],[14,-.38],[17,-.14],[21,.19],[25,.39],[31,-.07],[37,-.24],[43,0],[48,-.17])
  const inhale=bell(f,6,13,20,15),press=bell(f,16,19,30,23)
  for(const l of p.limbs){
    const {s}=l,rest={...l}
    const t=f+s*(.54*bell(f,0,5,16,9)-.86*bell(f,23,30,46,36))
    const [a,b,c,ax,ay,az]=spline(t,sweep)
    l.hip=at(H,7.35*s)
    leg(l,f)
    l.shoulder=at(C,s*(18.35+2.35*storm-2.6*press),.5-2.7*inhale+4.4*press,1.27+2.6*inhale+2*press)
    const lead=bell(f,5,10,18,14)
    const target=[s*(a+2.1*storm*(1-press)),b+s*5.5*lead,c+s*4*lead]
    const v=sub(target,l.shoulder)
    l.fist=go(l.shoulder,unit(v),Math.min(46.7,mag(v)))
    // Let the heel of each palm turn inward. The fingers remain parallel
    // through contact while the thick metal shackles clear each other.
    const flex=bell(f,17,19,27,22)
    l.palmAxis=[s*ax,ay,az]
    l.wrist=go(l.fist,unit([s*(ax-.79*flex),ay,az]),-5.7)
    l.pole=[s*(.78+.48*press),-1-.46*inhale,.18-1.23*inhale-.39*press]
    l.open=bell(t,5,12,37,26)
    l.splay=bell(t,6,10,19,17)
    for(const key of ['hip','shoulder','pole','wrist','fist'])l[key]=mix(rest[key],l[key],w)
    l.wrist=go(l.fist,unit(sub(l.wrist,l.fist)),5.7)
  }
  p.H=blend(p.H,H,w)
  p.C=blend(p.C,C,w)
  p.head=blend(p.head,orient(chin,yaw*.37,gaze,-roll*.7),w)
  p.fold=fold*w
  p.roar=.38*inhale+bell(f,14,18,32,24)
  p.blink=f===21||f===22
  p.breathe+=1.36*inhale-.84*press-.81*bell(f,0,5,9)
  p.wave=f/last
  p.wind=add(p.wind,spline(f,[
    [0,0,0,0],[5,4,4,3],[11,-4,-5,-6],[15,-2,0,-1],[19,4,12,8],
    [23,2,5,4],[26,1,-2,1],[32,-2,-4,-5],[38,-1,3,3],[42,1,-1,2],[48,0,0,0]
  ]))
  return p
}
function pose(p){
  solve(p)
  for(const l of p.limbs)if(l.open){
    const axis=l.palmAxis?l.palmAxis.map(v=>-v):sub(l.wrist,l.fist)
    l.hand=basis(l.fist,axis,[1,-l.s*l.splay*1.52,0])
    // Transport the shackle with the palm as the forearm swings past
    // horizontal. A fixed world-X reference flips the pin at full spread.
    l.cuff=basis(l.cuff.p,l.cuff.z,[1,-l.s*l.splay*1.52,0])
    l.pin=at(l.cuff,l.s*7.6,0,-.7)
  }
  return p
}
export function clap(storm=false){
  return cast('clap',storm,last,9,action,pose,(l,dest,t)=>{
    l.open=(dest.open||0)*ease(t)
    l.splay=dest.splay||0
  })
}
