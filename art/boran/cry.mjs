// War Cry. The hips change support ahead of each shoulder. The sternum
// gives on contact, then the back bows and both arms uncurl for the roar.
import {add,sub,mix,at,orient,blend,rot,mag,go,unit,ease,bell,spline,curve} from '../rig/math.mjs'
import {spine,solve} from './motion.mjs'
import {gait} from './fists.mjs'
import {cast} from './cast.mjs'

const end=78, beats=[12,23,33]
// Frame, pelvis xyz, hip yaw, chest pitch/yaw/bank.
const trunk=[
  [0,-1,-3.6,31.4,-.04,.29,.02,-.03],
  [4,-5,-6,22,.13,.86,.27,-.18],
  [7,-6,-5,24,.18,.45,.43,-.14],
  [10,-2,-2,31,.04,-.11,.22,-.03],
  [12,2,-1,30,-.14,-.2,-.18,.11],
  [14,5,-2,26,-.21,.09,-.42,.19],
  [17,7,-4,23,-.16,.33,-.52,.23],
  [20,6,-3,28,.02,.05,-.36,.14],
  [23,1,-1,31,.19,-.24,.17,-.12],
  [25,-3,-2,26,.21,.03,.44,-.21],
  [28,-5,-4,23,.12,.37,.53,-.23],
  [31,-2,-2,29,-.06,.02,.24,-.08],
  [33,2,0,31,-.17,-.22,-.18,.09],
  [35,5,-2,25,-.17,.04,-.34,.14],
  [38,4,-6,17,-.05,.81,-.19,.04],
  [39,3,-7,17,0,.83,-.1,.01],
  [41,1,-4,24,.06,.36,.02,-.05],
  [44,0,0,33,.08,-.28,.13,-.09],
  [47,-1,1,34,.04,-.41,.11,-.06],
  [51,0,1,31,-.03,-.21,-.05,.03],
  [56,3,3,25,-.12,.24,-.21,.13],
  [60,4,4,22,-.14,.42,-.22,.13],
  [64,1,1,24,-.07,.33,-.1,.04],
  [69,-4,-3,30,.05,.11,.08,-.09],
  [73,-3,-5,28,.02,.39,.09,-.07],
  [78,-1,-3.6,31.4,-.04,.29,.02,-.03]
]
// Work in the moving ribcage frame. Each hand describes a loop, leading
// with the elbow on the way out and hooking in towards its own pectoral.
const right=[
  [0,26,10,-42],[4,32,14,-30],[7,47,19,-6],[9,39,29,6],
  [10,29,33,5],[11,16,29,1],[12,8.7,18.3,-4.2],[13,9,18.5,-4.7],
  [15,16,25,-8],[18,33,26,-15],[22,44,12,-21],[25,50,5,-15],
  [28,48,21,0],[30,39,29,7],[31,29,33,6],[32,16,29,1],
  [33,8.7,18.3,-4.2],[34,9,18.7,-5],[36,14,22,-10],[39,19,18,-22]
]
const left=[
  [0,26,10,-42],[4,20,19,-33],[8,26,23,-28],[12,44,10,-23],
  [15,53,6,-12],[18,50,22,1],[20,42,29,7],[21,30,33,5],
  [22,16,30,.5],[23,8.7,18.3,-4.2],[24,9,18.6,-4.7],
  [26,16,24,-9],[29,34,25,-17],[33,45,13,-21],[36,33,19,-18],[39,16,20,-21]
]
const release=[
  [41,25,26,-12],[43,45,17,-6],[46,58,-4,-14],
  [49,55,-12,-22],[54,48,-10,-29],[59,42,1,-34],[63,36,13,-37],
  [69,23,17,-39],[73,26,8,-40],[78,26,10,-42]
]
for(const path of [left,right])path.push(...release)

function action(f,storm){
  const p=gait(storm)
  if(!f||f===end)return p
  const w=bell(f,0,4,end,72)
  const [x,y,z,hip,pitch,yaw,roll]=spline(f,trunk)
  const H=orient([x,y,z],hip,pitch*.2,-roll*.27), C=spine(H,pitch,yaw,roll)
  const fold=ease(pitch,.29,1.1)
  const ring=beats.reduce((v,k)=>v+bell(f,k-2,k,k+4,k+1),0)
  const bellow=bell(f,39,44,66,55),hitch=bell(f,33,38,43,39)
  const expand=bell(f,39,46,65,51)
  const shudder=Math.sin((f-42)*1.91)*bell(f,42,46,61,49)
  C.p[2]+=.46*shudder
  const chin=add(C.p,rot([0,10.1+4*fold+2*bellow,10.6-7.5*fold+2.6*bellow],yaw*.55))
  const gaze=curve(f,[0,-.17],[5,.13],[9,-.15],[13,-.41],[17,-.05],
    [20,-.16],[24,-.42],[28,-.04],[34,-.4],[39,.26],[42,-.24],
    [46,-.76],[50,-.64],[56,-.33],[61,-.04],[65,-.2],[73,-.08],[78,-.17])
  p.H=blend(p.H,H,w)
  p.C=blend(p.C,C,w)
  p.head=blend(p.head,orient(chin,yaw*.56+.05*Math.sin(f*.39)*bellow,gaze+.024*shudder,-roll*.64),w)
  p.blink=f===38||f===39||f===64
  p.fold=fold*w
  p.breathe+=1.29*expand-.92*ring-.97*hitch+.21*shudder
  p.roar=.32*ring+(.99+.068*shudder)*bellow+.21*bell(f,55,61,68)
  p.wave=f/end
  p.wind=add(p.wind,spline(f,[
    [0,0,0,0],[5,4,5,3],[10,-3,-5,-5],[13,8,-2,4],[17,0,4,2],
    [22,-4,-5,-3],[25,-8,2,6],[29,3,5,1],[33,7,-5,-4],[38,-1,7,5],
    [42,-4,-6,-6],[47,2,-11,-3],[52,4,-6,4],[60,0,1,3],[67,-4,-2,-3],[73,2,3,2],[78,0,0,0]
  ]))
  for(const l of p.limbs){
    const {s}=l,old={...l}
    // Widen the lead foot and transfer weight through the ball of the
    // rear foot, keeping that toe fixed through the upward thrust.
    const toe=s<0?.43*bell(f,40,46,54,49):0
    const step=s>0?bell(f,3,10,73,64):0
    const lift=s>0?bell(f,3,6,10)+.67*bell(f,64,69,73):0
    l.hip=at(H,7.35*s)
    l.footYaw-=.29*step
    l.pitch=toe+.31*lift
    const pivot=[0,9.3,-5.15]
    l.ankle=add(add(old.ankle,[8.2*step,6.4*step,8*lift]),sub(rot(pivot,l.footYaw),at(orient([0,0,0],l.footYaw,l.pitch),...pivot)))
    l.planted=!lift
    const t=f+s*bell(f,39,45,73,61)*.93
    const [a,b,c]=spline(t,s<0?right:left)
    const press=bell(a,0,8,36,13)
    l.shoulder=at(C,s*(18.35+2.35*storm-1.6*press),.5+3.4*press-3.1*expand,1.27+2.8*press+2.1*hitch-2*expand)
    const dest=at(C,s*(a+2*storm*(1-press)),b+storm*press*.85,c+.8*shudder)
    // Swing clear of the stones while the torso folds over the bent knees.
    dest[2]+=6*bell(f,0,4,8)+15*hitch+6*bell(f,55,61,68)
    const v=sub(dest,l.shoulder)
    l.fist=go(l.shoulder,unit(v),Math.min(46.3,mag(v)))
    const flex=bell(f,3,8,44,39)
    // Keep the cuff outside the fist and roll the knuckles in at impact.
    const wrist=unit([s*(.22+.81*press-.65*expand),-.19+.49*press-.67*flex*(1-press),1-.91*flex+.38*press-.31*expand])
    l.wrist=go(l.fist,unit(at({...C,p:[0,0,0]},...wrist)),5.7)
    l.pole=rot([s*(.79+.65*press),-.98+.78*press,.13-.89*flex-.21*expand],yaw)
    for(const k of ['shoulder','hip','fist','wrist','pole'])l[k]=mix(old[k],l[k],w)
    l.wrist=go(l.fist,unit(sub(l.wrist,l.fist)),5.7)
  }
  return p
}

export function cry(storm=false){
  return cast('cry',storm,end,8,action,solve)
}
