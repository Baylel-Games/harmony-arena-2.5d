// Harmony Arena Kumbaba. Re-voxelise the layered linen, straps and armour
// for each sampled pose. The sword is a separate, scalable rigid body.
import {sample} from './attack.mjs'
import {rig} from './stride.mjs'
import {sculpt,swatch} from './volume.mjs'
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs'
const root='assets/kumbaba/'
const source=JSON.parse(readFileSync(new URL('./kumbaba.json',import.meta.url)))
const {min,max,sin,cos,PI}=Math
const linen=swatch('49303a 82543f b27a51 dca567 f4ce92 fff1c7')
const pale=swatch('664034 986143 ca905f e8be83 fadcaa fff6d9')
const fold=swatch('342132 614037 8c5c43 ae784d d79960')
const skin=swatch('35192a 683030 9f5039 c77549 f09b62')
const hide=swatch('1e1522 3a2024 5d3529 884835 b46a3d')
const gold=swatch('592e25 995128 e49232 ffc955 fff3af')
const iron=swatch('120f20 271f2d 473544 784433 9f6340')
const pants=swatch('161524 252336 373045 534052 71505a')
const silk=swatch('0f2030 143641 196067 229786 54cfac')
const jewel=swatch('083e47 048786 15caa9 93ffce')
function warden(file,bone,t,wind,size){
  const rigged=rig(file,t,size,bone)
  const {ball,rod,loft,chain,png}=sculpt(232,180,118,rigged)
  const bind=(name,s)=>rigged.bone(name,s)
  for(const s of [-1,1]){
    const y=s*2.7
    bind('thigh',s)
    rod([s*9,y*.35,64],[16*s,y+1,33],12.2,8.2,pants)
    ball(12*s,y,49,11.8,12.5,15,pants)
    rod([16*s,y,39],[16*s,y+1,35],10,9,hide,true)
    bind('shin',s)
    rod([16*s,y+1,32],[18*s,y,6],8.3,5.4,hide)
    loft([[7,18*s,y,7,7],[20,17*s,y,8.4,8],[30,16*s,y,8.4,9]],(x,y,z)=>z>27||z<10?gold:iron)
    for(let i=0;i<3;i++)rod([17*s-6,y+5,10+i*5],[17*s+6,y+5,14+i*5],2.65,2.4,i===1?fold:linen)
    ball(16*s,y+8,30,6,3,7,hide)
    ball(16*s,y+10,30,3.8,1.8,4.7,gold)
    bind('foot',s)
    ball(18*s,y+4,4,7.6,12.4,4.9,iron)
    ball(18*s,y+1,7,7.2,8,5.6,hide)
    rod([12*s,y+9,6],[24*s,y+9,6],2,2,fold)
    bind('arm',s)
    const e=s<0?-5.7:-1.7,f=s<0?-6.85:8
    rod([24*s,0,103],[30*s,e,82],10,6.8,skin)
    ball(27*s,e/2,95,9.3,9.5,11,skin)
    rod([26*s,e*.5,92],[29*s,e,84],10,8.8,(x,y,z)=>z<87?gold:hide,true)
    ball(36*s,e,89,3.8,5,5,gold)
    ball(39*s,e,89,1.5,2.8,3,jewel)
    loft([[101,25*s,0,12,13],[104,25*s,0,12,13],[109,24*s,0,10,11],[113,23*s,0,5,6]],(x,y,z)=>z<104?gold:hide,3)
    bind('forearm',s)
    const p=u=>[s*(30+.4*u),e+(f-e)*u,82-21*u]
    rod(p(0),p(1),7,5.7,skin)
    rod(p(.14),p(.82),8.6,6.8,iron,true)
    for(const a of [.18,.51,.76])rod(p(a-.068),p(a+.068),9-a*1.6,9-a*1.6,gold,true)
    ball(30.4*s,f,61,6.1,6.3,6.3,hide)
    ball(30*s,f+3,60,5.4,4.5,4.5,skin)
  }
  bind('chest')
  loft([[60,0,0,17,11],[78,0,0,17,12],[96,0,0,23,14],[104,0,0,23,13],[113,0,0,12,10]],fold)
  for(let s of [-1,1]){
    chain([[s*13,8,67,4],[s*7,12,78,4],[-s*18,10,102,5],[-s*19,0,108,5],[-s*17,-11,104,5],[s*12,-10,71,4]],hide)
    rod([s*15,11,100],[s*3,16,88],1.3,1.3,gold)
  }
  bind('belt')
  loft([[53,0,0,22,15],[61,0,0,19,14],[74,0,0,18,14],[79,0,0,17,13]],(x,y,z)=>z<57?gold:z<68?silk:hide)
  ball(0,14,72,8,3,6,gold);ball(0,16,72,5,3,4,jewel)
  for(const s of [-1,1]){
    bind('sash',s)
    const end=19+6*s
    loft([[end,s*21,-10,1,1],[end+9,s*18,-7,7,4],[50,s*16,-3,8.5,11],[68,s*14,0,7,13]],(x,y,z)=>z<end+10?gold:x*s>20?fold:linen)
    ball(s*19,1,68,6.5,9,5,hide)
  }
  bind('sash',1)
  loft([[32,-5,18,1,1],[41,0,16,9,3],[63,0,14,9,3]],(x,y,z)=>z<40||Math.abs(x)>7?gold:silk)
  // Scarf tails stream behind the neck, with their tips lagging the stride.
  bind('chest')
  for(const s of [-1,1]){
    let tail=[]
    for(let i=0;i<=7;i++){
      const u=i/7
      tail.push([-10+6*s+u*(8*sin(t+u*5)+6*s),-8-u*(11+wind*38),110-u*(50+7*s-wind*24)+u*4*sin(t*2-u*6),6.3-3*u])
    }
    chain(tail,s<0?linen:silk)
    chain(tail.slice(5,7).map(p=>[...p.slice(0,3),4.5]),gold)
  }
  loft([[85,-6,9,4,5],[98,-1,3,21,15],[109,0,0,24,17],[118,0,0,16,14]],linen)
  chain([[-22,0,110,6],[-16,11,102,6],[-5,17,96,6],[15,11,105,6],[20,0,112,5]],pale)
  bind('head')
  ball(0,2,123,14.4,14,17,skin)
  for(const s of [-1,1]){
    ball(s*12,4,122,5.2,10,14,linen)
    ball(6*s,14,124,5.8,2.4,4.2,0x331923)
    rod([s*1.7,16,124],[10*s,15,127],2,1.5,0x211522)
    ball(s*6,16.3,122.7,3.5,1.5,1.6,0xffcb76)
    ball(s*5,17,122.5,1.35,1.25,1.65,0x28121a)
  }
  ball(0,16,120,2.5,2,3.8,skin)
  // Wrap the jaw and wind the alternating folds up over the crown.
  function wrap(z,rx,ry,r,lean,dip,mat){
    const path=[]
    for(let j=0;j<=28;j++){
      const a=j*PI/14
      path.push([rx*cos(a),1+ry*sin(a),z+lean*cos(a)-dip*sin(a),r])
    }
    chain(path,mat)
  }
  wrap(109,16,16,4.9,-4,4,fold)
  wrap(112,16,16,4.6,4,3,pale)
  wrap(117,14,16,4,1,2,linen)
  ball(0,1,135,17,16,13,pale)
  wrap(132,14,13,3.8,-4,0,fold)
  wrap(134,14,13,3.7,-4,0,linen)
  wrap(137,14,13,3.9,6,1,fold)
  wrap(139,14,13,3.8,6,1,pale)
  wrap(143,10,9,3.6,5,-1,linen)
  ball(-14,6,136,5,5,6,fold)
  ball(-15,9,136,3.8,3.8,4.5,gold)
  ball(-16,11,136,2.6,2.6,3,jewel)
  png(root+file)
}

const mix=(a,b,u)=>a.map((p,j)=>p.map((x,k)=>x+u*(b[j][k]-x)))
function at(name,time){
  const frames=source.clips[name].poses
  const p=min(time*source.fps,frames.length-1)
  return mix(frames[Math.floor(p)],frames[Math.ceil(p)],p%1)
}
function smooth(u){
  u=min(1,max(0,u))
  return u*u*(3-2*u)
}
function lift(u){
  const wind=smooth(u/.65)
  const frame=at('Cyclone',(.65+.35*wind)*source.clips.Cyclone.duration)
  // Cancel the donor's full-body turn. Keep the high guard and the
  // sword's sweep relative to the shoulders. Recover into MM_Jump.
  const a=(-104+90*wind)*PI/180
  const raised=frame.map(([x,y,z])=>[x*cos(a)-y*sin(a),x*sin(a)+y*cos(a),z])
  const jump=at('MM_Jump',.22+.41*u)
  return mix(jump,raised,smooth(.39+u/.18)*smooth((1-u)/.24))
}
function surf(u){
  // Brace the feet in the wave instead of cycling the running stride.
  const lean=at('AS_Kumbaba_RushStride',.16+.48*u)
  const feet=at('AS_Kumbaba_RushStride',.29)
  const crouch=sin(PI*u)
  return lean.map(([x,y,z],i)=>{
    if((i>=8&&i<=11)||(i>=15&&i<=18))return feet[i]
    if(i===0)return [x,y,z]
    return [x,y+6*crouch,z-6*crouch]
  })
}
export function buildWarden(figure,base){
  mkdirSync(root+'sheets',{recursive:true})
  const objects=[],tracks={}
  function bake(key,name,n,wind=0,start=0,end=source.clips[name].duration,rate=1,cycle=false,settle=0,pose=null){
    const partner=key==='partner', duration=(end-start)/rate
    const size=partner?{w:168,h:168,count:80}:{w:124,h:124,count:68}
    const frames=[],sockets=[]
    for(let i=0;i<n;i++){
      const u=i/(cycle?n:n-1),t=u*PI*2
      let row=pose?pose(u):at(name,start+u*(end-start))
      if(settle>0)row=mix(row,at('MM_Idle',0),max(0,1-(1-u)*duration/settle))
      const {bone}=sample({poses:[row],duration},0,1)
      if(partner)frames.push(figure(i,'partner',n,{bone,root,size}))
      else{
        const file='sheets/'+key+'-'+i+'.png'
        warden(file,bone,t,wind,size)
        frames.push(file)
      }
      sockets.push([7,19,20].map(j=>row[j].map((x,k)=>+(0.4368*(x-row[0][k])).toFixed(3))))
    }
    tracks[key]={duration,sockets}
    objects.push({...base,...size,indexed:true,id:'kum-'+key,solid:10,fps:24,loop:n/24,
      paints:[{...base.paints[0],frames,emissive:partner?base.paints[0].emissive:[]}]})
    console.log(key,n)
  }
  bake('idle','MM_Idle',20,0,0,2,1,true,.33)
  bake('walk','Anim_CK2_Walk_F_IP',19,.25,0,undefined,1,true)
  bake('run','Anim_CK2_Run_F_IP',16,.69,0,undefined,1,true)
  bake('decoy','MF_Unarmed_Jog_Fwd',22,.68,0,undefined,1,true)
  for(const [i,s] of source.montages.AM_Kumbaba_Combo.segments.entries()){
    bake(['slash1','recover1','slash2','recover2','slash3'][i],s.clip,[13,9,13,9,25][i],.6,
       s.anim_start_time,s.anim_end_time,s.anim_play_rate*source.kit.combo_play_rate,false,[0,.15,0,.15,.15][i])
  }
  bake('guard','Anim_CK3_Idle_S2_RM',14,.34,0,undefined,1,true)
  bake('eruption','AS_Kumbaba_Eruption',16,.56,0,undefined,1.35,false,.1)
  bake('mirage','AS_Kumbaba_MirageCast',9,.48,0,.3)
  bake('rush','AS_Kumbaba_RushStride',13,1,0,undefined,2,true)
  bake('flurry','AS_Kumbaba_FlurryCast',12,.65,0,.5)
  bake('finish','Anim_CS2_ComboD_RM',17,.78,1.62,2.3,1,false,.14)
  bake('jump','MM_Jump',14,.54)
  bake('air','Anim_CS3_ComboC2_RM_Still',17,1,0,.826,1.4)
  bake('whirl','AS_Kumbaba_RushStride',15,1,0,325/402,1,false,0,surf)
  bake('cyclone','Cyclone',19,.78,0,.66,1,false,0,lift)
  bake('glass','AS_Glass_Kumbaba',30,.7,0,undefined,1,false,.13)
  bake('partner','AS_Glass_Scorch',30,.7)
  writeFileSync(root+'tracks.json',JSON.stringify(tracks)+'\n')
  writeFileSync(root+'objects.json',JSON.stringify({refs:[{"turn":35,"t":1.3},{"turn":200,"t":2.7},{"turn":0,"t":0}],background:[26,31,39],objects},null,1)+'\n')
}
