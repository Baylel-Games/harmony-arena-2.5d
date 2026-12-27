import {add,sub,mul,mag,mix,go,spline,unit,bell,ease,clamp} from '../rig/math.mjs'
// A pinned grip and a much heavier tip. Smooth the moving reference curve,
// then project each joint to a fixed 7.5u link with the floor in world space.
const {sin,cos,abs,min,max,hypot}=Math
const n=22, copy=q=>q.map(v=>v.slice())
export function project(p,feet){
 for(let step=0;step<340;step++){
   let err=0
   for(let stride=1;stride<=2;stride++)for(let j=0;j<=n-stride;j++){
     const i=step%2?n-j-stride:j,a=p[i],b=p[i+stride]
     const wa=i>0?1:0,wb=i+stride<n?1:0
     const x=b[0]-a[0],y=b[1]-a[1],z=b[2]-a[2]
     const d=hypot(x,y,z),dist=stride===1?7.5:10.12
     if(stride===2&&d>dist)continue
     err=max(err,abs(d-dist))
     const k=(d-dist)/(max(1e-8,d)*(wa+wb))
     a[0]+=wa*k*x;a[1]+=wa*k*y;a[2]+=wa*k*z
     b[0]-=wb*k*x;b[1]-=wb*k*y;b[2]-=wb*k*z
   }
   for(let i=1;i<n;i++){
     const a=p[i]
     a[2]=max(1.69,a[2])
     for(const b of feet){
       const x=a[0]-b[0],y=(a[1]-b[1]-1.9)*.69,z=a[2]-b[2]
       const d=hypot(x,y,z)
       if(d<6.56&&d>.001){
         const t=6.56/d-1
         a[0]+=x*t;a[1]+=y*t/.69;a[2]=max(1.69,a[2]+t*z)
       }
     }
   }
   if(err<.00031)break
 }
}
export function drape(frames,rest,key){
 const poses=[]
 let prev=rest,older=rest
 const hit=key==='flip',strike=hit||key==='stake',cycle=key==='walk'||key==='run'
 const iters=cycle?3:1
 for(let iter=0;iter<iters;iter++)for(let j=0;j<frames.length;j++){
  const {f,offset=r0,marks,foot}=frames[j],hand=add(marks[6],offset),t=f/frames.at(-1).f
  const breeze=key==='run'?1:key==='walk'?.37:0
  const span=breeze?1:hit?bell(f,26,43,82,63):key==='jump'?bell(t,.07,.45,.97,.72):0
  const kick=strike?bell(f,14,22,hit?43:37,28):0
  const missDrag=strike?-min(1,f/20)*32*kick:0
  let [x,y,z]=rest.at(-1)
  if(hit)[x,y,z]=spline(f,[[0,x,y,z],[16,x-2,y,z],[23,32,-35,11.3],[29,32,-20,11.2],[35,33,1,11.3],
    [40,36,31,13.4],[45,39,55,17.33],[51,34,73,28.27],[57,27,73,37.78],[62,29,60,31.31],
    [68,38,38,12.31],[70,39.7,30,10.7],[73,40.5,23,14],[76,41,20,10.7],[88,40,7,10.7]])
  else y+=missDrag
  if(breeze){x=28;y=-58*breeze;z+=breeze*(1.15+.89*sin(t*Math.PI*4))}
  if(key==='jump'){y-=span*30;z+=span*2.7}
  let end=[x,y+offset[1],z]
  if(mag(sub(end,hand))>157)end=go(hand,unit(sub(end,hand)),157)
  const p=[]
  const neutral=(strike?1-bell(t,0,.065,1,.85):key==='land'||key==='getup'?ease(t,.73,1):0)
  for(let i=0;i<=n;i++){
    const u=i/n,h=1-u,d=sin(Math.PI*u),r=rest[i],sweep=hit?bell(f,31,48,75,60):0
    const base=add([r[0],r[1]+offset[1],r[2]],add(mul(sub(hand,add(rest[0],offset)),h**3),
      add([0,0,offset[2]*h],mul(sub(end,[40,7+offset[1],10.7]),u**3))))
    const target=mix(base,go(mix(hand,end,u),[(-26+18*u)*d,-45*d-10*sin(2*Math.PI*u),-26*d+24*sweep*d],1),span*.81)
    target[1]-=9*breeze*d
    target[2]=max(1.7,target[2])
    if(i===0){p.push(hand);continue}
    if(i===n){p.push(end);continue}
    const free=ease(prev[i][2],2,10)
    const v=sub(prev[i],older[i])
    const q=go(prev[i],v,(.53+.31*free)*(1-neutral))
    p.push(mix(q,target,cycle?.21:neutral*.89+.12))
  }
  project(p,foot.map(a=>add(a,offset)))
  if(iter===iters-1)poses.push(p.map(v=>sub(v,offset)))
  older=prev;prev=p
 }
 if(strike){poses[0]=copy(rest);poses[poses.length-1]=copy(rest)}
 return poses
}
const r0=[0,0,0]
