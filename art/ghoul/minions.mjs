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

const fract=t=>t-floor(t)

export function tank(mesh,clip,u){
  prepareTank(mesh)
  const {limb,arms}=legMap(mesh,false)
  const run=+(clip==='run'), idle=+(clip==='idle'), strike=+(clip==='punch'), rise=+(clip==='emerge')
  const t=u*.94, phase=u*TAU
  // Heel contact occurs at .2975 / .7975. The pelvis takes the weight
  // first, then the chest rolls across the supporting leg, then the head.
  const step=fract(2*(u+.2025))
  const land=run*pulse(step,0,.146,.19,.56)
  const brace=run*pulse(step,.044,.248,.29,.69)
  const push=run*pulse(step,.42,.76,.81,1)
  const sway=-run*cos(phase-.13), roll=-run*cos(phase-.43)
  const breath=idle*(sin(phase)+.17*sin(phase*2-.6))
  const watch=idle*(.67*sin(phase-.92)+.33*sin(2*phase+.54))

  // Load the back leg, then lead the fist with the spine. At .50 seconds
  // the fist is 75 world units forward. The wrist follows through while the
  // chest is already rebounding. A smaller second recoil settles the weight.
  const coil=strike*pulse(t,.034,.27,.325,.45)
  const draw=strike*pulse(t,.068,.30,.34,.482)
  const drive=strike*pulse(t,.295,.468,.50,.708)
  const hit=strike*pulse(t,.35,.497,.518,.779)
  const drag=strike*pulse(t,.49,.576,.619,.836)
  const recoil=strike*pulse(t,.504,.624,.662,.86)
  const settle=strike*pulse(t,.656,.793,.817,.94)

  // The earth clears the ankles at .38 seconds. The torso overshoots
  // before the soles hit, then collapses between the two bent knees.
  const crouch=rise*(1-ease(u,.15,.57))
  const leap=rise*pulse(u,.25,.49,.505,.65)
  const open=rise*pulse(u,.245,.535,.548,.704)
  const slam=rise*pulse(u,.585,.72,.739,.933)
  const echo=rise*pulse(u,.76,.893,.904,1)
  const low=crouch+.72*slam

  const bob=2.4*breath-3.8*land-3.15*brace+2.55*push-6.2*coil-4.9*drive+
    1.65*recoil-2.2*settle-17*crouch+3.4*open-11*slam+2.2*echo
  const shift=2.6*idle*sin(phase+.3)+5.9*sway-5.7*coil+4.1*drive-2.6*recoil+
    1.8*settle+2.9*slam
  const twist=idle*.082*sin(phase-.4)+.211*run*sin(phase-.19)+.40*coil-
    .23*drive-.12*drag+.108*recoil-.062*settle-.12*crouch+.08*open
  const bank=-.128*roll+.045*idle*sin(phase-.6)+.103*coil-.067*recoil+.046*slam
  const pitch=-.17*run-.09*brace+.069*push-.17*drive+.092*recoil-
    .076*settle-.36*crouch+.176*open-.234*slam+.055*echo+.053*breath
  const surge=7.1*drive-6.8*coil-4.6*recoil+1.9*settle+1.8*breath+
    run*2.9*sin(2*phase+.36)
  const legs=[stride(u,false),stride(u+.5,false)]
  const hands=[-1,1].map(s=>{
    const lead=s<0
    const p=phase+(lead?0:PI)-.12*s
    const swing=run*sin(p-.32), follow=run*sin(p-.91)
    return {
      elbow:.17*run+.19*follow+.26*hit+.59*draw+.51*crouch+.33*slam+.099*breath,
      wrist:.21*follow-.12*run-.39*draw+.19*drag-.29*recoil-.26*open+.24*slam+.067*watch,
      spread:.205*draw+.31*crouch+.385*open+.21*slam+.07*watch+
        run*(.145+.063*cos(p*2)+.055*swing),
      angle:.21*run+.455*swing+
        (lead ? .69*hit-.815*draw-.074*drag-.196*recoil+.11*settle
              : .65*draw-.56*hit-.19*drag+.23*recoil)+
        .32*crouch-.27*open+.32*slam+.099*breath,
      across:lead ? -.34*hit-.18*drag+.29*draw+.12*recoil : .15*draw,
      lift:run*(6+1.9*cos(p-.9))+3.5*land+3.6*brace+4*hit+7*draw+
        14*crouch+6*slam+2.6*idle,
    }
  })
  return (X,Y,Z,i=-1)=>{
    const s=X<0?-1:1,lead=s<0
    const a=lead?0:1,leg=legs[a],hand=hands[a]
    const arm=i>=0?arms[i]:+(Z>8&&(lead?X< -19&&Y>4:X>32))
    const lower=(i<0?1-arm:limb[i])*ease(abs(X),0,8)
    const torso=max(arm,ease(Z,10,57)),foot=lower*max(0,min(1,(43-Z)/35))
    const knee=lower*pulse(Z,7,21,22,40)
    let x=X,y=Y,z=Z
    if(arm){
      const wrist=arm*ease(Z,lead?39:28,lead?23:9)
      ;[y,z]=turn(y,z,lead?18:-12,lead?32:22,wrist*hand.wrist)
      ;[y,z]=turn(y,z,lead?11:-12,46,arm*ease(Z,55,36)*hand.elbow)
      ;[x,z]=turn(x,z,24*s,71,s*arm*hand.spread)
      ;[y,z]=turn(y,z,lead?8:-9,72,arm*hand.angle)
      ;[x,y]=turn(x,y,24*s,lead?8:-9,arm*hand.across)
      z+=arm*hand.lift
    }
    if(foot){
      const dy=run*(leg.y+(lead?-6:8))
      ;[y,z]=turn(y,z,lead?1:-15,6,foot*leg.roll*run)
      y+=foot*dy+knee*(run*(2.5+leg.lift*.32)+7.3*low+3*drive+3.1*land)
      z+=foot*run*leg.lift
      x+=s*knee*(5*low+2*run+2.2*coil)
    }
    const head=ease(Z,70,82)*ease(X,0,12)*ease(Y,1,12)
    ;[x,y]=turn(x,y,13,10,head*(.38*watch+.26*drive-.11*roll))
    ;[y,z]=turn(y,z,10,77,head*(.1*breath+.23*open-.22*crouch+.16*run-
      .21*brace-.16*slam+.12*echo+.18*recoil))
    ;[x,y]=turn(x,y,0,-4,twist*torso)
    ;[x,z]=turn(x,z,0,48,bank*torso*(1-.66*arm))
    ;[y,z]=turn(y,z,-5,43,pitch*torso*(1-.82*arm))
    x+=shift*torso
    z+=bob*torso+7*leap
    y+=torso*surge
    // The lowest point of the original mesh was the merged fingertip.
    return [x,y+6,max(0,z-.74)]
  }
}

export function imp(mesh,clip,u){
  const run=+(clip==='run'),burst=1-run,phase=u*TAU
  // Each leg has a short planted window. The intervening ballistic arc
  // moves the whole skeleton, including both feet, clear of the floor.
  const q=(fract(2*u)-.175)/.65
  const leap=run*max(0,4*q*(1-q))
  const squash=run*(.5+.5*cos(phase*2+.18))**2
  const reach=run*sin(phase+.24)
  const tuck=burst*pulse(u,0,.346,.421,.658)
  const pop=burst*ease(u,.438,.703)
  const flare=burst*pulse(u,.46,.686,.705,.99)
  const kick=burst*ease(u,.56,1)
  const torsoTilt=-.61*run-.13*squash+.18*leap-.576*tuck+.31*flare+.09*pop
  const legs=[stride(u,true),stride(u+.5,true)],{limb,arms}=legMap(mesh,true)
  const hands=[-1,1].map(s=>{
    const p=phase+(s<0?0:PI)+s*.249
    const reach=run*sin(p+.32)
    return {
      curl:.24+.49*run*sin(p-.7)+1.08*tuck-.56*flare,
      lead:.61+1.02*reach+.18*run*sin(2*p+.68)+.17*squash-.39*tuck+.68*pop,
      spread:.92*pop+.39*flare-.46*tuck+.09*run+.23*leap-.075*reach,
      cross:.2*run+.17*reach+.73*tuck-.27*pop,
      claw:.37*run*cos(p-.57)-.21*run+.33*tuck-.41*pop,
    }
  })
  return (X,Y,Z,i=-1)=>{
    const s=X<0?-1:1,idx=s<0?0:1,leg=legs[idx],hand=hands[idx]
    let x=X,y=Y,z=Z
    const arm=i>=0?arms[i]:+(abs(X)>25&&Z>12)
    const lower=(i<0?1-arm:limb[i])*ease(abs(X),0,8)
    const foot=lower*max(0,min(1,(37-Z)/30)),knee=lower*pulse(Z,7,20,21,36)
    const torso=max(arm,ease(Z,10,38))
    if(arm){
      ;[y,z]=turn(y,z,s*9+5,31,arm*ease(Z,37,23)*hand.claw)
      ;[y,z]=turn(y,z,s*5,49,arm*ease(Z,55,31)*hand.curl)
      ;[x,z]=turn(x,z,s*18,69,s*arm*hand.spread)
      ;[y,z]=turn(y,z,0,69,arm*hand.lead)
      ;[x,y]=turn(x,y,18*s,0,s*arm*hand.cross)
    }
    if(foot){
      ;[y,z]=turn(y,z,-4,5,run*leg.roll*foot)
      y+=run*(leg.y*foot+knee*(.21*leg.lift+2*squash))+7*knee*tuck-9*foot*kick
      z+=run*leg.lift*foot+foot*(4+4*s)*kick
      x+=foot*s*(-7*run+9*flare)
    }
    ;[x,y]=turn(x,y,0,0,torso*(.31*reach+.26*kick))
    ;[x,z]=turn(x,z,0,36,torso*(.135*run*sin(phase-.41)+.185*kick))
    ;[y,z]=turn(y,z,-4,34,torso*(1-arm*.7)*torsoTilt)
    const head=ease(Z,70,86)*ease(abs(X),22,10)
    ;[y,z]=turn(y,z,3,75,head*(.45*run+.10*leap-.13*tuck+.26*flare))
    x+=torso*(run*3*sin(phase)+flare*X*.18)
    z+=torso*(-6*squash+2.2*leap-10*tuck+6*pop)+16*leap+14*pop+6*kick
    return [x,y+3,max(0,z-.045)]
  }
}
