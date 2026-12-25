// Pose each part in 3D before sampling a fresh set of gameplay slices.
// +Y is the direction of travel. The staff is attached to the right fist.
import { dz } from './volume.mjs'
const {cos,sin,PI,min,max,hypot,sqrt,abs}=Math
const TAU=2*PI, scale=.56
export const fieldSize={w:168,h:168,count:62}
const mix=(a,b,u)=>a+(b-a)*u
const clamp=u=>min(1,max(0,u))
const smooth=u=>u*u*(3-2*u)

function legs(s,cycle,run,root,hipYaw) {
  // A planted foot moves back exactly one stride per cycle in root space.
  // Run has a flight phase. Walk keeps at least one foot on the ground.
  const q=(cycle+(s===1?0:.5))%1
  const stance=run?.34:.56, reach=run?30:24
  let forward=reach*(1-2*q/stance), height=0, pitch=0
  if(q>stance){
    const u=(q-stance)/(1-stance)
    const lift=sin(PI*u)
    forward=mix(-reach,reach,smooth(u))-(run?11:5)*sin(TAU*u)
    height=(run?29:11)*lift*(1+.34*sin(TAU*u))
    pitch=-(run?1.09:.59)*lift*(1+.32*sin(TAU*u))
  }
  const hip=[10*s+root[0],10*s*sin(hipYaw),67+root[2]]
  const ankle=[s*(run?8:10),forward,max(5+height,5-11*sin(pitch))]
  // Two-link IK in the sagittal plane, knee bending toward +Y.
  const y=ankle[1]-hip[1], z=ankle[2]-hip[2]
  const len=hypot(y,z), reach2=min(64.4,len)
  const along=(reach2*reach2+36**2-29**2)/(2*reach2)
  const offset=sqrt(max(0,36**2-along**2))
  const knee=[s*(run?10:12)+root[0]*.45,hip[1]+(y*along-z*offset)/len,hip[2]+(z*along+y*offset)/len]
  const Y=s*2.7
  function bone(a,b,A,B){
    const dy=b[1]-a[1],dz=b[2]-a[2],l=dy*dy+dz*dz
    const dy2=B[1]-A[1],dz2=B[2]-A[2]
    return (x,y,z)=>{
      const u=((y-a[1])*dy+(z-a[2])*dz)/l
      const side=((y-a[1])*dz-(z-a[2])*dy)/l
      return [x-mix(a[0],b[0],u)+mix(A[0],B[0],u),A[1]+dy2*u+dz2*side,A[2]+dz2*u-dy2*side]
    }
  }
  const K=[16*s,Y+1,32], A=[18*s,Y,5]
  return {
    thigh:bone([9*s,Y*.35,67],K,hip,knee),
    shin:bone(K,A,knee,ankle),
    foot:(x,y,z)=>[x-A[0]+ankle[0],forward+(y-Y)*cos(pitch)-(z-5)*sin(pitch),
      ankle[2]+(z-5)*cos(pitch)+(y-Y)*sin(pitch)]
  }
}

function pose(action,t) {
  if(action==='idle') return ()=>((x,y,z)=>[x,y,z])
  const run=action==='run', cyc=t/TAU
  const root=[(run?1.55:2.6)*sin(t+.6),0,
    run ? -7.4-5.8*cos(2*t-1.6) : -4.4-2.6*cos(2*t-.38)]
  const hipYaw=(run?.26:.18)*cos(t)
  const yaw=-(run?.28:.15)*cos(t-.13), lean=(run?.265:.075)+.023*sin(2*t-.6)
  function torso(x,y,z) {
    const d=y*cos(lean)+(z-68)*sin(lean)
    return [root[0]+x*cos(yaw)-d*sin(yaw),d*cos(yaw)+x*sin(yaw),
      68+root[2]+(z-68)*cos(lean)-y*sin(lean)]
  }
  const neck=torso(0,2,114)
  function head(x,y,z){
    const sweep=clamp((z-133+max(0,x-6)*.65)/27)
    const drag=(run?29:11)*sweep
    return [neck[0]+x-drag*.35,neck[1]+y-2-drag,neck[2]+z-114-drag*.18]
  }
  function belt(x,y,z){
    return [root[0]+x*cos(hipYaw)-y*sin(hipYaw),x*sin(hipYaw)+y*cos(hipYaw),z+root[2]]
  }
  const limb={}
  for(const s of [-1,1]){
    const leg=legs(s,cyc,run,root,hipYaw)
    const swing=-s*cos(t+.13)
    const shoulder=[24*s,0,103], elbow=[30*s,s<0?-5.7:-1.7,82]
    // The free arm pumps forward as the opposite leg takes weight.
    const angle=(s<0?(run?.31:.16):(run?.87:.5))*swing-(s<0?.08:.18)
    const bend=s>0?(run?1.07:.34):.08
    function rotate([x,y,z],a,pivot){
       const dy=y-pivot[1],dz=z-pivot[2]
       return [x,pivot[1]+dy*cos(a)-dz*sin(a),pivot[2]+dy*sin(a)+dz*cos(a)]
    }
    const arm=(x,y,z)=>torso(...rotate([x,y,z],angle,shoulder))
    const forearm=(x,y,z)=>arm(...rotate([x,y,z],bend,elbow))
    const grip=forearm(-30.4,-6.85,61)
    const staff=(x,y,z)=>{
      const a=yaw*.43-(run?.32:.12)-.11*swing
      const v=x+30.4,d=y+6.85
      return [grip[0]+v*cos(a)-d*sin(a),grip[1]+d*cos(a)+v*sin(a),
        grip[2]+z-61+v*.025*sin(t)]
    }
    function sash(x,y,z) {
       const u=clamp((65-z)/44)
       const phi=u*(run?1.04:.46)*(s===1?.67:1.04)
       return belt(x+u*5*sin(2*t+3*u),y-(65-z)*sin(phi)+5*u*cos(t),65-(65-z)*cos(phi))
    }
    limb[s]={...leg,arm,forearm,sash,staff}
  }
  return (name,s)=>({chest:torso,belt,head,staff:limb[-1].staff}[name]??limb[s][name])
}

export function rig(action,t,size=fieldSize, get=pose(action,t)) {
  const {w,h,count}=size
  const col=new Uint32Array(w*h*count), best=new Float32Array(col.length)
  let transform
  return {
    col,size,
    bone(name,s){transform=get(name,s)},
    place(x,y,z,rgb){
      if(!transform)return // A separately animated body part.
      const [a,b,c]=transform(x,y,z)
      const i=Math.floor(a*scale)+w/2,j=Math.floor(b*scale)+h/2,k=Math.round(c*scale/dz)
      if(k<0)return
      if(i<0||i>=w||j<0||j>=h||k>=count)throw Error('Pose outside stack: '+[action,t,a,b,c])
      const index=(k*h+j)*w+i
      const dx=a*scale-i+w/2-.5,dy=b*scale-j+h/2-.5,dz0=c*scale/dz-k
      const score=1-dx*dx-dy*dy-dz0*dz0+(rgb===0xffeb62?.8:0)
      if(score>=best[index]){best[index]=score; col[index]=rgb}
    }
  }
}
