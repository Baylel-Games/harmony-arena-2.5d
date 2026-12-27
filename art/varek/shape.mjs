// A separate set of cool steel, ink, leather, wine, skin and glass ramps.
// Every material goes through the court's own lighting and slice sampler.
import {at,sub,mix,basis,tau} from '../rig/math.mjs'
import {shade,dye} from '../rig/mesh.mjs'
import {sides} from '../rig/skeleton.mjs'
const {cos,sin,PI,max}=Math
export const palette=[
  '070818 0b0e1a 101528 191e34 272e4a 3d4665 657093 9da9c0',
  '171325 242038 333049 453f5b 625770 86798b',
  '262537 3a394e 525064 6c697f 8a869d afaab8 d7d5de e9f1fb fff9e7 ffffff',
  '1a131f 281b25 3b2027 562d2a 763d32 925442 ac7851 dbac7a f2d4b8',
  '210d19 380f21 551326 6d1227 921b31 b7203a d63844 fe5d5e ff9c71',
  '341924 512531 803e40 a35e50 c98169 e6a085 fbb697 ffd2a8 fff0cd',
  '0f244b 184385 2162ba 3e8deb 70baff b2e1ff e8fbff',
  '302039 573752 815461 a58d8d c2b1ad e9dbcd'
].join(' ')
export const c={
  hair:0x0e1321, shine:0x354261, shade:0x0a0b15, shirt:0x1e1c24,
  coat:0x2b253f, pleat:0x1f1c30, seam:0x413d51, lapel:0x99152d, lining:0x821122,
  pants:0x211c22, boot:0x251e28, hide:0x50302c, edge:0x7d4238,
  mail:0x474354, steel:0x9a94a5, silver:0xdddbe6, ice:0xe9f1fb, skin:0xb67767
}
export const polish=(base,edge,n=2)=>(u,v)=>dye(base,edge,.12+.14*u+.59*cos(v*PI*2-.25)**4)
export const metal=polish(c.mail,c.silver),rim=polish(c.steel,c.ice)
export const silk=(color,k=3)=>(u,v)=>shade(color,.99+.10*sin(tau*v*Math.min(3,k)+u*2))
export const offset=(f,...v)=>({...f,p:at(f,...v)})
export function diamond(m,f,rx,ry,rz,mat=rim){
  m.loft(f,[[-rz,.02,.02],[0,rx,ry],[rz,.02,.02]],mat,4)
}

export function face(m,D){
  const pt=(...v)=>at(D,...v)
  // High cheekbones and a squared chin. Keep a plane of skin above the
  // eyebrows for the diagonal cut. +X is the scarred side.
  const rows=[[-6.93,1.42,1.32,0,3.04],[-6.25,2.52,3.07,0,2.38],
    [-4.84,4.14,4.4,0,1.24],[-3.06,5.55,5.18,0,.39],[-1.4,5.8,5.61,0,.31],
    [.15,6.12,5.77,0,.1],[1.56,6.11,5.93,0,.21],[3.22,6.09,6.16],
    [5.26,5.66,5.88],[7.49,4.33,4.39,0,-.8],[8.6,1.26,2,0,-1]]
  // Nested cheek surfaces keep the dark hair on the far side from showing
  // through between two sampled slices in three-quarter views.
  for(const inset of [0,.67,1.3])m.loft(D,rows.map(([z,x,y,...d])=>[z,x*1.04-.62*inset,y+.3-inset,...d]),
    (u,v,i)=>shade(c.skin,.83+.17*sin(v*tau)+.13*u-(i===5?.18:0)),18,
    ([x,y,z],u,t,i)=>[x,y+(i>=2&&i<=7?.31*sin(t)**2:0),z])
  m.taper(pt(0,6.35,1.89),pt(0,7.05,-1.62),.56,.94,shade(c.skin,1.04),D.x)
  m.oval(pt(.03,7.01,-1.58),1.08,.87,.82,shade(c.skin,.94),D,7,5)
  for(const s of sides){
    const q=(x,y,z)=>pt(s*x,y,z)
    m.oval(q(5.96,-.45,-1.05),1.09,1.46,2.23,c.skin,D,8,5)
    m.line(q(.05,6.43,-3.39),q(2.07,5.83,-3.59),0x49242a)
    m.strand([q(1.01,6.78,1.78),q(1.95,6.88,1.69),q(3.87,5.85,2.47),q(4.78,4.68,2.84)],
      t=>[.26+.26*sin(PI*t),.41],c.hair,D.z,7,6)
    m.line(q(1.24,7.03,1.8),q(4.48,5.54,2.73),c.shade)
    m.line(q(1.36,6.94,.89),q(4.15,5.77,1.35),0x49242a)
    m.line(q(1.61,7.03,.19),q(3.93,6.29,.63),0xffdfd5)
    m.line(q(2.43,6.95,.36),q(2.75,6.71,.89),0x461628)
    m.line(q(1.13,7.26,1.22),q(4.09,6.32,2.1),0x281b25)
  }
  m.strand([pt(.84,6.3,5.82),pt(1.48,6.74,5.38),pt(2.84,6.57,3.83),pt(3.5,5.79,2.33)],
    t=>.18+.19*sin(PI*t),0x73223a,D.x,6,6)
  m.line(pt(.88,6.66,5.83),pt(3.26,6.28,2.32),0x861a28)
  m.line(pt(3.5,6.52,.65),pt(4.64,5.52,-.64),0x862036)
  m.line(pt(4.61,5.52,-.64),pt(4.08,5.55,-2.49),0x711426)
  m.taper(pt(0,5.71,-4.47),pt(0,4.95,-6.69),.76,.28,c.hair,D.x)
  m.line(pt(0,5.94,-4.69),pt(0,5.32,-6.2),c.hair)
}

export function legs(m,p,l,s){
  const {hip,knee,shoe:f}=l
  const a=basis(knee,sub(hip,knee),mix(p.H.x,f.x,.33))
  const b=basis(f.p,sub(knee,f.p),mix(p.H.x,f.x,.76))
  // Fitted charcoal trousers, folds tucked into a wide black boot cuff.
  m.loft(a,[[-2,1.67,1.96],[-.65,3.68,3.71],[2.5,4.14,4.26],[4.3,4.26,4.51,0,.28],
    [7.6,4.57,5.02,0,.55],[11.68,4.89,5.29,0,.43],[15.4,5.13,5.72,0,.1],
    [18.5,5.24,5.29,0,-.29],[20.6,4.75,4.55,0,-.4],[22.4,3.03,3.35],[23.53,.1,.1]],
    (u,v,i,j)=>shade((s>0?j===0:j===7)&&i>1?c.seam:c.pants,
      .98+.12*sin(tau*5*v+3*u)+.12*sin(16*u+3*v)),14)
  m.oval(knee,3.92,4.11,3.83,c.pants,a)
  m.band(a,3.96,4.05,1.86,.41,c.boot,.7)
  m.loft(b,[[-.55,2.31,2.22],[1.38,2.95,3.41],[4.11,2.71,2.95,0,-.27],
    [7.73,3.08,3.51,0,-.63],[11.3,3.86,4.16,0,-.74],[14.78,4.14,4.42,0,-.58],
    [16.4,4.13,4.25],[18.31,3.68,3.82],[20.7,3.53,3.35],[21.52,1.87,1.74]],
    polish(c.shade,0x443746,4),13)
  m.loft(b,[[11.68,4.35,4.49],[12.68,5.31,5.26],[13.46,5.23,5.26],[16.27,4.48,4.83],
    [17.36,4.5,4.7],[17.71,4.09,4.14]],(u,v,i)=>i===1?metal(u,v):silk(c.boot)(u,v),14,
    ([x,y,z],u,t)=>[x,y,z+.98*sin(t)-1.4*cos(t*2)*(1-u)])
  const pin=offset(b,0,5.03,14.61)
  diamond(m,pin,1.59,1.34,3.31)
  for(const k of sides){
    m.taper(at(pin,.39*k,.25,.07),at(pin,3.45*k,-1.16,.85),1.25,.04,metal,b.z)
    m.taper(at(pin,1*k,.09,.13),at(pin,2.93*k,-.96,-2.16),.99,.16,metal,b.z)
  }
  // Hard leather heel and toe with the underside in local foot space.
  const sole=m.points.length
  m.loft(f,[[-4.53,2.93,5.43,0,2.31],[-4.16,3.18,5.85,0,2.42],
    [-3.34,3.34,5.93,0,2.48],[-2.41,3.33,5.91,0,2.41],[-1.51,3.21,5.43,0,2.13],
    [-.42,2.91,3.63,0,.38],[1.62,2.94,3.19],[2.28,2.54,2.69]],
    (u,v,i)=>shade([c.shade,c.shade,c.pants,c.boot,c.boot,c.shirt,c.boot,c.shade][i],1+.1*sin(v*17)),
    14,([x,y,z],u,t)=>[x,y,z+.49*max(0,sin(t))**3])
  // Only the toe flexes against the floor when he rolls onto the ball
  // of the boot. Leave the ankle and the weapon mount where the rig put them.
  for(let i=sole;i<m.points.length;i++)m.points[i][2]=max(0,m.points[i][2])
  m.band(b,2.92,3.09,2.26,.62,c.hide,-.6)
  for(const k of sides)m.taper(at(f,3.14*k,1.37,.12),at(f,.0,3.87,2.74),.78,1.26,metal,b.z)
  diamond(m,offset(f,s*3.1,-.28,.6),.61,1.41,1.66,metal)
  return at(f,0,5.67,-2.31)
}
