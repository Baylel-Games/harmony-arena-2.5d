import {at,add,mul,go,mix,unit,basis,tau} from './math.mjs'
import {shade,dye} from './mesh.mjs'
import {sides} from './skeleton.mjs'
const {cos,sin}=Math
const black=0x171421,brow=0x321f24,gold=0xd49d54,red=0xb3222e,silk=0xd03931,
  ivory=0xe0dce1,steel=0x998fa7,silver=0xc8bfd2,midnight=0x161b2b,indigo=0x233349
const bright=(col,lit)=>(u,v)=>dye(col,lit,.25+cos(tau*v-.74)**6*.49+.24*u)

function face(m,D,skin,saya){
  // Jaw, tapered chin, cheek plane, temples and occiput. The eyes and
  // eyebrows are picked out in head space after the surface bake, as on
  // the other Harmony heroes: natural contrast, no luminous eye mask.
  const pt=(...v)=>at(D,...v)
  m.loft(D,[[-6.59,.94,1.66,0,2.1],[-5.74,2.73,3.54,0,1.73],
    [-4.26,4.35,4.41,0,1.06],[-2.15,5.55,5.39,0,.51],[-.6,5.88,5.79,0,.04],
    [.75,5.97,5.83],[2.12,6.12,6.13],[4.18,5.96,5.76],[6.06,5.1,5.17,0,-.34],
    [7.73,3.08,3.86,0,-.84],[8.46,.4,.6,0,-.87]],
    (u,v,i,j)=>shade(skin,((i===4||i===5)&&v<.5?.87:1)*(.84+.21*sin(v*tau)+.12*u)),
    18,([x,y,z],u,t,i)=>[x,y+(i>=2&&i<=6?.25*sin(t)**2:0),z])
  m.taper(pt(0,5.31,1.55),pt(0,6.43,-1.45),.51,.91,shade(skin,1.08),D.x)
  m.line(pt(-1.22,5.69,-3.39),pt(1.38,5.43,-3.25),saya?0x713238:0x502329)
  for(const s of sides){
    m.oval(pt(5.58*s,-.15,-1),1.2,1.74,2.02,skin,D,8,5)
    m.line(pt(1.15*s,6.34,1.05),pt(4.09*s,4.94,1.88),brow)
    m.line(pt(1.46*s,6.28,.25),pt(3.92*s,5.13,.91),black)
    m.line(pt(1.84*s,6.32,-.22),pt(3.26*s,5.75,.13),saya?0xffd49b:0xf9dcab)
    if(saya){
      m.strand([pt(s*1,5.91,-.7),pt(s*3,5.83,-.79),pt(s*4.68,4.24,-.25),pt(s*6.13,1.57,.82)],
        u=>.53+.22*u,0x972731,D.z,5,6)
      const from=pt(s*6.15,.35,-2.36),to=pt(s*6.95,.11,-5.85)
      m.taper(from,to,.56,.94,red,D.x)
      m.oval(from,.83,.88,1.09,gold,D,6,5)
    }else{
      const k=basis(pt(6.56*s,.39,-3.83),D.y,D.x)
      m.band(k,1.17,1.77,0,.52,gold,0,12)
      m.oval(pt(s*6.21,.39,-2.32),.68,.64,.83,gold,D,6,4)
    }
  }
}

function cut(m,D,wind){
  const pt=(...v)=>at(D,...v),fl=wind.flick
  // Close undercut and combed, asymmetrical silver locks. Soft blue-violet
  // occlusion between strands keeps the white crown from becoming a disk.
  m.oval(pt(.31,-2.51,1.29),6.42,4.49,5.86,bright(0x191729,0x433745),D,14,9)
  m.oval(pt(-.67,-.56,5.12),6.99,6.63,4.75,bright(steel,ivory),D,14,8)
  const lock=(ps,r,c,reference=D.y)=>{
    m.strand(ps.map(v=>pt(...v)),u=>[r*(1-.95*u**2),.75*r*(1-.96*u**2),.68*u],
      (u,v)=>shade(dye(c,ivory,.23+.4*u),.85+.22*(cos(v*tau-.37)**4)+.09*sin(v*tau+u)),reference,9,7)
  }
  for(let i=0;i<6;i++){
    const y=5.33-i*2.39,w=1.94+.41*cos(i*.72),f=1.16*sin(i*2.27)
    lock([[2.16+.8*sin(i),y*.84,4.85],[.48,y+.46,10.45+f],
      [-5.37,y+.52,7.36+f],[-8.23-1.6*cos(i*2.8)+fl*.54,y-.89*wind.back,2.21+i*.67+f]],
      w,i%2?silver:ivory)
  }
  lock([[2.8,4,5.1],[.3,7.21,6.46],[-4.8,7.48,2.52],[-5.72,4.65,.34+fl*.38]],1.63,silver,D.z)
  lock([[3.28,3.3,5.1],[6.79,2.9,5.24],[6.31,1.63,9.12],[8.23,.02,8.66]],1.54,silver)
  lock([[1,-.28,6.44],[2.8,-1.42,10.45],[5.53,-3.53,9.87],[5.71,-6.8,10.43]],1.88,ivory)
  lock([[-2,-3.15,4.24],[-6.22,-6,8.44],[-5,-7.2,3.14],[-8.53,-7.08,3]],1.67,steel)
}

function hair(m,D,wind){
  const pt=(...v)=>at(D,...v)
  m.oval(pt(0,-2.38,2.58),6.45,5.44,6.51,bright(midnight,indigo),D,15,9)
  m.oval(pt(0,-.66,5.66),6.14,6.79,3.64,bright(midnight,0x314669),D,13,7)
  for(const s of sides){
    for(let i=0;i<3;i++){
      const d=i*1.63
      const ps=[pt(-s*.37,5.03-d,4.23+d*.61),pt(s*5.2,6.22-d,6.6+d*.24),
        pt(s*(7.04-i),-2.36,2.42+d),pt(.12,-6.4,8.45)]
      m.strand(ps,u=>[1.82-.67*u,1.36],bright(midnight,0x294058),D.z,7,9)
    }
    m.strand([pt(s*4.98,2.16,4.47),pt(s*6.84,4,.65),pt(s*5.66,3.19,-1.39),pt(s*7.26,2.38,-2.39)],
      u=>1.35-1.17*u,bright(midnight,indigo),D.x)
  }
  const knot=pt(.42,-4.75,7.85)
  const tail=unit(add(mul(D.y,-1),mul(D.z,.65)))
  const band=basis(knot,tail,D.x)
  m.loft(band,[[-1.88,3.5,3.5],[-.86,3.83,3.83],[.67,3.73,3.73],[1.44,3.54,3.57],[2.32,3.3,3.3]],
    (u,v,i)=>bright(i===2?0x623720:0xbb7b36,0xf6c776)(u,v),14)
  const root=go(knot,tail,2.03)
  const mid=add(go(root,tail,8.46),mul(D.x,-6.6))
  const {back,side,flick,drop}=wind
  const to=add(root,[-14.28+side*5.71+back*6.8,-8.51-13.65*back,-12.47+flick*2.42+9.4*back+drop*6.13])
  const c=add(mix(root,to,.64),[-6.09+side*3.48,-3.56,9.65+1.21*flick])
  for(let i=0;i<7;i++){
    const a=i/7*tau
    const off=(p,r)=>go(go(p,D.x,r*cos(a)),D.z,r*sin(a))
    const path=[off(root,1.65),off(mid,3.06),off(c,3.16),off(add(to,[1.76*sin(i*5.8),i%3-1,(i-3)*1.25]),1.92)]
    m.strand(path,u=>[2.26*(1-.96*u**3),1.95*(1-.9*u*u),u*.66],
      (u,v)=>dye(midnight,i%2?0x3c7581:0x355d7a,(.97-.47*cos(v*tau))*(.36+.44*u)),D.x,7,10)
  }
}

function scarf(m,C,wind){
  // A separate tip phase and a damped delay on the two ends of the silk
  // prevent synchronous flapping and keep it behind the striking limb.
  const {back,side,flick,drop}=wind
  for(const s of sides){
    const long=s<0
    const b=long?1:.75
    const r=at(C,s*2.43,-3.86,3.24)
    const w=unit(add(mul(C.y,-1),mul(C.z,.16)))
    const v=add(mul(w,.42),[side*.92-1.36+.46*back+.13*s,-.31-back*.76,-.27+drop*.71+back*.36])
    const A=go(go(r,w,5.8),C.x,s*2.55)
    const B=go(add(r,[-3*s+1.52*flick,1,s*3.24+2.6*flick]),v,16.75*b)
    const end=go(add(r,[-1.78*s+3.45*flick,-1.65+1.29*s,-1.77+s*7.43+4.18*flick]),v,26*b)
    const path=[r,A,B,end]
    m.strand(path,u=>[2.73*(.92+.11*sin(6*u)-.82*u**5),.64+.16*sin(4*u),-.78*u+.42*s],
      (u,v,i,j)=>shade(j===0?0xea5341:long?red:0x8c1d2c,.94+.15*cos(v*tau*2+3*u)+.08*sin(u*16)),C.z,8,11)
  }
}
export function portrait(m,p,skin,saya){
  face(m,p.D,skin,saya)
  if(saya){
    cut(m,p.D,p.wind)
    scarf(m,p.C,p.wind)
  }else hair(m,p.D,p.wind)
}
