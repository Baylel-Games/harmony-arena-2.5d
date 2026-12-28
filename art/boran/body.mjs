import {at,add,mix,mul,sub,tau,X,basis,blend} from '../rig/math.mjs'
import {Mesh,shade} from '../rig/mesh.mjs'
import {lock,fur,ink,hide,face} from './mane.mjs'
import {stormArms} from './storm.mjs'
const {cos,sin,abs}=Math
const pec=0x68484a, shadow=0x3f2930, gold=0xc38d40, rim=0xf5c263
function bone(m,a,b,keys,c,x=X){
  const frame=basis(a,sub(b,a),x)
  m.sections(keys.map(([u,...r])=>[{...frame,p:mix(a,b,u)},...r]),c,13)
  return frame
}
function stroke(m,pts,c=0xa98bff){
  for(let i=1;i<pts.length;i++)m.line(pts[i-1],pts[i],c)
}
function core(m,p){
  const {C,H,breathe:b}=p
  const neck=basis(H.p,sub(C.p,H.p),mix(C.x,H.x,.5))
  const rings=[
    [-.3,4,5],[-.18,10,7.6],[0,11.3,8.05],[.21,10.36,8.65],
    [.38,11.28,8.94],[.56,14.18,9.78],[.78,18.05,11.29],[.96,19.5,11.85],
    [1.18,17.4,10.45],[1.41,12.5,8],[1.47,5,4]
  ]
  m.sections(rings.map(([r,x,y])=>[
    basis(mix(H.p,C.p,r),neck.z,mix(H.x,C.x,r)),x+Math.max(0,r)*b*.25,y]),
    (u,v)=>v>.11&&v<.39&&u<.72?shadow:ink,22)
  m.oval(at(C,0,-5,2),18.1,8.37,11.54,fur,C,15,9)
  for(const s of [-1,1]){
    const q=(x,y,z)=>at(C,x*s,y,z)
    m.oval(q(9.9,-4.5,-4.1),8.43,7.46,11.4,fur,C,13,9)
    // Taper abdomen below the pectoral shelf. Ribs twist away from the hips.
    for(let i=0;i<3;i++){
      const F=blend(H,C,.28+i*.16)
      const mid=mix(H.p,C.p,.27+i*.167)
      m.oval(at({...F,p:mid},s*(3.46+.33*i),8.56+i*.54,-.7),3.7+i*.42,2.4,3.8,shade(hide,.81+.055*i),F)
      lock(m,[q(14.55,0,-3-i*4),q(14.5,2,-6-i*4),q(12,6,-11-i*4),q(8,7.5,-15-i*4)],
        3.14,3.7,fur,C.y)
    }
    const peck=basis(q(8.7,8.32+.25*b,-3.3),add(C.z,mul(C.x,-.19*s)),C.x)
    m.oval(peck.p,9.8,5.25+.3*b,6.8+.36*b,pec,peck,16,10)
    // A short fork on each pectoral. Brightest at the shoulder.
    const vein=(x,z)=>at(peck,x*s,(5.64+.3*b)*Math.sqrt(1-(x/9.8)**2-(z/6.8)**2),z)
    stroke(m,[vein(-5.4,-1.7),vein(-2.2,-.12),vein(-.74,-.45),vein(2.5,1.65)],0x9a71e2)
    stroke(m,[vein(2.5,1.65),vein(3.78,1.13),vein(7.42,3.58)],0xd3aaff)
    stroke(m,[q(7,-12.1,-3),q(11,-12.4,-.23),q(13,-11.99,-1),q(15.6,-10,1.82)],0x855de3)
  }
  m.oval(at(H,0,0,-.8),11.75,8.1,6.4,ink,H)
}
function legs(m,l){
  const {s,hip,knee,ankle,foot:F}=l
  const T=bone(m,knee,hip,[[-.18,3.8],[0,6.12,6.45],[.36,8.22,7.3],[.62,8.54,8.02],
    [.97,7.17,7.8],[1.24,4.7]],fur)
  m.oval(at({...T,p:mix(knee,hip,.56)},s*2,2,0),6.4,6.25,9.4,0x2a2c46,T)
  m.oval(knee,6.43,6.3,5.7,fur,T)
  const leg=bone(m,ankle,knee,[[-.12,3.65],[.05,4.26],[.32,5.29,5.68],[.62,6.3,6.7,0,-1.35],
    [.85,6.06],[1.12,4.7]],ink)
  const q=(x,y,z)=>at(leg,s*x,y,z)
  lock(m,[q(3,-1,12),q(6,.5,10),q(6,1,7),q(4.5,2,1.3)],2.3,2.5,fur,leg.y)
  const a=(x,y,z)=>at(F,x*s,y,z)
  m.oval(a(0,0,-.33),4.57,5,4.83,0x332432,F)
  m.oval(a(.34,3,-2.15),6.29,8.36,3.12,0x493039,F,13,7)
  for(let i=0;i<4;i++){
    const x=-2.66+2.63*i,y=9.76-.37*i
    m.oval(a(x,y,-3.49),1.65,3.14,1.66,hide,F,8,5)
    m.oval(a(x,y+1.79,-2.88),.92,1.14,.79,ink,F,7,4)
  }
  m.oval(a(-4.29,6.45,-3),2.1,3.78,2,hide,F,9,6)
}
function cuff(m,l){
  const {cuff:F,s}=l
  const q=(x,y,z)=>at(F,s*x,y,z)
  m.loft(F,[[-2.85,5.97],[-2.32,7.23],[-1.71,7.34],[-1.45,7.01],[1.35,7.2],
    [1.64,7.68],[2.43,7.6],[2.96,6.88]],(u,v,i)=>shade(
      [0x734628,gold,rim,0x805326,0xa46e30,gold,rim,0xad7935][i],.98+.11*cos(v*tau*6)),16)
  for(const a of [1.04,2.11,3.14,4.18,5.23]){
    const t=q(7.16*cos(a),7.16*sin(a),0)
    m.oval(t,1.15,1.15,1.35,0xf4be69,F,7,4)
  }
  // Old hammer marks in the casting.
  stroke(m,[q(2,7.13,-1.7),q(2.7,6.82,.2),q(2.31,7.08,1.45)],0x684026)
}
function arms(m,l,p){
  const {s,shoulder:A,elbow:E,wrist:W,hand:K}=l
  const B=bone(m,E,A,[[-.24,4.54],[.02,6.52],[.26,7.94,8.31],[.6,8.34,8.92],
    [.88,8.73],[1.18,6]],fur)
  m.oval(at({...B,p:mix(E,A,.46)},.8*s,3.16,0),6.9,6.22,9.41,0x272942,B)
  m.oval(E,7.2,7.22,7.16,ink,B)
  const power=p.power||0,cap=1+.14*power
  m.oval(A,10.82*cap,10.46*cap,10.66*cap,0x292a45,B,16,10)
  // Lightning follows the curved cap, with shorter branches on the rear.
  const spark=(azi,lat)=>at({...B,p:A},11.25*cap*s*cos(azi)*cos(lat),
    11.04*cap*sin(azi)*cos(lat),11.27*cap*sin(lat))
  for(const side of [1,-1]){
    const bolt=pts=>pts.map(([a,z])=>spark(side*a,z))
    stroke(m,bolt([[.32,1.31],[.39,.9],[.16,.65],[.26,.36],[.21,.04],[.61,-.3],[.51,-.66],[.82,-.99]]),
      side===1?0xcbbaff:0x9a75eb)
    stroke(m,bolt([[.24,.23],[.62,.35],[.77,.25],[1.2,.51]]),0xab8bff)
    stroke(m,bolt([[.29,-.03],[.66,-.3],[.93,-.33],[1.26,-.64]]),0xebe0ff)
  }
  const v=(x,y,z)=>at(B,x*s,y,z)
  stroke(m,[v(5.5,6.2,15),v(6.6,5.1,12.7),v(4.6,8.22,9.64),v(6.2,6.1,7.9),v(5.15,6,3)],0xb897ff)
  stroke(m,[v(6.46,5.21,12.9),v(8.4,1.8,10.18),v(8.1,-.28,7.5)],0x996feb)
  const F=bone(m,W,E,[[.02,5.94],[.22,7.45],[.36,8.2,8.41],[.57,8.89,9],[.8,8.47,8.3],
    [1,6.85],[1.19,3.97]],0x262940)
  const q=(x,y,z)=>at(F,x*s,y,z)
  for(const k of [-1,0,1]){
    const e=k===0?1:0
    lock(m,[q(3,3*k,5),q(7.2,7*k,9),q(9.8,7.85*k,15),q(9+3*e,7*k,21+e*3)],
      4.65,4.47,k===1?0x353853:0x2d314f,F.y,mul(p.wind,.45))
  }
  lock(m,[q(-1,-3,6),q(2,-8,12),q(3,-9,16),q(4,-10,21)],5,3.53,fur,F.x)
  if(power>.01)stormArms(m,p,l,F)
  const f=(x,y,z)=>at(K,s*x,y,z)
  // Extend the fingers from the same curled knuckles. The inside of
  // each palm is three units from the hand mark at full extension.
  const open=l.open||0,grasp=l.grasp||0
  m.oval(f(0,0,.25),6.63+.6*power-open*(3.46+.6*power),5.9+.74*power,5.84,0x503439,K,13,8)
  m.oval(f(2.65-.95*open,-.4,1.66),4.42-2.24*open,5.71,4.75,fur,K)
  for(let i=0;i<4;i++){
    const y=4.38-i*2.86, z=-2.95+.19*abs(i-1)
    const spread=y*(1+.19*open+.1*grasp),tip=open*(5.6-.61*abs(i-1))
    m.oval(f(-1.22+.84*open,spread,z-.64*tip),4.9-2.65*open,2.13-.38*open,2.94+.28*tip,i%2?0x593e43:hide,K,10,6)
    // The catching hand fans its fingers around a torso. Curl each
    // fingertip towards the camera, with the index leading the catch.
    const end=f(-4.48+3.46*open-2*grasp,spread+y*1.18*grasp,-1.87-1.42*tip-grasp*(6.8-1.4*abs(i-1)))
    if(grasp){
      const joint=f(-.65,spread+y*.56*grasp,z-.66*tip-4.1*grasp)
      m.taper(f(-.55,spread,z-.64*tip),joint,1.91,1.64,hide,K.x)
      m.taper(joint,end,1.68,1.32,i%2?0x593e43:hide,K.x)
    }
    m.oval(end,1.33+.32*open,1.68,2.11,0x4c3238,K,8,5)
  }
  m.oval(f(-3.3+2.56*open,3.96+2.3*open,1.1-2*open),2.55,2.55,3.88,hide,K)
  if(grasp){
    const tip=f(-1-4.22*grasp,6+6.5*grasp,-1-3.1*grasp)
    m.taper(f(-1,5.8,-1),tip,2.35,1.86,hide,K.x)
    m.oval(tip,1.94,1.9,2.23,0x593e43,K,9,6)
  }
  cuff(m,l)
}
export function body(p){
  const m=new Mesh('boran')
  core(m,p)
  for(const l of p.limbs){ legs(m,l); arms(m,l,p) }
  face(m,p)
  if(p.power){
    // Indigo reflected light in the dark fur. Keep gold, hair and the
    // face in their own ramps so the silhouette survives at combat zoom.
    for(const c of m.colors)if(c[2]>c[0]&&c[2]<106){
      c[0]*=1-.19*p.power
      c[1]*=1-.22*p.power
      c[2]+=p.power*(c[2]*.38+5)
    }
    if(p.power>.5)for(const mark of m.features){
      if([0x9a71e2,0xd3aaff,0xcbbaff,0xebe0ff,0xb897ff].includes(mark[1]))mark[1]=0xfcfaff
    }
  }
  return m
}
