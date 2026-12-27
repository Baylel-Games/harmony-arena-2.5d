import {at,go,mix,add,basis,blend,tau,ease,clamp,spline} from '../rig/math.mjs'
import {shade,dye} from '../rig/mesh.mjs'
import {sides} from '../rig/skeleton.mjs'
import {c,polish,silk,metal,rim,diamond,offset} from './shape.mjs'
const {cos,sin,PI,abs,sqrt,max}=Math

function cross(m,f,size){
  const pt=(...v)=>at(f,...v.map(x=>x*size))
  for(const [x,z,r] of [[0,-4.58,1],[0,2.52,.83],[-2.8,.22,.85],[2.8,.22,.85]]){
    const from=pt(0,0,.24),to=pt(x,0,z)
    m.taper(from,to,.8*size,.52*size,metal,f.y)
    diamond(m,{...f,p:to},r*size,.79*size,1.26*r*size,rim)
    m.line(go(from,f.y,.75*size),go(to,f.y,.56*size),c.silver)
  }
}

function belts(m,{H,wind:w},slice){
  const wear=polish(0x301f25,c.edge,4)
  for(const [z,angle,x] of [[5.87,.05,-1.85],[2.43,.27,.12],[-1.4,-.23,-.83]]){
    const f=slice(z),r=z>4?9:10.12
    m.loft(f,[[-1.89,r-.23,6.51],[-1.42,r+.56,6.94],[1.37,r+.53,6.96],[1.81,r-.18,6.58]],
      wear,16,([x,y,z])=>[x,y,z+angle*x])
    const b=basis(at(f,x,7.11,z>4?.0:-.13),f.y,go(f.x,f.z,angle))
    m.band(b,2.24,1.26,0,.39,polish(c.hide,c.steel),0,8)
    m.taper(at(b,-2.36,0,.2),at(b,1.11,0,.27),.32,.39,c.steel,b.y)
    for(const k of sides)m.oval(at(f,5.08*k,6.13,angle*k*5),.44,.37,.53,c.shade,f,6,4)
  }
  // Twin phials ride on his weapon side. Each flask sits in two leather loops.
  for(let i=0;i<2;i++){
    const f=offset(H,-7.26-i*2.69,6.97-i*1.72,3.54-2.22*i)
    m.loft(f,[[-4.83,1.11],[-4.31,1.76],[-3.13,2.05],[.88,2.14],
      [2,1.68],[2.56,.82],[3.6,.81],[3.85,1],[4.32,.93],[4.45,.05]],
      (u,v,j)=>j>5?metal(u,v):polish(0x2883d7,0xa8e5ff)(u,v),11)
    m.band(f,2.19,2.17,-.41,.49,c.shade)
    m.line(at(f,-.88,2.08,-1.92),at(f,-.91,2.15,-.65),0x70baff)
    m.line(at(f,-1.23,1.97,.31),at(f,-1.27,1.74,1.83),0xe8fbff)
  }
  const leather=offset(H,9.92,1.35,-1.41)
  m.loft(leather,[[-4.7,1.5,2],[-3.85,2.68,3.54],[2.63,2.83,3.88],[3.76,1,2.55]],
    wear,10)
  m.oval(at(leather,1.8,.1,1.31),1.25,3.89,2.46,c.hide,H,8,5)
  diamond(m,offset(leather,3.23,.1,.57),.47,.76,1.14,metal)
  for(let i=0;i<2;i++){
    const f=offset(H,8.17+1.91*i,5.51-i*.85,.91)
    const v=z=>at(f,-.22*z,0,z)
    m.taper(v(-6.34+i),v(6.48+i),.96,1.04,polish(0x664642,0xa27b65),f.x,7)
    m.taper(v(6.48+i),v(9.86+i),1.04,.07,0xbc8f73,f.x,7)
  }
  for(const z of [-1.04,3.35])m.taper(at(H,6.75-.22*z,6.3,z),at(H,11.44-.22*z,4.81,z+.47),1,1.1,wear,H.z)
  const charm=at(H,5.4,6.36,-.8)
  const end=at(H,5.74+1.92*w.side,7.33+abs(w.flick),-6.64+1.22*w.flick)
  m.strand([charm,go(charm,H.z,-3),go(end,H.z,2),end],.49,metal,H.x)
  cross(m,{...H,p:end},.64)
}

function tails(m,{H,wind:w}){
  // Transport the cloth down the hip instead of rotating the whole cape.
  // The split, side pleat, lining and piping all use the same material point.
  const drag=w.twist||0
  for(const s of sides){
    const fan=ease(Math.abs(drag),.65,1.48)
    const spin=drag*(1-.29*fan)+.21*s*w.flick
    const catchWind=clamp(.19+.58*w.back+.21*abs(w.side)+.22*s*drag+.12*w.flick)
    const turn=(u,v)=>ease(v,.78-.21*catchWind,.98)*ease(u,.07,.87)*catchWind
    const panel=(u,v,lining=0)=>{
      const lag=u*u*(1.73-.73*u)
      const theta=spin*lag,arc=-.41+1.96*v
      const fold=sin(7.5*v+2.2*u+w.flick*lag)
      const x=s*((9.14+(5.07+1.87*clamp(w.back,0,1))*u+.94*sin(PI*u)+.51*fold)*sin(arc)+
        (1-v)*(5.53+.75*w.flick)*u+4.18*(1-v))
      const y=-(6.03+4.91*u+1.12*fold)*cos(arc)+1.16*v
      const side=x*cos(theta)-y*sin(theta)
      const bow=x*sin(theta)+y*cos(theta)
      const push=w.back*(.89+.14*s)+.17*abs(w.side)+.11*abs(drag)
      const ripple=1.13*sin(6.5*u-3.1*v+.87*s+w.flick*1.6)*u
      const lift=clamp(.19+.67*push+.1*w.flick*s,.08,1.31)
      const trail=sin(lift)*27*lag
      const curl=drag*(.21+.095*s)*fan
      const flare=trail*cos(curl)
      const height=(1-cos(lift))*(28+2.7*s*fan)*lag
      const hem=(3.14*cos(2.77*v)-1.5*v**4+.81*s+2.6*w.flick*(s*.38+.62))*lag
      const foldback=turn(u,v)
      const z=4.2-32.23*u+height+hem+ripple+5.62*foldback
      const cloth=at(H,side+(11.73*w.side+2.3*fan*s)*lag+trail*sin(curl)+.84*s*u*fold-lining*s*sin(arc+theta*s)+s*3.49*foldback,
        bow-flare+1.14*ripple+lining*cos(arc+theta*s)-3.4*foldback,z-lining*lag*clamp(push,0,1.4))
      // When the leg bends deeply, the silver point skims the floor.
      // Excess length trails out behind it instead of lifting the pelvis.
      const touch=Math.log1p(Math.exp(.84*(1.63-cloth[2])))/.84
      return add(cloth,[(.45*s*H.x[0]-.89*H.y[0])*touch,
        (.45*s*H.x[1]-.89*H.y[1])*touch,touch])
    }
    // At speed the leading corner turns back and exposes the wine lining.
    const pigment=(u,v)=>shade(dye(c.coat,c.lapel,ease(turn(u,v),.06,.54)),
      1+.13*sin(8*v+2*u+w.flick*u))
    m.grid(15,17,(u,v)=>panel(u,v),pigment,false,s>0)
    m.grid(15,17,(u,v)=>panel(u,v,.78),pigment,false,s>0)
    if(w.back>.56){
      for(const depth of [1.1,2.1])m.grid(15,17,(u,v)=>add(panel(u,v,.34),[0,0,-depth*ease(w.back,.56,1)*ease(u,.04,.68)]),pigment,false,s>0)
    }
    m.grid(15,17,(u,v)=>panel(u,v,1.82),(u,v)=>shade(dye(c.pleat,c.lining,.08+.9*ease(v,.33,.79)),.95+.13*sin(8*v-3*u)),false,s<0)
    for(const e of [0,1]){
      m.strand(u=>panel(u,e,.57),.84,c.pleat,H.x,6,14)
      m.strand(u=>panel(u,e),.5,c.seam,H.y,6,14)
    }
    m.strand(v=>panel(1,v,.54),.83,c.seam,H.z,6,14)
    // Silver acanthus at the two front points of the hem.
    for(const [a,b] of [[.85,1],[.96,.79]]){
      const path=[panel(1,.98),panel(.958,.95),panel(.97,.847),panel(a,b)]
      m.strand(path,t=>1.15*(1-t*t)+.06,metal,H.x,7,6)
    }
  }
}

export function mantle(m,p){
  const {C,D,H,wind:w}=p
  const slice=h=>({...blend(H,C,ease(h,0,23.36)),p:mix(H.p,C.p,h/23.36)})
  const rows=[[-5.72,3,3.12],[-3.5,8.38,5.37],[0,9.67,6.28],[3.8,8.94,5.83],
    [7.6,7.79,5.34],[9.9,8.21,5.68],[13.46,9.16,6.05],[15.48,10.07,6.76],
    [18.52,10.96,6.98],[21.5,11.42,6.47],[23.36,10.41,4.78],[25.4,5.72,3.36],[25.91,3.18,3.04]]
  m.sections(rows.map(([z,...rest])=>[slice(z),...rest]),(u,v,i)=>
    shade(i<4?c.pants:c.coat,.94+.15*cos(33*v-2*u)+.08*sin(32*u)),18)
  const pt=(x,z,d=0)=>{
    const [a,b]=spline(z,rows)
    return at(slice(z),x,b*sqrt(max(.02,1-(x/a)**2))+d)
  }
  m.grid(12,12,(u,v)=>pt((2*v-1)*(3.76+3.06*u),4.8+19.36*u,.51),silk(c.shirt,2),false,true)
  m.strand(u=>pt(0,5+14*u,.89),.37,c.seam,C.x,6,11)
  for(const z of [8.52,11.85,15.2])diamond(m,{...slice(z),p:pt(0,z,1.22)},.8,.55,.81,metal)
  m.taper(C.p,at(D,0,0,-3.22),3.94,3.77,c.skin,C.x)
  const collar=offset(C,0,0,2.7)
  m.loft(collar,[[-2.4,4.93,4.81],[1.02,5.11,4.93],[3.1,4.92,4.31]],
    silk(c.shirt),14,([x,y,z],u,t)=>[x,y,z-1.42*sin(t)])
  for(const s of sides){
    const lapel=(u,v)=>pt(s*(2.19+1.11*u+v*(1.83+4.71*u)),6.31+16.68*u,1.42+v*.49)
    m.grid(6,14,lapel,(u,v)=>shade(c.lapel,.91+.38*u+.14*cos(7*v)),false,s>0)
    m.strand(u=>lapel(u,1),.54,c.seam,C.x,6,12)
    m.strand([lapel(.61,.47),lapel(.82,1),lapel(.84,.9),lapel(.8,.19)],u=>.91*(1-u*u),metal,C.z)
    m.strand([lapel(.72,.76),lapel(.83,.71),lapel(.83,.68),lapel(.93,.21)],u=>.84*(1-u*u),metal,C.z)
    const wing=(u,v)=>{
      const flare=2.61*sin(PI*v)
      return at(C,s*(5.13+3.32*v+u*(1.04+1.42*v)),5.4-11.31*v-u*1.44,
        -.41+u*(5.24+flare-2.15*cos(PI*v)))
    }
    m.grid(8,9,wing,(u,v)=>dye(c.pleat,c.seam,.27+.33*u),false,s>0)
    m.strand(v=>wing(1,v),.72,c.seam,C.x,6,10)
    m.strand(u=>wing(u,0),.86,c.lapel,C.y,6,8)
    m.strand(u=>lapel(u,.29),.72,0xaa1b2c,C.x,6,9)
    m.strand([wing(.35,.03),wing(.77,.08),wing(.64,.39),wing(.93,.49)],
      u=>.95*(1-u**2),metal,C.y,6,8)
  }
  const swing=1.72*w.side+1.56*(w.twist||0)
  const anchor=pt(.47*swing,20.23,2.15+abs(w.flick))
  for(const s of sides){
    const point=u=>mix(anchor,at(C,6.6*s,2.47,2.8),u)
    const chain=u=>go(go(point(u),C.y,2.42*sin(PI*u)),C.z,-.81*sin(PI*u))
    m.strand(chain,.65,metal,C.x)
    for(let i=0;i<5;i++){
      const q=chain((i+.23)/5)
      m.oval(q,1.11,.73,.77,i%2?metal:rim,C,7,4)
    }
  }
  const cf=basis(go(go(anchor,C.z,-2.61),C.y,.74),go(C.z,C.x,-.14*swing),C.x)
  m.taper(anchor,cf.p,.73,.75,metal,C.x)
  cross(m,cf,1.25)
  for(const d of [-.3,.3]){
   m.line(at(cf,d,1.24,2.23),at(cf,d,1.24,-4.93),0xe9f1fb)
   m.line(at(cf,-3.09,1.24,-d),at(cf,3.09,1.24,-d),0xd7d5de)
  }
  tails(m,p)
  belts(m,p,slice)
}
