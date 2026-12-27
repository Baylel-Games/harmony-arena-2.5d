// Varek in black broadcloth and tarnished silver. Motion comes exclusively
// from the supplied human pose, including drag in local hip coordinates.
import {at,go,mix,sub,unit,basis,tau,dot} from '../rig/math.mjs'
import {Mesh,shade,dye} from '../rig/mesh.mjs'
import {sides} from '../rig/skeleton.mjs'
import {c,face,legs,polish,silk,metal,rim,diamond,offset} from './shape.mjs'
import {mantle} from './look-mantle.mjs'
const {cos,sin,PI}=Math

function head(m,{D,wind:w}){
  face(m,D)
  const pt=(...v)=>at(D,...v)
  const hair=(u,v)=>dye(c.shade,c.shine,.06+.59*cos(tau*v+1.68*u)**4)
  m.oval(pt(.03,-2.36,1.66),6.69,5.29,7.26,hair,D,16,10)
  m.oval(pt(.02,-1.47,5.91),6.53,6.14,4.33,hair,D,16,9)
  // Two swept temple waves with a low peaked centre part. Curl the ends
  // separately from the crown to keep a clean eye-line in the swing.
  for(const s of sides){
    const q=(x,y,z)=>pt(s*x,y,z)
    for(let i=0;i<3;i++){
      const path=[q(.05,5.12-i*2.9,7.36+i*1.41),q(2.31,5.93-i*3.1,13.43),
        q(5.99,4.93-i*3.91,8.36),q(6.47,2.38-i*3.26,3.1-i*1.23)]
      m.strand(path,t=>[1.22+sin(t*PI)*.66,1.51+.7*t],hair,D.y,9,10)
    }
    for(const k of [0,1.7,3.04]){
      const path=u=>{
        const lag=u*u*(.48+.52*u),wave=sin(10.47*u+.92*k+.48*w.flick*lag)
        const x=s*(5.77+.63*sin(PI*u)+.73*wave+.57*u)+lag*(4.42*w.side+2.77*(w.twist||0))
        const y=2.54-k*2.18+.91*cos(11*u+.67*k)+1.69*u-9.17*w.back*lag
        const z=5.82-(15.67+2.42*cos(k*1.4)+s*.96)*u+(4.65*w.back+2.48*w.flick+s*w.side)*lag
        return pt(x,y,z)
      }
      m.strand(path,t=>[1.67*(1-t**6)+.12,1.88*(1-t**4)+.17,.47*sin(8*t+k)],hair,D.x,8,16)
    }
  }
  for(let i=-2;i<=2;i++){
    const path=u=>{
      const g=u**2
      return pt(i*1.78+1.1*sin(9*u+i)+g*(5.67*w.side+4.1*(w.twist||0)),
        -2.72-4.81*sin(u*2.07)-g*(3.92+12*w.back)+.93*cos(13*u+i),
        8.29-22.11*u+g*(2.68*cos(2*i)+5.38*w.back+3.16*w.flick))
    }
    m.strand(path,u=>[2.29*(1-u**6)+.11,2.3*(1-u**5)+.22],hair,D.x,8,13)
  }
}

function shoulder(m,{C},l,a,s){
  const pointStart=m.points.length,lineStart=m.features.length
  const f=basis(go(l.shoulder,C.x,.35*s),mix(C.z,a.z,.46),C.x)
  const q=(x,y,z)=>at(f,x*s,y,z)
  // Two nested shells. A low silver edging forms a point over the arm,
  // and a scroll continues around the outside onto the back of the cap.
  for(let i=1;i>=0;i--){
    const shell=offset(f,s*i*.52,0,-3.77*i)
    const r=6.52-.44*i
    m.loft(shell,[[-2.64,r-.36,r-.55],[-2.04,r+.27,r+.16],[-1.31,r+.16,r+.08],
      [1.32,r-.27,r-.32],[3.79,r-.76,r-.81],[4.62,r-1.84,r-1.94],[5.01,.31,.31]],
      (u,v,j)=>j===1?c.silver:j===2?c.steel:j===0?c.mail:silk(i?c.pleat:c.coat,3)(u,v),16,
      ([x,y,z],u,t)=>[x,y,z-.22*s*x-1.98*cos(4*t)*(1-u)**2+.36*u*s*x])
  }
  for(const k of sides){
    const curl=[q(.34,6.52*k,-2.73),q(5.43,5.14*k,1.04),q(2.23,3.62*k,3.88),q(.58,4.53*k,3.51)]
    m.strand(curl,u=>1.23*(1-u**3)+.08,rim,f.x,7,9)
    m.strand([q(6.63,0,-7.29),q(7.58,k*3.68,-5.14),q(6.36,3.91*k,-2.12),q(5.47,3.16*k,-3.51)],
      u=>1.01*(1-u*u)+.08,metal,f.z,7,8)
  }
  diamond(m,offset(f,s*6.51,0,-5.41),.76,1.84,2.76,metal)
  m.line(q(.7,6.48,-2.17),q(3.7,5.87,-1.16),0xd7d5de)
  m.line(q(3.7,5.87,-1.16),q(5.96,3.01,-1.93),0xafaab8)
  // Fit the silver shells to the upper arm along their own two axes.
  // Local coordinates keep the trim attached through the entire turn.
  const taper=v=>{
    const d=sub(v,f.p)
    return go(go(v,f.x,-.14*dot(d,f.x)),f.y,-.104*dot(d,f.y))
  }
  for(let i=pointStart;i<m.points.length;i++)m.points[i]=taper(m.points[i])
  for(let i=lineStart;i<m.features.length;i++)m.features[i][0]=taper(m.features[i][0])
}

function arm(m,p,l,s){
  const {shoulder:root,elbow,wrist}=l
  const a=basis(elbow,sub(root,elbow),p.C.x)
  const b=basis(wrist,sub(elbow,wrist),a.x)
  m.loft(a,[[-2.23,1.63],[.18,3.47],[2.12,3.89],[3.19,3.71],[4.37,4.26],
    [7.82,3.83],[11.27,4.35],[13.31,4.32],[15.25,2.93],[15.54,.41]],
    silk(c.coat),13,([x,y,z],u,t)=>[x,y,z+.59*cos(t+u)*sin(PI*u)])
  m.oval(elbow,3.4,3.64,3.72,c.pleat,a)
  shoulder(m,p,l,a,s)
  // Leather underwraps under the broad silver vambrace. The centre has
  // dark fluting and the engraved leaf tapers towards the wrist.
  const rows=[[-1.38,2.6],[.26,2.94],[3.61,3.19],[7.83,3.62],[10.49,3.64],[12.68,2.73]]
  m.loft(b,rows,silk(c.boot),12)
  for(const z of [3.75,9.38])m.band(b,2.84+.094*z,2.9+.08*z,z,.4,c.boot,.7)
  const plate=(u,v)=>{
    const t=(v-.5)*3.94,r=3.09+.89*u
    return at(b,s*r*cos(t-.26*s),r*sin(t-.26*s),.61+10.92*u-1.41*cos(t)*(1-u))
  }
  m.grid(12,9,plate,(u,v)=>dye(c.mail,c.silver,
    .12+.52*cos(5.39*v-.36*u)**4+.13*u),false,s<0)
  for(const k of [0,1]){
    m.strand(v=>plate(k,v),.65,metal,b.z,7,11)
    m.strand(u=>plate(u,k),.47,c.steel,b.x,6,9)
  }
  m.strand([plate(.16,.76),plate(.37,.45),plate(.89,.38),plate(.9,.71)],t=>.92-.71*t,rim,b.y,6,6)
  const palm=at(b,0,0,-2.18)
  m.oval(palm,2.9,2.47,3.1,c.boot,b)
  if(s<0){
    // Knuckles curl around the actual grip axis, even above the shoulder.
    const g=basis(palm,unit(p.angle),b.x)
    m.oval(at(g,-.44,1.63,.02),2.21,1.47,2.88,c.boot,g,8,6)
    m.oval(at(g,1.85,.42,1.71),1.3,1.6,1.83,c.hide,g,7,5)
  }else{
    m.oval(at(b,0,.79,-4.42),2.41,1.39,2.79,c.boot,b,9,6)
    m.taper(at(b,-2.24,.45,-1.39),at(b,-3,2.34,-4.14),1.32,.81,c.hide,b.x)
  }
  return palm
}

function grip(m,p,hand){
  const f=basis(hand,unit(p.angle),p.C.x)
  m.loft(f,[[-7.03,.22],[-6.59,1.57],[-5.83,1.71],[-5.21,1.14],[3.15,1.34],[3.74,1.77],
    [5.07,2.01],[6.36,2.63],[7.26,2.58],[7.48,1.14],[8.08,.87]],
    (u,v,i)=>i===3||i===4?polish(c.shade,c.hide)(u,v):metal(u,v),12)
  m.band(f,2.38,2.38,6.71,.56,rim)
  m.band(f,1.92,1.92,4.76,.49,c.steel)
  const loop=basis(at(f,0,0,9.37),f.y,f.x)
  m.band(loop,1.68,1.88,0,.79,rim,0,14)
  return at(f,0,0,11.13)
}

export function costume(p,includeLegs=true){
  const m=new Mesh('varek')
  const fingers=[],feet=[]
  mantle(m,p)
  for(const [i,l] of p.limbs.entries()){
    feet.push(includeLegs?legs(m,p,l,sides[i]):l.shoe.p)
    fingers.push(arm(m,p,l,sides[i]))
  }
  head(m,p)
  const eye=grip(m,p,fingers[0])
  m.marks=[...fingers,...feet,p.D.p,p.H.p,eye]
  return m
}

// Keep the full coat, weapon hand and belt on the torso stack. The boots
// and trousers alone change phase with distance travelled or time in air.
export function boots(p){
  const m=new Mesh('varek')
  const feet=p.limbs.map((l,i)=>legs(m,p,l,sides[i]))
  m.marks=[p.H.p,p.H.p,...feet,p.H.p,p.H.p,p.H.p]
  return m
}
