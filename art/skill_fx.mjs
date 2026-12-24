// The art is built from horizontal voxel cuts. Only the warning and
// cooling decals are flat, so they hug the courtyard through a camera turn.
import {sculpt,swatch} from './volume.mjs'
const {cos,sin,abs,hypot,floor,atan2,PI}=Math
const TAU=2*PI
const fire=swatch('9e1821 e02d0e ff5411 ff9121 ffd23d fff58a fffff0')
const [red,orange,flame,gold,yellow,light,white]=fire
const [teal,mint]=swatch('38d2d2 aaffef')
const rock=swatch('201726 38202a 60262a 963930 d54827')
export function skillEffects(root) {
 const result=[]
 function effect(id,w,h,count,n,fn,em=fire){
   const frames=Array.from({length:n},(_,i)=>{
     const volume=sculpt(w,h,count),file='sheets/'+id+'-'+i+'.png'
     fn(volume,i*TAU/n)
     volume.png(root+file)
     return file
   })
   result.push({id,w,h,count,view:64,pos:[32,44],loop:n/16,fps:16,rate:24,
     lightScale:1,shadowSlice:count-1,parts:[],paints:[{
     frames,blink:[],parts:[],emissive:em.map(c=>[c>>16,(c>>8)&255,c&255])}]})
 }
 effect('sun',76,84,48,8,({ball,rod},t)=>{
   ball(0,0,35,26,26,26,(x,y,z)=>fire[3+floor(1.48+1.4*sin(t*2+.22*y+.18*z+.13*x))])
   for(let j=0;j<14;j++){
     const a=j*TAU/14+t, len=18+11*sin(5*a-t)
     const arc=(a,y,r)=>[cos(a)*r,y,35+sin(a)*r]
     const p=arc(a,12,18), q=arc(a+.66,0,26), r=arc(a+1.45,-len,22)
     rod(p,q,5,4.4,j%3?flame:yellow)
     rod(q,r,4.5,.7,j%2?orange:flame)
     rod(arc(a,13,19),arc(a+.74,-1,29),3.7,1,j%2?light:gold)
     if(j%2)rod(arc(a+.7,2,33),arc(a+1.25,-8,32),1.6,.6,gold)
   }
   ball(0,5,35,21,21,21,light)
   ball(0,8,35,18,18,18,white)
 })
 effect('comet',42,42,62,6,({ball,rod},t)=>{
    ball(0,0,16,14,14,14,flame)
    for(let i=0;i<10;i++){
      const a=i*TAU/10+t, high=61+20*sin(i*7+t)
      const p=[12*cos(a),12*sin(a),14], q=[14*cos(a+.4),14*sin(a+.4),32]
      rod(p,q,5,4,i%2?orange:gold)
      rod(q,[8*cos(a+.91),8*sin(a+.91),high],4.6,.1,i%3?flame:orange)
      rod([p[0],p[1],11],q,3,1,i%3?yellow:light)
    }
    rod([0,0,14],[1,1,69],12,1,light)
    ball(0,0,12,10,10,10,white)
 })
 // A jagged basalt fin, with a bright crack that forks near the tip.
 effect('basalt',42,48,52,1,({loft,rod})=>{
   loft([[0,0,0,14,13],[15,0,1,14,14],[40,-2,7,9,10],[69,-7,16,.5,.5]],rock,1.3)
   for(let i=0;i<5;i++){
     const a=i*TAU/5,p=[12*cos(a),13*sin(a),3],q=[10*cos(a+.35)-1,10*sin(a+.35)+5,30]
     rod(p,q,2.1,1.4,flame)
     rod(q,[-7+5*cos(a),11+6*sin(a),54],1.7,.45,gold)
     rod(p,q,1.2,.7,light)
   }
 })
 effect('magma',70,40,9,5,({loft},t)=>{
   loft([[0,0,0,32,17],[2,0,0,32,17]],(x,y)=>{
      const q=sin(.36*x+.2*y+t)+sin(.52*y-.14*x)+sin(.18*x-.36*y+t)
      if(abs(x)>29+q||abs(y)>14+q)return null
      return q<-.65?rock[1]:q<-.16?red:q<.75?orange:q<1.38?flame:q<2.1?gold:light
   },3.8)
 })
 for(const id of ['sight','rune','ash']){
    effect(id,98,98,2,1,({loft})=>{
      loft([[0,0,0,48,48],[.5,0,0,48,48]],(x,y)=>{
        const r=hypot(x,y),a=atan2(y,x)+PI
        if(id==='ash') {
          const g=sin(15*a+r*.2)+sin(9*a+r*.11)+sin(x*.63+y*.5)
          if(r>35+5*g)return null
          return g>1.75&&r>18?orange:g<-.25?rock[0]:rock[1]
        }
        const cool=id==='sight'
        if(r>39&&r<42&&(!cool||sin(8*a)>.0))return cool?teal:flame
        if(r>35&&r<36.7&&sin(4*a)>.08)return cool?mint:light
        if(r>27&&r<47&&abs(sin(a*4))<(r-27)*.011)return cool?mint:yellow
        if(r<27&&!cool&&abs(r-19-7*cos(a*5))<1.2)return gold
        return null
      })
    },[...fire,mint,teal])
 }
 return result
}
