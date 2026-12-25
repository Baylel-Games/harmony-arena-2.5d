// Retarget the joint samples of AM_SwordV1_Combo onto the Scorch sculpt.
// UE positions are in cm, in this skeleton +Y is forward and -X is the right hand.
import { readFileSync, writeFileSync } from 'node:fs'
const data=JSON.parse(readFileSync(new URL('./combo.json',import.meta.url)))
const {min,max,sin,cos,hypot}=Math
const sub=(a,b)=>a.map((v,i)=>v-b[i])
const add=(a,b)=>a.map((v,i)=>v+b[i])
const mul=(a,t)=>a.map(v=>v*t)
const lerp=(a,b,u)=>add(a,mul(sub(b,a),u))
const dot=(a,b)=>a.reduce((q,x,i)=>q+x*b[i],0)
const unit=a=>mul(a,1/(hypot(...a)||1))
const cross=([x,y,z],[u,v,w])=>[y*w-z*v,z*u-x*w,x*v-y*u]
function ease(t){
  t=max(0,min(1,t))
  return t*t*(3-2*t)
}
export const attackSize={w:136,h:136,count:76}
const scale=.56
const world=p=>mul(p,scale)
const stand=(x,y,z)=>[x,y,z]
// Transform a limb in its bone frame. Keep the circular cross-section and
// twist the armour along with the body even during the airborne turn.
export function segment(a,b,start,end,across){
  const bind=sub(b,a), axis=unit(bind), axis2=unit(sub(end,start))
  const side=unit(cross(axis,[1,0,0])), right=cross(side,axis)
  const side2=unit(cross(axis2,across)), right2=cross(side2,axis2)
  return (x,y,z)=>{
    const delta=[x-a[0],y-a[1],z-a[2]]
    const t=dot(delta,axis)/hypot(...bind)
    const p=dot(delta,side),q=dot(delta,right)
    return [0,1,2].map(k=>start[k]+(end[k]-start[k])*t+side2[k]*p+right2[k]*q)
  }
}
export function sample(clip,i,blend=null){
  const row=clip.poses[i]
  const points=Object.fromEntries(data.bones.map((b,k)=>[b,mul(sub(row[k],row[0]),.78)]))
  const t=i/data.fps, remaining=clip.duration-t
  const mix=blend??ease(remaining/(clip===data.clips[2]?.17:.21))*(clip===data.clips[0]?ease(t/.13):1)
  const {pelvis,neck_01:neck,upperarm_r,upperarm_l,thigh_l,thigh_r}=points
  const up=unit(sub(neck,pelvis))
  const front=unit(cross(up,sub(upperarm_l,upperarm_r)))
  const right=unit(cross(front,up))
  const hipSide=unit(sub(thigh_l,thigh_r)),hipFront=unit(cross([0,0,1],hipSide))
  const chest=segment([0,0,67],[0,0,114],pelvis,neck,right)
  const headBase=add(neck,mul(sub(points.head,neck),.82))
  function head(x,y,z){
    const sweep=max(0,min(1,(z-135+max(0,x-6)*.5)/22))
    const drag=(clip===data.clips[2]?21:10)*sweep*mix
    return add(headBase,add(mul(right,x-drag*.5),add(mul(front,y-2-drag),mul(up,z-122))))
  }
  function belt(x,y,z){
    return add(pelvis,add(mul(hipSide,x),add(mul(hipFront,y),mul(cross(hipSide,hipFront),z-67))))
  }
  const limbs={}
  for(const s of [-1,1]){
    const get=b=>points[b+(s<0?'_r':'_l')]
    const Y=2.7*s, H=[s*9,Y*.35,67],K=[s*16,Y+1,32],A=[s*18,Y,5]
    const shoulder=[24*s,0,103], elbow=[30*s,s<0?-5.7:-1.7,82], hand=[s*30.4,s<0?-6.85:8,61]
    const foot=get('foot'),toes=get('ball')
    const forward=unit(sub(toes,foot)), outward=unit(cross(forward,sub(get('calf'),foot)))
    const sole=cross(outward,forward)
    const pivot=add(foot,mul(sole,-1.7))
    const joint=lerp(get('upperarm'),chest(...shoulder),.45)
    limbs[s]={
      arm:segment(shoulder,elbow,joint,get('lowerarm'),right),
      forearm:segment(elbow,hand,get('lowerarm'),get('hand'),right),
      thigh:segment(H,K,get('thigh'),get('calf'),hipSide),
      shin:segment(K,A,get('calf'),pivot,outward),
      foot:(x,y,z)=>add(pivot,add(mul(outward,x-A[0]),add(mul(forward,y-Y),mul(sole,z-5)))),
      sash(x,y,z){
        const u=max(0,(67-z)/44)
        const p=belt(x+4*u*sin(8*t+3*u),y,67)
        return add(p,[u*7*sin(11*t),-u*(clip===data.clips[2]?24:11),z-67+6*u*u])
      }
    }
  }
  const parts={head,chest,belt}
  function bone(name,s=1){
    if(mix<=0) return stand
    // Collapse the staff into an ember before the punch. Both hands are free
    // in the source montage. Reform the staff during the return to idle.
    if(name==='staff'){
      const hand=lerp([-30.4,-6.85,61],points.hand_r,mix)
      return (x,y,z)=>add(hand,mul([x+30.4,y+6.85,z-61],1-mix))
    }
    const transform=parts[name]??limbs[s][name]
    return mix>=1?transform:(x,y,z)=>lerp([x,y,z],transform(x,y,z),mix)
  }
  if(blend!==null) {
    const sockets=[bone('forearm',-1)(-30.4,-6.85,61),bone('forearm',1)(30.4,8,61),
      bone('foot',-1)(-18,0,4),bone('foot',1)(18,5,4),bone('head')(6,1,144)]
    return {bone,sockets:sockets.map(world)}
  }
  const strike=clip===data.clips[0]?bone('forearm',-1)(-30.4,-6.85,61):bone('foot',-1)(-18,5,4)
  const knee=bone('shin',-1)(-16,-1.7,32)
  return {bone,track:[row[0][1]*.24,...world(strike),...world(knee),...world(bone('head')(6,1,144))]}
}
export const attacks=data.clips.map((clip,i)=>{
  const frames=clip.poses.map((_,j)=>sample(clip,j))
  return {name:['punch','kick','leap'][i],clip,frames}
})
export function writeTracks(path){
  let start=0
  const {Fire,Combo,Cancel,Aim}=data.tracks
  const tracks=attacks.map(({clip,frames},i)=>{
    const shot=Fire[i],trail=data.tracks['Leg Trail'][i-1]
    const at=v=>(v.at-start)/data.rate
    const end=v=>at(v)+v.duration/data.rate
    const rate=clip.rate*data.rate
    const info={rate:rate*data.fps, duration:clip.duration/rate,
      release:at(shot),angle:shot.curve_angle,roll:shot.curve_roll,aim:end(Aim[i]),
      chain:[.72,.92,clip.duration][i]/rate, window:Combo[i]?end(Combo[i]):0,
      cancel:at(Cancel[i]),ribbon:trail?[at(trail),end(trail)]:[0,0],
      samples:frames.map(f=>f.track)}
    start+=clip.duration/clip.rate
    return info
  })
  writeFileSync(path,JSON.stringify(tracks,(_,v)=>typeof v==='number'?+v.toFixed(5):v)+'\n')
}
