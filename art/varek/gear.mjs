import {sculpt,swatch,dz} from '../volume.mjs'
import {flask} from './water-flask.mjs'
const {abs,max}=Math
export function equipment(path){
 const objects=[]
function register(id,w,h,count,frames,fps=24,bank=9){
 objects.push({id,w,h,count,indexed:true,paletteBank:bank,view:256,pos:[128,180],shadowSlice:1,lightScale:1,loop:frames.length/fps,fps,rate:120,solid:10,parts:[],paints:[{emissive:[],blink:[],frames,parts:[]}]})
}
// Solid steel links, alternating oval openings, and a riveted five-point mace.
// Each link is a separately oriented 3D Susuki object. Its axis is local Z.
const iron=swatch('51516f 727ea4 8f9cc4 b4c4e7 cedcfb e7f1ff fff9e7 ffffff')
for(const flip of [0,1]){
 const w=8,h=8,d=7,m=sculpt(w,h,d)
 const curve=[]
 for(let i=0;i<=24;i++){
   const t=i*Math.PI/12,x=Math.sin(t)*1.75,z=3*dz+Math.cos(t)*4.07
   curve.push([flip?0:x,flip?x:0,z,.94])
 }
 m.chain(curve,iron)
 const id='iron-'+flip, file=id+'.png';m.png(path+file)
 register(id,w,h,d,[file],24,10)
}
{
 const w=26,h=26,d=15,m=sculpt(w,h,d),z=7*dz
 const edge=swatch('151829 232641 353857 51546d 697492 868fb0 c1c9ea eff6ff')
 m.ball(0,0,z,5.29,5.29,5.84,edge)
 m.loft([[z-1.45,0,0,5.27,5.27],[z-.76,0,0,5.72,5.72],[z+.76,0,0,5.72,5.72],[z+1.45,0,0,5.27,5.27]],iron)
 for(let i=0;i<5;i++){
   const t=2*Math.PI*i/5,a=Math.cos(t),b=Math.sin(t)
   m.rod([4.17*a,4.17*b,z],[11.36*a,11.36*b,z],2.31,.75,iron)
 }
 m.rod([0,0,z+3.5],[0,0,z+10.48],2.54,.59,iron)
 m.rod([0,0,z-4],[0,0,z-9.78],2.73,1.08,edge)
 const id='mace',file=id+'.png';m.png(path+file);register(id,w,h,d,[file],24,10)
}

 objects.push(flask(path),blade(path))
 return objects
}
function blade(root){
 const id='silver-stake',w=16,h=16,count=22
 const col=new Uint32Array(w*h*count)
 const tool=sculpt(w,h,count,{col,size:{w,h,count}})
 const ramp=swatch('141122 26314b 555878 878ca6 c7d7e7 e4eeff fffbfa 3b1a2e 942344 f1585a 9b5231 fcc467 fff9ba')
 for(let z=0;z<count;z++)for(let y=0;y<h;y++)for(let x=0;x<w;x++){
   const a=x+.5-w/2,b=y+.5-h/2,ax=abs(a),by=abs(b),r=Math.hypot(a,b)
   const side=(-a+b)/max(.1,r)
   let k=-1
   if(z===0||z===1){
     if(r<(z?3.75:2.79))k=side>0?5:2
     if(r<1.6)k=9
   }else if(z<7){
     if(r<1.99)k=z%2?7:8
   }else if(z===7||z===8||z===9){
     if(r<3.65)k=side>0?11:10
     if(z===8&&ax+by*.85<7.8&&by<1.78)k=b>0?6:3
     if(z===8&&ax<1.1)k=9
   }else{
     const edge=(22-z)*.276+.86
     if(ax+by<edge){
       k=a<0?(b<0?4:6):(b<0?1:3)
       if(z<15&&ax<1)k=11
       if(z>18)k=6
     }
   }
   if(k>=0)col[(z*h+y)*w+x]=ramp[k]
 }
 tool.png(root+id+'.png')
 return {id,w,h,count,indexed:true,paletteBank:11,view:256,pos:[128,180],shadowSlice:1,lightScale:1,loop:1,fps:1,rate:120,solid:0,parts:[],paints:[{emissive:[[255,251,250],[252,196,103]],blink:[],frames:[id+'.png'],parts:[]}]}
}
