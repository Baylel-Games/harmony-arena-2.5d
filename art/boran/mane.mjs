import {at,mul,go,tau,X} from '../rig/math.mjs'
import {shade} from '../rig/mesh.mjs'
import {crest,stormFace} from './storm.mjs'
const {sin,cos,PI}=Math
export const fur=0x23263d, ink=0x151627, hide=0x654748
const cheek=0x32232f, nose=0x493038, tusk=0xc4a77e
// Chunky locks with ridges readable at one screen pixel per court unit.
// Wind only moves the free ends. Long tips trail the shorter guard hairs.
export function lock(m,path,wide,deep,base,ref=X,wind=[0,0,0]){
  const curve=path.map((pt,i)=>go(pt,wind,[0,.04,.48,1][i]))
  const paint=(u,v)=>shade(base,(.74+.39*sin(PI*u)+.25*u)*(.9+.16*cos(2*tau*v+.81*u)))
  m.strand(curve,t=>{
    const f=(.69+.38*sin(PI*t))*(1-t**2.5)+.028
    return [wide*f,deep*f,.18*sin(PI*t)]
  },paint,ref,8,7)
}
function mane(m,p){
  const {C,head:D,wind}=p
  // The collar bridges the neck while the head can scan independently.
  const back=at(C,0,-1.7,7.8)
  m.oval(back,17,11.8,11.4,0x818397,C,15,9)
  m.oval(at(D,0,-5,2.4),12.8,11.6,10.8,0xb4b6ca,D,13,8)
  for(const s of [-1,1]){
    const a=(x,y,z)=>at(C,x*s,y,z), b=(x,y,z)=>at(D,x*s,y,z)
    const w=mul(wind,1.08+.16*s)
    // Swept silhouette feathers are separated above the main collar.
    lock(m,[b(5,-1,8),b(11,-1,13),a(14,-2,15),a(21,-7,16.3)],3.3,2.4,0xb0b9da,D.z,w)
    lock(m,[b(2,-3,9),b(7,1,16),a(11,-7,16),a(14,-11,19.5)],3.5,2.6,0xc0c6e4,D.z,w)
    // White bib split around the charcoal beard, sweeping up over the traps.
    lock(m,[b(7,1,-1),b(10,4,0),a(13,13,3),a(11,12,-5)],3.05,3.8,0xa9aac0,D.x,w)
    lock(m,[b(7,0,6),b(14,3,7),a(16,6,9),a(20,4,11)],4.3,3.5,0xc0c2db,D.z,w)
    lock(m,[b(9,-1,3),b(13,2,4),a(13,12,8),a(15,9,1)],3.65,3.15,0xd1d3eb,D.x,w)
    lock(m,[b(7,-1,8),b(13,-3,13),a(14,2,14),a(19,-4,12)],4.8,4.2,0xbdbfd9,D.z,w)
    lock(m,[b(5,-1,9),b(10,-1,13),a(13,5,14),a(17,1,16)],3.7,3.65,0xd6d7ef,D.z,w)
    // Short, dark tapered tips at the base, longer silver waves on top.
    for(let i=0;i<3;i++){
      const x=6.9+i*4.3
      lock(m,[a(x-3,-4,8),a(x,-9,10),a(x+3,-13,4),a(x+1.6,-12,-6+i*4)],
        4.1,3.6,[0x777e99,0x9ca1b9,0xa9acc7][i],C.x,mul(w,1.32-.17*i))
      lock(m,[b(1.9+i*2,-4,6),a(x-4,-3,19),a(x+1,-12,12),a(x+2,-15,3+i*3)],
        4.55,3.9,[0xbfc4df,0xb7bdd6,0xc9cbe1][i],C.x,mul(w,1.14))
    }
    lock(m,[a(1,-8,8),a(3,-15,6),a(5,-15,0),a(2,-12,-10)],4.3,3.4,0x979dbb,C.x,w)
  }
  for(const [x,height,depth] of [[-5,14,9],[5,15,10],[0,16,6]]){
    lock(m,[at(D,x*.68,2,6),at(D,x,2,height+1),at(D,x,-10,height),at(C,x*1.66+4,-depth-3,18.6)],
      4.72,3.8,x===0?0xd4d8ee:0xbfc4dc,D.x,mul(wind,1.42))
  }
  lock(m,[at(C,0,-8,9),at(C,0,-14,12),at(C,-1,-18,8),at(C,0,-16,1)],4.8,3.8,0xc4c6df,C.x,wind)
}
export function face(m,p){
  mane(m,p)
  crest(m,p)
  const power=p.power||0, roar=p.roar||0
  const D=p.head, b=(...v)=>at(D,...v)
  m.oval(D.p,9.25,8.35,9.7,ink,D,14,10)
  m.oval(b(0,4,.2),7.25,5.25,7.24,hide,D,14,9)
  m.oval(b(0,6.6,-3.95),5.9,4.55,4.2,nose,D)
  // Brow, mutton chops, compact rounded ears and lower canine teeth.
  for(const s of [-1,1]){
    const q=(x,y,z)=>b(s*x,y,z)
    m.oval(q(8.7,2.1,1.35),1.85,1.9,2.6,nose,D)
    m.oval(q(8.9,3.5,1.32),1.12,.66,1.48,cheek,D)
    for(let i=0;i<3;i++){
      const z=2.7-i*3.7
      lock(m,[q(4,4,z),q(8,6,z+.9),q(10,2,z),q(11.9-i,0,z-2.6-i*1.2)],
        3.2,3.25,[0x242941,ink,0x212235][i],D.z)
    }
    lock(m,[q(3,3,-4),q(7,6,-6),q(7,4,-9),q(5,2,-12)],2.9,3.2,ink,D.x)
    lock(m,[q(2,5,5),q(3,5,9),q(8,4,10),q(10,3,12.5)],3.55,3.2,fur,D.x)
    m.oval(q(3.43,8,1.25),3.12,1.29,1.82,0x201323,D)
    m.strand([q(.35,8.3,2.75),q(1.87,10,2.5),q(4.62,9.1,3.7),q(6,7.1,4.25)],
      u=>1.35-.31*u,0x442f36,D.z,8,6)
    if(!p.blink){
      const start=q(1.43,10.96,1.07),end=q(5.47,10.12,2.18)
      m.oval(q(3.4,9.94,1.52),2.38,1.1,1.46,0x872af8,D)
      m.line(start,end,0xce95ff)
      m.line(q(1.95,10.91,2.03),q(5.2,10.2,2.94),0x9357ff)
      m.line(q(2.3,11.06,1.35),q(4.3,10.96,1.89),0xffedff)
    }
  }
  lock(m,[b(0,2,6.8),b(0,8,9),b(0,8,11),b(-1.5,4,15.4)],3.68,2.7,0x24283f,D.x)
  lock(m,[b(0,3,-6),b(0,9,-8),b(0,7,-11),b(0,5,-14.5)],4.85,3.8,ink,D.x,p.wind)
  m.oval(b(0,9.38,-1.6),4.6,2.75,2.57,0x795458,D,13,7)
  m.oval(b(0,10.97,-.32),3.34,1.9,1.88,nose,D,12,7)
  if(roar>.03){
    m.oval(b(0,10.18,-5-2*roar),4.84,2.03,1.3+4.35*roar,0x1b1020,D,14,9)
    m.oval(b(0,11.67,-5.3-4.1*roar),3.64,.52,1.62*roar,0xa44c68,D)
    for(let i=-1;i<=1;i++)m.oval(b(i*1.35,12.05,-4.1),.84,.77,.94,0xe9dbbc,D)
  }
  m.oval(b(0,9.4,-5.7-5.8*roar),4.98,2.25,1.65,hide,D)
  for(const s of [-1,1]){
    const q=(x,y,z)=>b(s*x,y,z)
    m.line(q(1,12.78,-.53),q(2.1,12.63,.02),0x1d1521)
    m.line(q(0,11.77,-4-5.8*roar),q(4.48,10.68,-4.47-5*roar),0x241527)
    m.taper(q(3.9,10.83,-5.27-5.8*roar),q(3.77,11.57+power,-3.24-4*roar-1.6*power),.64+.53*power,.12,tusk,D.x)
  }
  m.line(b(5,9.2,2),b(6.6,7.42,3.2),0xaa7fff)
  m.line(b(6.6,7.42,3.2),b(6.15,6.6,5.32),0xaa7fff)
  stormFace(m,p)
}
