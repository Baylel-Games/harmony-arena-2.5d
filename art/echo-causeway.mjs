// Flooded Causeway. The columns use the same local axes and slice spacing
// as the actors. The grille lifts independently so the arch keeps its shadow.
import {swatch} from './volume.mjs'

const granite=swatch('212335 2c3449 36465a 465a69 617680 809598 9bacaa')
const chipped=swatch('293244 3c4859 4b5c6e 637884 829797 a6b1a2 c8c7af')
const recess=swatch('0f1426 161e32 253047 304157 435464')
const bronze=swatch('482a31 633b31 915939 c28443 dfa757 fcd481 fee6ab')
const jade=swatch('194346 317574 4da897 75d6b3 acf4ce')
const greens=swatch('173335 234b43 386a4c 56874a 87a84a b3c75e')
const {sin,cos,PI}=Math
const sides=[-1,1]
function block(v,x,y,z,w,d,h,stone=granite){
  v.loft([[z,x,y,w-1,d-1],[z+1,x,y,w,d],[z+h-1,x,y,w,d],[z+h,x,y,w-1,d-1]],stone,6)
}
function ivy(v,x,y,z,seed,spread,drape){
  let state=seed
  const rand=()=>((state=Math.imul(state,1664525)+1013904223>>>0)/4294967296)
  for(let i=0;i<38;i++){
    let a=rand()*2*PI,b=rand()*spread,r=1.6+rand()*3
    v.ball(x+cos(a)*b,y+sin(a)*b*.62,z+rand()*2,r,r*.79,r*.78,greens)
  }
  for(let i=0;i<6;i++){
    let u=x+spread*(rand()-.5)*1.5,k=drape*(.3+rand()*.7),p=[u,y+1,z+1]
    for(let n=0;n<k;n+=3){
      let q=[u+2*sin(.19*n),y+3+cos(.3*n),z-n]
      v.rod(p,q,1.3,1.2,greens)
      v.ball(q[0]+(n%2?2:-2),q[1],q[2],2.7,1.8,1.8,greens)
      p=q
    }
  }
}
function column(v,s){
  const h=s?58:88
  block(v,0,0,0,41,40,9)
  block(v,0,0,9,38,37,5,chipped)
  block(v,0,0,14,34,32,5,recess)
  block(v,0,0,19,32,30,4,chipped)
  for(let i=0;i<(s?3:5);i++)block(v,(i%2)*.7,0,23+i*13,29,27,13,i%2?granite:chipped)
  const z=(h-23)/2+23
  for(let k of sides){
    for(let a of [-19,0,19]){
      block(v,a,k*26,23,a?2.3:8,2,h-23,recess)
      block(v,k*28,a,23,2,2,h-23,recess)
    }
    const p=(u,d)=>[u,k*29,z+d]
    const b=s?10:15
    v.chain([[...p(0,-b),1.45],[...p(7,0),1.4],[...p(0,b),1.5],[...p(-7,0),1.4],[...p(0,-b),1.45]],bronze)
    v.ball(0,k*29,z,3.8,2,6,jade)
    v.ball(0,k*30,z,1.6,1.3,2.7,0x55ffcc)
  }
  block(v,0,0,h,32,31,5,recess)
  block(v,0,0,h+5,36,35,7,granite)
  block(v,0,0,h+12,39,37,6,chipped)
  for(let i=0;i<11;i++){
    const a=2*PI*i/11
    v.rod([cos(a)*26,sin(a)*26,h+17],[cos(a)*30,sin(a)*30,h+18],1.3,1.2,bronze)
  }
  ivy(v,-19,34,h+18,317,15,s?27:46)
  ivy(v,21,-24,h+18,918,14,20)
  if(s)block(v,5,7,h+18,15,12,6,granite)
}
export function causeway(clip){
  clip('pier',104,104,79,v=>column(v,false),1)
  clip('broken-pier',104,104,61,v=>column(v,true),1)
  clip('arch',160,78,97,v=>{
    for(const k of sides){
      let x=k*52
      block(v,x,0,0,24,27,9)
      block(v,x,0,9,22,25,5,chipped)
      for(let j=0;j<5;j++)block(v,x,0,14+j*12,16,19,12,j%3?chipped:granite)
      block(v,x,0,74,20,22,5)
      block(v,x,0,79,22,23,5,chipped)
      block(v,x,19,32,10,3,33,recess)
      v.ball(x,23,48,5,3,9,bronze)
      v.ball(x,25,48,3,2,5,0x55ffcc)
      ivy(v,x,21,84,k+221,15,25)
    }
    for(let j=0;j<19;j++){
      const a=PI*(j+.5)/19,b=cos(a),d=sin(a),z=j===9?58:51+j%3
      for(let y=-14;y<=14;y+=7) v.rod([36*b,y,78+36*d],[z*b,y,78+z*d],3.2,4.7,j===9?bronze:j%3?chipped:granite,true)
      v.rod([35*b,16,78+35*d],[39*b,16,78+39*d],2.9,3.2,granite)
    }
    v.ball(0,20,121,3.8,2.3,6,0x55ffcc)
    ivy(v,-21,14,125,236,16,18)
    ivy(v,34,14,114,112,13,16)
  },1)
  clip('grille',86,32,78,v=>{
    for(let i=-4;i<=4;i++){
      const x=i*8.15,h=80+Math.sqrt(36*36-x*x)
      block(v,x,0,6,3.9,5,h-6,i%2?granite:recess)
      v.rod([x,0,1],[x,0,13],.6,3.8,bronze)
      for(let z of [21,73])v.ball(x,8.5,z,1.9,1.5,2,bronze)
    }
    for(let z of [18,70])block(v,0,0,z,38,8,7,recess)
    v.chain([[0,9,22,2.5],[20,9,47,2],[0,9,72,2.5],[-20,9,47,2],[0,9,22,2.5]],bronze)
    v.ball(0,9,47,8,4,10,bronze)
    v.ball(0,12,47,3,2,6,0xffa02e)
  },1)
}
