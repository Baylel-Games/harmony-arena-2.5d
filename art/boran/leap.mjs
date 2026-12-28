// Standalone film take. The engine supplies the ballistic root motion.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {at,add,sub,mix,go,mag,unit,orient,blend,spline,curve,ease,bell,rot} from '../rig/math.mjs'
import {dz,sculpt} from '../volume.mjs'
import {clips,pose,spine,solve,upright} from './motion.mjs'
import {charge,plasma} from './storm.mjs'
import {simulate,chains} from './chain.mjs'
import {body} from './body.mjs'
import {frame,dims,stormDims} from './bake.mjs'

const {abs,ceil,max,sin,cos}=Math
const root='out/boran/leap',fps=60,impact=78,last=120
const lerp=(a,b,t)=>a+(b-a)*t

// Pelvis (XYZ), spine pitch, shoulder yaw and roll. The hips lead on
// takeoff and continue compressing for four frames after the fists stop.
const torso=[
  [0,-1,-4,31,.3,.02,-.03],
  [6,-2,-9,25,.68,-.08,-.06],
  [11,-2.5,-13,17.5,1.02,-.17,-.1],
  [14,-1.7,-10,21,.84,-.15,-.08],
  [18,0,-3,36,.28,.05,.01],
  [23,1.4,-1,36.8,.07,.17,.08],
  [34,2,1.3,32,-.13,.26,.13],
  [48,.4,1.6,29,-.25,.17,.075],
  [56,-1,.1,30,-.31,.04,.04],
  [64,-1.6,-2,31.8,-.17,-.14,-.07],
  [71,-1,-4.7,30,.19,-.17,-.084],
  [76,.2,-8,26,.66,-.045,-.024],
  [78,.6,-10,22,.86,.02,.025],
  [82,1,-11,17.4,1.2,.07,.06],
  [86,.45,-10,18.3,1.11,.025,.02],
  [91,-.6,-10.4,16.3,1.15,-.03,-.034],
  [99,-1.4,-12,21,.95,-.065,-.076],
  [108,-1.5,-8,27,.56,-.075,-.04],
  [115,-1,-4,32.4,.28,.03,.015],
  [120,-1,-4,31,.3,.02,-.03]
]

// Swing angle from down through forward to overhead, extension, lateral
// reach, and flexion at the wrist. The elbows stay wide around the mane.
const sweep=[
  [0,.21,43,8,.03],[6,-.19,37,15,.45],[11,-.86,34,18,.5],
  [14,-.53,35,17,.47],[18,.36,42,15,.32],[24,1.36,44,12,.24],
  [32,2.38,43,8,.28],[42,3.01,42,2,.19],[49,3.24,43,-2,.12],
  [57,3.42,39,-4,.23],[62,3.29,40,-3,.27],[67,2.92,42,0,.24],
  [71,2.18,44,2,.15],[74,1.38,45,1,.04],[78,.48,44,-2,-.25]
]

function arms(f,l,yaw,k){
  const {s,shoulder}=l
  const stagger=s*bell(f,7,28,70,53)
  const [a,r,x,flex]=spline(f-1.6*stagger,sweep)
  const az=yaw*.53
  const swing=rot([s*x,r*sin(a),-r*cos(a)],az)
  // Keep the last tangent fast through the contact. Frame 80 below is
  // an extrapolation for the spline only. The physical grip stops at 78.
  const [width,depth,z]=spline(Math.min(f,impact),[
    [68,25,26,99],[71,23,42,82],[74,20,53,56],
    [76,18,47,32],[78,17,36,5.86],[80,16,24,-19]
  ])
  const plant=ease(f,66,74)
  const downstroke=[s*(width+k),depth,z]
  let fist=mix(add(shoulder,swing),downstroke,plant)
  const axis=rot([-s*.13,sin(a+flex),-cos(a+flex)],az)
  let grip=unit(mix(axis,[-s*.03,.08,-1],ease(f,73,78)))
  if(f>90){
    const [x,y,z]=spline(f-s*bell(f,90,98,115,104),[
      [90,17,36,5.86],[95,20,35,6.45],[101,26,30,9.3],
      [109,30,19,14.7],[116,27,11,16],[120,26,10,15]
    ])
    fist=[s*(x+k),y,z]
    grip=unit([-s*.12,.08+.25*bell(f,91,104,116),-1])
  }
  const pole=rot([s*1.14,-.84*cos(a),-.84*sin(a)],az)
  l.pole=mix(pole,[s*.95,-.86,.02],ease(f,71,79))
  l.fist=fist
  l.wrist=go(fist,grip,-5.7)
  l.knuckle=f>=impact&&f<=90
}

function legs(f,l){
  const {s}=l
  const air=bell(f,17,29,81,69)
  const tuck=bell(f,22,44,74,55)
  const toe=bell(f,14,20,34,24)
  const pitch=.46*toe+(.68+.19*s)*tuck+.17*air
  const heel=9.6*sin(pitch)+.55*ease(f,17,18)*toe
  l.ankle=add(l.ankle,[s*(2.5*air+3.4*tuck),-12*air+(9*s+4)*tuck+2.2*toe,
    heel+air*(3.7+1.3*s)+tuck*(4.5-2.2*s)])
  l.pitch=pitch
  l.footYaw+=s*(.12*air-.22*tuck)
  l.planted=f<18||f>=81
}

export function leap(f,storm=false){
  const p=upright(0,false),k=Number(storm)
  if(storm)charge(p,'idle',clips.idle,0,0)
  if(f===0||f===last)return solve(p)
  const weight=bell(f,0,9,last,105)
  const [x,y,z,pitch,yaw,roll]=spline(f,torso)
  const H=orient([x,y,z],-.46*yaw,.4*pitch,-.47*roll)
  const C=spine(H,pitch,yaw,roll)
  const gaze=curve(f,[0,-.17],[11,-.21],[19,-.37],[39,-.06],[58,.18],[74,.38],[81,.42],[94,.04],[113,-.21])
  const fold=ease(pitch,.24,1.17)
  const chin=add(C.p,rot([.8*roll,10+3.7*fold,10.3-7.9*fold],yaw*.46))
  const head=orient(chin,yaw*.22,gaze,-roll*.74)
  for(const l of p.limbs){
    const {s}=l,rest={...l}
    l.hip=at(H,7.35*s)
    l.shoulder=at(C,(18.25+2.4*k)*s,.42,1.1+3.7*bell(f,22,43,76,62)+roll*s*6)
    legs(f,l)
    arms(f,l,yaw,k)
    for(const key of ['hip','shoulder','pole','ankle','wrist','fist'])l[key]=mix(rest[key],l[key],weight)
    l.wrist=go(l.fist,unit(sub(l.wrist,l.fist)),5.7)
  }
  p.H=blend(p.H,H,weight)
  p.C=blend(p.C,C,weight)
  p.head=blend(p.head,head,weight)
  p.fold=fold*weight
  p.roar=.96*bell(f,28,46,87,73)
  p.blink=f>=79&&f<83
  p.breathe+=weight*(1.3*bell(f,10,41,79,63)-.81*bell(f,74,82,103))
  p.wave=2*f/last
  const gust=spline(f,[
    [0,0,0,0],[12,-1,2,3],[22,2,7,-6],[43,-3,11,-2],[57,-1,9,1],
    [72,3,7,7],[78,1,6,9],[83,-1,-3,-5],[90,1,1,2],[103,0,2,-1],[120,0,0,0]
  ])
  p.wind=add(p.wind,[weight*gust[0],weight*gust[1],weight*gust[2]])
  return solve(p)
}

export function take(storm){
  const poses=Array.from({length:last+1},(_,i)=>leap(i,storm))
  const {n,fps:rate}=clips.idle
  const idle=simulate(Array.from({length:n},(_,i)=>pose('idle',i/n,0,storm)),rate,true)[0]
  // Run free through impact. Match the idle only as the hands lift off.
  const links=simulate(poses.slice(0,93),fps,false,{start:idle})
  const recovery=simulate(poses.slice(92),fps,false,{start:links[92],end:idle})
  links.push(...recovery.slice(1))
  links[last]=idle
  return {poses,links}
}

function measure(clip,storm){
  let w=0,h=0,count=0
  const idle=pose('idle',0,0,storm)
  for(const [i,p] of clip.poses.entries()){
    if(i===0||i===last)assert.deepEqual(p,idle)
    for(const [j,l] of p.limbs.entries()){
      const near=(a,b,length,tol=.00001)=>assert(abs(mag(sub(a,b))-length)<tol,
        `Leap frame ${i} side ${l.s}: expected ${length}, found ${mag(sub(a,b))}`)
      near(l.hip,l.knee,16.8)
      near(l.knee,l.ankle,15.8)
      near(l.shoulder,l.elbow,21.5)
      near(l.elbow,l.wrist,21)
      near(l.wrist,l.fist,5.7)
      const {joints}=clip.links[i][j]
      near(joints[0],l.pin,0)
      for(let n=1;n<4;n++)near(joints[n],joints[n-1],4.1,.03)
      if(i>=impact&&i<=90)near(l.fist,[l.s*(17+Number(storm)),36,5.86],0)
      if(i===48)assert(l.fist[2]>p.head.p[2]+28)
    }
    const m=body(p)
    chains(m,clip.links[i],p)
    for(const [x,y,z] of m.points.concat(m.features.map(([q])=>q))){
      w=max(w,abs(x)); h=max(h,abs(y)); count=max(count,(1.1*z+.19)/dz)
    }
  }
  return [2*ceil(w+1),2*ceil(h+1),ceil(count)+1]
}

function bake(storm){
  const id=storm?'boran-storm-leap':'boran-leap',clip=take(storm)
  const [w,h,count]=(storm?stormDims:dims).leap=measure(clip,storm)
  console.log(id,w,h,count)
  const frames=clip.poses.map((_,i)=>{
    const vox=frame('leap',clip,i,storm)
    const file='sheets/'+id+'-'+i+'.png'
    sculpt(w,h,count,vox).png(root+'/'+file)
    return file
  })
  const emissive=storm?plasma.map(c=>[c>>16,(c>>8)&255,c&255]):[]
  return {id,w,h,count,indexed:true,paletteBank:storm?13:12,view:256,pos:[128,180],shadowSlice:1,
    lightScale:1,loop:frames.length/fps,fps,rate:120,solid:10,parts:[],paints:[{emissive,blink:[],frames,parts:[]}]}
}

if(path.resolve(process.argv[1]||'')===fileURLToPath(import.meta.url)){
  fs.mkdirSync(root+'/sheets',{recursive:true})
  const {refs,background}=JSON.parse(fs.readFileSync('assets/boran/objects.json'))
  const objects=[bake(false),bake(true)]
  fs.writeFileSync(root+'/objects.json',JSON.stringify({refs,background,objects}))
}
