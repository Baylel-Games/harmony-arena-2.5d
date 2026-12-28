// Space pushes off at f10 and touches down at f46. A second press
// redirects the jump into a long aerial bound. The eight entries
// converge on f6, crest at f16 and plant the knuckles together on f30.
import {add,sub,go,mix,unit,at,orient,blend,spline,rot,ease,bell,mag} from '../rig/math.mjs'
import {spine,hinge,solve} from './motion.mjs'
import {gait} from './fists.mjs'
import {cast,take} from './cast.mjs'
import {settle} from './chain.mjs'

const {min,sin,cos}=Math
const lift=10,land=46,last=60,impact=30,release=36,recover=44
const neutral=[-1,-3.6,31.4,-.04,.29,.02,-.03,-.17]
// Pelvis XYZ and yaw, spine pitch, sternum yaw and bank, gaze.
// The hips uncoil first. The shoulder girdle swings one way on the
// ascent while the rear knee crosses in the opposite direction.
const jump=[
  [0,...neutral],[2,-3,-5,25,.16,.62,.22,-.13,-.01],
  [4,-4,-10,17,.24,1.08,.32,-.17,.08],
  [6,-2,-13,13.8,.12,1.26,.19,-.08,-.13],
  [7,0,-12,14,.01,1.24,.08,-.01,-.26],
  [9,1,-7,26,-.09,.98,-.15,.06,-.31],
  [10,2,-2,35,-.18,.78,-.31,.11,-.33],
  [13,4,3,38,-.31,.66,-.47,.21,-.26],
  [17,3,5,36,-.35,.49,-.52,.23,-.17],
  [22,1,1,32,-.25,.25,-.33,.16,-.02],
  [27,-3,-6,26,.11,.41,-.04,.01,.14],
  [30,-4,-8,24,.24,.68,.19,-.16,.22],
  [34,-3,-7,25,.31,.81,.39,-.21,.23],
  [39,1,-2,30,.16,.65,.41,-.07,.2],
  [42,3,1,34,.06,.57,.23,.09,.19],
  [44,3,1,32,.03,.72,.15,.13,.21],
  [46,2,-3,26,-.04,.94,.06,.12,.32],
  [48,0,-7,17,-.16,1.18,-.16,.04,.48],
  [50,-3,-10,14,-.21,1.24,-.23,-.09,.28],
  [53,-4,-11,19,-.16,.91,-.12,-.17,-.03],
  [56,-2,-7,28,-.04,.49,.09,-.07,-.24],
  [58,0,-4,32,.01,.24,.07,.02,-.22],[60,...neutral]
]
// Draw the knees and elbows in, then punch the right shoulder past
// the head. Counter-rotate the hips as the other arm sweeps forward.
const bound=[
  [0,-2,-5,28,.15,.46,.17,-.11,.16],
  [3,-4,-10,23,-.16,1.12,.41,-.24,.13],
  [4,-4,-12,22,-.23,1.24,.37,-.21,.04],
  [6,-1,-9,29,-.06,1.02,.03,-.05,-.27],
  [8,2,-5,34,.21,.92,-.43,.2,-.33],
  [11,3,-4,35,.28,1.08,-.57,.26,-.25],
  [14,2,-6,33,.18,1.19,-.4,.15,-.1],
  [16,0,-9,32,.02,1.25,-.16,.05,.02],
  [19,-3,-13,29,-.17,1.12,.22,-.12,.17],
  [22,-4,-14,28,-.29,.87,.49,-.23,.29],
  [25,-2,-10,32,-.17,.83,.37,-.19,.33],
  [28,2,-6,34,.02,.99,.09,-.02,.35],
  [30,2,-5,28,.11,1.1,-.12,.08,.51],
  [32,1,-5,19,.14,1.31,-.24,.06,.7],
  [34,-2,-7,13.4,.04,1.43,-.14,-.08,.54],
  [36,-3,-11,16,-.16,1.19,.03,-.13,.08],
  [38,0,-10,23,-.12,.8,.14,-.02,-.22],
  [41,2,-4,32.4,.03,.2,.1,.05,-.27],[44,...neutral]
]
const hands=[
  [0,26,13,15],[2,31,21,10],[4,24,26,5.86],[8,24,26,5.86],
  [9,25,26,9],[10,27,25,14],[13,33,27,22],[16,39,33,36],
  [21,44,31,57],[25,46,16,63],[29,46,10,55],[34,42,3,42],
  [38,39,2,31],[41,34,10,22],[44,28,22,14],[46,23,27,5.86],
  [52,23,27,5.86],[54,25,25,8],[57,33,17,17],[60,26,13,15]
]
// The leading fist reaches over the horizon while the other one
// sweeps close to the flank. The hands exchange leads over the crest.
const right=[
  [0,37,11,45],[4,29,25,20],[6,30,36,26],[8,30,55,43],
  [11,24,77,57],[15,26,70,53],[18,33,55,46],[22,40,22,32],
  [25,38,19,25],[28,31,34,17],[30,24,32,5.86],[31,22,28,-1]
]
const left=[
  [0,37,11,45],[4,32,14,20],[6,34,-1,22],[10,32,-21,31],
  [12,34,-17,29],[16,36,18,21],[20,29,57,38],[23,21,68,46],
  [25,23,66,42],[28,26,50,24],[30,24,32,5.86],[31,22,23,-4]
]
function fore(l,f,k,second){
  const {s,shoulder}=l
  let [x,y,z]=spline(f,second?(s<0?right:left):hands)
  const reach=second?bell(f,4,9,30,25):bell(f,10,19,44,37)
  if(second&&f>=impact){
    ;[x,y,z]=spline(f-s*.72*bell(f,36,39,recover),[
      [release,24,32,5.86],[38,27,27,10],[41,34,16,18],[44,26,13,15]
    ])
  }else if(!second){
    // One arm ahead and the other grazing the ribs before the cross-over.
    const twist=sin((f-11)*.19)
    y+=reach*s*twist*(17-7*ease(f,24,32))
    z+=reach*s*(12*twist-2)
    x+=reach*(s*6*cos(.19*f)-6*twist*twist)
    if(s<0&&f>43&&f<47)z+=3.8*bell(f,43,46,47)
  }
  const v=sub([s*(x+2*k),y,z],shoulder)
  l.fist=go(shoulder,unit(v),min(47.1,mag(v)))
  l.pole=[s*(1.06+.33*reach),-.96+.66*reach,.12-.7*reach]
  const elbow=hinge(shoulder,l.fist,l.pole,21.5,26.7)
  const grip=mix([-.05*s,.08,-1],unit(sub(l.fist,elbow)),.89*ease(z,9,38))
  l.wrist=go(l.fist,unit(grip),-5.7)
  l.knuckle=second?f>=impact&&f<=release:
    (f>=4&&f<=8)||(f>=land+(s<0?1:0)&&f<=52)
}

// One folded knee under the ribs against the opposite arm. Kick through
// behind the hip, then let the trailing leg swing past the lead on descent.
const kick=[
  [0,14,-13,20,.59],[4,20,1,16,.91],[6,16,-14,18,.74],
  [9,13,-30,20,1.04],[13,11,-36,28,1.26],[17,12,-31,31,1.08],
  [21,18,-16,27,.91],[25,20,2,17,.63],[29,17,-3,15,.53],[32,16,-7,11,.38]
]
function hind(l,f,second){
  const {s}=l
  const coil=second?0:bell(f,15,28,41,31)
  const touch=s<0?32:33
  const air=second?1-ease(f,touch-5,touch):bell(f,lift,16,land,40)
  const toe=second?.58*bell(f,touch-3,touch,touch+3):bell(f,6,lift,19,13)
  const [x,y,z,flex]=second?spline(f+2.3*s*bell(f,4,10,29,21),kick):
    [13+5*coil,-19+5*s+coil*(22+11*s),21-4*s+coil*(1-2*s),.42+.47*coil+.13*s]
  const pitch=.69*toe+air*flex
  const yaw=-.23*s-.17*s*air-.13*toe
  // Keep the ball of the foot fixed as the heel lifts or settles.
  const axis=[0,9.3,-5.15]
  const pivot=sub(rot(axis,-.23*s),at(orient([0,0,0],yaw,pitch),...axis))
  const ground=add([s*15.3,-1.7+s*4.8,5.2],pivot)
  l.ankle=mix(ground,[s*x,y,z],air)
  l.pitch=pitch
  l.footYaw=yaw
  l.planted=!air
}

function action(f,storm,second=false){
  const p=gait(storm),end=second?recover:last
  if((!f&&!second)||f===end)return p
  const w=(second?1:ease(f,0,3))*(1-ease(f,end-4,end))
  const [x,y,z,hip,pitch,yaw,roll,gaze]=spline(f,second?bound:jump)
  const H=orient([x,y,z],hip,.32*pitch,-roll*.28)
  const C=spine(H,pitch,yaw,roll)
  const fold=ease(pitch,.29,1.16)
  const shrug=second?bell(f,30,33,38,34):0
  const chin=add(C.p,rot([0,10+4*fold-3*shrug,10.6-7.9*fold-1.6*shrug],yaw*.45))
  const head=orient(chin,yaw*.28,gaze,-roll*.6)
  for(const l of p.limbs){
    const {s}=l,rest={...l}
    l.hip=at(H,7.35*s)
    // The upper arms close around the jaw as the impact subsides.
    l.shoulder=add(at(C,(18.3+2.35*storm-2*shrug)*s,.42,1.15),[0,6*shrug,5*shrug])
    hind(l,f,second)
    fore(l,f,+storm,second)
    for(const key of ['hip','shoulder','pole','wrist','fist'])l[key]=mix(rest[key],l[key],w)
    l.wrist=go(l.fist,unit(sub(l.wrist,l.fist)),5.7)
  }
  p.H=blend(p.H,H,w)
  p.C=blend(p.C,C,w)
  p.head=blend(p.head,head,w)
  p.fold=fold*w
  p.blink=second?f>=31&&f<=34:f===5||f===48||f===49
  p.roar=second?.94*bell(f,4,9,21,14)+.49*bell(f,26,30,37):.66*bell(f,7,11,23,15)+.43*bell(f,44,47,54)
  p.breathe+=second?-.85*bell(f,0,4,8)+1.2*bell(f,5,11,28,19)-1.05*bell(f,28,34,41):
    -.76*bell(f,0,6,10)+.9*bell(f,11,22,41,30)-.81*bell(f,44,50,56)
  p.wave=second?1+(f-recover)/30:f/30
  p.wind=add(p.wind,spline(f,second?[
    [0,0,4,0],[4,3,2,5],[7,-2,12,-8],[11,-6,16,-6],
    [15,1,14,-3],[19,4,11,2],[23,6,12,4],[26,1,11,6],
    [30,-4,12,13],[33,-2,-2,3],[35,2,-5,-6],[38,2,1,-3],
    [41,-1,2,-2],[44,0,0,0]
  ]:[
    [0,0,0,0],[4,2,3,3],[7,1,0,2],[11,-3,7,-8],[16,-6,9,-5],
    [22,-1,7,-2],[29,4,3,3],[36,5,6,6],[42,0,7,7],[46,-1,5,10],
    [49,-2,-1,2],[52,0,-3,-4],[56,3,2,-2],[60,0,0,0]
  ]))
  return p
}

// Continue the source pose during the gather. Blend the pelvis before
// the arms, so the shoulders can start the snap before the wrists follow.
function redirect(storm,anchor,f){
  const a=action(min(land,anchor+f),storm),p=action(f,storm,true)
  const w=ease(f,0,5),hand=ease(f,0,5.7)
  for(const key of ['H','C','head'])p[key]=blend(a[key],p[key],w)
  for(const key of ['fold','roar','breathe'])p[key]=(a[key]||0)*(1-w)+p[key]*w
  const delta=p.wave-a.wave
  p.wave=a.wave+(delta-Math.round(1-(recover+anchor)/30))*w
  p.wind=mix(a.wind,p.wind,w)
  for(const [j,l] of p.limbs.entries()){
    const src=a.limbs[j]
    for(const key of ['hip','shoulder','pole','ankle'])l[key]=mix(src[key],l[key],w)
    for(const key of ['pitch','footYaw'])l[key]=src[key]*(1-w)+l[key]*w
    const arc=sin(Math.PI*hand)
    // The lead hand arcs forward. Tuck the other close to the flank
    // and raise the elbow to clear the ribs before the acceleration.
    l.fist=go(mix(src.fist,l.fist,hand),[4*l.s,l.s<0?10:0,-5-2*l.s],arc)
    l.pole=go(l.pole,[0,-.1,.3],arc)
    const elbow=hinge(l.shoulder,l.fist,l.pole,21.5,26.7)
    const grip=unit(mix([-.05*l.s,.08,-1],unit(sub(l.fist,elbow)),.89*ease(l.fist[2],9,38)))
    l.wrist=go(l.fist,grip,-5.7)
  }
  return p
}

export function brace(storm=false){
  const out=cast('spring',storm,last,7,action)
  const {poses,links}=out.spring
  const main=Array.from({length:recover+1},(_,f)=>f===0?poses[30]:
    solve(f<6?redirect(storm,30,f):action(f,storm,true)))
  out.brace=take(main,links[30],links[0])
  for(let i=0;i<8;i++){
    const anchor=lift+5*i
    const frames=[poses[anchor],...Array.from({length:5},(_,j)=>solve(redirect(storm,anchor,j+1))),main[6]]
    const clip=take(frames,links[anchor],out.brace.links[6])
    clip.poses.pop()
    clip.links.pop()
    out['brace-'+i]=clip
  }
  for(const clip of Object.values(out))for(let i=1;i<clip.poses.length;i++){
    if(i===last||i===recover&&clip===out.brace)continue
    for(const [j,l] of clip.poses[i].limbs.entries())
      for(let n=0;n<6;n++)settle(clip.links[i][j].joints,[l.pin,l.wrist,l.fist],[])
  }
  return out
}
