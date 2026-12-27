// Doom Bell. Retarget the turning footwork to a much slower wind-up,
// an airborne half-circle at full reach and a free-hand benediction.
import {bell,curve,ease,mix,unit,spline,add} from '../rig/math.mjs'
import {join} from '../rig/skeleton.mjs'
import {pose} from './motion.mjs'
import {vow} from './judgment-pose.mjs'

const {sin,cos,PI,max}=Math
function between(a,b,u) {
  const p=join('vigil',a,b,u)
  p.angle=unit(mix(a.angle,b.angle,u),a.angle)
  p.wind=Object.fromEntries(Object.keys(a.wind).map(k=>[k,a.wind[k]+u*(b.wind[k]-a.wind[k])]))
  return p
}

export function bellPose(f) {
  const t=curve(f,[0,58],[8,60],[15,66.8],[18,70],[23,75],[30,80],[37,85],[40,88],[44,94.5],[49,100],[60,126])
  let p=pose(t)
  if(f<14) p=between(pose(f*.94),p,ease(f,4,14))
  if(f>42) {
    const time=curve(f,[42,13],[47,20],[50,29],[53,38],[58,74],[60,96])
    p=between(p,vow(time),bell(f,42,50,60,52)*.86)
  }
  // Keep the landing low, but allow real foot clearance through the turn.
  const turn=bell(f,14,26,48,38)
  p.wind.back+=.22*turn
  p.wind.flick+=.30*sin((f-13)*.38)*turn
  p.wind.side+=.21*turn
  p.ground=f>21&&f<41?'run':'ground'
  return p
}

// Hilt and mace are hard constraints. Interior links lag the wrist in
// the direction of rotation. The renderer meters steel by arc length.
export function bellChain({marks,f}) {
  const eye=marks[6]
  const hang=add(eye,[-6.5,-1.7,-18])
  const [radius,z,drag,lift]=spline(f,[
    [0,20,24,0,-1],[6,42,15,12,-7],[10,87,56,22,10],
    [15,139,92,42,22],[19,252,74,57,9],[23,480,48,68,-7],
    [30,480,51,52,-10],[37,480,42,63,-7],[40,259,34,49,5],
    [44,107,15,29,12],[48,62,18,15,-5],[53,38,28,8,-4],[60,20,21,0,0]
  ])
  const turn=k=>(k-30)*PI/14
  const a=f<21?curve(f,[0,-.8],[6,-1.85],[11,-3.12],[14,-3.48],[18,turn(18)],[21,turn(21)],[23,turn(23)]):
    f<=39?turn(f):curve(f,[37,turn(37)],[39,turn(39)],[41,turn(41)],[44,3.56],[48,4.03],[55,4.62],[60,4.84])
  const u=bell(f,0,7,58,47)
  const head=mix(hang,[sin(a)*radius,cos(a)*radius,z],u)
  head[2]=max(head[2],10.45)
  return Array.from({length:23},(_,i)=>{
    const t=i/22
    const bend=sin(PI*t)*u
    const p=mix(eye,head,t)
    if(i>0&&i<22) {
      p[0]+=cos(a)*drag*bend
      p[1]-=sin(a)*drag*bend
      p[2]=max(1.7,p[2]+bend*lift)
    }
    return p
  })
}
