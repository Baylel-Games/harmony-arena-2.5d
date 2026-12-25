// Scorch • Harmony Arena. +Y faces the viewer, Z goes up. The sculpt
// generates one native Susuki object with a two-second idle animation.
import { rig, fieldSize } from './stride.mjs'
import { sculpt, swatch, dz } from './volume.mjs'
import { mkdirSync,writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
process.chdir(fileURLToPath(new URL('../',import.meta.url)))
const {sin,cos,abs,atan2,PI,min,max}=Math
const TAU=2*PI
const skin=swatch('171221 251925 39232e 4b2d32 623738 82443c a65441')
const braid=swatch('100f1c 211623 36232b 503132 6b4037')
const iron=swatch('0f1020 1d1926 312633 4a3640 675056 916353')
const obsidian=swatch('0c0a19 17131f 251c2c 382837 54323a 796060')
const gold=swatch('492024 81371d af5417 e48222 f8ad38 ffda69 fff5ad')
const brass=swatch('281621 502329 7c3a21 a95923 dc8026 ffbb46')
const silk=swatch('98252a c6401d e95f1b ff861e ffa733 ffc548 ffdf70')
const red=swatch('530f21 871422 b9231c e13619 fd5620 ff8631')
const lava=swatch('af1e19 e93216 ff4913 ff661a ff822b')
const sole=swatch('160f1c 311e22 582e24 8b482a bc6d29')
const fire=swatch('cc241a ff4010 ff7310 ffa416 ffdb32 fff56a ffffc6')
const eye=0xffeb62, shade=0x130e18
const w=232,h=156,count=110,frames=24
const dir='assets/scorch'
mkdirSync(dir+'/sheets',{recursive:true})
const names=[]

function figure(f,action='studio',length=frames,attack=null) {
 const moving=attack||action==='walk'||action==='run'
 const t=TAU*f/length, b=moving?0:sin(t)*1.24, pulse=t*(moving?1:3)
 const body=action==='studio'?null:rig(action,t,attack?.size,attack?.bone)
 const bone=(name,s=1)=>body?.bone(name,s)
 const {ball,loft,rod,chain,png}=sculpt(w,h,count,body)
 // A folded ribbon of fire has a hot centre, orange skin and a cooler tip.
 function plume(path,phase,amount,hot=0) {
   const pts=path.map(([x,y,z,r],i)=>{
     const u=i/(path.length-1), q=phase+u*5.2-pulse
     return [x+amount*u*sin(q),y+amount*u*cos(q),z+amount*u*sin(q+.9),r*(1+.09*sin(q+1))]
   })
   for(let i=1;i<pts.length;i++) {
     const a=pts[i-1], c=pts[i]
     rod(a.slice(0,3),c.slice(0,3),a[3],c[3],(x,y,z,nx,ny,nz,u)=>{
       const v=(i-1+u)/(pts.length-1)
       const l=ny*.28+nz*.52-nx*.15
       const q=3.0+hot-2.6*v+2*l/max(1,a[3]+u*(c[3]-a[3]))+.48*sin(10*v+phase-pulse)
       return fire[max(0,min(6,Math.floor(q)))]
     })
   }
 }
 // The shaft passes behind the body through the open space under the elbow.
 bone("staff")
 const grip = 61+b*.46
 const pole=(x,y=0,z=0)=>[x,-20.8-.46*x+y,grip+.406*(x+30)+z]
 const seg=(x,X,r,R,m)=>rod(pole(x),pole(X),r,R,m,true)
 seg(-76,56,2.1,2.5,obsidian)
 seg(-57,-29,3.8,2.6,sole)
 for(let x=-55;x<-30;x+=3.8)seg(x,x+1.25,3.95,3.95,brass)
 for(const x of [-59,-56,-46,-35,-25,38,44,48,53]) {
   seg(x,x+2.6,4.5,4.5,gold)
   seg(x+.2,x+1,4.8,4.8,brass)
 }
 seg(-102,-80,.5,6.6,obsidian);seg(-80,-64,6.6,3.1,obsidian)
 for(const x of [-89,-80,-70]) {
   for(const s of [-1,1])rod(pole(x),pole(x-7,s*3,s*11.4),3.75,.4,obsidian)
   ball(...pole(x,6),2,1.9,2.3,x===-78?fire[4]:gold)
 }
 for(const s of [-1,1])chain([...[-66,-76,-85,-97,-105].map((x,i)=>[...pole(x,s*2.7,s*sin(i)*2),[2,3.7,3,1.7,.3][i]])],obsidian)
 rod(pole(-76,5,0),pole(-83,6.8,-1),2.1,1.45,gold)
 ball(...pole(-80,7.3),2.05,1.36,1.65,fire[4])
 // Split blackened tines around the blazing end.
 seg(45,76,3.6,.6,obsidian)
 for(const s of [-1,1]) {
   chain([[...pole(41),3],[...pole(52,0,s*5),4.6],[...pole(62,s*2,s*8),3.4],
     [...pole(70,s*3,s*6),2],[...pole(82,0,s*4),.2]],iron)
   rod(pole(52,0,s*4),pole(54,0,s*12),3.7,.3,obsidian)
 }
 const wick=ps=>ps.map(([x,y,z,r])=>[...pole(x,y,z),r])
 plume(wick([[54,-2,3,2],[68,-3,9,4],[76,-3,13,4],[81,-4,21,3],[87,-4,22,2],[92,-4,20,.36]]),.5,3.8,.9)
 plume(wick([[61,0,1,3],[73,0,1,7],[84,0,4,8],[91,1,9,6],[99,2,12,4],[106,2,11,2],[109,2,6,.45]]),3,3.4,1.8)
 plume(wick([[67,0,-6,2],[76,1,-7,4.7],[84,1,-7,4],[90,0,-2,3.4],[96,0,0,2],[100,0,-2,.2]]),.5,4.1,.5)
 plume(wick([[57,2,1,.6],[69,4,3,3.6],[78,6,6,5],[86,6,6,4],[92,5,12,2],[101,6,13,.4]]),4.5,3.6,2.55)
 plume(wick([[66,3,9,.5],[74,6,10,2.4],[82,5,14,2.5],[86,5,21,.3]]),2.6,3.4,1.9)
 plume(wick([[76,6,-5,2.5],[84,6,-9,2],[88,6,-7,1.6],[94,6,-5,.4]]),3.4,3.1,1.7)
 plume(wick([[85,3,3,1.5],[95,4,5,3.4],[100,4,2,3],[105,4,4,1.1],[107,4,8,.35]]),.4,2.75,.5)
 plume(wick([[63,3,-4,.8],[72,4,-10,2.1],[76,4,-15,2.2],[82,3,-16,1.4],[86,3,-14,.4]]),.5,3.1,.8)
 plume(wick([[80,4,7,3],[86,3,11,3.5],[95,3,15,3],[101,3,15,1.9],[104,3,12,.3]]),2.1,2.2,2.3)
 // Trousers are two independent puffed shapes with scalloped dark hems,
 // cut-in points of gold fabric and small diamond-shaped embroideries.
 for (const s of [-1,1]) {
   bone("foot",s)
   const X=s*18, Y=s*2.7
   loft([[0,X+s,Y+3,6,10],[2.5,X+s,Y+3,6,10],[4,X+s,Y+3,5.5,9]],sole,3)
   loft([[1.5,X+s,Y+3,6.2,10.4],[2.7,X+s,Y+3,6.1,10.3]],brass,3)
   ball(X+s,Y+3,4,5.5,9.3,3.5,skin)
   for(let i=-2;i<3;i++)ball(X+s+i*1.95,Y+10.2,4.3,1.13,2.6-abs(i)*.35,1.6,skin)
   for(const y of [2,8])ball(X+s,Y+y,5,5.85,1.55,3.55,y===2?sole:gold)
   bone("shin",s)
   loft([[4,X,Y,4.8,5],[11,X,Y,4.3,4.4],[21,X-s,Y,6.5,6.5],[32,s*16,Y+1,6.4,6.8]],braid)
   for(let k=0;k<4;k++){
     const z=8+k*4, side=k%2===0?s:-s
     rod([X-4*side,Y+1,z-1],[X+4*side,Y+2,z+4],1.6,1.8,k===0?gold:iron)
     rod([X-3*side,Y+3.8,z],[X+4*side,Y+4.4,z+3.3],1.36,1.35,k===3?brass:iron)
   }
   const K=s*16
   loft([[20,K,Y+2,5,6],[26,K,Y+2,7.1,7.3],[32,K,Y+1,6.9,7.2],[35,K,Y,6.5,6]],iron,2.8)
   chain([[K-6,Y+7,27,1.4],[K,Y+9,21,1.6],[K+6,Y+7,27,1.5]],gold)
   loft([[30,K,Y+1,7.55,7.6],[34,K,Y+1,7.7,7.8]],brass)
   loft([[32,K,Y+1,7.9,7.9],[33.5,K,Y+1,8,7.8]],gold)
   bone("thigh",s)
   loft([[32,K,Y+1,6.1,6.9],[35,s*17,Y+1,10,10],[41,s*17,Y,12.5,11.3],
     [47,s*16,Y,12.9,11.7],[54,s*14,Y,12.2,11],[65,s*10,Y*.35,11.2,10.8],
     [71,s*9,0,9,9]],(x,y,z,nx,ny)=>{
       const a=atan2(ny,nx*s), u=a*5.1+.1*z*s
       const hem=39+4.5*sin(u)+3*cos(2*u+.6)+2.5*cos(a*3+1)
       if(z<hem || (z<48 && sin(a*8+z*.4)>.71 && z>hem-4 && z<hem+3)) return braid
       if(abs(z-58)*.62+abs(s*x-15)<2.9 && abs(y)>6 || abs(z-64)*.7+abs(y-Y)<2.3 && abs(x)>17)return red
       if(sin(a*6.2+.22*z)>.71 && z<52)return silk[2]
       return silk
     },2.3)
 }
 bone("belt")
 ball(0,0,65,17.4,10.5,9.2,red)
 // Back panel and torn silk hanging from the front of the belt.
 for(const s of [-1,1]) {
   bone("sash",s)
   for(let i=0;i<32;i++) {
     const z=21+i*1.5, u=(68-z)/47, x=sin(5*u+t)*2.1*u, y=s*(11.7+u*2+sin(7*u+t)*1.7)
     const width=8.1-1.6*u+1.2*sin(4*u)
     loft([[z,x,y,width,2.25],[z+1.51,x,y,width,2.25]],(X,Y,Z)=>{
       if(Z<20+abs(X-x)*1.46+4.7*(1+sin(X*1.38)) || (Z<38 && abs(X-x+4-u*6)<.8))return null
       const fold=cos(.98*(X-x)+u*1.6)
       return red[(s===1?2:1)+(fold>.44?1:0)-(fold<-.65?1:0)+(Z>59?1:0)]
     },3)
   }
 }
 // Tapered rib cage, lats and stomach. Raise the sternum as he inhales.
 bone("chest")
 const z0=103+b
 loft([[70,0,0,13,8.5],[78,0,0,12.6,8.4],[86+b*.33,0,0,14.4,8.9],
   [95+b,0,0,19.5,10.6],[z0,0,0,23,11],[108+b,0,0,19,10],[114+b,0,-1,7,6]],skin,2.4)
 for(const s of [-1,1]) {
   bone("chest")
   ball(s*10,-6,98+b,10,6,11.4,skin)
   rod([s*6,-3,110+b],[s*20,0,z0],6,6.6,skin)
   ball(9.7*s,7.3,101+b,10.4,6.15+b*.15,7.6,skin)
   for(let i=0;i<3;i++) {
     const x=4.2+i*.55
     ball(s*x,7.2+i*.55,78+i*6.8+b*i*.35,4.35+i*.58,2.95+i*.25,4.7,skin)
     rod([s*(8.4+i*1.1),5.7,79+i*5.25],[s*(11+i*2.7),3.7,83+i*5.75+b],2.65,3.8,skin)
   }
   bone("arm",s)
   const elbow=[s*30,s<0?-5.7:-1.7,82+.75*b], wrist=[s*30.6,s<0?-6.5:7,66+.5*b]
   rod([s*24,0,z0],elbow,7.7,5.25,skin)
   ball(s*27,1.3,92+b,6.8,6.1,10,skin)
   ball(s*26,-3,92+b,6.7,6,10.7,skin)
   // Painted broken ring on each shoulder and a lightning-shaped tail.
   ball(s*24.3,0,z0,9.3,10.3,9.8,(x,y,z,nx,ny,nz)=>{
      const d=(abs(x)-23)*.69+(z-z0)*.735
      if((d>-1.55 && d<2.5) || (d>2 && d<7 && abs(y+3)<1.9) || (d>4.8 && d<7.6 && y>1))return lava
      return skin
   })
   chain([[s*13,5,109+b,1.7],[s*18,6.4,109+b,2.1],[s*22,8,106+b,1.6]],lava)
   chain([[s*32,0,98+b,1.9],[s*33,3,93+b,2.2],[s*32,1,93+b,1.8],[s*33,2,88+b,.5]],lava)
   // Dark backing, burnished cuffs, red enamel and separate knuckles.
   bone("forearm",s)
   rod(elbow,wrist,6.6,4.9,iron)
   const Y=s<0?-5.55:4, k=s*30.4, B=.53*b
   loft([[65+B,k,Y+1,5,5],[68+B,k,Y+1,6.5,6.6],[79+B,k,Y-1,8.4,8.2],[84+B,k,Y-2,7.2,7.2]],(x,y,z,nx,ny)=>{
      const panel=abs((x-k)*s-1.6)*1.25+abs(z-76-B)*.68
      if(ny>0 && panel<4.4)return lava
      if(ny<0 && panel<5.2)return red
      return panel<6.2||z>81+B||z<68+B ? gold:iron
   },2.6)
   chain([[k+s*4,Y+5,84+B,1.4],[k-s*3,Y+7.5,77+B,1.3],[k+s*2,Y+7,70+B,1.3]],gold)
   rod([k+s*5.1,Y,78+B],[k+s*8.6,Y-3.2,87+B],3.7,.3,brass)
   const handY=s===1?8:-6.85
   ball(k,handY,grip,5,5,6,skin)
   for (let j=-1.5;j<2;j++) {
     ball(k+j*2.1,handY+2.6,grip-1.2+j*.2,1.35,2.97,3.8,skin)
   }
   rod([k-s*3.4,handY+3,grip+2],[k-s*2.1,handY+5.25,grip-.95],2,1.5,skin)
 }
 bone("belt")
 // Braided waist rope with a central lion mask and a diamond inset.
 loft([[65,0,0,16.3,11.3],[69,0,0,17.6,12.6],[75,0,0,16,11.75]],braid)
 for(let i=0;i<28;i++){
   const a=TAU*i/28
   const knot=i%7===2
   rod([16*cos(a),11.7*sin(a),68.7],[15.4*cos(a+.155),11.45*sin(a+.155),72.4],2.45,2.5,knot?gold:i%7>2?red:braid)
 }
 for(const s of [-1,1]){
   for(let i=0;i<6;i++)ball(s*(7.2+i*.72),12.8-.65*i,66-i*3.3,2.8,2.85,3.6,i===5?gold:i>2?braid:red)
   rod([s*11,9.7,50],[s*13,9,47],1.85,.3,gold)
 }
 function gem(x,y,z,rx,ry,rz,m) {
   loft([[z-rz,x,y,.3,.3],[z,x,y,rx,ry],[z+rz,x,y,.3,.3]],m,1.25)
 }
 ball(0,13,69,9,3.45,6.6,brass)
 gem(0,15,71,9.3,3.1,8.1,gold)
 gem(0,17.5,72,5.4,1.7,4.9,brass)
 gem(0,19,72,2.56,1.7,3.2,gold)
 for(const s of [-1,1]){
   rod([s*2,16,67],[s*6,15,69],1.2,1.8,obsidian)
   rod([s*2.4,17,68],[s*4.8,16,69],.72,.87,fire[4])
   ball(s*2.9,15.2,64.7,2.4,2.5,2.55,brass)
 }
 gem(0,17.1,66.2,3.2,2.1,3.5,gold)
 bone("chest")
 // Heavy gold torc on a twisted dark rope.
 ball(0,-1,112+b,8,7.8,9.5,skin)
 for(let i=0;i<26;i++){
   const a=TAU*i/26, h=sin(a)
   const x=14*cos(a), y=12.8*h, z=110+b-4*h-max(0,h)**4*4.1
   ball(x,y,z,3.25,3.1,3.15,i%3===0||h>.85?gold:braid)
 }
 for(const s of [-1,1]) {
   ball(s*5,13.4,104+b,3.3,3.2,3.5,gold)
   rod([s*6.4,14.3,102+b],[s*7.9,15.1,106+b],1.9,1.25,brass)
 }
 ball(0,15,103+b,5.6,4.2,5.1,brass)
 gem(0,17,104+b,5.9,3.25,6.8,gold)
 gem(0,19.6,104+b,2.6,1.25,4.1,brass)
 gem(0,20.3,104+b,1.28,1.1,2.9,fire[3])
 // Pull the side links forward so they silhouette against the collarbones.
 for (const s of [-1,1]) {
   rod([s*7,12.7,104.7+b],[s*14,7.6,109.5+b],2.7,2.4,braid)
   ball(s*10.4,11,107.1+b,2.84,2.75,2.95,gold)
   ball(s*12.7,9,108.7+b,1.45,2.5,2.2,brass)
 }
 // Jaw, nose, brow ridges, luminous eyes. Keep them legible at X1.
 bone("head")
 const H=124+Math.round(b/dz)*dz
 loft([[H-10,0,5,3.8,4],[H-7,0,3.6,7.05,6.5],[H+1,0,2.3,8.45,8.6],
    [H+7,0,1.6,8.7,8.7],[H+12,0,.4,6.5,7.5],[H+14,0,.3,2,4.5]],skin,2.8)
 ball(0,0,H+8,9.15,9.1,7.4,braid)
 for(const s of [-1,1]) {
   ball(s*8.45,2.7,H,1.6,2.65,3.7,skin)
   if(s===-1)ball(-9.2,4.1,H-3,1.6,1.45,1.7,gold)
   ball(s*5.4,8.7,H-1.5,2.5,1.7,2.6,skin)
   rod([s*1.6,10.6,H+.4],[s*6.6,9.65,H+2.55],2.1,1.6,shade)
   rod([s*1,10.85,H+2.1],[s*6.7,9.65,H+4.3],1.3,1.26,skin)
   rod([s*2.88,11.95,H+.18],[s*5.96,11.55,H+1.96],.93,1.05,eye)
   rod([s*2.5,10.75,H-3.3],[s*5.15,10,H-5.8],.53,.61,braid)
 }
 rod([0,10.7,H+2],[0,12.4,H-2],1.25,1.65,skin)
 ball(0,11.6,H-2.5,2.2,1.36,1.08,skin)
 ball(0,10,H-7.3,3.7,1.25,1.9,skin)
 chain([[-3.4,10,H-5.9,.61],[0,11.5,H-5.3,.95],[3.4,10,H-5.9,.61]],shade)
 // The signature swept crown consists of curved, independently flickering locks.
 const crown=(ps,phase,amp,hot)=>plume(ps.map(([x,y,z,r])=>[x,y,H+z,r]),phase,amp,hot)
 crown([[-6,-3,10,3],[1,-6,15,6],[9,-7,15,5],[16,-6,10,3.8],[23,-7,14,.2]],1,3,.4)
 crown([[-6,0,9,3.1],[-5,1,16,4.6],[-1,0,22,4],[3,0,25,2.4],[7,1,23,.4]],2,2.4,1.5)
 crown([[0,1,11,6.6],[4,0,17,7.1],[13,1,19,6],[19,0,27,3.1],[24,-1,28,2.25],[28,0,24,.3]],1,3.2,1.5)
 crown([[3,2,10,5.7],[12,0,13,6.9],[21,0,14,7.5],[29,-1,11,6.4],[32,-2,5,4.7],[36,-2,0,2.75],[40,-1,3,.4]],4,3.5,.75)
 crown([[16,-2,12,4],[25,-4,12,4],[33,-3,8,3.1],[42,-3,14,1.7],[46,-3,12,1.5],[45,-2,8,1.1],[42,-2,9,.37]],2,2.5,.4)
 crown([[4,4,9,3.5],[10,5,8,2.6],[13,5,3,2],[18,4,2,1.7],[20,4,-1,.3]],3,2.1,.65)
 crown([[-5,5,9,3],[0,5,12,5.4],[6,5,16,5.4],[14,6,15,4],[22,6,19,3],[26,5,15,.3]],2,2.8,2.2)
 crown([[-1,7.8,7.8,2.3],[3,8,11.4,2.95],[9,9,13,3.3],[16,8,13,2.3],[19,8,15,.2]],4,1.8,2.5)
 crown([[-5,7,9,2.6],[-6,7,14,2.3],[-3,7,19,1.65],[-1,7,19,.1]],3.8,1.6,2.1)
 crown([[-8,2,8,1.1],[-10,1,11,1.35],[-9,0,14,.1]],1.9,1,.5)
 crown([[0,7,10,1.1],[7,10,14,1.9],[12,9,17,1.77],[21,8,17,1.1],[26,8,13,.27]],1.6,1.8,3.8)
 crown([[10,7,12,1.8],[21,7,13,2.6],[27,6,11,1.85],[29,5,6,1.12],[33,4,4,.45]],2,2.2,1.8)
 crown([[-4,6,10,1],[0,9,16,2],[4,9,21,1.6],[9,9,23,.4]],3.5,2.8,3.6)
 crown([[8,-1,10,1.4],[15,1,7,1.84],[24,4,7,2.1],[27,5,5,1.6],[27,5,2,1.3],[24,5,3,.4]],5,2.3,.55)
 crown([[4,2,15,2],[9,4,23,2.1],[16,5,28,2.1],[22,4,27,1.2],[24,4,24,.34]],1.5,3.8,1.9)
 if(body){
    const sheet='sheets/'+action+'-'+String(f).padStart(2,'0')+'.png'
    png((attack?.root ?? (attack?'assets/attacks/':'assets/stride/'))+sheet)
    return sheet
 }
 const file='sheets/scorch-'+String(f).padStart(2,'0')+'.png'
 png(dir+'/'+file); return file
}

const field=process.argv.includes("--field")
const combat=process.argv.includes("--attacks")
const skills=process.argv.includes("--skills")
const sand=process.argv.includes("--kumbaba")
if(!field&&!combat&&!skills&&!sand) for(let f=0;f<frames;f++)names.push(figure(f))
const manifest={
 refs:[{turn:35,t:1.3},{turn:200,t:2.7},{turn:0,t:0}],background:[26,31,39],
 objects:[{id:'scorch-idle',w,h,count,view:288,pos:[144,212],shadowSlice:1,
  lightScale:1,loop:2,fps:12,rate:120,solid:16,parts:[],paints:[{
    emissive:[eye,...fire.slice(1)].map(c=>[c>>16,(c>>8)&255,c&255]),
    blink:[],frames:names,parts:[]
  }]}]
}
if(sand){
 const {buildWarden}=await import('./kumbaba.mjs')
 buildWarden(figure,manifest.objects[0])
}else if(skills){
 const {buildSkills}=await import('./skills.mjs')
 buildSkills(figure,manifest)
}else if(combat){
 const { attacks, attackSize, writeTracks }=await import('./attack.mjs')
 const root='assets/attacks'
 mkdirSync(root+'/sheets',{recursive:true})
 const base=manifest.objects[0]
 manifest.objects=attacks.map(({name,frames,clip})=>{
    const n=Math.ceil(frames.length/2)
    const files=Array.from({length:n},(_,i)=>figure(i,name,n,{size:attackSize,bone:frames[i*2].bone}))
    console.log(clip.name,n,'frames')
    return {...base,...attackSize,indexed:true,id:'scorch-'+name,fps:30,loop:n/30,solid:10,
      paints:[{...base.paints[0],frames:files}]}
 })
 const {effects}=await import('./effects.mjs')
 manifest.objects.push(...effects(root).map(o=>({...o,indexed:true})))
 const {footwork}=await import('./footwork.mjs')
 footwork(root,manifest.objects,figure)
 writeFileSync(root+'/objects.json',JSON.stringify(manifest,null,2)+'\n')
 writeTracks(root+'/tracks.json')
}else if(field){
 const root='assets/stride'
 mkdirSync(root+'/sheets',{recursive:true})
 const base=manifest.objects[0]
 manifest.objects=[['idle',24,12],['walk',20,26],['run',16,27]].map(([action,n,fps])=>{
    const frames=Array.from({length:n},(_,i)=>figure(i,action,n))
    console.log(action,n,'frames')
    return {...base,...fieldSize,indexed:true,id:'scorch-'+action,fps,loop:n/fps,solid:10,
      paints:[{...base.paints[0],frames}]}
 })
 writeFileSync(root+'/objects.json',JSON.stringify(manifest,null,2)+'\n')
}else{
writeFileSync(dir+'/objects.json',JSON.stringify(manifest,null,2)+'\n')
console.log('Scorch:',frames,'frames,',count,'slices each')


}
