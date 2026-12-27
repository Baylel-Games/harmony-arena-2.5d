import {dot,X,at,add,sub,mul,go,mix,cross,unit,mag,clamp,basis,orient,blend,tau,ease} from './math.mjs'
import {Mesh,shade,dye} from './mesh.mjs'
import {sides} from './skeleton.mjs'
import {portrait} from './portrait.mjs'
const {cos,sin,PI,pow,max,abs}=Math
const black=0x171628,slate=0x35354b,ink=0x202136,stitch=0x807988,leather=0x643a2b,
  scarlet=0xb0232c,carmine=0x822034,russet=0x923926,garnet=0x661d29,
  bronze=0x986039,gold=0xd79c4f,gleam=0xf5c879,ivory=0xe0caab,
  frost=0xd4cede,salt=0xa9a2bb,teal=0x1d6267,sea=0x238782,navy=0x233349,deep=0x112139
const fabric=(color,folds=4,amount=.1,turn=0)=>(u,v)=>
  shade(color,1+amount*(cos(tau*v*folds+turn+u*2.7)+.4*sin(11*u+v*13)))
const satin=(base,edge)=>(u,v)=>dye(base,edge,.19+.62*pow(cos(v*tau+.9),6)+.1*u)
const here=(f,x,y,z)=>({...f,p:at(f,x,y,z)})
function torso(m,p,skin,saya){
  const {H,C,D}=p
  const spine=sub(C.p,H.p)
  const slice=h=>{
    const f=blend(H,C,ease(h,-.7,22))
    f.p=go(H.p,spine,h/mag(spine))
    return f
  }
  // An unbroken jacket panel from the seat to the collar. The side seams
  // follow the waist twist rather than bridging between two rigid halves.
  const contour=[[-5.2,2.4,2.2,0,-1],[-3.4,7.3,4.7,0,-.8],[-1,8.75,5.6,0,-.5],
    [1.5,8.85,5.85,0,-.45],[4.4,7.5,5],[6.5,6.52,4.7],[9.1,6.54,4.95],
    [12,7.68,5.24],[14.5,8.4,5.8,0,.37],[17.75,9.25,6.22,0,.52],
    [20,9.56,5.81,0,.25],[21.8,10.12,4.6],[23.25,9.04,3.8],[24.4,4.6,3],[24.8,3,2]]
  m.sections(contour.map(([z,w,d,x,y])=>[slice(z),w,d,x,y]),(u,v,i,j)=>{
    if(i<5)return fabric(saya?ink:navy,5,.11)(u,v)
    const color=saya?(i>=11?black:slate):teal
    const light=1+.1*cos(tau*v*5-2*u)+.067*sin(34*u+tau*v*2)
    return shade(color,(i===5||i===6?.78:1)*light)
  },16,([x,y,z],u,t,i)=>[x,y+(i>=8&&i<=10?.38*sin(3*t-.2):0),z])
  const belt=slice(5.2)
  m.loft(belt,[[-2,7.9,5.2],[-1.35,8.4,5.65],[.7,8.14,5.5],[1.77,7.69,5.27],[2,7.05,4.9]],
    (u,v)=>shade(saya?gold:leather,.8+.22*sin(tau*v*3+u)+.18*u),17,
    ([x,y,z],u,t)=>[x,y,z+.45*cos(t)+.24*sin(2*t+u)])
  m.band(belt,7.86,5.32,.82,.59,saya?gleam:bronze,.42)
  m.band(belt,8.19,5.54,-1.34,.46,saya?bronze:gold,-.4)
  m.taper(at(C,0,0,-.2),at(D,0,-.4,-3.3),3.7,3.25,skin,C.x)
  const ch=(x,y,z)=>at(slice(z),x,y,0)
  if(saya){
    // Woven silver swallow on the front and back of the indigo gi.
    for(const side of [1,-1]){
      const arc=(a,b,c,d,r,col)=>m.strand([a,b,c,d],u=>[r*(1-.88*u),.6],col,C.x,6,6)
      const wing=side>0?frost:salt
      arc(ch(-5,side*4.31,9),ch(-.5,side*6.23,11),ch(4.2,side*6.58,16),ch(6.5,side*4.28,21),1.68,wing)
      arc(ch(2.5,side*6.26,14.7),ch(-1.5,side*6.38,16),ch(-4,side*6.1,17.8),ch(-7,side*4.2,20.5),1.38,wing)
      arc(ch(.6,side*5.91,13.4),ch(-1.8,side*5.5,12),ch(-5,side*4.02,10),ch(-6,side*3.4,7.7),1.16,stitch)
    }
    const knot=at(belt,6.35,3.8,.12)
    m.oval(knot,1.96,1.69,2.13,satin(bronze,gleam),belt)
    for(const s of sides){
      const shape=[knot,at(belt,9.4,3.65,-1),at(H,10.55,3+s*3,-3),at(H,11.4,1+s*4,-5.7+s*2)]
      m.strand(shape,u=>[1.32-.7*u,.69],satin(bronze,gold),belt.y)
    }
    // Two biased folds over the clavicle; the tail has a separate lag.
    const collar=blend(C,D,.29)
    m.loft(collar,[[-2.8,4,3.61],[-2.1,6.35,5.66],[-.65,6,5.7],[1.23,5.9,5.12],[2.5,4.66,4.4],[2.8,3.7,3.6]],
      (u,v,i)=>shade([garnet,carmine,scarlet,carmine,scarlet,scarlet][i],.96+.12*sin(15*v-3*u)),15,
      ([x,y,z],u,t)=>[x,y,z-1.42*sin(t)+.44*sin(2*t+u)])
    m.band(collar,5.96,5.18,.31,.64,scarlet,-1.1)
  }else{
    // Ivory lapels, brushed brass gorget and the two tails of a tide coat.
    const buckle=here(belt,0,5.45,.07)
    m.oval(buckle.p,2.68,.87,2.33,gold,buckle)
    m.oval(at(buckle,0,.71,0),1.67,.75,1.49,bronze,buckle)
    m.oval(at(buckle,0,1.18,0),.9,.51,1.12,sea,buckle)
    for(const s of sides){
      m.strand([ch(s*1,5.39,7),ch(s*4.1,6.55,13.8),ch(s*9.39,5.61,18.55),ch(s*7.61,-2.36,24.76)],
        u=>[1.18+u*1.48,.78,.28*s],satin(0xb39472,ivory),C.x,8,11)
      const collarPath=[at(C,3*s,4,-.23),at(C,8.7*s,3.8,4),at(C,9.3*s,-4.58,6),at(C,-.7*s,-4.4,6.3)]
      m.strand(collarPath,u=>[.93,2.2+.22*u],satin(0xb89874,ivory),C.y)
      m.strand(collarPath.map(x=>go(x,C.z,2.23)),.54,gold,C.y)
      const start=at(H,6.14*s,-2.82,3.68)
      const l=pantsTail(p.limbs[s>0?1:0],s)
      function pantsTail(limb,s){
        const {hip,knee}=limb
        const rise=clamp((knee[2]-hip[2]+20)*.048)
        const drift=p.wind.back
        const end=add(mix(hip,knee,.87),[s*(5.16+rise*1.82),-7.3-drift*6.2,2.4+drift*4.1])
        return [start,at(H,10*s,-4,-1),add(mix(start,end,.68),[s*3,-2.42,0]),end]
      }
      const panel=u=>[4.4+1.15*sin(PI*u),.95,s*.43]
      m.strand(l,panel,(u,v)=>shade(teal,.84+.2*sin(tau*v*4-2*u)),C.x,10,9)
      for(const d of sides)m.strand(l.map(q=>go(q,H.x,d*3.74)),.55,ivory,C.y)
    }
    m.loft(here(C,0,0,1.85),[[-2,4.64,4.52],[-.5,5.76,5.33],[1.26,5.12,4.66],[1.9,4.43,4]],
      fabric(scarlet),14,([x,y,z],u,t)=>[x,y,z-1.7*sin(t)])
    m.strand([ch(-3.9,5.68,7.2),ch(-3.32,7.23,12),ch(4.67,7.81,16),ch(4,4.64,22.94)],
      u=>[1.23+u*.44,.65,-.45],satin(carmine,scarlet),X)
    for(const s of sides){
      m.strand([at(C,s*4.5,-2,1.4),at(C,s*6,-5.4,-6),at(H,-s*4,-6.5,10),at(H,-s*6,-4.3,4.9)],
        [1.16,.65],satin(leather,bronze),C.x)
    }
  }
}

function legs(m,pose,l,s,saya){
  const {hip,knee,shoe:f}=l, ankle=f.p
  // Distinct femoral, kneecap and gastrocnemius contours. Both legs are
  // modelled in their own local forward plane (folds follow the joint).
  const a=unit(sub(hip,knee)),b=unit(sub(knee,ankle))
  const right=unit(cross(sub(knee,hip),b),pose.H.x)
  const ref=dot(right,pose.H.x)<0?mul(right,-1):right
  const thigh=basis(knee,a,mix(pose.H.x,ref,.31))
  const shin=basis(ankle,b,mix(ref,f.x,.59))
  const pant=saya?0x303047:0x273b50
  const trim=saya?0x9b8da0:0x436075
  m.loft(thigh,[[-1.85,1.73,2],[-.65,3.54,3.59],[2,3.9,4.2],[4.4,4.35,4.46,0,.4],
    [7.6,4.72,5.08,0,.65],[10.75,5.09,5.34,0,.54],[15.6,5.41,5.85,0,.21],
    [18.5,5.32,5.31,0,-.34],[20.6,4.88,4.51,0,-.45],[22.4,3.03,3.35],[23.5,.1,.1]],
    (u,v,i,j)=>shade((s>0?j===0:j===7)&&i>1?trim:pant,.97+.09*sin(tau*5*v+3*u)+.14*sin(16*u+3*v)),
    14,([x,y,z],u,t,i)=>[x,y,z+sin(t+.6)*.51*sin(PI*u)])
  m.oval(knee,3.78,4.04,3.7,saya?0x2d2939:navy,thigh)
  if(saya){
    m.band(thigh,5.15,5.41,11.86,.55,0x645066,-.71)
    m.band(thigh,4.95,5.2,10.48,.5,bronze,-.65)
  }
  const main=saya?russet:leather
  const edge=saya?scarlet:0x946043
  m.loft(shin,[[-.63,2.4,2.24],[1.44,2.95,3.33],[4.84,2.76,3.02,0,-.36],
    [7.8,3.14,3.55,0,-.58],[11.3,3.85,4.14,0,-.92],[14.78,4.16,4.54,0,-.78],
    [16.17,4.14,4.2,0,-.46],[18.22,3.61,3.79],[20.74,3.48,3.36],[21.5,1.85,1.71]],
    (u,v,i,j)=>shade(i>7?pant:sin(tau*v)>.32?edge:main,.94+sin(tau*v*4-1.6*u)*.12+(i===5?.13:0)),
    13)
  m.loft(shin,[[14.8,4.21,4.38,0,-.54],[15.38,4.47,4.68,0,-.45],
    [17.12,4.69,4.78,0,-.31],[17.71,4.32,4.38,0,-.3],[17.93,3.61,3.53]],
    (u,v,i)=>satin([black,main,edge,gold,leather][i],i===3?gleam:edge)(u,v),13,
    ([x,y,z],u,t)=>[x,y,z+.84*cos(t+.28)])
  m.band(shin,3.12,3.43,4.25,.62,saya?0x372039:bronze,.6)
  m.band(shin,3.05,3.27,5.36,.42,saya?gold:leather,.5)
  if(saya){
    // A swept gold quill over two short, overlapping garnet plates.
    for(let i=0;i<2;i++){
      const path=[at(shin,s*3.1,1.3,8.5+i*4),at(shin,s*4.86,.13,10+i*4),
        at(shin,s*5.36,-3.87,12.85+i*4),at(shin,s*(5.6+i*.77),-6.97-i,14.4+i*4)]
      m.strand(path,u=>[1.87*(1-u*u)+.17,.83*(1-u)+.36],satin(carmine,scarlet),shin.z,7,5)
      m.strand(path.map((v,j)=>go(v,shin.z,(1-j/3)*1.5)),u=>.63-.43*u,i?gleam:gold,shin.z,5,4)
    }
    m.oval(at(shin,3.81*s,1.3,13.4),.84,1.27,1.48,gold,shin)
  }else{
    m.band(shin,3.83,4.02,12,.54,0x49282a,-1)
    m.oval(at(shin,3.88*s,.31,12),.8,1.3,1.31,gold,shin)
  }
  // The actual sole is flat on its local ground plane, with a thicker heel.
  m.loft(f,[[-4.53,2.88,5.37,0,2.32],[-4.16,3.18,5.81,0,2.4],
    [-3.34,3.38,5.88,0,2.49],[-2.41,3.3,5.88,0,2.36],
    [-1.66,3.25,5.31,0,1.95],[-.33,2.93,3.68,0,.37],[1.62,2.95,3.15],[2.28,2.55,2.72]],
    (u,v,i)=>shade([black,black,saya?bronze:0x33212a,main,edge,main,main,black][i],1+.091*sin(v*17)),13,
    ([x,y,z],u,t)=>[x,y,z+.52*pow(max(0,sin(t)),3)])
  return at(f,0,5.67,-2.31)
}

function arms(m,pose,l,s,saya,skin){
  const {shoulder,elbow,wrist}=l
  const up=basis(elbow,sub(shoulder,elbow),pose.C.x)
  const fore=basis(wrist,sub(elbow,wrist),up.x)
  const cloth=saya?skin:teal
  m.loft(up,[[-1.67,.9,.95],[.34,2.74,2.68],[2.31,2.78,2.91],[4.73,3.32,3.45,0,.33],
    [7.7,3.42,3.65,0,.19],[10.08,3.85,3.78],[12.15,4.08,4.04],[13.88,3.86,3.68],[15.72,2.7,2.91],[16.36,.21,.23]],
    (u,v,i)=>shade(cloth,.91+.074*cos(3*u+v*tau*2)+.18*u),12)
  m.oval(elbow,2.69,2.71,2.92,skin,up)
  if(saya){
    if(s===1){
      for(const [h,r,c] of [[6.2,3.47,black],[7.38,3.77,slate],[8.46,3.69,black]])
        m.band(up,r,r,h,.64,c,-.38)
    }
  }else{
    m.band(up,3.33,3.56,4.05,.94,ivory,.27)
    m.band(up,3.4,3.62,5.3,.54,gold,.3)
    const cap=basis(go(shoulder,pose.C.x,s*.6),unit(add(up.z,pose.C.z)),pose.C.x)
    const w=s<0?6.31:4.71
    m.loft(cap,[[-3.72,w*.85,w*.88],[-3,w,w],[-1.73,w*1.04,w],[.36,w*.99,w],
      [2.67,w*.88,w*.85],[4.18,w*.53,w*.53],[4.7,.1,.11]],
      (u,v,i)=>satin([leather,gold,bronze,bronze,gold,bronze,gold][i],s<0?gleam:bronze)(u,v),14,
      ([x,y,z],u,t)=>[x,y,z-s*.8*cos(t)])
    m.band(cap,w,w,-2.65,.53,s<0?gleam:gold)
    if(s<0)m.oval(at(cap,s*w,.23,-.52),.68,1.59,1.44,sea,cap)
  }
  const bracer=saya?ink:leather
  m.loft(fore,[[-.41,2.07,2.1],[1.35,2.43,2.3],[3.3,2.4,2.5],[5.3,2.83,2.94],[8.1,3.36,3.37],
    [9.56,3.24,3.42],[11,2.75,2.87],[12.2,2.57,2.76]],
    (u,v,i)=>shade(i>=6?skin:bracer,.96+.12*sin(v*4*tau+u)),12)
  for(const [z,r] of [[1.63,2.42],[4.14,2.57],[6.26,2.95],[8.68,3.36]]){
    const c=z<2?gold:saya?(z>7?0x766578:0x5a586f):z>7?gold:bronze
    m.band(fore,r,r,z,.48,c,s*.66,12)
  }
  const fist=go(wrist,fore.z,-1.84)
  m.oval(fist,2.55,2.26,2.93,saya?black:leather,fore,10,6)
  const thumb=at(fore,-s*1.78,1.14,-1.94)
  m.oval(thumb,1.27,1.07,1.95,saya?skin:bronze,fore,7,4)
  m.taper(at(fore,-1.84,1.13,-3.46),at(fore,1.84,1.16,-3.42),1.08,.94,saya?skin:0x9d6943,fore.z,7)
  return fist
}

function weapon(m,p,fist){
  // The brass water ring follows the right grip. During a cast the disc
  // tilts to horizontal and leaves the hand on the projectile frame.
  const {C,ring}=p
  const {angle=-.31,bank=.21,reach=-1,show=true}=ring??{}
  const spin=orient(fist,angle,bank)
  const x=spin.x,y=unit(go(mul(spin.z,reach),spin.y,1-Math.abs(reach)))
  const z=unit(cross(x,y)),c=go(fist,y,9.21),axis={p:c,x,y,z}
  if(!show)return c
  m.band(axis,9.97,9.97,0,1.14,satin(bronze,gleam),0,36)
  m.band(axis,8.35,8.35,0,1.11,satin(0x298981,0x83dbc7),0,36)
  for(let i=0;i<4;i++){
    const a=PI*.5*i+.14
    const frame=basis(at(axis,9.13*cos(a),9.13*sin(a),0),z,add(mul(x,cos(a)),mul(y,sin(a))))
    m.oval(frame.p,2.58,2,1.52,satin(bronze,gold),frame,8,5)
    for(const s of sides){
      const gem=at(frame,0,0,s*1.52)
      m.line(gem,at(frame,.61,.8,s*1.52),0x53fff1)
      m.strand([at(frame,.57,.67,s*.71),at(frame,.46,2.31,s*.86),
        at(frame,-1.23,4.14,s*1.08),at(frame,-4.24,5.04,s*.48)],
        u=>1.19-u*.93,dye(0x238782,0x94daca,.52),z,5,5)
    }
  }
  return c
}
export function dress(hero,pose){
  const m=new Mesh(hero),saya=hero==='saya'
  const skin=saya?0xc57955:0x9b573d
  torso(m,pose,skin,saya)
  const armsOut=[],feet=[]
  for(const [i,l] of pose.limbs.entries()){
    const s=sides[i]
    feet.push(legs(m,pose,l,s,saya))
    armsOut.push(arms(m,pose,l,s,saya,skin))
  }
  const muzzle=saya?armsOut[0]:weapon(m,pose,armsOut[0])
  portrait(m,pose,skin,saya)
  m.marks=[...armsOut,...feet,pose.D.p,pose.H.p,muzzle]
  return m
}
