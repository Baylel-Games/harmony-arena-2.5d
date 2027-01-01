// Ze, in world units. Standing profile: 0-8 paws; 6-21 haunches and
// brush tail; 15-38 waistcoat, arms and collar; 38-59 face; 52-81 ears.
// Sample local shapes twice per axis so diagonals survive voxelisation.
import {sculpt,dz,swatch} from '../volume.mjs'
import {pose,add,sub,mix,mul,unit,cross} from './pose.mjs'
const {sin,cos,PI,floor,round,abs,max,min} = Math
const cream=swatch('895536 af7851 d99d6c eebf89 f6d9a7 ffe9c3 fff7dc')
const honey=swatch('61322a 945031 bb6d37 d78b4e eeac6a f8ca88 ffdfac')
const ear=swatch('843633 ab4745 d56354 f08767 fca379 ffc191')
const coat=swatch('101924 182531 20373a 2b4946 466257 647763 819174')
const lapel=swatch('17222a 233036 344335 4b5a44 687657 8c9063')
const rust=swatch('411e22 662720 963f21 b95a2b da7033 f2964a ffc879')
const brass=swatch('48232a 7e4329 a76128 d18a34 f6b844 ffdf77 fff0b6')
const dark=swatch('160f1a 251a21 392324 55322a 744831 9a653e b58251')
const steel=swatch('1a2431 34485b 537183 7295a0 acd0cb dbebd8 fffff4')
const gem=swatch('052639 00505a 007476 00a490 26d7bc 83ffe2 d9fff5')
const ink=0x24151c, light=0xfffce4
export const emissive=[gem[5],gem[6]]

function brush(out) {
  const {w,h,count,col}=out, weights=new Uint8Array(col.length)
  const id=(x,y,z)=>[x,y,z]
  let bone=id, detail=0
  const v=sculpt(512,512,256,{col,place(x,y,z,c){
    const [a,b,k]=bone(x/2,y/2,z/2-64)
    const i=floor(a)+w/2, j=floor(b)+h/2, q=round(k/dz)
    if(q<0)return
    if(i<0||j<0||i>=w||j>=h||q>=count)throw Error('Ze pose exceeds stack '+[a,b,k])
    const index=(q*h+j)*w+i
    const score=round(100*(1-(a-floor(a)-.5)**2-(b-floor(b)-.5)**2-(k/dz-q)**2))+detail
    if(score>=weights[index]){col[index]=c;weights[index]=score}
  }})
  const pt=([x,y,z])=>[2*x,2*y,2*z+128]
  return {
    local(fn,priority=0){bone=fn||id;detail=priority},
    ball(p,x,y,z,c){v.ball(...pt(p),x*2,y*2,z*2,c)},
    rod(a,b,r,s,c,flat=false){v.rod(pt(a),pt(b),r*2,s*2,c,flat)},
    loft(rings,c){v.loft(rings.map(([z,x,y,r,d])=>[z*2+128,x*2,y*2,r*2,d*2]),c)},
    path(ps,c){v.chain(ps.map(p=>[...pt(p),p[3]*2]),c)}
  }
}

function ears(b,p) {
  const {loft,rod,path}=b
  for(const side of p.sides){
    b.local(side.ear)
    // Stretched cup with a curled pale edge, warm inner bowl, and dark tips.
    loft([[-2,0,0,2,1.6],[5,0,0,5.8,3],[13,0,0,7.3,3.4],
      [19,0,0,6,2.9],[25,0,.8,3.1,1.7],[30,0,1.6,.48,.45]],honey)
    loft([[0,0,1.1,2.1,1.8],[6,0,1.3,5.9,2.6],[13,0,1.5,7.2,2.45],
      [19,0,1.4,6,2.3],[25,0,1.9,3.3,1],[29,0,2,1,.45]],cream)
    loft([[2,0,2,1.5,1.7],[8,0,2.6,4.9,1.8],[14,0,2.5,5.5,2],
      [20,0,2.6,4.1,1.4],[26,0,2.4,.8,.76]],ear)
    for(const s of [-1,1])path([[s*1.4,3,2,1.6],[s*3.7,4,6,1.15],
      [s*5.7,3.8,12,.9],[s*5,3.55,18,1],[s*1,2.7,27,.5]],cream)
    rod([0,4,2],[1,4.7,9],1.8,.15,cream)
    if(side.s<0)for(const [x,z] of [[-5.9,11],[4.6,18],[4,21]]){
      const s=Math.sign(x)
      for(const y of [-1,3.6])rod([x-s*1.9,y,z],[x+s*2,y,z],1.25,1.15,brass)
      rod([x+s*2,3.6,z],[x+s*2,-1,z],1.15,1.15,brass)
      rod([x-s*1.8,4.6,z],[x+s*1.4,4.6,z],.51,.48,brass[5])
    }
  }
}

function face(b,p) {
  const {ball,path,rod,loft}=b
  b.local(p.head)
  loft([[-10,0,2,5,5],[-8,0,2,11,9],[-5,0,1,14.7,10.8],
    [0,0,0,14,11],[5,0,-.6,12.5,10.7],[9,0,-1,9.8,8.8],[12,0,-1,4.4,4.3]],cream)
  ball([0,-2,3],13.7,10.2,9.6,honey)
  // Whisker pads, forehead blaze and sideburn tips.
  for(const s of [-1,1]){
    ball([s*6.8,6.5,-3.4],8.2,6.1,5.9,cream)
    rod([s*11,4,-3],[s*16,1,-3.9],3.6,.4,cream)
    rod([s*10,4,-5],[s*14.9,2,-7.7],3.4,.4,cream)
    ball([s*6.5,6.4,3.1],6.2,4.5,5.3,honey)
  }
  loft([[-2,0,10,3.6,2.6],[3,0,9.5,2.6,1.9],[7,0,7,2.1,2.5],[11,0,3,1.2,2.3]],cream)
  for(const s of [-1,1]) {
    // Half-lidded eyes look up and out under a strongly angled brow.
    const x=s*6.6
    ball([x,10.5,1.3],4.7,1.9,2.42,0x532524)
    if(p.blink<.55){
      ball([x,11.15,1.2],4.4,1.86,1.78,ink)
      b.local(p.head,28)
      ball([s*6.1,12.83,.8],2.03,1.2,1.35,0xd6761c)
      ball([s*5.83,13.61,1.1],1.04,.95,1.4,ink)
      ball([s*5.45,14.48,1.42],.72,.7,.74,light)
      b.local(p.head)
    }
    const lid=p.blink*2.4
    rod([s*2.2,10.75,2.9-lid],[s*10.65,9.3,5.05-lid],1.55,2.05,honey)
    path([[s*2.2,11.75,1.85-lid,.79],[s*6.7,12.8,2.46-lid,.83],[s*11.4,10.8,3.36-lid,.58]],ink)
  }
  ball([0,10.5,-4.85],7.8,3.8,3.5,cream)
  for(const s of [-1,1])ball([s*2.65,12.25,-2.45],4.1,2.85,2.4,cream)
  b.local(p.head,32)
  path([[-9,12.4,-2.1,.63],[-7.5,13.48,-3.1,.67],[-4,14.57,-4.1,.65],
    [0,14.8,-3.85,.65],[3.4,14.8,-4.32,.65],[7.7,13.4,-3.4,.53]],ink)
  rod([3.3,15.1,-4.42],[3.8,14.7,-7.03],1.07,.31,light)
  ball([0,15,-1.9],1.75,1.17,1.14,ear)
  rod([0,15.5,-1.85],[0,15.29,-3.55],.9,.24,0xd06050)
  // Brass aviators sit high enough to show both eyes until Wild Rush.
  const g=p.rush?1.7:9
  b.local(p.head)
  for(const s of [-1,1]){
    path([[0,-12,g-2,1.65],[s*8,-10,g-2,1.7],[s*13,-4,g-2,1.86],
      [s*13,4,g-1,1.85],[s*9,p.rush?10:6,g,1.77]],dark)
    const a=[s*5.4,p.rush?10.9:5.4,g]
    const v=[s*.21,p.rush?.99:.70,p.rush?.04:.71]
    const ring=(k,end,r,c)=>rod(add(a,mul(v,k)),add(a,mul(v,end)),r,r,c,true)
    ring(-2,3,5.72,dark)
    ring(.25,3.75,5.32,brass)
    ring(2.5,4,4.08,0x532d21)
    ring(3.4,4.42,3.6,gem[1])
    ring(4.3,4.8,2.6,gem[2])
    const d=add(a,mul(v,4.88))
    rod(add(d,[-2,0,0]),add(d,[0,p.rush?0:-1.37,1.5]),.56,.64,gem[5])
  }
  rod([-1.8,p.rush?14:8,g+1],[1.8,p.rush?14:8,g+1],1,1,brass)
  path([[-1,0,10,2],[0,2,13,1.49],[1,1,15,.43]],cream)
}

function suit(b,p) {
  const {ball,rod,loft,path}=b
  // Cream haunches, long frock coat, rust waistcoat, lapels and watch.
  b.local(p.body)
  ball([0,0,.8],10.6,9.3,9.3,cream)
  ball([0,-.7,10],9.5,7.8,12,cream)
  loft([[2,0,-2,10.7,8.7],[8,0,-2,9.4,8.4],[14,0,-1.3,8.7,7.9],
    [20,0,-1,10.1,7.7],[23,0,-.5,6.9,5.6]],coat)
  loft([[4,0,6.4,4.5,3.35],[10,0,5.7,5.3,3.59],[20,0,4,5.6,3.6]],rust)
  for(const s of [-1,1]){
    path([[s*8.4,4.65,3,3.12],[s*7.1,4.5,11,3.27],[s*6,4,20,3.8]],coat)
    path([[s*8.3,3,21,2.5],[s*5.9,6.3,17,2.35],[s*3.5,8.25,12,.6]],lapel)
    rod([s*6,4.9,22],[s*1.5,7.65,18],1.76,1.2,cream)
    for(const z of [6,10,14])ball([s*6.1,8,z],.93,.88,1,brass)
  }
  rod([0,9.65,4.4],[0,8.47,16],.52,.61,rust[0])
  for(const z of [7,10,13,16])ball([.55,9.6,z],.76,.78,.7,brass)
  rod([-7,4,20],[7,9,4],.97,.92,dark)
  rod([6.8,9,4],[6.8,9,1.15],.62,.58,brass)
  ball([6.8,9.5,1.4],2.6,1.28,2.57,brass)
  ball([6.8,10.48,1.45],1.68,.73,1.68,gem)
  rod([0,-9.2,3],[0,-8.7,19],.69,.6,coat[1])
  rod([-7.1,-6.5,8],[7.1,-6.5,8],1.15,1.1,dark)
  // Striped white-tipped brush, with its own sway behind the hips.
  b.local()
  const tail=(t)=>add(p.hips,[6*p.tail*t,-4-17*t,(-3+7*p.lean)*sin(t*PI)+5*t*t])
  for(const [a,k,r,s,c] of [[0,.5,2.8,5.1,honey],[.5,.72,5.5,6.2,dark],
    [.72,.9,6.2,5.9,honey],[.9,1,5.7,4.6,cream]])rod(tail(a),tail(k),r,s,c)
}

function limb(b,p,arm) {
  const {s,hip,knee,foot,ankle,shoulder,elbow,paw,direction:d}=arm
  const {ball,rod,path}=b
  b.local()
  rod(hip,knee,4.6,3.15,cream)
  rod(knee,ankle,2.8,1.75,honey)
  ball(foot,2.84,4.17,1.95,cream)
  for(const i of [-1,0,1])ball(add(foot,[1.63*i,3.1-.33*abs(i),-.31]),.92,1.39,1.14,honey)
  rod(shoulder,elbow,4.55,3.74,coat)
  rod(elbow,paw,3.85,3.1,coat)
  rod(mix(elbow,paw,.49),mix(elbow,paw,.8),3.98,4.2,cream,true)
  rod(mix(elbow,paw,.77),paw,4.42,4.28,dark,true)
  ball(paw,4.28,4.46,4.23,dark)
  const axis=unit(cross(d,[0,0,1]))
  // Roll the wrists outwards. The three talons stay distinct head-on.
  const span=unit(add(axis,mul(cross(axis,d),s*.68)))
  const up=unit(cross(span,d))
  const local=(x,y,z)=>add(paw,add(mul(span,x),add(mul(d,y),mul(up,z))))
  b.local(local)
  // Broad brass knuckle bar with visible turquoise bosses, spaced blades
  // and a tapered bright edge. Fold the talons under the bar for the gallop.
  rod([-4,1,1],[4,1,1],2.58,2.58,brass)
  rod([-3,.1,3.2],[3,.1,3.2],1.45,1.45,brass)
  ball([0,.2,4.42],2.16,2.15,1.2,gem)
  ball([0,.1,5.16],.99,1.15,.69,gem[5])
  for(const i of [-1,0,1]){
    const x=4.02*i, length=arm.tether?0:(16.7-abs(i)*2.65)*p.claw
    rod([x,1.4,.3],[x,4.4,.76],1.75,1.4,brass)
    ball([x,2.1,2.5],1.04,1.04,.79,gem[4])
    if(length<2)continue
    const v=(u,dz,r)=>[x*(1+.54*u),4.3+length*u,.82+1.85*sin(PI*u)-3.8*u*u+dz,r]
    path([v(0,0,1.35),v(.43,0,1.33),v(.78,0,.92),v(1,0,.41)],steel)
    path([v(.09,.94,.59),v(.39,1,.62),v(.76,.5,.49),v(.96,.3,.34)],steel[6])
  }
}

export function frame(name,u) {
  const w=128,h=128,count=64
  const out={w,h,count,col:new Uint32Array(w*h*count)}
  const b=brush(out),p=pose(name,u)
  suit(b,p)
  for(const arm of p.sides)limb(b,p,arm)
  ears(b,p)
  face(b,p)
  return out
}
