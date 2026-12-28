// A continuous performance at 60 Hz. The origin follows the feet along +Y.
// R = anatomical right (-X). Poses are cut into playable clips at 23 and 47.
import {add,sub,go,mix,unit,at,orient,blend,spline,curve,rot,ease,bell,mag} from '../rig/math.mjs'
import {clips,spine,hinge,solve,upright,gallop} from './motion.mjs'
import {charge} from './storm.mjs'
import {simulate,settle} from './chain.mjs'

const {sin,PI,min,max}=Math
const fps=60,second=23,third=47,impact=62,last=78
const lerp=(a,b,t)=>a+(b-a)*t
const series=(n,fn)=>Array.from({length:n},(_,i)=>fn(i))

// Hips lead the rib cage; don't rotate them as one rigid block.
// Frame, pelvis xyz, pelvis yaw, chest pitch/yaw/bank.
// The first contact drives down and through. The planted right fist
// becomes the support that drives the opposite shoulder up out of the dip.
const torso=[
  [0,-1,-3.6,31.4,-.04,.29,.02,-.03],
  [2,-4,-7,26,.36,.48,.41,-.04],
  [5,-9,-10,30,.46,-.14,1.03,-.31],
  [6,-7,-7,30,.12,-.045,.93,-.33],
  [8,0,1,25,-.61,.56,-.23,-.03],
  [9,3,4,23.5,-.79,.79,-.85,.16],
  [10,3.8,4.7,23,-.83,.81,-.89,.18],
  [12,6,6,20,-.81,.93,-1.05,.21],
  [15,6.2,3,17,-.6,1.06,-.93,.11],
  [18,2,1.4,19,-.21,.97,-.45,-.08],
  [21,-3,-1,22,.24,.89,.16,-.22],
  [23,-5,-3,21,.48,.79,.53,-.25],
  [26,-8,-7,17,.67,.91,.98,-.22],
  [28,-9,-8,16,.47,1.03,1.21,-.17],
  [29,-8,-5,17,.12,1.01,1.18,-.14],
  [31,-3,3,22,-.31,.78,.74,-.08],
  [32,0,5,26,-.46,.60,.36,.06],
  [33,.3,5.6,26.8,-.52,.55,.31,.09],
  [35,5.6,6,30,-.76,.29,-.47,.24],
  [38,8,-.4,32,-.83,-.18,-1.26,.34],
  [40,7,-4,30,-.7,-.23,-1.35,.27],
  [44,1,-7,21,-.3,.57,-.72,.1],
  [47,-2,-9,16,-.11,1.11,-.23,-.03],
  [49,-2,-10,15,-.04,1.16,-.08,-.06],
  [51,-1,-9,20,.02,.84,.04,-.05],
  [53,0,-6,32,.08,.23,.09,-.02],
  [56,1,-1,45,.13,-.39,.14,.08],
  [57,1.2,.1,46,.13,-.38,.13,.07],
  [59,1.4,2,41,.07,-.04,.055,.04],
  [61,1,2.1,30,-.07,.57,-.07,.01],
  [62,.6,-3,22,-.1,1.0,-.1,.02],
  [64,.1,-7,15,-.08,1.31,-.06,.04],
  [66,-.3,-9,14,-.05,1.36,-.04,.05],
  [69,-1,-11,19,.01,1.02,.04,.025],
  [71,-2,-10,20,.04,.97,.06,.02],
  [74,-3,-6,25,.03,.67,.095,-.05],
  [77,-1,-3,32,-.025,.27,.03,-.04],
  [78,-1,-3.6,31.4,-.04,.29,.02,-.03]
]

// An overhand punch: cock behind the ear, arc over the elbow, then drive
// the knuckles almost straight through the target. Leave the elbow soft.
// The shoulder keeps travelling through the two near-identical contact poses.
const right=[
  [0,-27,13,15],[2,-41,-3,27],[4,-42,-23,60],[5,-34,-26,76],
  [6,-30,-16,85],[7,-32,23,84],[8,-19,59,64],
  [9,-3,84,38],[10,-2,85,37.5],[11,0,85,36],[13,6,78,27],
  [15,1,61,17],[17,-14,40,9],[20,-26,23,5.86],[26,-26,23,5.86],[28,-26,19.875,5.86],
  [29,-26,16.671875,5.86],[30,-28,12,7.6],[32,-38,3,13],[35,-43,-5,27],
  [38,-21,23,33],[40,-18,32,28],[44,-27,35,12],
  [47,-25,29,5.86],[49,-25,29,5.86],
  [51,-41,18,19],[53,-56,-5,51],[55,-41,-22,96],[57,-22,-21,115],
  [59,-17,13,109],[60,-17,44,86],[61,-17,54,49]
]
// The left arm counterbalances the right, folds across the sternum,
// then opens knuckles-first, finishing above and outside the shoulder.
const left=[
  [0,25,13,15],[3,12,39,28],[5,7,48,37],[7,32,30,26],
  [9,48,2,20],[11,46,-12,23],[15,34,-23,37],[18,33,-16,43],
  [21,44,10,42],[23,28,30,38],[26,-5,43,33],[28,-21,44,23],
  [29,-24,43,22],[30,-21,49,26],[31,-12,60,35],
  [32,8,73,49],[33,11,74,50],[34,21,69,54],[36,54,49,66],
  [38,71,7,77],[40,61,-22,72],[42,50,-32,53],
  [44,54,-8,26],[46,38,19,10],[48,25,31,5.86],[49,25,31,5.86],
  [51,39,28,15],[53,57,4,47],[55,38,-21,93],[57,22,-24,114],
  [59,19,10,108],[60,18,40,87],[61,17,54,49]
]

function arm(f,l,k) {
  const {s,shoulder}=l
  let fist=spline(min(impact,f),[...(s<0?right:left),[62,s*17,36,5.86],[64,s*16,22,-62]])
  if(f>69){
    const [x,y,z]=spline(f-s*.72*bell(f,69,73,78),[
      [69,17,36,5.86],[72,22,33,7.3],[76,30,17,15],[78,26,12,15]
    ])
    fist=[s*x,y,z]
  }
  if(s<0 && f>=20 && f<=29)fist[1]=23-20*ease(f,26,34)
  fist[0]+=s*k*(1+1.6*bell(f,0,4,57,50))
  const brace=s<0?bell(f,13,17,34,29):0
  const down=max(1-ease(f,1,4),brace,bell(f,42,46,54,50),ease(f,58,62))
  const cock=s<0?bell(f,1,5,9,6):0
  const curl=s>0?bell(f,20,27,34,30):0
  const overhead=bell(f,51,55,61,57)
  const extension=s<0?bell(f,5,8,16,12):bell(f,29,32,43,38)
  const pole=[s*(1+.35*overhead+.28*curl),-.84+1.13*overhead+.62*curl-.43*cock,.02-.85*extension-.75*overhead-.53*curl]
  // Cap the target before solving. Excess reach must never pull a shoulder
  // socket off the rib cage. Ground supports are authored inside that limit.
  const length=mag(sub(fist,shoulder))
  if(length>47.2)fist=go(shoulder,unit(sub(fist,shoulder)),47.2)
  const elbow=hinge(shoulder,fist,pole,21.5,26.7)
  const line=unit(sub(fist,elbow))
  const grip=unit(mix(line,[0,1,s<0?-.3:.23],extension*.095))
  l.pole=pole
  l.fist=fist
  l.wrist=go(fist,unit(mix(grip,[-s*.03,.08,-1],down)),-5.7)
  l.knuckle=(s<0&&f>=20&&f<=29)||(f>=(s<0?47:48)&&f<=49)||(f>=impact&&f<=69)
}

// Subtract the same 18/20/12 units travelled by the playable combo.
// The support heel rises about its ball, rather than sliding straight up.
// Each foot gets its own landing, lift, and driven turn.
function foot(f,l) {
  const {s}=l
  const root=18*ease(f,3,11)+20*ease(f,26,34)+12*ease(f,56,64)
  const rear=s<0
  const stride=rear?[
    [0,-15.3,-6.5,.23],[9,-15.3,-6.5,.23],
    [16,-19,10,.42],[24,-19,10,.42],[31,-16,48,.09],
    [51,-16,48,.09],[55,-14,49,.24],[59,-17,48,.33],[62,-15.3,43.5,.23]
  ]:[
    [0,15.3,3.1,-.23],[1,15.3,3.1,-.23],[8,18,31,-.34],
    [33,18,31,-.34],[39,17,34,-.51],[52,17,34,-.51],
    [56,14,39,-.24],[60,18,53,-.37],[63,15.3,53.1,-.23]
  ]
  const [x,y,base]=spline(f,stride)
  const spring=rear?bell(f,51,56,62,57):bell(f,52,57,63,58)
  const lift=rear?8*bell(f,9,12,16)+10*bell(f,24,28,31)+20*spring:
    11*bell(f,1,5,8)+4*bell(f,33,36,39)+16*spring
  const toe=rear?bell(f,4,9,14,10)+.47*bell(f,19,23,29):bell(f,26,32,38,34)
  const pitch=.69*toe+.58*spring
  const yaw=base-.42*toe
  const anchor=[0,9.3,-5.15]
  const flat=rot(anchor,base),pivot=at(orient([0,0,0],yaw,pitch),...anchor)
  l.ankle=add([x,y-root,5.2+lift],sub(flat,pivot))
  l.pitch=pitch
  l.footYaw=yaw
  l.planted=lift<.001
}

export function gait(storm,name='idle',u=0){
  const p=name==='run'?gallop(u):upright(u,false)
  if(storm)charge(p,name,clips[name],u,0)
  return p
}

function action(f,storm) {
  const p=gait(storm),k=+storm
  if(!f||f===last)return p
  const w=bell(f,0,2.4,last,74)
  const [x,y,z,hipYaw,pitch,yaw,roll]=spline(f,torso)
  const H=orient([x,y,z],hipYaw,.27*pitch,-.25*roll)
  const C=spine(H,pitch,yaw,roll)
  const fold=ease(pitch,.24,1.22)
  const chin=add(C.p,rot([0,10+4.3*fold,10.4-8.5*fold],yaw*.55))
  // Lead with the eyes; let the jaw, cape of hair and cuffs follow the hit.
  const gaze=curve(f,[0,-.17],[5,-.05],[8,.11],[12,.31],[16,.24],[23,-.08],
      [29,-.23],[34,-.2],[39,-.02],[48,.14],[56,-.27],[61,.39],[65,.71],[72,-.03],[78,-.2])
  const head=orient(chin,yaw*.37,gaze,-roll*.77)
  for(const l of p.limbs){
    const {s}=l,rest={...l}
    l.hip=at(H,7.35*s)
    const lift=bell(f,50,55,62,57)*3.7
    const thrust=s<0?bell(f,6,9,15,12):bell(f,29,32,40,35)
    l.shoulder=add(at(C,(18.25+2.4*k)*s,.42,1.1+lift),[0,2.3*thrust,0])
    foot(f,l)
    arm(f,l,k)
    for(const key of ['hip','shoulder','pole','wrist','fist'])l[key]=mix(rest[key],l[key],w)
    l.wrist=go(l.fist,unit(sub(l.wrist,l.fist)),5.7)
  }
  p.H=blend(p.H,H,w)
  p.C=blend(p.C,C,w)
  p.head=blend(p.head,head,w)
  p.fold=fold*w
  p.roar=.81*bell(f,4,9,19,11)+.87*bell(f,28,33,44,37)+bell(f,49,56,71,63)
  p.blink=f>=64&&f<=66
  p.breathe+=p.roar-.6*bell(f,13,16,24)-.8*bell(f,61,65,75)
  p.wave=2*f/last
  p.wind=add(p.wind,spline(f,[
    [0,0,0,0],[5,4,4,-3],[9,-7,8,7],[13,-3,4,2],[18,4,-3,-4],
    [27,4,2,2],[32,-5,6,-6],[37,-7,1,-2],[42,4,-1,4],[48,3,4,2],
    [55,-1,5,-8],[59,1,4,-3],[62,0,8,11],[65,-2,-3,3],[70,1,2,-3],[78,0,0,0]
  ]))
  return p
}

// Operate on targets before IK. Plant the rear foot before the lead foot
// steps out. During a gallop the last supporting knuckle pushes off late.
export function transition(a,b,u,feet,exiting=false){
  if(!u)return a
  if(u===1)return b
  const w=ease(u),v=ease(u,0,.95),arc=sin(PI*w)
  const p={...a}
  for(const key of ['H','C','head'])p[key]=blend(a[key],b[key],w)
  for(const key of ['fold','roar','breathe'])p[key]=lerp(a[key]||0,b[key]||0,w)
  p.wave=lerp(a.wave||0,b.wave||0,w)
  p.wind=add(mix(a.wind,b.wind,w),[0,2*arc,-arc])
  p.limbs=a.limbs.map((src,i)=>{
    const dest=b.limbs[i],l={...src}
    for(const key of ['hip','shoulder','pole'])l[key]=mix(src[key],dest[key],w)
    const goal=feet[i],contact=a.fold===1?1/3:.45
    const step=ease(u,i?contact:0,i?1:contact)
    l.ankle=mix(src.ankle,goal.ankle,step)
    const moving=sub(goal.ankle,src.ankle)
    const height=sin(PI*step)*min(src.planted?3.9:.8,.45*Math.hypot(...moving))
    l.ankle[2]+=height
    for(const key of ['pitch','footYaw'])l[key]=lerp(src[key],goal[key],step)
    l.planted=height<.001&&(step===0?src:goal).planted
    const push=i&&src.knuckle
    const hand=push?ease(u,2/9,.95):v
    l.knuckle=src.knuckle&&hand===0
    const swing=push?sin(PI*hand):arc
    l.fist=add(mix(src.fist,dest.fist,hand),[l.s*swing*3,swing*(exiting?3:1.6),swing*2])
    const grip=mix(sub(src.fist,src.wrist),sub(dest.fist,dest.wrist),hand)
    l.wrist=go(l.fist,unit(grip),-5.7)
    return l
  })
  return p
}

export function cycle(storm,name){
  const {n,fps}=clips[name]
  const poses=series(n,i=>solve(gait(storm,name,i/n)))
  return {poses,links:simulate(poses,fps,true)}
}

export function fists(storm=false){
  const idle=cycle(storm,'idle'),run=cycle(storm,'run'),rest=idle.links[0]
  const poses=series(last+1,f=>solve(action(f,storm)))
  const links=simulate(poses.slice(0,70),fps,false,{start:rest})
  links.push(...simulate(poses.slice(69),fps,false,{start:links[69],end:rest}).slice(1))
  // Violent changes in direction can fold a loose link against the cuff.
  for(let i=1;i<last;i++)for(const [j,l] of poses[i].limbs.entries())
    settle(links[i][j].joints,[l.pin,l.wrist,l.fist],[])
  links[last]=rest
  const segment=(lo,hi)=>({fps,poses:poses.slice(lo,hi+1),links:links.slice(lo,hi+1)})
  const clips={right:segment(0,second),backhand:segment(second,third),slam:segment(third,last)}
  function bridge(name,start,end,raw,exit=false){
    const n=exit?10:9
    const frames=series(n+1,i=>solve(raw(i,i/n)))
    const rows=simulate(frames,fps,false,{start,end})
    // The clevis can turn through a right angle while matching two
    // moving wrists. Relax the matched chain against the new grip.
    for(let i=1;i<n;i++)for(const [j,l] of frames[i].limbs.entries())
      settle(rows[i][j].joints,[l.pin,l.wrist,l.fist],[])
    rows[0]=start
    rows[n]=end
    const len=exit?n+1:n
    clips[name]={fps,poses:frames.slice(0,len),links:rows.slice(0,len)}
  }
  for(const [name,lo,hi] of [['right',0,second],['backhand',second,third],['slam',third,last]]){
    if(name!=='slam')bridge(name+'-out',links[hi],rest,(_,u)=>
      transition(action(hi,storm),gait(storm),u,poses[0].limbs,true),true)
    if(lo)bridge('idle-'+name,rest,links[lo+9],(i,u)=>
      transition(gait(storm),action(lo+i,storm),u,poses[lo+9].limbs))
  }
  for(let j=0;j<4;j++){
    const offset=j*run.poses.length/4
    bridge('run-right'+(j?'-'+j:''),run.links[offset],links[9],(i,u)=>
      transition(gait(storm,'run',(offset+i)/run.poses.length),action(i,storm),u,poses[9].limbs))
  }
  return clips
}
