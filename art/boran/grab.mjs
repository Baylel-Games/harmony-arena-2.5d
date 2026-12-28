// Primal Grab, 60 Hz. The right hand is -X and the opponent is along +Y.
// Both branches leave the same contact pose. The hold and both exits share
// one loaded stance, including the rear toe pivot and the hanging links.
import {add,sub,mix,at,orient,blend,rot,mag,go,unit,ease,bell,spline,curve,basis,tau} from '../rig/math.mjs'
import {spine,hinge,solve} from './motion.mjs'
import {gait,cycle} from './fists.mjs'
import {simulate,settle,match} from './chain.mjs'

const fps=60
const rest=[-1,-3.6,31.4,-.04,.29,.02,-.03,-.17,0]
const contact=[3,6,21,-.57,.96,-.87,.14,.13,-.03]
const carry=[3,0,29,-.19,.01,-.26,-.17,-.35,.37]
const down=[-27,14,15,26,13,15]
const seize=[-3,84,34,41,-21,26]
const load=[-37,38,86,40,9,21]

// Pelvis xyz and yaw, chest pitch/yaw/bank, gaze pitch and yaw. An
// independent hand track keeps the opponent's centre on a smooth arc.
const clips={
  snatch:{
    last:28,
    body:[
      [0,...rest],[3,-5,-7,22,.20,.71,.37,-.14,.08,.14],
      [6,-8,-10,18,.48,.91,.98,-.31,.16,.13],
      [8,-7,-9,20,.43,.69,1.08,-.29,.04,.06],
      [10,-3,-5,25,.03,.35,.68,-.18,-.08,-.04],
      [12,1,2,24,-.47,.60,-.21,.04,.06,-.09],
      [14,...contact],[16,5,8,17,-.62,1.14,-1.03,.22,.26,-.05],
      [18,6,6,16,-.51,1.13,-.94,.18,.16,.03],
      [21,5,2,22,-.28,.68,-.58,.04,-.18,.19],
      [24,1,-2,31,-.08,-.08,-.24,-.25,-.53,.39],
      [26,2,-1,31,-.12,-.14,-.17,-.24,-.45,.42],
      [28,...carry]
    ],
    arms:[
      [0,...down],[3,-37,2,17,18,32,14],[6,-46,-22,27,19,49,26],
      [9,-51,-18,47,19,45,46],[11,-48,20,51,43,32,39],
      [12,-37,49,49,53,16,36],[13,-16,72,41,49,-6,32],
      [14,...seize],[16,-1,85,29,30,-26,20],[18,-6,80,27,24,-17,13],
      [21,-24,67,53,29,1,12],[24,-39,36,89,47,20,22],
      [26,-40,32,92,46,16,24],[28,...load]
    ],
    wind:[[0,0,0,0],[6,4,8,4],[10,-4,-1,-5],[14,-7,-11,5],[17,-3,3,7],[20,5,5,-2],[24,3,3,-8],[27,0,-1,-3],[28,0,0,0]]
  },
  // Load over the rear heel. The free hand reaches towards the throw
  // before the hips drive, then pulls sharply back to counter the launch.
  throw:{
    last:32,
    body:[
      [0,...carry],[3,1,-2,25,.12,.12,.11,-.23,-.27,.26],
      [6,-5,-6,24,.47,-.16,.65,-.31,-.21,.11],
      [8,-7,-7,26,.42,-.34,.92,-.34,-.16,.07],
      [10,-4,-5,31,.08,-.35,.69,-.22,-.18,.01],
      [12,1,0,33,-.43,-.04,.03,-.03,-.14,-.13],
      [14,5,7,27,-.67,.66,-.83,.21,.01,-.04],
      [16,6,8,20,-.77,1.01,-1.21,.36,.33,-.13],
      [19,6,6,16,-.74,1.21,-1.33,.33,.41,-.19],
      [22,3,3,17,-.56,1.13,-1.05,.26,.23,-.09],
      [26,-2,-2,25,-.13,.53,-.42,.09,-.11,.04],
      [29,-3,-5,31,.09,.19,.09,-.06,-.21,.02],[32,...rest]
    ],
    arms:[
      [0,...load],[3,-49,27,80,32,25,29],[6,-54,0,83,20,48,48],
      [8,-46,-23,91,9,53,62],[10,-36,-29,104,22,44,66],
      [11,-32,-12,110,39,35,57],[12,-28,20,110,52,21,43],
      [13,-20,52,97,51,-1,35],[14,-7,79,69,41,-21,29],
      [15,6,83,47,30,-29,25],[17,24,66,15,18,-32,23],
      [20,15,44,8,9,-20,16],[22,-7,36,9,17,-11,11],
      [25,-32,20,11,26,10,12],[29,-32,8,19,27,18,18],[32,...down]
    ],
    wind:[[0,0,0,0],[4,2,2,3],[8,6,7,1],[11,-3,3,-6],[14,-10,-11,5],[17,-4,4,11],[21,7,4,3],[26,1,-4,-6],[30,1,1,0],[32,0,0,0]]
  },
  miss:{
    last:16,
    body:[
      [0,...contact],[3,4,8,16,-.69,1.24,-1.14,.24,.31,-.12],
      [6,4,6,14,-.53,1.23,-.89,.16,.30,-.10],
      [9,0,1,19,-.22,.81,-.29,.04,.01,-.01],
      [13,-4,-5,29,.12,.19,.23,-.13,-.22,.05],[16,...rest]
    ],
    arms:[
      [0,...seize],[2,4,82,24,27,-25,19],[4,4,69,14,22,-19,10],
      [7,-12,50,8,22,3,10],[10,-27,23,11,27,20,14],
      [13,-31,10,19,31,20,19],[16,...down]
    ],
    wind:[[0,-7,-11,5],[3,-2,5,5],[7,4,3,1],[11,1,-4,-5],[16,0,0,0]]
  },
  letgo:{
    last:16,
    body:[
      [0,...carry],[3,3,1,27,-.28,.26,-.38,-.09,-.14,.34],
      [6,3,4,23,-.4,.60,-.52,.04,.11,.21],
      [9,3,5,20,-.35,.83,-.53,.15,.25,.13],
      [11,-1,0,21,-.16,.73,-.24,.11,.14,.03],
      [14,-3,-4,28,.06,.22,.11,-.04,-.23,.03],[16,...rest]
    ],
    arms:[
      [0,...load],[3,-35,47,77,39,9,17],[6,-25,59,52,36,2,13],
      [9,-14,62,31,31,-4,15],[11,-29,48,25,35,4,17],
      [14,-34,17,17,29,16,17],[16,...down]
    ],
    wind:[[0,0,0,0],[5,1,-4,4],[10,4,3,6],[14,-1,1,-3],[16,0,0,0]]
  }
}


// Short irregular struggles run through the planted support instead of
// hovering at the wrist. The root and knuckles never jump on wraparound.
function effort(f){
  const t=f*tau/30, a=Math.sin(t), b=Math.sin(2*t), c=Math.sin(3*t)
  const d=1-Math.cos(t), tug=b+.25*c
  const oscillate=(values,delta)=>values.map((v,i)=>v+delta[i])
  return {
    body:oscillate(carry,[a-.28*b,.56*b,-.94*d+.27*tug,.021*b,
      .063*d-.016*b,.048*a-.024*tug,.03*tug,.022*a+.028*b,.036*b]),
    arms:oscillate(load,[-1.85*a,.83*tug+.75*d,-2.05*d+1.27*tug,2*a+.73*b,2*tug,-2*d+.75*b]),
    wind:[-a-.32*b,.82*b,1.53*a-.5*c], wave:f/30,
    roar:.22+.18*d-.073*tug,spread:1,heel:.23,step:0,open:.23+.09*b,
    hoist:1,push:0,weight:1
  }
}

// Two quick, heavy footfalls. The pelvis takes the landing first, then
// the shoulder yields under the load. Keep the captive high while the
// free arm swings back and reaches across to balance the opposite knee.
export const haul={n:20,stride:96,fps:220*20/96}
function loaded(f){
  const {sin,cos}=Math
  const phase=f/haul.n,t=tau*phase,s=sin(t),swing=1-cos(t),dip=sin(2*t),lag=1-cos(2*t)
  const [x,y,z,hip,pitch,yaw,roll,gaze,look]=carry
  return {
    body:[x+2.55*s,y-.78*dip,z-3.05*dip-.33*lag,hip-.107*swing+.069*s,
      pitch+.074*lag+.046*dip,yaw+.115*swing-.069*s,roll+.062*s+.018*lag,
      gaze+.062*lag+.05*s,look-.1*swing],
    arms:[-37+1.68*s+.86*swing,38+.67*lag-1.6*s,86-1.83*dip-1.04*lag,
      40+2.9*s-3.25*swing,9+12*swing-7.5*s,21+3.3*swing-2*dip-.83*lag],
    wind:[-1.7*s,1.66*lag-.72*s,-2.36*dip+lag],wave:phase,
    roar:.22+.12*lag+.08*swing,open:.23+.055*s-.035*dip,
    hoist:1,push:0,weight:1
  }
}
function sample(name,f){
  if(name==='hold')return effort(f)
  if(name==='carry')return loaded(f)
  const clip=clips[name]
  const q={body:spline(f,clip.body),arms:spline(f,clip.arms),wind:spline(f,clip.wind),wave:f/clip.last}
  if(name==='snatch')return {...q,
    weight:ease(f,0,3),spread:ease(f,5,12),step:bell(f,5,9,12),
    heel:.82*bell(f,7,14,25,18)+.23*ease(f,17,25),
    push:bell(f,10,14,23,17),hoist:ease(f,18,24),
    roar:.62*bell(f,8,13,19,15)+.85*bell(f,18,23,28,25)+.22*ease(f,24,28),
    open:curve(f,[0,0],[6,.2],[10,.72],[12,1],[14,1],[16,.24],[18,.09],[23,.21],[28,.23])}
  if(name==='throw')return {...q,
    weight:1-ease(f,28,32),spread:1-ease(f,22,30),step:bell(f,22,26,30),
    heel:.23*(1-ease(f,0,6))+.89*bell(f,8,15,24,19),push:bell(f,10,14,21,17),hoist:1-ease(f,11,15),
    roar:.22*(1-ease(f,0,5))+bell(f,8,13,25,18),
    open:curve(f,[0,.23],[5,.09],[12,.11],[14,1],[16,1],[20,.76],[23,.41],[29,0])}
  if(name==='miss')return {...q,
    weight:1-ease(f,12,16),spread:1-ease(f,6,14),step:bell(f,6,10,14),
    heel:.82*(1-ease(f,3,11)),push:1-ease(f,3,9),hoist:0,
    roar:.62*(1-ease(f,1,7)),open:1-ease(f,0,5)}
  return {...q,
    weight:1-ease(f,12,16),spread:1-ease(f,8,15),step:bell(f,8,11,15),
    heel:.23*(1-ease(f,0,13)),push:bell(f,3,9,13),hoist:1-ease(f,0,8),
    roar:.22*(1-ease(f,0,7)),open:curve(f,[0,.23],[7,.21],[9,1],[11,1],[16,0])}
}

function stance(l,q){
  // The heel lifts about the ball of the foot without sliding. Take the
  // left foot out of the way first, then plant it to absorb the lunge.
  const rear=l.s<0,step=rear?0:q.step
  const base=rear?.23:-.23-.13*q.spread
  const yaw=rear?base-.43*q.heel:base
  const pitch=rear?.83*q.heel:.38*step
  const anchor=[0,9.3,-5.15],pivot=at(orient([0,0,0],yaw,pitch),...anchor)
  const pos=rear?[-15.3,-6.5,5.2]:[15.3+4.8*q.spread,3.1+13.5*q.spread,5.2+10*step]
  l.ankle=add(pos,sub(rot(anchor,base),pivot))
  l.pitch=pitch
  l.footYaw=yaw
  l.planted=!step
}

function jog(l,phase){
  // Seven intervals of support cancel root travel exactly. Both feet
  // leave the floor on the rebound. The rear ankle folds up under the
  // thigh, then opens as the knee comes through for heel contact.
  const age=(Math.round(phase*haul.n)+(l.s<0?10:0))%haul.n
  const r=Math.max(0,(age-7)/13),swing=Math.sin(Math.PI*r)
  // Recover the loaded side earlier to get a foot back under the wrist.
  const tuck=l.s<0?swing**2*(1+Math.cos(Math.PI*r)):0
  const pitch=swing*(.34+.63*Math.cos(Math.PI*r))-.22*tuck
  l.ankle=[l.s*(14.9+1.65*swing),1.1+haul.stride*((3.5-age)/haul.n+ease(r))+7.5*tuck,
    5.2+6.6*swing**1.4+9.1*Math.max(0,Math.sin(pitch))-.9*tuck]
  l.pitch=pitch
  l.footYaw=-l.s*(.24-.12*swing)
  l.planted=age<=7
}

function action(name,f,storm){
  const p=gait(storm),q=sample(name,f)
  const {weight:w,hoist,push,open}=q
  if(!w)return solve(p)
  const [x,y,z,hip,pitch,yaw,roll,gaze,look]=q.body
  const H=orient([x,y,z],hip,pitch*.23,-roll*.29)
  const C=spine(H,pitch,yaw,roll)
  const fold=ease(pitch,.29,1.18)
  const chin=add(C.p,rot([0,10.2+4.35*fold,10.7-7.9*fold],yaw*.52))
  p.H=blend(p.H,H,w)
  p.C=blend(p.C,C,w)
  p.head=blend(p.head,orient(chin,look,gaze,-roll*.72),w)
  p.wave=q.wave
  p.blink=(name==='snatch'&&f===18)||(name==='throw'&&(f===17||f===18))
  p.breathe+=q.roar-.56*fold*w
  p.wind=add(p.wind,q.wind)
  p.fold=fold*w
  p.roar=q.roar
  for(const l of p.limbs){
    const {s}=l,right=s<0,original={...l}
    if(name==='carry')jog(l,q.wave)
    else stance(l,q)
    l.hip=at(H,7.35*s)
    const up=right?hoist:0, thrust=right?push:0
    l.shoulder=add(at(C,s*(18.35+2.3*storm),.7+1.3*up,1.27+4.5*up+2.6*thrust),[0,2.8*thrust,0])
    // Let the elbow travel around the back with the rib cage while
    // cocking the hand. A fixed world-space pole flips as the wrist passes.
    l.pole=rot([s*(1+.28*thrust),-.81+.66*up,-.15-.7*thrust-.9*up],Math.max(0,yaw)*.94)
    const goal=q.arms.slice(right?0:3,right?3:6)
    goal[0]+=s*2.35*storm*(1-thrust)
    const line=sub(goal,l.shoulder)
    l.fist=go(l.shoulder,unit(line),Math.min(47.2,mag(line)))
    const elbow=hinge(l.shoulder,l.fist,l.pole,21.5,26.7)
    const forearm=unit(sub(l.fist,elbow))
    l.wrist=go(l.fist,forearm,-5.7)
    for(const key of ['hip','shoulder','pole','wrist','fist'])l[key]=mix(original[key],l[key],w)
    l.wrist=go(l.fist,unit(sub(l.wrist,l.fist)),5.7)
    if(right)l.open=open
  }
  solve(p)
  // Rotate the finger fan up toward the approaching opponent. Keep the
  // heel of the palm at the contact mark used to attach them in play.
  const hand=p.limbs[0]
  const fingers=basis(hand.fist,[-.14,-.38,-1],[.22,1,-.38])
  hand.hand=blend(hand.hand,fingers,open)
  hand.grasp=ease(open,.25,.98)
  return p
}

export function grab(storm=false){
  const rest=cycle(storm,'idle').links[0]
  const series=(name,n)=>Array.from({length:n},(_,i)=>action(name,i,storm))
  const guard=series('hold',30)
  const hold={poses:guard,links:simulate(guard,fps,true),fps}
  const poses=series('carry',haul.n)
  const out={hold,carry:{poses,links:simulate(poses,haul.fps,true),fps:haul.fps}}
  // Lead the links through their hanging pose at the hand-off. Blend
  // directions about the moving cuff, never the positions of the pins.
  for(const [i,row] of out.carry.links.entries()){
    const t=1-ease(Math.min(i,haul.n-i),0,7)
    if(t)for(const [s,chain] of row.entries())chain.joints=match(chain.joints,hold.links[0][s].joints,t)
  }
  for(const name of ['snatch','miss','throw','letgo']){
    const poses=series(name,clips[name].last+1)
    let start=hold.links[0],end=rest
    if(name==='snatch'){
      start=rest;end=hold.links[0]
      poses[28]=guard[0]
    }else if(name==='miss'){
      start=out.snatch.links[14]
      poses[0]=out.snatch.poses[14]
    }else poses[0]=guard[0]
    const links=simulate(poses,fps,false,{start,end})
    links[0]=start
    links[poses.length-1]=end
    out[name]={poses,links,fps}
  }
  for(const {poses,links} of Object.values(out))for(const [i,p] of poses.entries()){
    if(links[i]===rest)continue
    // At full acceleration the second link can fold against a pin.
    for(const [side,l] of p.limbs.entries())for(let j=0;j<4;j++)
      settle(links[i][side].joints,[l.pin,l.wrist,l.fist],[])
  }
  return out
}
