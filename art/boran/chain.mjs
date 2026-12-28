import {X,Y,Z,add,sub,mul,go,mix,dot,mag,unit,at,basis,sample,ease,tau} from '../rig/math.mjs'
import {rgb,shade,dye} from '../rig/mesh.mjs'

// Joint pitch is shorter than the eye. The neighbouring bow threads
// through the opening at right angles, with the last bow torn apart.
const pitch=4.1, bow=2.2, straight=.83, wire=.95
const down=mul(Z,-1)
const {abs,ceil,cos,exp,max,min,sin}=Math

// Inverse masses are equal except at the fixed pin. A minimum chord
// across each pair of links keeps a slack chain from folding into itself.
function constrain(p,i,j,length,minimum=false){
  const delta=sub(p[j],p[i]),d=mag(delta)
  if(minimum&&d>=length)return
  const correction=mul(unit(delta,down),(length-d)/(i?2:1))
  if(i)p[i]=sub(p[i],correction)
  p[j]=add(p[j],correction)
}

function outside(p,c,r,normal){
  const v=sub(p,c)
  return dot(v,v)<r*r?go(c,unit(v,normal),r):p
}

export function settle(p,[pin,wrist,fist],grounded){
  const normal=unit(sub(pin,wrist),X)
  for(let pass=0;pass<20;pass++){
    for(let i=1;i<=3;i++)constrain(p,i-1,i,pitch)
    for(let i=2;i<=3;i++)constrain(p,i-2,i,pitch*1.52,true)
    for(let i=1;i<=3;i++){
      const q=outside(outside(p[i],fist,8.35,normal),wrist,9.7,normal)
      // A horizontal eye needs its full radius above the floor. A
      // hanging one only overhangs its last joint by the rounded toe.
      const tilt=min(abs(unit(sub(q,p[i-1]))[2]),i<3?abs(unit(sub(q,p[i+1]))[2]):1)
      const floor=bow+wire-(pitch/2-straight)*tilt
      grounded[i]=q[2]<=floor
      p[i]=[q[0],q[1],max(floor,q[2])]
    }
  }
}

function advance(state,input,dt){
  const p=[input[0]]
  for(let i=1;i<=3;i++){
    const q=state.p[i],v=sub(q,state.old[i])
    const drag=exp(-dt*(state.grounded[i]?25:7))
    p.push(go(go(q,v,drag),down,2200*dt*dt))
  }
  settle(p,input,state.grounded)
  state.old=state.p
  state.p=p
}

// Match the two adjacent gaits at the ends of the drop. Blend directions
// in the pin's space, going through a low arc on a reversal.
export function match(joints,goal,t){
  const p=[joints[0]]
  for(let i=1;i<=3;i++){
    const a=sub(joints[i],joints[i-1]),b=sub(goal[i],goal[i-1])
    const swing=go(mix(a,b,t),down,4*t*(1-t)*pitch)
    p.push(go(p[i-1],unit(swing,down),pitch))
  }
  return p
}

// Integrate each hand at >=180 Hz. Run the loop through its seam until
// both positions and velocities recur, then keep one complete period.
function solve(limbs,fps,cyclic,start,end){
  const inputs=limbs.map(({pin,wrist,fist})=>[pin,wrist,fist])
  if(cyclic)inputs.push(inputs[0])
  const steps=ceil(180/fps),dt=1/(steps*fps)
  const {s,pin}=limbs[0],rest=unit([.5*s,-.1,-1])
  const p=start?start.joints.map(q=>add(pin,sub(q,start.pin))):[0,1,2,3].map(i=>go(pin,rest,pitch*i))
  const state={p,old:p,grounded:[]},rows=[]
  if(!start)for(let i=0;i<1/dt;i++)advance(state,inputs[0],dt)
  for(let pass=0;pass<(cyclic?12:1);pass++){
    const start=[...state.p,...state.old]
    for(const [i,limb] of limbs.entries()){
      if(i||cyclic)for(let k=1;k<=steps;k++){
        advance(state,k===steps?inputs[i]:sample(inputs,i-1+k/steps,cyclic),dt)
      }
      const normal=unit(sub(limb.pin,limb.wrist),mul(X,s))
      let joints=state.p
      if(end&&i){
        joints=match(joints,end.joints,ease(i/(limbs.length-1),.1,1))
        settle(joints,inputs[i],[])
      }
      rows[i]={s,pin:limb.pin,normal,joints}
    }
    if([...state.p,...state.old].every((q,i)=>mag(sub(q,start[i]))<.001))break
  }
  return rows
}

// Let each eye catch the wind a little later than the previous one.
// The unpowered swing still contributes hand inertia during the gallop.
function lift(row,limb,{power,wave=0}){
  const {s,pin,joints:rest}=row,t=tau*wave,joints=[pin]
  for(let i=0;i<3;i++){
    const lag=unit(sub(rest[i+1],rest[i]))
    const a=2*t-.68*i+s*1.1,b=3*t-.51*i-s*.86
    const wind=unit([s*(1.15-.13*i+.1*cos(b)), -.42-.08*i+.21*sin(a)+.32*lag[1],
      -.12+.41*i+.26*sin(b)+.15*cos(a)+.18*lag[2]])
    // Swing around the outside of the fist as the current picks up.
    const d=go(mix(lag,wind,power),X,s*1.8*power*(1-power))
    joints.push(go(joints[i],unit(d),pitch))
  }
  settle(joints,[pin,limb.wrist,limb.fist],[])
  return {...row,joints,rest:row}
}

export function simulate(poses,fps,cyclic,{start,end}={}){
  if(!poses.length)return []
  const hands=poses[0].limbs.map((_,j)=>solve(poses.map(p=>p.limbs[j]),fps,cyclic,
    start?.[j].rest??start?.[j],end?.[j].rest??end?.[j]))
  return poses.map((p,i)=>hands.map((hand,j)=>p.power>0?lift(hand[i],p.limbs[j],p):hand[i]))
}

// Faceted clevis with a recessed field and a raised square rivet.
function medallion(mesh,pin,normal){
  const f=basis(pin,normal,Y)
  mesh.loft(f,[[-.85,2.4],[-.3,2.88],[.5,2.88],[1,2.35],[1,1.9],[.75,1.55],[.75,0]],
    (u,v,i)=>[0x784226,0x985e29,0xe3aa42,0xffdc77,0xf5bd48,0x7d4827,0x4c3021][i],8)
  mesh.loft(f,[[.72,1.58],[1.35,1.37],[1.72,.8],[1.72,0]],
    (u,v,i)=>[0xb57a27,0xf7ba3c,0xffe690,0xffcf56][i],4)
}

// Rounded oblong centreline. Repeating the end angles at the other
// offset forms the two straight rails between the semicircles.
const eye=Array.from({length:15},(_,i)=>[
  (i-(i>=4)-(i>=11))*tau/12, i<4||i>=11?straight:-straight
])
const split=[[.91,straight],...eye.slice(3,-3),[tau-1.23,straight]]
const gold=[0xe9a939,0xffd865,0xd29735,0xac7025,0x885026,0xb87a29,0xe6a43b,0xffce56]
const inset=gold.map(c=>shade(c,.81))
function link(mesh,f,index,power){
  const broken=index===2,paint=index===1?inset:gold
  const path=broken?split:eye
  const point=(i,b)=>{
    const [a,z]=path[i],r=bow+wire*cos(b)
    return at(f,r*sin(a),wire*sin(b),z+r*cos(a))
  }
  mesh.grid(8,path.length-1,(u,v,i)=>point(i,v*tau),(u,v,i,j)=>{
    if(!broken||!power)return paint[j]
    return dye(paint[j],0xc08aff,power*.85*ease(abs(u-.5),.26,.5))
  },true,true)
  if(!broken)return
  // Expose the two bright fracture faces instead of rounding over the gap.
  for(const i of [0,path.length-1]){
    const [a,z]=path[i]
    const c=mesh.vertex(at(f,bow*sin(a),0,z+bow*cos(a)),rgb(0xffeb9c))
    const rim=gold.map((_,j)=>mesh.vertex(point(i,j*tau/8),rgb(0xffc550)))
    for(let j=0;j<8;j++){
      const l=rim[j],r=rim[(j+1)%8]
      mesh.faces.push(i?[c,r,l]:[c,l,r])
    }
  }
}

// The live edge of the split ring feeds one short fork. All harmonics
// close over the gait, including the small changes in the discharge.
function discharge(mesh,f,s,power,wave){
  const [a,z]=split.at(-1)
  const root=at(f,bow*sin(a),0,z+bow*cos(a))
  const t=tau*wave,u=sin(5*t+s),v=cos(7*t-s),w=sin(3*t+.8*s)
  const length=(7.1+.8*u+.67*w)*power
  const ray=(r,x,y=0)=>add(root,mul([s*(.64*r+x),-.32*r+y,.73*r-.75*x],length))
  const path=[root,ray(.18,.1+.05*u),ray(.34,-.2+.045*v,.06),
    ray(.52,.13+.04*w,-.05),ray(.67,-.09+.03*u),ray(1,.1*w,-.07*v)]
  const fork=[path[3],ray(.63,.29,.06),ray(.75,.24,.08),ray(.86+.08*v,.38,.13)]
  for(let i=1;i<fork.length;i++)mesh.line(fork[i-1],fork[i],i===1?0xddcaff:0xb291ff)
  for(let i=1;i<path.length;i++){
    const x=path[i-1],y=path[i]
    const rim=[-.51*s,-.28,.45]
    if(i<4)mesh.line(add(x,rim),add(y,rim),0xb291ff)
    mesh.line(x,y,i===path.length-1?0xddcaff:0xf7f7ff)
  }
}

export function chains(mesh,row,{power=0,wave=0,limbs}={}){
  for(const [j,{s,pin,normal,joints}] of row.entries()){
    const first=mesh.points.length
    medallion(mesh,pin,normal)
    let axis=down,span=unit([s,.78,0])
    for(let i=0;i<3;i++){
      const a=joints[i],b=joints[i+1],dir=unit(sub(b,a),axis)
      // Transport the plane through the bend before the quarter-turn.
      const bisector=unit(add(axis,dir),axis)
      const f=basis(mix(a,b,.5),dir,go(span,bisector,-2*dot(span,bisector)))
      link(mesh,f,i,power)
      // When the wrists roll out during the roar, the back of the
      // clevis and the first bow sit flush against the clenched hand.
      if(i===0&&power&&limbs){
        const {fist}=limbs[j]
        for(let k=first;k<mesh.points.length;k++)mesh.points[k]=outside(mesh.points[k],fist,6.4,normal)
      }
      if(i===2&&power>.15)discharge(mesh,f,s,power,wave)
      axis=dir
      span=f.y
    }
  }
}
