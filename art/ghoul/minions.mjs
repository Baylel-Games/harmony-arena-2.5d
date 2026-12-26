// Meshy bind-space units. +Y looks forward, Z=0 is the floor. Keep all
// joint positions here in source units so sockets use the same deformation.
const {sin,cos,PI,max,min,abs,floor}=Math
const TAU=2*PI
function ease(t,a,b){
  const u=max(0,min(1,(t-a)/(b-a)))
  return u*u*(3-2*u)
}
const pulse=(t,a,b,c,d)=>ease(t,a,b)*(1-ease(t,c,d))
const turn=(x,y,a,b,r)=>[a+(x-a)*cos(r)-(y-b)*sin(r),b+(x-a)*sin(r)+(y-b)*cos(r)]
const prepared=new WeakMap()

// The outer toes and curled fingertips meet along a tiny strip below 4.
// Split the two surfaces using connectivity above the strip. Only the
// in-memory triangle and matching UV arrays are changed, once per mesh.
export function prepareTank(mesh){
  if(prepared.has(mesh))return prepared.get(mesh)
  const {points:p,faces,uv,n}=mesh
  const arm=new Uint8Array(n),adj=Array.from({length:n},()=>[]),seeds=[]
  for(let i=0;i<faces.length;i++){
    const a=faces[i],b=faces[i%3===2?i-2:i+1]
    adj[a].push(b);adj[b].push(a)
  }
  for(let i=0;i<n;i++)if(p[i*6]>42&&p[i*6+2]<55)seeds.push(i)
  while(seeds.length){
    const j=seeds.pop(),i=j*6
    if(arm[j]||p[i+2]<4||p[i+2]>60||p[i]<5)continue
    arm[j]=1
    seeds.push(...adj[j])
  }
  for(let j=0;j<n;j++)if(p[6*j+2]<4&&p[6*j]>32.65)arm[j]=1
  const ff=[],tt=[]
  for(let j=0;j<faces.length;j+=3){
    const a=faces[j],b=faces[j+1],c=faces[j+2]
    if((arm[a]!==arm[b]||arm[b]!==arm[c])&&min(p[6*a+2],p[6*b+2],p[6*c+2])<4)continue
    ff.push(a,b,c)
    tt.push(...uv.subarray(j*2,j*2+6))
  }
  mesh.faces=new Uint32Array(ff)
  mesh.uv=new Float32Array(tt)
  mesh.k=ff.length/3
  prepared.set(mesh,arm)
  return arm
}

// Cloth and the ends of the hanging chain overlap the leg bounds. Follow
// topology from each ankle instead of splitting the fabric down the middle.
const legsFor=new WeakMap()
function legMap(mesh,small){
  if(legsFor.has(mesh))return legsFor.get(mesh)
  const {faces,n,points:v}=mesh,adj=Array.from({length:n},()=>[])
  const mask=new Float32Array(n),stack=[],arms=new Float32Array(n)
  for(let i=0;i<faces.length;i++){
    const a=faces[i],b=faces[i%3===2?i-2:i+1]
    adj[a].push(b);adj[b].push(a)
  }
  for(let j=0;j<n;j++){
    if(v[6*j+2]<4&&abs(v[6*j])<26)stack.push(j)
  }
  while(stack.length){
    const j=stack.pop()
    if(mask[j]||v[6*j+2]>(small?34:30))continue
    mask[j]=1
    stack.push(...adj[j])
  }
  // Diffuse the arm and thigh weights across the shoulder girdle and hips.
  // This follows the topology around the armpits and the imp's asymmetrical
  // pauldrons, where a horizontal cut alone would tear the shoulder.
  const right=prepared.get(mesh)
  const hold=small?63:60
  for(let i=0;i<n;i++){
    const x=v[6*i],y=v[6*i+1],z=v[6*i+2]
    arms[i]=z<=hold? +(mesh.labels[i]===1 || right?.[i]===1)
      :small?ease(abs(x)+max(0,-y-10)*.6,8,21)*ease(z,81,64)
      :ease(abs(x),13,30)*ease(z,92,65)*(x<0?1:ease(y,6,-6))
  }
  for(const [weights,lo,hi] of [[arms,hold-12,small?78:85],[mask,small?27:23,small?37:42]]){
    const temp=weights.slice()
    for(let k=0;k<15;k++){
      for(let i=0;i<n;i++){
        if(v[6*i+2]<lo || v[6*i+2]>hi || !adj[i].length)continue
        let sum=0
        for(const j of adj[i])sum+=weights[j]
        temp[i]=.46*weights[i]+.54*sum/adj[i].length
      }
      weights.set(temp)
    }
  }
  const weights={limb:mask,arms}
  legsFor.set(mesh,weights)
  return weights
}

// The stance segment moves exactly against root travel. Cubic return
// continues that velocity through toe-off and again at heel strike.
function stride(u,small){
  const length=small?64/.26:110/1.10, stance=small ? .175 : .405
  const t=u-floor(u),half=stance*.5
  if(t<half||t>=1-half)return {y:-length*(t<half?t:t-1),lift:0,roll:0}
  const a=(t-half)/(1-stance),b=sin(PI*a)
  const y=length*(stance*(ease(a,0,1)-.5)-(1-stance)*a*(1-a)*(1-2*a))
  return {y,lift:(small?24:13)*b*b*(1+.33*cos(PI*a)),roll:-(small ? .9 : .48)*sin(TAU*a)*b}
}

export function tank(mesh,clip,u){
  prepareTank(mesh)
  const {limb,arms}=legMap(mesh,false)
  const run=clip==='run'?1:0, idle=clip==='idle'?1:0
  const strike=clip==='punch',rise=clip==='emerge',t=u*.94
  const phase=u*TAU
  const breath=idle*sin(phase),sway=idle*sin(phase+.3)
  // Coil into the back leg, then drive the left fist through at 500 ms.
  const draw=strike?pulse(t,0,.29,.315,.46):0
  const hit=strike?pulse(t,.31,.50,.53,.90):0
  const trail=strike?pulse(t,.47,.585,.615,.94):0
  const crouch=rise?1-ease(u,.08,.72):0
  const spring=rise?pulse(u,.35,.68,.69,1):0
  const legs=[stride(u,false),stride(u+.5,false)]
  const bob=1.5*breath-run*2.7*cos(2*phase)-5*draw-5*hit-15*crouch+3*spring
  const shift=1.9*sway-3.1*run*cos(phase)-3*draw+4*hit
  const twist=idle*.055*sin(phase-.4)+.125*run*sin(phase)+.29*draw-.23*hit-.09*trail
  return (X,Y,Z,i=-1)=>{
    const s=X<0?-1:1,lead=s<0
    const a=lead?0:1,leg=legs[a],p=phase+PI*a
    const arm=i>=0?arms[i]:lead?+(X< -19&&Y>4):+(X>32)
    const lower=(i<0?1-arm:limb[i])*ease(abs(X),0,8)
    const torso=max(arm,ease(Z,10,57)),foot=lower*max(0,min(1,(43-Z)/35)),knee=lower*pulse(Z,7,21,22,40)
    let x=X,y=Y,z=Z
    if(arm){
      const swing=run*(.17+.31*sin(p-.1)),out=lead?hit:0
      ;[y,z]=turn(y,z,lead?11:-12,46,arm*ease(Z,55,36)*(.26*out+.6*draw+.31*run+.44*crouch+.08*breath))
      ;[x,z]=turn(x,z,24*s,71,s*arm*(.13*draw+.26*crouch+.14*spring+.048*sway+.075*run))
      ;[y,z]=turn(y,z,lead?8:-9,72,arm*(swing+(lead ? .69*hit-.63*draw-.1*trail : .49*draw-.45*hit)+.29*crouch+.07*breath))
      ;[x,y]=turn(x,y,24*s,lead?8:-9,arm*(lead?-.34*hit-.09*trail+.24*draw:0))
      z+=arm*(4*run+4*hit+4*draw+12*crouch+1.6*idle)
    }
    if(foot){
      const dy=run*(leg.y+(lead?-6:8))
      ;[y,z]=turn(y,z,lead?1:-15,6,foot*leg.roll*run)
      y+=foot*dy+knee*(run*(5+leg.lift*.38)+8*crouch+3*hit)
      z+=foot*run*leg.lift
      x+=s*knee*(4*crouch+2*run)
    }
    const head=ease(Z,70,82)*ease(X,0,12)*ease(Y,1,12)
    ;[x,y]=turn(x,y,13,10,head*(.25*idle*sin(phase-.6)+.3*hit))
    ;[y,z]=turn(y,z,10,77,head*(.09*breath+.23*spring-.25*crouch+.11*run))
    ;[x,y]=turn(x,y,0,-4,twist*torso)
    ;[y,z]=turn(y,z,-5,43,(-.13*run-.17*hit-.29*crouch+.075*spring+.042*breath)*torso*(1-.82*arm))
    x+=shift*torso
    z+=bob*torso
    y+=torso*(7*hit-4*draw+1.5*breath)
    // The lowest point of the original mesh was the merged fingertip.
    return [x,y+6,max(0,z-.74)]
  }
}

export function imp(mesh,clip,u){
  const run=clip==='run'?1:0,phase=u*TAU
  // The runner folds around its core before the burst throws both arms out.
  const tuck=run?0:pulse(u,0,.34,.44,.74),pop=run?0:ease(u,.42,.93)
  const legs=[stride(u,true),stride(u+.5,true)],{limb,arms}=legMap(mesh,true)
  return (X,Y,Z,i=-1)=>{
    const s=X<0?-1:1,idx=s<0?0:1,p=phase+idx*PI,leg=legs[idx]
    let x=X,y=Y,z=Z
    const arm=i>=0?arms[i]:+(abs(X)>25)
    const lower=(i<0?1-arm:limb[i])*ease(abs(X),0,8)
    const foot=lower*max(0,min(1,(37-Z)/30)),knee=lower*pulse(Z,7,20,21,36)
    const torso=max(arm,ease(Z,10,38))
    if(arm){
      ;[y,z]=turn(y,z,s*5,49,arm*ease(Z,55,31)*(.41+.23*run*sin(p-.36)+.9*tuck))
      ;[x,z]=turn(x,z,s*18,69,s*arm*(.85*pop-.36*tuck+.1*run))
      ;[y,z]=turn(y,z,0,69,arm*(.58+.81*run*sin(p)-.38*tuck+.72*pop))
      ;[x,y]=turn(x,y,18*s,0,s*arm*(.24*run+.6*tuck-.3*pop))
    }
    if(foot){
      ;[y,z]=turn(y,z,-4,5,run*leg.roll*foot)
      y+=run*(leg.y*foot+knee*(1+.19*leg.lift))+6*knee*tuck
      z+=run*leg.lift*foot
      x-=run*foot*7*s
    }
    ;[x,y]=turn(x,y,0,0,torso*run*.23*sin(phase))
    ;[y,z]=turn(y,z,-4,34,torso*(1-arm*.7)*(-.47*run-.35*tuck+.18*pop))
    const head=ease(Z,70,86)*ease(abs(X),22,10)
    ;[y,z]=turn(y,z,3,75,head*(.45*run+.24*pop))
    x+=torso*(run*2*sin(phase)+pop*X*.16)
    z+=torso*(run*(2-4*cos(2*phase))-10*tuck+6*pop)+pop*9
    return [x,y+3,max(0,z-.045)]
  }
}
