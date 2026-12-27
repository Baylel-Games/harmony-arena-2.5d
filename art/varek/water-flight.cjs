// Distances in AFOR's arena, time in sixtieths of a second. +Y is aim.
// All three flasks leave the same left hand in the same cast. Air and
// ground take the same trajectories until the mace actually intersects.
const {sin,cos,hypot,min,max,PI}=Math
const slots=[-1,0,1],draw=7,release=22,land=66,life=180,end=120
const breaks=[40,42,44],groundRadius=83
const clip=t=>min(1,max(0,t)),mix=(x,y,t)=>x+(y-x)*t
const ease=(t,a=0,b=1)=>{const u=clip((t-a)/(b-a));return u*u*(3-2*u)}
const gate=(t,a,b,c,d)=>ease(t,a,b)*(1-ease(t,c,d))
const atHit=(air,i)=>air?breaks[i]:land
const floorPoint=i=>[slots[i]*130,332+6*(1-Math.abs(slots[i])),10.5]
function held(frame,i){
 const [x,y,z]=frame.marks[1],s=slots[i],open=ease(frame.f,7,22)
 return [x+s*(3.25+3.15*open),y+.3+4.7*open-Math.abs(s)*1.5,z+1+2*open+Math.abs(s)*1.15]
}
function cast(frame){
 const start=slots.map((_,i)=>held(frame,i))
 function point(f,i){
   const u=clip((f-release)/(land-release)),p=start[i],e=floorPoint(i)
   const s=slots[i]
   const rise=(.151-.004*Math.abs(s))*(land-release)**2*u*(1-u)
   return [mix(p[0],e[0],u),mix(p[1],e[1],u),mix(p[2],e[2],u)+rise]
 }
 const impact=breaks.map((t,i)=>point(t,i))
 return {start,point,impact}
}
module.exports={slots,draw,release,land,life,end,breaks,clip,mix,ease,gate,atHit,floorPoint,held,cast,groundRadius}
