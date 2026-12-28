// The same skeleton drives both forms. Sculpt the anticipation and chest
// release before IK, leaving the feet planted even at maximum compression.
import {add,sub,mix,go,at,orient,blend,ease,tau,unit} from '../rig/math.mjs'
import {dye,shade} from '../rig/mesh.mjs'
const {cos,sin,PI}=Math

export function charge(p,name,clip,u,start){
  const entering=name==='awaken',leaving=name==='release'
  const f=u*(clip.n-1)
  const power=entering?ease(f,27,43):leaving?1-ease(f,8,36):1
  const wave=clip.from?start+(clip.to ? .25 : -start)*ease(u):
    name==='idle'?5*u:entering?u*2:u
  p.power=power
  p.wave=wave
  const t=wave*tau
  const coil=entering?ease(f,0,25)*(1-ease(f,26,38)):0
  const roar=entering?ease(f,28,40)*(1-ease(f,45,73)):0
  const sink=entering?ease(f,47,63)*(1-ease(f,63,90)):leaving?sin(PI*u)**2:0
  const still=1-p.fold
  const weight=power*still
  const surge=entering?ease(f,30,44)*(1-ease(f,44,68)):0
  p.roar=roar
  p.blink=coil>.95||leaving&&sink>.92
  p.wind=add(p.wind,[power*sin(t)*1.6,2.1*power+5*roar,power*cos(t)*1.5+5*surge-2*sink])
  p.breathe+=.2*power*sin(t)+roar*.9-.9*coil
  const pelvis=[0,-2*coil, -1.25*weight-8.8*coil+2*roar-4.9*sink]
  const chest=[0,1.9*weight+6.9*coil-11*roar+3*sink, -1.2*weight-13.6*coil+3.9*roar-5.8*sink]
  const chin=[0,3.8*weight+7.5*coil-16*roar+4*sink, -3*weight-20*coil+6.2*roar-7*sink]
  const lean=(frame,d,angle,k)=>{
    const pos=add(frame.p,d)
    return blend({...frame,p:pos},orient(pos,0,angle),k)
  }
  p.H.p=add(p.H.p,pelvis)
  const strength=Math.max(coil,roar,sink*.6)
  const angle=(a,b,c)=>(coil*a+roar*b+sink*c)/Math.max(.001,coil+roar+sink)
  p.C=lean(p.C,chest,angle(.65,-.22,.47),strength)
  p.head=lean(p.head,chin,angle(.48,-.76,.16),strength)
  for(const l of p.limbs){
    const s=l.s
    l.hip=add(l.hip,pelvis)
    l.shoulder=add(l.shoulder,add(chest,[s*(2.5*power-2*coil),1.6*coil,1.8*weight+2.7*roar]))
    const lift=entering?ease(f,4+(s+1)*1.8,25)*(1-ease(f,28,42)):0
    const spread=entering?ease(f,29+(s+1)*.7,43)*(1-ease(f,46,74+(s+1)*2)):0
    // Draw the fists to the sternum, then open the elbows on staggered arcs.
    const delta=[s*(5.2*weight+1.4*power*sin(t)*still),3.7*weight,weight*3.1-sink*3.8]
    const fist=add(l.fist,delta)
    let target=mix(fist,at(p.C,s*8.25,22,-4+s*2.7),lift)
    target=mix(target,at(p.C,s*51,6,6+3*s),spread)
    target[1]+=sin(PI*spread)*14
    target[2]+=sin(PI*spread)*6
    const axis=unit(mix(mix(sub(l.fist,l.wrist),[-s*3,2,4.2],lift),[s*4,2,4.25],spread))
    l.wrist=go(target,axis,-5.7)
    l.fist=target
    l.pole=mix(l.pole,[.68*s,-.62,-1.7],Math.max(lift,spread))
  }
}

// A heavy white outer crest with dark violet roots and bright cold tips.
// The longer locks swing later than their roots and stream back in a gallop.
export function crest(m,p){
  const {C,head:D,power:k=0,wind,wave,fold}=p
  if(k<.01)return
  const t=wave*tau
  // The rib cage pitches through almost a right angle over the hands.
  // Hair roots follow it, but the free tips trail the head in world space.
  const swept=blend(C,orient(C.p,.06*cos(t),-.31+.098*sin(t-.76)),fold*.92)
  const tip=(x,y,z)=>at(swept,x,y,z*(1-.22*fold))
  const hair=(path,r,phase,ref,depth)=>{
    const gust=sin(t-phase)
    const points=path.map((pt,i)=>{
      const w=i/3
      return go(mix(path[0],pt,k),[wind[0]+1.6*gust, -wind[1]-7.5*fold, wind[2]+2.9*gust],k*w*w)
    })
    m.strand(points,u=>{
      const a=r*k*(.71+.44*sin(PI*u)-.68*u**3)
      return [a,a*.77,.23*u]
    },(u,v)=>{
      const root=dye(0x513795,0xa38ded,depth)
      const mid=dye(0xb9a7ff,0xd7eaff,depth)
      const base=dye(dye(root,mid,ease(u,.08,.56)),0xf7fbff,ease(u,.48,.93))
      return shade(base,.94+.15*cos(v*tau+.6)+.14*sin(v*tau*3+.4))
    },ref,9,10)
  }
  for(const s of [-1,1]){
    const a=(x,y,z)=>tip(x*s,y,z),d=(x,y,z)=>at(D,x*s,y,z)
    // Lower row flares over the shoulder and down the back.
    for(let i=0;i<4;i++){
      const n=i*4.65
      hair([at(C,(5+n)*s,-4,10),a(6+n,-12,6),a(11+n,-21,6+i*2),a(11+n,-26+i*2,11+i*3)],
        6.3-i*.36,1.5+i*.47+s*.33,C.x,.14+i*.08)
    }
    hair([at(C,5*s,-3,9),a(11,-15,2),a(8,-20,-7),a(14,-21,-8)],6.1,s*.6,C.x,.18)
    hair([d(7,-2,3),d(12,1,7),a(22,5,11),a(31,1,17)],5.3,.73+s*.4,D.z,.42)
    hair([d(5,-3,7),d(10,4,13),a(25,2,16),a(27,-5,25)],6.1,1.7+s*.5,D.z,.52)
    hair([d(4,0,6),d(9,3,14),a(18,-2,22),a(19,-8,32)],6.9,1.3+s*.38,D.x,.86)
    hair([d(6,0,6),d(6,-6,16),a(14,-18,20),a(13,-21,27)],6.4,1.7+s*.64,D.x,.56)
    hair([d(1,2,7),d(6,3,16),a(10,-2,26),a(9,-10,36)],5.8,2.4+s*.6,D.x,.87)
    // Two wisps curl past the cheek without hiding the silhouette of the jaw.
    hair([d(8,1,5),d(15,9,2),d(11,10,-3),d(9,11,-11)],3.7,.5+s*.22,D.x,.76)
  }
  hair([at(D,0,0,5),at(D,0,-1,18),tip(1,-1,29),tip(-2,-7,42)],6.7,1.25,D.x,.91)
  hair([at(C,0,-4,11),tip(0,-12,17),tip(2,-17,24),tip(3,-22,35)],7.5,2.26,C.x,.57)
}

export const plasma=[0xfcfaff,0xacebff,0x985aff,0xe2c6ff,0xffedff,0xddcaff,0xb291ff,0xf7f7ff]
function fork(m,path,hot,thick=false){
  for(let i=1;i<path.length;i++){
    const a=path[i-1],b=path[i]
    if(thick)for(const d of [[0,0,1],[0,0,-1],[.68,0,0],[-.68,0,0]])
      m.line(add(a,d),add(b,d),plasma[2])
    m.line(a,b,hot)
  }
}

export function stormArms(m,p,l,F){
  const {s,hand:K}=l,k=p.power
  const q=(x,y,z)=>at(F,x*s,y,z)
  const phase=p.wave*tau+.54*s
  // Bands framing each forearm, then swept, angular guard hairs.
  for(const d of [-1,0,1]){
    const tip=q(12+4*k,8*d,19+k*(d===0?10:4)+1.2*sin(phase+d))
    m.strand([q(4,2*d,3),q(10,5*d,6),q(12,7*d,15),tip],
      u=>[5.6*k*(1-u**2.62)+.08,4.9*k*(1-u**2.36)+.08],
      (u,v)=>shade(dye(0x282449,0x8870e8,ease(u,.38,1)),.86+.25*sin(tau*v)),F.y,8,8)
  }
  if(k<.38)return
  const hot=sin(phase)>.12?plasma[0]:plasma[3]
  for(const d of [1,-1]){
    const r=(x,y,z)=>q(x,d*y,z)
    fork(m,[r(-1,7.85,3.5),r(.3,8.85,6.6),r(4.2,8.22,8.25),r(3.43,9.32,11),
      r(7.7,9.53,14.2),r(7.47,9.74,16.3),r(12.1,9.24,19.5)],hot,true)
    fork(m,[r(4,8.16,8),r(7.5,7.77,7),r(11,6.67,9.57)],plasma[1])
    fork(m,[r(3.43,9.32,11),r(.67,9.84,14),r(1.76,9.4,16),r(-1,8.3,18)],plasma[3])
  }
  // Lightning between the knuckles leaves the hand itself dark and legible.
  for(let i=0;i<3;i++){
    const f=(x,y,z)=>at(K,s*x,y+3-i*2.86,z)
    fork(m,[f(-6.48,.2,-.33),f(-6.45,-.18,-2.36),f(-5.4,.15,-4.65)],plasma[3])
  }
}

export function stormFace(m,p){
  const H=p.head,k=p.power
  if(!k||k<.3)return
  for(const s of [-1,1]){
    const a=(x,y,z)=>at(H,x*s,y,z)
    const tail=sin(tau*p.wave+s)*.73
    fork(m,[a(1.6,11.38,.95),a(4.4,11.2,1.55),a(6.3,10.36,2.7)],plasma[0],true)
    fork(m,[a(5,11.2,1.75),a(8,10.4,3.3),a(8.7,9.65,2.9),a(12,7.3,4.5+tail)],plasma[1])
    fork(m,[a(3.3,10.31,.43),a(5.45,10.55,-.84),a(5,9.79,-2.46)],plasma[3])
  }
  fork(m,[at(H,0,10.3,3.6),at(H,-1.25,9.66,6.5),at(H,1,9.06,7.75),at(H,0,8.31,11.2)],plasma[1])
}
