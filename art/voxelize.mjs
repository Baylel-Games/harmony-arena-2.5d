// Bake animated UE meshes into ordinary Susuki XY slabs. Runtime has no
// mesh, skeleton or camera-facing billboard. UE world transforms are in cm.
import { readFileSync, mkdirSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { dz, sculpt, swatch } from './volume.mjs'
const base = 'out/roster/'
const root = 'assets/roster/'
mkdirSync(root+'sheets',{recursive:true})
const json = file => JSON.parse(readFileSync(base+file+'.json'))
const {min,max,round,abs,hypot,sqrt,floor,ceil,pow}=Math
const plus=(a,b)=>a.map((v,k)=>v+b[k])
const minus=(a,b)=>a.map((v,k)=>v-b[k])
const mul=(a,m)=>a.map(v=>v*m)
const unit=a=>mul(a,1/(hypot(...a)||1))
const cross=([x,y,z],[u,v,w])=>[y*w-z*v,z*u-x*w,x*v-y*u]
const dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
const clip=(v,h=255)=>min(h,max(0,v))
const tint=(r,g,b)=>(round(clip(r))<<16)|(round(clip(g))<<8)|round(clip(b))
const channels=c=>[c>>16,(c>>8)&255,c&255]
const size={star:.465,hunt:.46,ice:.605,shadow:.49,hound:.388,fire:.45,sand:.45,elder:.47,treant:.52}
const sockets=['hand_r','hand_l','ball_r','ball_l','head','pelvis']
const v3=t=>t.slice(0,3)
function rotate([x,y,z],q,inv=1){
  const [, , ,a,b,c,w]=q
  const p=2*(b*z-c*y),r=2*(c*x-a*z),s=2*(a*y-b*x)
  return [x+inv*w*p+b*s-c*r,y+inv*w*r+c*p-a*s,z+inv*w*s+a*r-b*p]
}
function rebase(p,bind){
  return rotate(minus(p,bind),bind,-1).map((v,i)=>v/bind[i+7])
}
function apply(p,t){
  return plus(rotate(p.map((v,i)=>v*t[i+7]),t),t)
}
function interpolate(a,b,t){
  const sign = a[3]*b[3]+a[4]*b[4]+a[5]*b[5]+a[6]*b[6] < 0 ? -1:1
  const v=a.map((x,i)=>x+t*((i>=3&&i<=6?sign:1)*b[i]-x))
  const len=hypot(...v.slice(3,7))
  for(let i=3;i<7;i++)v[i]/=len
  return v
}
// UE animation sequences authored for Manny omit the optional CC twist
// tracks. A missing twist follows its parent limb, never the bind T-pose.
function parent(b){
  const hit=/cc_base_([lr])_(calf|forearm|upperarm|thigh)twist/.exec(b)
  if(hit) return (hit[2]==='forearm'?'lowerarm':hit[2])+'_'+hit[1]
  return b
}
const models={}
function model(id){
  if(models[id]) return models[id]
  const geo=json(id+'.geo')
  const bind=id==='bow'?{}:json(id+'.bind')
  // UV sampling only. Keep the UE asset and the original texture unchanged.
  const tex=execFileSync('ffmpeg',['-v','error','-i',base+id+'.png','-vf','scale=768:768:flags=area','-f','rawvideo','-pix_fmt','rgb24','-'],{maxBuffer:4<<20,windowsHide:true})
  const bones=Object.keys(bind)
  return models[id]={...geo,bind,bones,tex,id}
}
// Crossbow clips include a separate w_crossbow track. Sample its authored
// rotation instead of estimating the rail from the off hand, which leaves
// the weapon completely while feeding a bolt. The stock stays in the grip.
let bowGuides
function guidedBow(clip,u,grip){
  const key=clip.slice(5)==='Walk'?'SightF':clip.slice(5)
  bowGuides??=json('hunter.guides')
  const track=bowGuides[key].weapon
  const p=clipTime(u)*(track.length-1)
  const q=interpolate([0,0,0,...track[floor(p)]],[0,0,0,...track[ceil(p)]],p%1)
  const reference=[0,0,0,...bowGuides.Aim.weapon[0]]
  const raw=key==='Reload'||key==='SightF'
  const swing=v=>rotate(raw?v:rotate(v,reference,-1),q)
  const aim=key==='Idle'?0:key==='Raise'?clipTime(u):1
  const pitch=(raw?0:(4.25*aim-10*(1-aim)))*Math.PI/180
  const dir=swing([0,Math.cos(pitch),Math.sin(pitch)])
  const side=swing([-1,0,0]), up=unit(cross(dir,side))
  const rail=(x,y,z)=>mul(plus(plus(mul(dir,x),mul(side,y)),mul(up,z)),size.hunt)
  const origin=minus(grip,rail(-12.4,3.8,-1.7))
  const tilt=-4.25*Math.PI/180
  const muzzle=plus(origin,rail(19.5+25*Math.cos(tilt),0,8.93+25*Math.sin(tilt)))
  return {dir,side,up,origin,muzzle}
}
function frameSampler(id,clip){
  const m=model(id), data=json(clip+'.pose'), bones=m.bones
  const index=bones.map((b,i)=>data.indices.includes(i)?i:bones.indexOf(parent(b)))
  const head=m.bind.head,headIndex=bones.indexOf('head')
  const widen={ice:.24,shadow:.52,star:.35,hunt:.26,hound:.07,elder:.27,treant:.14}[id]??0
  const stylize=(p,w)=>p.map((a,i)=>a+(a-head[i])*w*widen*(i===2?.8:1))
  const bound=m.weights.map((ws,i)=>{
    const vertex=stylize(m.vertices[i],ws.find(([j])=>j===headIndex)?.[1]??0)
    return ws.map(([j,w])=>{
    const b=index[j]
    if(!data.indices.includes(b)) throw Error('untracked bone '+bones[j]+' in '+clip)
    return [b,w,rebase(vertex,m.bind[bones[b]])]
    })
  })
  return u=>{
    const f=clipTime(u)*(data.frames.length-1)
    const a=data.frames[floor(f)],b=data.frames[ceil(f)]
    const world=[]
    data.indices.forEach((j,i)=>{world[j]=interpolate(a[i],b[i],f%1)})
    const root=v3(world[0])
    // Emit root-relative sockets for trails, projectile origins and feet.
    const orient=([x,y,z])=>id==='hound'?[-y,x,z]:[x,y,z]
    const normalise=p=>mul(orient(minus(p,root)),size[id])
    const names=id==='hound'?['neck','chest','frontl3','frontr3','head','hips']:sockets
    const marks=names.map(k=>normalise(v3(world[bones.indexOf(k)]??world[0])))
    const pose=bound.map(ws=>{
      const v=[0,0,0]
      for(const [j,w,p] of ws){
        const t=apply(p,world[j])
        for(let i=0;i<3;i++)v[i]+=t[i]*w
      }
      return normalise(v)
    })
    const parts=[[m,pose]]
    // Emberbolt's rail is -X in mesh space, 52% scale. Reorient from the
    // trigger grip and support hand, with the two hands free during rolls.
    if(id==='hunt' && !/Roll|HeroLand|SkyLand|knock/.test(clip)){
      const bow=model('bow')
      let dir,side,up,origin,muzzle
      if(clip.startsWith('hunt_')){
        const grip=normalise(v3(world[bones.indexOf('middle_01_r')]))
        ;({dir,side,up,origin,muzzle}=guidedBow(clip,u,grip))
      }else{
        dir=unit(minus(marks[1],marks[0]))
        if(clip.includes('SkyShot'))dir=unit([dir[0]*.2,1,-.35])
        side=unit(cross([0,0,1],dir)); up=unit(cross(dir,side))
        origin=plus(marks[0],plus(mul(dir,9),mul(up,3)))
        muzzle=plus(origin,mul(dir,23))
      }
      marks.push(muzzle)
      parts.push([bow,bow.vertices.map(([x,y,z])=>origin.map((v,i)=>v+(-x*dir[i]-y*side[i]+z*up[i])*.52*size[id]))])
    } else if(id==='hound')marks.push(normalise(v3(world[bones.indexOf('jaw')])))
    else marks.push(marks[0])
    const feet=Math.min(...pose.map(v=>v[2]))
    const lift= -feet + 0.3
    for(const [,pts] of parts)for(const p of pts)p[2]+=lift
    for(const p of new Set(marks))p[2]+=lift
    // The source eyes vanish at less than a single world pixel. Reinsert
    // the luminous iris and the upper lid in the moving head's local frame.
    const gaze={shadow:[2.9,9.25,6.6],ice:[4.6,17.1,7.7],star:[2.9,9.9,4.4],hunt:[3.7,13.7,10]}[id]
    const eyes=[]
    if(gaze)for(const side of [-1,1])for(let q=-1;q<=1;q+=.33){
      for(const lid of [true,false]){
        const v=plus(head.slice(0,3),[side*(gaze[0]+1.5*q),gaze[1]-.6*q,gaze[2]+q*.62+(lid?1.64:0)])
        const pt=normalise(apply(rebase(stylize(v,1),head),world[headIndex]))
        pt[2]+=lift
        eyes.push([pt,lid?0x130f1d:({shadow:0xe5caff,ice:0x39dcff,hunt:0xfbc56e,star:0xfff9e7})[id]])
      }
    }
    return {parts,marks,eyes}
  }
}
function clipTime(t){return Math.max(0,Math.min(1,t))}
// Colour ramps shared by the entire pack, one indexed palette bank. A key,
// a soft opposite fill and a cool rim keep the silhouettes legible at 1x.
const palette=swatch(
  '090b19 111628 161b2d 22213a 2c2d45 3c3a54 5b5e74 717984 a6afbc b4cbd8 c8dae2 e3edf1 fff9e7 ffffff '+
  '160f26 21102a 301b39 381942 452a54 4e3267 522666 6c4583 825795 9d77b7 c69ddd e7d1fc 261541 321c56 46256b 5a3187 6337b4 724bcd 9967e1 b283fc caabff e5caff 29204a 3a3165 554481 6d5994 7665bd 968bdb b7a5ef c8c0fa '+
  '091326 0a213c 102e55 133c72 16468c 205aa2 2778cc 498ee6 6cacf8 96c9ff c6e5ff d9f9ff '+
  '0c2543 133153 204368 275680 32638f 3c77a8 518ec1 64a2d4 80b2db 97c6eb b1daf4 e4f3ff 102337 1f364b 27485f 385b70 4e778b 6994a9 77b2be a2cfdc c9fbff 064a7c 0864ad 0c93d2 19b5eb 39dcff 7ceeff 9dfbff '+
  '180f19 23131e 35181b 401b20 522126 66332b 79372b 914634 a95b3d bf6942 dc8550 f8a568 fdc497 fedaaf fff1ca '+
  '2a161a 452628 5b3632 734947 815447 99675a b97e65 db9073 dda48f fdc6a5 ffdfc3 fff1d9 fffff2 36160f 692614 8d2912 b83a0e e65610 ff7618 ff9036 ffc257 ffea7a '+
  '271918 33231e 47342d 533e35 6b5144 826657 987566 b99a7c c1a891 d3bcac ecd6bd fae6d3 fff6ed '+
  '402315 643621 784a23 915020 99581e ae6a28 c48135 dc9242 f4ab4e fbc56e ffdd94 ffe8b4 fff3d4 '+
  '47331f 645023 84662f 99722a b18c35 d39c2a f2ba31 ffd34e ffe97d fff1b6 '+
  '0f1916 12251a 22331a 2d491e 38551d 476822 527d2a 6b9032 90aa44 b7cd66 ddeb7a 182c24 213d2e 31543c 477043 5b8747 71a34e 86c883 114849 13837c 22b49b 56e7cd '+
  '130f1d 201824 26212a 312831 433741 675453 80746a 968a7e 97918e b4aba8 c8c7c3 dedbd5 e8e4de 182030 252938 33394b 3f4457 555972 666879 787987 908d9f a198a8 b6b1c1 e0d5da 142040 1e2c47 2e4361 486180 596c84 8695a3')
if(palette.length>255)throw Error('palette '+palette.length)
const colors=palette.map(channels)
const cache=new Uint32Array(1<<18)
function nearest(r,g,b){
  const ix=(r>>2)*4096+(g>>2)*64+(b>>2)
  if(cache[ix])return cache[ix]
  let best=Infinity,index=0
  r=(r&252)+2;g=(g&252)+2;b=(b&252)+2
  for(let i=0;i<colors.length;i++){
    const c=colors[i], d=2*(r-c[0])**2+3*(g-c[1])**2+2*(b-c[2])**2
    if(d<best){best=d;index=i}
  }
  return cache[ix]=palette[index]
}
function raster(vox,part,size){
  const [m,points]=part, {w,h,count}=size
  const {tex,faces,uv,id}=m
  // Re-evaluate normals after skinning. Cross product order matches UE.
  const normals=points.map(()=>[0,0,0]), facets=[]
  for(const [i,j,k] of faces){
    const n=cross(minus(points[k],points[i]),minus(points[j],points[i]))
    for(const q of [i,j,k])for(let a=0;a<3;a++)normals[q][a]+=n[a]
    facets.push(unit(n))
  }
  const smooth=normals.map(unit)
  for(let t=0;t<faces.length;t++){
    const [ia,ib,ic]=faces[t],a=points[ia],b=points[ib],c=points[ic]
    const [A,B,C]=uv[t], n=facets[t], na=smooth[ia],nb=smooth[ib],nc=smooth[ic]
    const face=id==='ice'?.6:.24
    // Sub-voxel coverage at the same density in all three dimensions.
    const edge=max(hypot(...minus(b,a)),hypot(...minus(c,a)),hypot(...minus(b,c)))
    const steps=max(2,ceil(edge*1.93))
    for(let i=0;i<=steps;i++)for(let j=0;j<=steps-i;j++){
      const u=i/steps,v=j/steps,l=1-u-v
      const x=a[0]*l+b[0]*u+c[0]*v+w/2,y=a[1]*l+b[1]*u+c[1]*v+h/2,z=(a[2]*l+b[2]*u+c[2]*v)/dz+.5
      const X=floor(x),Y=floor(y),Z=floor(z),q=(Z*h+Y)*w+X
      const score=1-(x-X-.5)**2-(y-Y-.5)**2-(z-Z-.5)**2
      if(score<=vox.score[q])continue
      if(X<0||Y<0||Z<0||X>=w||Y>=h||Z>=count)throw Error(id+' outside '+[X,Y,Z,w,h,count])
      const U=floor(clip((A[0]*l+B[0]*u+C[0]*v)*768,767)),V=floor(clip((A[1]*l+B[1]*u+C[1]*v)*768,767))
      const offset=3*(V*768+U)
      const nx=n[0]*face+(1-face)*(na[0]*l+nb[0]*u+nc[0]*v)
      const ny=n[1]*face+(1-face)*(na[1]*l+nb[1]*u+nc[1]*v)
      const nz=n[2]*face+(1-face)*(na[2]*l+nb[2]*u+nc[2]*v)
      const d=.79*nz-.48*nx+.34*ny, rim=max(0,(nx*.8-ny*.44+nz*.4-.48)*2)
      const light=.84+.45*d+.25*rim
      let r=tex[offset],g=tex[offset+1],b_=tex[offset+2]
      const lum=(r+g+b_)/3
      if(id==='shadow'){
        const s=(.62*lum+41)*light+rim*84+27*d
        r=s*.96; g=s*.72; b_=s*1.68+12
      }else if(id==='ice'){
        const s=(lum*.87+23)*light+rim*30
        r=s*.56+d*26;g=s*.95+d*18;b_=s*1.34+8
      }else if(id==='hound'){
        // Preserve the dark coat. A warm grazing light outlines the ears,
        // shoulders and hocks when three silhouettes cross in the same lane.
        r=r*light*1.22+22+53*rim+23*d
        g=g*light*1.05+11+30*rim+13*d
        b_=b_*light+21+15*rim+17*d
      }else{
        const s=id==='hunt'||id==='bow'?1.14:1.04
        r=(r*1.2-.2*lum)*light*s+6*rim
        g=(g*1.2-.2*lum)*light*s+8*rim
        b_=(b_*1.2-.2*lum)*light*s+16*rim+6
      }
      vox.col[q]=nearest(clip(r),clip(g),clip(b_))
      vox.score[q]=score
    }
  }
}

// Frames 10–24 of both run takes are one matching stride. Their root
// travels 156 court units on Elder and 225 on the full-sized treant.
const groveStride=[10/43,24/43]
const acts={
 elder:['elder_',{idle:['idle',24,0,.32],run:['run',18,...groveStride],jump:['jump',14],cast1:['AS_Elder_Cast1',16],cast2:['AS_Elder_Cast2',16],cast3:['AS_Elder_Cast3',18,0,.65],wall:['AS_Mage_Elemental_Water_Conjure_01',24,2.3/11.3,3.90/11.3],vine:['AS_flyB_S0_0C',18],sink:['CrawlingGhoul_IdleBurrowIntoGround',14],emerge:['CrawlingGhoul_IdleBurstOutFromGround',17],curl:['Anim_Roll_Forward_01',10],forest:['forest',21]}],
 treant:['treant_',{idle:['idle',14,0,.32],run:['run',15,...groveStride],rise:['rise',12],swing:['AS_Treant_Swing',17]}],
 shadow:['AS_Abaraku_Cast_',{idle:[':AS_flyB_S0_0C',22],walk:[':AS_flyB_S1_0C',18],run:[':AS_flyB_S2_0C',18],phase:[':AS_flyB_S4_0C',16],jump:[':AS_flyB_Z1rapid_rise00',12],glide:[':AS_flyB_Z2descent00',12],beam:['Beam',12],blast:['Detonate',12],pull:['Blast',21],ward:['Screen',16],echo:['Realm',11],rise:['Rise',49],laser:['Laser',24]}],
 ice:['AS_Colossus_',{idle:['Idle',24],walk:['Walk_F',18],run:['Run_F',18],jab:['Jab',16],hook:['Hook',18],finish:['Finisher',25],charge:['Charge',18],load:['LeapLoad',20,0,.4],jump:['Jump',16],twice:['JumpAgain',15],fall:['Fall',12],land:['Land',12],launch:['IcePunch',15],dive:['ElbowDrop',25],wall:['GlacierWall',26],storm:['GroundSlam',18],bomb:['Backhand',14],fault:['FaultLine',32]}],
 star:['AS_Radiant_',{idle:['Idle_Starlight',48],run:['Run_Fwd_600',16],jump:[':star_Jump',17],snap:['Barrage_Snap',19],fire:['Cannon_Fire',19],airfire:['Cannon_Fire_Air',18],hold:['Cannon_Hold',14],airhold:['Cannon_Hold_Air',14],lift:['Cannon_Lift',11],airlift:['Cannon_Lift_Air',11],divine:['Divine',60],flicker:['Flicker',8],warp:['Flicker_Air',8],path:['Lightpath',19],airpath:['Lightpath_Air',18],twins:['Primary_TwinPulse',14],volley:['Volley_Cast',16],airvolley:['Volley_Cast_Air',15],kick:['Volley_Kick',20],up:['Warp_Air',10]}],
 hunt:['A_Bekonto_',{idle:[':hunt_Idle',36],aim:[':hunt_Aim',15],raise:[':hunt_Raise',9],fire:[':hunt_Fire',10],reload:[':hunt_Reload',27],walk:[':hunt_Walk',19],run:['RunF',16],jump:['JumpStart',12],fall:['JumpFall',13],land:['JumpEnd',10],roll:['RollF',16],back:['RollB',16],left:['RollL',16],right:['RollR',16],hover:['SkyAim',20],dive:['SkyDive',18],drop:['SkyFall',13],kneel:['SkyLand',14],rise:['SkyRise',15],...Object.fromEntries([1,2,3,4,5].map(i=>['sky'+i,['SkyShot'+i,9]]))}],
 hound:['A_Hound_',{idle:['Idle',18],run:['Run',10],bite:['Bite',12],low:['BiteLow',12],hook:['BiteHook',12]}]
}
const falls=['sand','fire','shadow','ice','hunt','star','elder']
const onlyFall=process.argv.includes('--fall')
const recover=process.argv.includes('--reactions')
const punches=['ice-jab','ice-hook','ice-finish']
const onlyPunches=process.argv.includes('--punches')
const onlyHunter=process.argv.includes('--hunter')
const onlyHounds=process.argv.includes('--hounds')
const onlyElder=process.argv.includes('--elder')
const partial=onlyPunches||onlyHunter||onlyHounds||onlyElder
const selected=name=>onlyElder?/^(elder|treant)-/.test(name):onlyHounds?name.startsWith('hound-'):onlyPunches?punches.includes(name):onlyHunter?/^hunt-(idle|walk|raise|aim|reload|fire)$/.test(name):true
const objects=[],tracks={},order=new Map()
if(onlyFall||recover||partial){
  const original=JSON.parse(readFileSync(root+'objects.json')).objects
  original.forEach((v,i)=>order.set(v.id,i))
  objects.push(...original.filter(x=>onlyFall?!x.id.endsWith('-knock'):recover?!x.id.endsWith('-getup'):!selected(x.id)))
  Object.assign(tracks,JSON.parse(readFileSync(root+'tracks.json')))
}
const test=process.argv.includes('--proof')
const showingFall=(onlyFall||recover)&&test
const rows=showingFall?falls.length:onlyElder?2:Object.keys(acts).length
const proof=Buffer.alloc(7*190*rows*155*3,40)
function stamp(v,{w,h,count},cx,cy,angle,tilt){
  const c=Math.cos(angle),s=Math.sin(angle)
  const W=7*190,H=rows*155
  const depth=new Float32Array(W*H).fill(-1e9)
  for(let i=0;i<v.length;i++){
    if(v[i]===0)continue
    const a=channels(v[i]),x=i%w-w/2+.5,y=floor(i/w)%h-h/2+.5,z=floor(i/(w*h))*dz
    const X=round(cx+x*c-y*s), d=x*s+y*c
    const Y=round(cy+d*Math.sin(tilt)-z*Math.cos(tilt))
    for(const dy of [0,1]) {
      const q=(Y+dy)*W+X, value=d*Math.cos(tilt)+z*Math.sin(tilt)
      if(value>=depth[q]){depth[q]=value;for(let j=0;j<3;j++)proof[q*3+j]=a[j]}
    }
  }
}
function bake(id,prefix,key,[suffix,n,start=0,end=1],col){
  const name=id+'-'+key,clip=suffix.startsWith(':')?suffix.slice(1):prefix+suffix
  const pose=frameSampler(id,clip)
  const cycle=['idle','walk','run','hold','airhold','phase','glide','hover','aim'].includes(key)
  const keys=showingFall?[0,.135,.283,.43,.58,.725,1]:test?[key==='idle'?0:.44]:Array.from({length:n},(_,i)=>i/(cycle?n:n-1))
  const rows=keys.map(t=>pose(start+t*(end-start)))
  let W=0,H=0,Z=0
  for(const row of rows)for(const [,pts] of row.parts)for(const [x,y,z] of pts){
    W=max(W,abs(x));H=max(H,abs(y));Z=max(Z,z)
  }
  const size={w:2*ceil(W+1),h:2*ceil(H+1),count:ceil(Z/dz)+1}
  const {w,h,count}=size
  const score=new Float32Array(w*h*count),vox={score,col:new Uint32Array(score.length),size}
  let frames=[]
  for(const [i,row] of rows.entries()){
    score.fill(0);vox.col.fill(0)
    for(const part of row.parts)raster(vox,part,size)
    // Close single-voxel cracks at the subpixel edges of fingers and cloth.
    const stride=w*h
    for(let j=1;j<score.length-1;j++){
      if(vox.col[j])continue
      for(const d of [1,w,stride]){
        if(score[j-d]&&score[j+d]){vox.col[j]=vox.col[j-d];break}
      }
    }
    for(const [[x,y,z],c] of row.eyes){
      const ix=(round(z/dz)*h+floor(y)+h/2)*w+floor(x)+w/2
      if(ix>=0&&ix<vox.col.length)vox.col[ix]=c
    }
    if(test){
      let x=col*190+95,y=Object.keys(acts).indexOf(id)*155+130
      if(showingFall) stamp(vox.col,size,i*190+95,falls.indexOf(id)*155+118,-1.06,.53)
      else stamp(vox.col,size,x,y,col===0?0:col===1?2.54:-.98,col<2?.34:.57)
      continue
    }
    const path='sheets/'+name+'-'+i+'.png'
    sculpt(w,h,count,vox).png(root+path)
    frames.push(path)
  }
  if(test)return
  const duration=json(clip+'.pose').length*(end-start)
  tracks[name]={duration,marks:rows.map(r=>r.marks.map(v=>v.map(a=>round(a*100)/100)))}
  if(punches.includes(name)){
    // Store in decimetres with mesh scale 1.12. Retain the full 60 Hz
    // motion separately from the lower-rate stack so recovery never slides.
    const {frames,indices}=json(clip+'.pose'),slot=indices.indexOf(0)
    const advance=frames.map(p=>round((p[slot][1]-frames[0][slot][1])*.112*10000)/10000)
    if(advance.length!==[46,52,77][punches.indexOf(name)]||abs(advance.at(-1)-[24.5,28,32][punches.indexOf(name)])>.04)
      throw Error('Run sample_roster.py -RosterPunchesOnly on the updated Colossus combo before baking '+name)
    tracks[name].drive=advance
  }
  objects.push({id:name,...size,indexed:true,view:256,pos:[128,180],shadowSlice:1,lightScale:1,loop:n/24,fps:24,rate:120,solid:10,parts:[],paints:[{emissive:id==="ice"?[[57,220,255]]:id==="shadow"?[[229,202,255]]:[],blink:[],frames,parts:[]}]})
  console.log(name,n,w,h,count)
}
if(!onlyFall&&!recover)for(const [id,[prefix,clips]] of Object.entries(acts)){
  if(onlyElder&&!selected(id+'-'))continue
  const samples={elder:'idle idle run cast1 wall vine forest',treant:'idle idle run rise swing run swing',ice:'idle idle run jab wall dive load',shadow:'idle idle run beam pull rise laser',star:'idle idle run twins airhold divine path',hunt:'idle idle run fire reload roll hover',hound:'idle idle run bite low hook run'}
  if(test)samples[id].split(' ').forEach((key,i)=>bake(id,prefix,key,clips[key],i))
  else for(const [key,def] of Object.entries(clips))if(selected(id+'-'+key))bake(id,prefix,key,def)
}
if(onlyElder&&!test){
  bake('elder','elder_knock_','knock',['Launch_F',12,0,.78],0)
  bake('elder','elder_knock_','getup',['GetUp_Supine',12,.20,.88],0)
}
if(onlyFall||(!test&&!partial&&!recover))for(const id of falls)bake(id,id+'_knock_','knock',['Launch_F',12,0,.78],0)
if(recover||(!test&&!partial&&!onlyFall)){
  // The downed hold is timed by the simulation. Only bake the active roll
  // onto one knee and stand, avoiding identical lead/tail frames.
  for(const id of falls)bake(id,id+'_knock_','getup',['GetUp_Supine',12,.20,.88],0)
}
if(test){
  execFileSync('ffmpeg',['-v','error','-y','-f','rawvideo','-s','1330x'+rows*155,'-pix_fmt','rgb24','-i','-','-frames:v','1',recover?'out/getup.png':showingFall?'out/impact.png':'out/figures.png'],{input:proof,windowsHide:true})
}else{
  if(partial)objects.sort((a,b)=>order.get(a.id)-order.get(b.id))
  writeFileSync(root+'objects.json',JSON.stringify({refs:[{turn:35,t:1.3},{turn:200,t:2.7},{turn:0,t:0}],background:[26,31,39],objects},null,1)+'\n')
  writeFileSync(root+'tracks.json',JSON.stringify(tracks)+'\n')
  console.log('poses',objects.reduce((n,o)=>n+o.paints[0].frames.length,0),'palette',palette.length)
}
