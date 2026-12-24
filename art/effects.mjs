// Native, emissive 3D stacks. Rings sit on the ground, the fireball points
// along +Y and the game tilts the sparks along their velocities.
import {sculpt,swatch} from './volume.mjs'
const {cos,sin,PI}=Math
const TAU=2*PI
const fire=swatch('c61d16 f0370b ff5c0c ff9415 ffcd29 fff58a fffff2')
const [red,orange,flame,gold,yellow,light,white]=fire
const wood=swatch('241628 49242a 803b27 b56632 f3a647')
const band=swatch('361721 9f421f e89b28 ffe679')
const silk=swatch('3a1221 711325 a91c1e da3622 ff6522')
const dark=0x211329
export function effects(root){
 const objects=[]
 function add(id,w,h,count,frames,fn,emissive=fire){
   const names=Array.from({length:frames},(_,i)=>{
      const s=sculpt(w,h,count),file='sheets/'+id+i+'.png'
      fn(s,i*TAU/frames)
      s.png(root+'/'+file)
      return file
   })
   objects.push({id,w,h,count,view:64,pos:[32,44],loop:frames/24,fps:24,rate:24,
     lightScale:1,shadowSlice:id==='daruma'?1:count-1,parts:[],paints:[{
      frames:names,blink:[],parts:[],emissive:emissive.map(c=>[c>>16,(c>>8)&255,c&255])}]})
 }
 // A lacquered daruma on a bound wooden post, with a circular brass target.
 add('daruma',52,48,50,1,({loft,rod,ball})=>{
   const disk=(z,h,r,R,c)=>loft([[z,0,0,r,r],[z+h,0,0,R,R]],c)
   disk(0,4,17,16,wood)
   disk(4,4,15,12,dark)
   disk(8,28,6,6,wood)
   for(const z of [6,10,15,23,27,31])disk(z,2,z===6?15:8,z===6?15:8,band)
   for(const s of [-1,1]){
     rod([0,0,9],[s*11,0,3],3,4,wood)
     rod([0,0,29],[s*21,0,29],3.7,3.7,wood)
     rod([s*17,0,29],[s*20,0,29],4.7,4.7,band,true)
     rod([s*13,0,27],[s*15,1,18],1.6,2,silk)
   }
   disk(31,2,13,14,band)
   ball(0,0,47,18,16,19,silk)
   ball(0,8,52,15,9,10,band)
   ball(0,10,52,14,8,9,0xffddb1)
   for(const s of [-1,1]){
     rod([s*2,18,55],[s*11,14,58],1.4,1.9,dark)
     ball(s*6,17,52,3.6,2,3.3,0xfff9cd)
     ball(s*6,18,52,1.8,1.8,2.1,dark)
     rod([s*1,18,49],[s*10,15,47],.91,1.4,dark)
     rod([s*10,15,47],[s*13,12,50],1.4,.8,dark)
     for(const i of [0,1,2])rod([s*(8+3*i),12-i*2,35+i],[s*(9+3*i),14-i*2,41+i],1.2,.9,band)
   }
   for(const [r,y,c] of [[6,15,band],[4,16,dark],[2,17,0xffba39]])ball(0,y,39,r,1.8,r,c)
   disk(65,2,7,6,band)
 },[])
 add('fireball',36,72,22,6,({ball,rod},t)=>{
   ball(0,0,14,11,12,11,orange)
   for(let j=0;j<10;j++){
     const a=j*TAU/10+t*.5, b=a+.55, c=b-.33
     const len=21+8*sin(j*11+t)
     const p=[cos(a)*7,4,14+sin(a)*7]
     const q=[cos(b)*10,-9,14+sin(b)*10]
     const tail=[cos(c)*7,-len,14+sin(c)*7]
     rod(p,q,4,3.1,j%3?flame:orange)
     rod(q,tail,3.1,.4,j%3?orange:red)
     rod([p[0],6,p[2]],q,4.1,1.3,j%2?gold:yellow)
   }
   ball(0,4,14,10.5,10,10.4,yellow)
   ball(0,6,15,9.5,9.5,9.5,light)
   ball(0,8,16,8.5,8,8,white)
   for(const s of [-1,1])rod([s*8,6,20],[s*9,-15,21],2.2,.3,white)
 })
 // Short curved tongues anchored to the target, with split tips and a light core.
 add('lick',24,20,20,6,({rod,ball},t)=>{
   const x=2*cos(t), y=1.5*sin(t)
   ball(0,0,5,4.7,4.7,5.6,orange)
   rod([0,0,5],[x-1,y,14],4.7,3.8,flame)
   rod([x-1,y,14],[x+2,y,20+2*sin(t)],3.8,1.9,orange)
   rod([x+2,y,20+2*sin(t)],[x+cos(t),y,25+2*sin(t)],2,.4,red)
   rod([0,0,5],[4+x,0,13],3.7,2.4,gold)
   rod([4+x,0,13],[5,0,18+sin(t)*2],2.4,.4,orange)
   rod([0,2,4],[x,2+y,13],4.4,2.6,yellow)
   rod([x,2+y,13],[x+1,1+y,18],2.6,.41,gold)
   rod([0,5,5],[x,4+y,11],2.4,.8,light)
 })
 add('coal',14,14,10,1,({ball})=>ball(0,0,6,5.9,5.9,5.9,white))
 add('streak',8,26,5,1,({rod})=>rod([0,-10,2],[0,10,2],.25,1.2,white))
 add('shock',76,76,3,1,({rod})=>{
   const p=(a,r)=>[cos(a)*r,sin(a)*r,1]
   for(let j=0;j<96;j++){
     const a=j*TAU/96
     if(j%24<21)rod(p(a,32),p(a+.075,32),1.2,1.2,j%24<16?yellow:orange)
     if(j%24<14)rod(p(a+.15,29),p(a+.23,29),1.1,1.1,flame)
     if(j%12===0)rod(p(a,32),p(a,37),1.6,.6,light)
   }
 })
 add('burst',72,72,44,5,({rod,ball},t)=>{
   ball(0,0,26,12,12,12,light)
   for(let j=0;j<15;j++){
     const a=j*TAU/15, h=sin(7*j+t)*5
     const p=[cos(a)*7,sin(a)*7,26+h]
     const q=[cos(a+.23)*16,sin(a+.23)*16,29+h*2]
     const r=[cos(a+.42)*(24+h),sin(a+.42)*(24+h),34+h*3]
     rod(p,q,7,4,j%2?gold:flame)
     rod(q,r,4,.4,j%2?flame:orange)
     rod(p,[q[0],q[1],q[2]+3],5,1.3,j%2?light:yellow)
     if(j%3===0)rod(q,[q[0]*1.3,q[1]*1.3,51+h],3,.4,gold)
   }
   ball(0,0,30,11,11,11,white)
 })
 return objects
}
