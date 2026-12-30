// Echo Legion. All poses are sampled from articulated, world-space volumes.
// +Y is the actor's forward axis. Node 22+, no packages required.
// 0..7 stride, 8..15 anticipation, 16..23 attack and return, 24..27 idle.
import {mkdirSync,writeFileSync} from 'node:fs'
import {sculpt,swatch} from './volume.mjs'
import {causeway} from './echo-causeway.mjs'
import {oldRoad} from './echo-road.mjs'
import {chapter} from './echo-chapter.mjs'
import {grove} from './echo-grove.mjs'
const out='assets/echo/'
mkdirSync(out+'sheets',{recursive:true})
const {PI,sin,cos,max,min,sqrt,abs,floor}=Math, tau=2*PI
const objects=[]
const stone=swatch('212132 323347 48485e 626176 818395 a6a5a9 c8c7bf')
const ivory=swatch('423346 645263 887575 b79b8a e4c5a5 f6e4bc fff3d4')
const brass=swatch('4c2025 793c26 9e582a ca7f32 eaa347 ffc763 fff1a6')
const sun=swatch('d34819 f97719 ffa62e ffdf6c fffbcd')
const wire=swatch('391a30 662437 963343 c34c45 e96252 ff9270')
const ink=swatch('0b1021 14182b 202035 302e46 403e58 545571')
const moss=swatch('122c36 164139 27614d 437c50 7b9942 abc14b d2e768')
const patina=swatch('102433 1c3542 1c4b50 206766 3e9582 72b39a abdba4')
const silk=swatch('300f2c 601732 9a1f3a be3440 df3e47 fb7256 ffa071')
const amethyst=swatch('1d142e 281e47 3d275b 623679 8c488e b361a3 e899ba')
const coal=0x100e21
const shine=0xfff9cd
const ember=0xffa02e
const hot=0xff6542
const eye=0xffe26b
const glow=[shine,eye,ember,hot,0xfba546,0xff3d55,0xeb83ed,0x55ffcc,...sun.slice(2)]
const signs=[-1,1]
const clamp=x=>max(0,min(1,x))
const ease=x=>clamp(x)**2*(3-2*clamp(x))
function clip(id,w,h,n,draw,frames=28){
  const files=[]
  for(let i=0;i<frames;i++){
    const v=sculpt(w,h,n)
    const t=i%8/8*tau,run=i<8?1:0, prep=i>=8&&i<16,hit=i>=16&&i<24
    const u=hit?(i-16)/7:0
    const wind=prep?ease((i-8)/7):hit?1-ease((u+.09)*3.2):0
    const impact=hit?ease((u+.09)*4.3)*(1-ease((u-.35)/.65)):0
    const breath=sin(t*(i>=24?2:1))
    try {draw(v,{i,t,run,s:sin(t)*run,c:cos(t)*run,wind,impact,breath,hit,u,prep})}
    catch(e){throw Error(id+' / pose '+i+' '+e)}
    const key='sheets/'+id+'-'+i+'.png'
    v.png(out+key);files.push(key)
  }
  objects.push({id:'echo-'+id,w,h,count:n,view:192,pos:[96,143],indexed:true,paletteBank:7,
    shadowSlice:0,lightScale:1,loop:frames/12,fps:12,rate:120,solid:0,parts:[],paints:[{
      blink:[],parts:[],emissive:glow.map(c=>[c>>16,c>>8&255,c&255]),frames:files}]})
}
function lathe(v,x,y,z,profile,m,p=2){
  v.loft(profile.map(([h,r,d=r])=>[z+h,x,y,r,d]),m,p)
}
function gem(v,x,y,z,r,bright=0) {
  v.ball(x,y,z,r*1.35,r*.78,r*1.55,brass)
  v.ball(x,y+r*.48,z,r,r*.49,r*1.15,bright?shine:ember)
  v.ball(x,y+r*.86,z+.2*r,r*.46,r*.22,r*.74,shine)
}
function ring(v,x,y,z,r,thick,m,steps=16) {
  v.chain(Array.from({length:steps+1},(_,i)=>[x+r*cos(tau*i/steps),y+r*sin(tau*i/steps),z,thick]),m)
}
function tuft(v,x,y,z,q=1){
  for(let i=0;i<7;i++){
    let a=i*2.39,b=sqrt(i)*2.1*q
    v.ball(x+cos(a)*b,y+sin(a)*b,z+(7-i)*.44*q,3.8*q,3.2*q,(3.9-i*.24)*q,moss)
  }
  for(const s of signs)v.chain([[x,y,z+1,1.3*q],[x+s*3*q,y+s*3*q,z+6*q,1.9*q],[x+s*6*q,y+s*2*q,z+9*q,.2*q]],moss)
}
function foot(v,x,y,z,r,m){
  lathe(v,x,y,z,[[0,r,r*1.21],[2.5,r,r*1.18],[r+.5,r*.73,r*.79]],m,3)
  lathe(v,x,y,z,[[1,r+.25,r*1.25],[2,r+.25,r*1.24]],brass,3)
}
function limb(v,a,b,r,m){
  v.rod(a,b,r,r*.78,m);v.ball(...b,r*.94,r*.94,r*.94,brass);v.ball(...b,r*.76,r*.76,r*.76,ink)
}
// Lowered square brow, spiral fluted horns and alternating pairs of hooves.
clip('ram',74,96,44,(v,{s,c,wind:w,impact:h,breath})=>{
  const z=25+abs(s)*3-4*w-2*h+breath*.7, y=15-w*3+h*4, head=z+4-8*w-5*h
  v.ball(0,-4,z,15.7,22,14.2,ink)
  for(const side of signs){
    for(const front of signs){
      const k=side*front,x=side*(11+2*w)
      const hoof=[x,front*14+k*s*6+front*w*3,max(0,c*k)*6]
      const knee=[x*1.1,front*15-k*s*3,z-7]
      v.rod([x*.74,front*12,z],knee,7.8,5.6,stone)
      v.rod(knee,[x,hoof[1],hoof[2]+5],4,4,ink)
      foot(v,...hoof,5.6,stone)
      v.ball(x*1.24,knee[1]+1,knee[2],4,5,4.7,brass)
    }
    for(let i=0;i<4;i++){
      const a=i/3*1.4
      v.ball(side*14*cos(a),-5,z+14*sin(a),5,16-i*.6,5.9,stone)
    }
    v.rod([side*8,6,z+3],[side*16,13,head+9],4,2,ink)
  }
  for(let i=0;i<5;i++)tuft(v,cos(i*1.35)*6,-18+i*5,z+16+i%2,.87)
  v.ball(0,y,head,12,11,11,stone)
  lathe(v,0,y+6,head-8,[[0,6,6],[9,9,8],[17,10,7],[20,5,6]],stone,4)
  v.ball(0,y+12,head-3,6,5,4,ink)
  for(const k of signs){
    v.ball(k*7.7,y+11,head+3,4,3.1,3.1,ink)
    v.ball(k*7.8,y+13,head+3,2.7,1.9,1.8,w>.55?shine:ember)
    v.ball(k*3,y+15,head-3,1.5,2,1.4,coal)
    let horn=[]
    for(let j=0;j<=31;j++){
      const a=.27+j/31*5.36,r=13-j*.225
      horn.push([k*(13+j*.42),y+cos(a)*r-4,head+sin(a)*r+1,5.7-j*.156])
    }
    v.chain(horn,brass)
    for(let j=2;j<25;j+=4){
      const [x,b,d,r]=horn[j]
      v.ball(x,b,d,r+.4,r+.45,r+.45,j%8===2?brass[1]:brass[5])
    }
    v.rod([2*k,y+13,head+5],[10*k,y+9,head+10],2.7,2.1,brass)
  }
  gem(v,0,y+13,head+8,2.85,w>.7)
})
// The beak really splits during the final frames of the wind-up.
clip('ibis',68,114,58,(v,{s,c,wind:w,impact:h,breath})=>{
  let z=31+abs(s)*2-4*w+2*h
  for(const k of signs){
    let y=k*9*s,f=max(0,c*k)*8
    v.chain([[k*5,-3,z,3.2],[k*6,y*.35-7,17+f*.43,1.8],[k*7,y,f+2,1.3]],brass)
    v.ball(k*6,y*.35-7,17+f*.43,2.65,2.65,2.65,ink)
    for(let n=-1;n<=1;n++)v.rod([k*7,y,f+1.6],[k*7+n*4,y+6-abs(n),f+1.2],1.3,.75,brass)
  }
  v.ball(0,-4,z,9,13,9,patina)
  v.chain([[0,2,z,7],[0,9,z+8,5.4],[0,2-w*4,z+18,4.4],[0,5-7*w+7*h,z+26+2*breath,3.6]],ivory)
  let a=7-8*w+8*h,b=z+28+breath-4*h
  for(const k of signs){
    for(let j=0;j<5;j++){
      let x=k*(7+j*.98+12*w)
      v.rod([7*k,2,z+5-j],[x,-12-j*3,z+2-j*2+w*10-j*.7],4.7-j*.45,1.25,j%2?stone:ivory)
      v.rod([x,-12-j*3,z+2-j*2+w*10-j*.7],[x+2*k,-17-j*3,z-j*2.7+w*10],1.7,.45,brass)
    }
    v.ball(k*7.5,2,z+6,4.3,5.5,4.2,brass)
  }
  gem(v,0,10,z+1,4,w>.5)
  v.ball(0,a,b,6.8,10,6.8,ivory)
  for(let i=-1;i<=1;i++){
    v.chain([[i*2,a,b+4,3],[i*5,a-11,b+6+4*w,2.9],[i*9,a-23,b+7+i*2+9*w,.5]],silk)
  }
  for(const k of signs){
    v.ball(k*5,a+4,b+1,2.6,3.7,2.6,ink)
    v.ball(k*6.8,a+4,b+1,1.4,2,1.35,eye)
    const tip=[k*(2+w*10),a+35,b-4]
    v.rod([k*2,a+7,b],tip,2.9,.75,brass)
    v.rod([k*3.4,a+11,b+1],tip,1.2,.7,w>.65?shine:ember)
    v.rod([k*3,a+7,b],[k*6,a+2,b+4],2,1.8,brass)
  }
})
// Six jointed legs, two spindles and two red-hot steel stitching needles.
clip('spider',94,90,42,(v,{t,run,wind:w,impact:h,breath})=>{
  const z=15+2*abs(sin(t))*run+breath-3*h+5*w
  for(const k of signs){
    for(let j=-1;j<=1;j++){
      const a=t+PI*(j+1)+k*PI/2
      const x=(j===0?36:31)*k, y=j*20+sin(a)*6*run
      const b=[x*.72,y*.82,z+5+(j===1?10*w:0)]
      limb(v,[k*8,j*6,z],b,3.8,ink)
      v.ball(...b,4,4,4,brass)
      v.rod(b,[x,y,max(1,1+cos(a)*7*run)],3.3,.75,stone)
    }
  }
  v.ball(0,-4,z,13,15,10,ink)
  v.ball(0,9,z,10.6,10,8,brass)
  v.ball(0,14,z-1,9,6.2,6,ink)
  for(const k of signs){
    v.ball(k*4.6,19,z,2.45,2,2.45,ember)
    v.ball(k*7.7,17,z+2,1.4,1.55,1.55,eye)
    const x=8.3*k
    lathe(v,x,-6,z+5,[[0,7.6],[18,7]],wire)
    for(const lift of [5,23])lathe(v,x,-6,z+lift,[[0,8.5],[1.8,8.5],[3.3,6.7]],brass)
    for(let j=0;j<4;j++)ring(v,x,-6,z+10+j*3,7.35,.8,j%2?silk[5]:silk[1])
    v.rod([x,-6,z+22],[x,-6,z+28],3,2.5,brass)
    const palm=[k*(16+14*w),22+9*h,z+9+7*w-9*h]
    limb(v,[k*5,10,z],palm,3.1,brass)
    const needle=[k*(19+13*w),33+5*h,max(1,2+w*14)]
    v.rod(palm,needle,2.4,.75,ivory)
    v.ball(...palm,3.4,3.4,3.4,brass)
    v.rod([k*(19+13*w),32+5*h,6+w*14],[0,32+5*h,4+w*14],1,1,w>.4?hot:wire[5])
  }
})

// Bronze bell head on a long haft. Rotate the bell axis around the handle.
clip('maul',152,152,92,(v,{s,c,wind:w,impact:h,breath})=>{
  const z=24+3*abs(s)+breath+6*w-7*h
  for(const k of signs){
    const y=8*k*s+4*k*(w+h),f=max(0,c*k)*6
    v.rod([k*9,0,z],[k*13,y,6+f],7.2,5.5,ink)
    foot(v,13*k,y,f,7.8,stone)
  }
  lathe(v,0,0,z-6,[[0,13,9],[7,15,12],[23,21,13],[27,16,10]],stone,3)
  lathe(v,0,0,z-4,[[0,15,11],[4,15,11]],brass,3)
  gem(v,0,13,z+11,4.7,w>.5)
  v.ball(0,5+h*8,z+28,11,10,11,ink)
  lathe(v,0,5+8*h,z+28,[[0,12],[4,11],[10,9],[13,5]],stone,4)
  v.rod([-4,15+h*8,z+26],[4,15+h*8,z+26],1.6,1.6,eye)
  tuft(v,-3,1+8*h,z+39)
  const palm=[17,4+12*h,z+18+16*w+1*h]
  for(const k of signs){
    const a=[k*19,0,z+17],b=k>0?palm:[-23+30*(w+h),8+9*(w+h),z-5+29*w+14*h]
    limb(v,a,b,8.5,ink)
    v.ball(...a,10.5,11,11,stone)
    v.ball(...b,9,10,9,stone)
    tuft(v,k*19,-3,z+24,.96)
    v.ball(k*21,9,z+19,4,3.8,4,brass)
  }
  const theta=.71+.67*w-1.09*h,phi=-.45+.50*w+2.03*h
  const ax=[cos(phi)*cos(theta),sin(phi)*cos(theta),sin(theta)]
  const up=[-cos(phi)*sin(theta),-sin(phi)*sin(theta),cos(theta)]
  const place=(d,b=0)=>palm.map((n,j)=>n+ax[j]*d+up[j]*b)
  v.rod(place(-24),place(39),2.6,3,ink)
  for(const d of [-22,-17,-9,10,15,23,26,30])v.rod(place(d),place(d+2),3.6,3.6,brass,true)
  const head=(a,b,r1,r2,m)=>v.rod(place(38,a),place(38,b),r1,r2,m,true)
  head(-14,12,14,9,brass);head(-12,-7,14,12,patina);head(-14,-11,15,15,brass)
  head(-16,-14,12,12,ink);head(-16.5,-15,8.5,8,ember)
  head(2,7,12,11,patina);head(7,11,12,11,brass);head(11,14,8,6,stone)
  v.ball(...place(38,-16),4,4,4,w>.25?shine:brass)
})
// Four wings fan around the thorax. Concentric eyes close at target lock.
clip('moth',118,92,58,(v,{i,t,wind:w,impact:h,breath})=>{
  const z=31+4*sin(t)+8*w-12*h
  const flap=i<8?sin(t):i>=24?sin(t*2)*.55:sin(t)*.12+w*.62-h*.54
  v.rod([0,-15,z-5],[0,9,z],2.6,5.3,ink)
  v.ball(0,6,z,6,8,7,brass)
  for(const k of signs){
    v.ball(k*3,11,z+1,2.4,2.5,2.6,ember)
    v.chain([[k*2,8,z+4,1.1],[k*6,12,z+11,1],[k*12,14,z+14,.9]],ivory)
    for(const j of [0,1]){
      const angle=(j?.13:.49)+flap*(j?.53:.63)
      const wing=(u,q,b=0)=>[k*(3+u*cos(angle)-b*sin(angle)),q+(j?-10:5)+u*(j?-.47:.38),z+u*sin(angle)+q*.32+b*cos(angle)]
      for(let f=0;f<=22;f++){
        let u=f*(j?1.56:2.06),dx=f/22,size=sin(PI*dx)*13+4*(1-dx)
        size*=1-.09*cos(f*1.35)
        const up=wing(u,size),lo=wing(u,-size)
        v.rod(up,lo,2.36,2.25,amethyst)
        v.rod(wing(u,size,1),wing(u,-size+2,1.4),1.25,1.26,f>18?wire:amethyst[2])
        for(const q of [-1,1])v.ball(...wing(u,q*size,1.5),1.85,1.7,1.65,f%3?amethyst[5]:ivory[4])
      }
      for(const q of [-.9,-.6,.6,.93])v.rod(wing(2,0,2.1),wing(j?27:34,q*11,2.3),1.1,.8,amethyst[4])
      for(let a=0;a<5;a++){
        let r=[10.2,9,7.4,6.1,3.3][a]*(j?.67:1)
        if(a>1)r*=1-w*.88
        if(r<.85)continue
        const base=j?19:26
        v.rod(wing(base-r*.48,-r*.25,2.85+a*.39),wing(base+r*.48,r*.25,2.85+a*.39),r*.75,r*.75,[amethyst[4],ink,wire[5],eye,amethyst[0]][a],false)
      }
    }
    v.chain([[k*15,-20,z+6,3.4],[k*20,-28,z+2,2.4],[k*(16+3*breath),-34,z-7,1.6],[k*(21+6*breath),-41,z-10,.6]],silk)
  }
})
// The lantern swings on a hook, rising before the three sparks leave.
clip('keeper',90,76,62,(v,{i,s,c,wind:w,impact:h,breath})=>{
  const z=9+2*abs(s)+breath
  for(const k of signs)foot(v,-6+6*k,s*6*k,1+max(0,c*k)*4,4,ink)
  lathe(v,-6,0,z-5,[[0,15,11],[2,16,12],[7,14,11],[26,9,9],[30,11,9]],patina)
  lathe(v,-6,0,z-4,[[0,16,12],[2,16,12]],silk)
  for(let j=0;j<7;j++){
    const a=j*tau/7+.3
    v.rod([-6+cos(a)*8,7*sin(a),z+23],[-6+cos(a)*14,11*sin(a),z-3+cos(j)*2],3.7,2.8,j%3?patina:ink)
  }
  const head=z+31+3*w-5*h
  v.chain([[-6,0,head-6,12],[-6,0,head+3,11],[-8,-5,head+10,8],[-14,-11,head+13,5],[-16,-16,head+10,1]],patina)
  v.ball(-6,8,head,9,6.2,9,coal)
  for(const k of signs)v.ball(-6+4*k,13,head,1.4,1.1,1.9,ember)
  v.rod([-2,3,z+20],[12,7,z+20+6*w],4.6,3.2,patina)
  v.ball(12,7,z+19+6*w,4.4,4.4,4.4,brass)
  const y=7+6*s+9*h,l=z+12+w*12-h*4
  v.chain([[12,7,2,1.3],[12,7,54+9*w,2],[16,8,61+10*w,2],[26,8,60+10*w,1.7],[29,7,55+9*w,1.3],[25,7,52+9*w,1.1]],brass)
  v.rod([26,7,55+9*w],[26,y,l+14],1,1,brass)
  lathe(v,26,y,l, [[-7,8],[-4,11],[8,11],[12,7]],sun)
  for(const d of [-10,10])lathe(v,26,y,l+d,[[0,8],[2,12.5],[4,10],[6,6]],brass,3)
  for(let j=0;j<6;j++){
    const a=j*tau/6
    v.rod([26+10*cos(a),y+10*sin(a),l-6],[26+11*cos(a),y+11*sin(a),l+12],1.36,1.2,brass)
  }
  v.rod([26,y,l-10],[26,y,l-15],1.5,2.4,silk)
  tuft(v,-16,3,z+22,.75)
})

// Lithe masked cymbalist. His sleeves and sash trail the clapping wrists.
clip('dancer',160,138,84,(v,{t,s,c,run,wind:w,impact:h,breath})=>{
  const z=37+4*abs(s)+breath*1.6-5*w-8*h
  for(const k of signs){
    const y=15*s*k+5*k+10*h,up=max(0,c*k)*11+max(0,k)*7*w
    const a=[k*7,0,z], b=[k*(12+6*w),12+6*s*k,z*.56+up*.7],d=[k*(13+w*10),y,up+4]
    limb(v,a,b,5.9,ink)
    v.rod(b,d,4.6,2.4,patina)
    v.rod([d[0],y,up+5],[d[0]+k*5,y+7,up+1.6],3.7,1.3,brass)
    v.ball(...b,4.5,4.6,4.6,brass)
    const end=[k*(40+w*14-34*h),5+34*h,z+19+w*17+h*6+k*4*breath]
    const mid=[k*(21+9*w+3*h),-4+19*h,z+11+w*16-7*h]
    limb(v,[10*k,0,z+18],mid,4.2,silk)
    v.rod(mid,end,4.3,2.5,ivory)
    v.ball(...end,4,4,4,brass)
    // Tilt both faces forward, close them together on the off beat.
    const delta=1.13-h*1.07
    const q=d=>[end[0]+k*cos(delta)*d,end[1]+sin(delta)*d,end[2]-d*.12]
    for(const [da,db,r1,r2,m] of [[0,4,4,7,ink],[3,6,6,20,brass],[6,7,20.5,20.5,brass[5]],[7,8,18,18,brass],[8,9,13,11,patina],[9,12,8,5,brass],[12,14,4,2,eye]]){
      v.rod(q(da),q(db),r1,r2,m,true)
    }
    const a1=k*(14+5*breath)
    v.chain([[k*5,-3,z,3],[a1,-13,z-2,4.1],[k*27,-20,z+6+5*breath,4],[k*35,-26,z-4,2.3],[k*39,-29,z-10+4*breath,.6]],silk)
    v.rod([k*5,0,z],[k*11,0,z-12],5,2,silk)
  }
  lathe(v,0,0,z-3,[[0,10,7],[10,7,5],[21,12,7],[25,7,6]],ink,2.5)
  lathe(v,0,0,z,[[0,10,8],[4,10,8]],brass)
  v.rod([-9,3,z+22],[7,7,z+5],3,2,silk)
  gem(v,0,7,z+17,3.8,h>.3)
  v.ball(0,0,z+34,8.5,7.4,10,ink)
  lathe(v,0,5,z+24,[[0,1,1],[9,8,6],[14,9,6],[18,6,4]],brass,2.6)
  for(const k of signs){
    v.rod([k*2,11,z+34],[k*7,10,z+36],1.3,1.7,coal)
    v.ball(k*4,11.5,z+35,1.6,1,1.1,shine)
    v.rod([k*6,7,z+38],[k*12,4,z+47],2.7,.3,brass)
  }
  v.chain([[0,0,z+40,4],[2,-4,z+52,4.5],[0,-16,z+55,4],[-7,-23,z+48,3.4],[-11+6*s,-22,z+43,.6]],silk)
})
// Knell is three independent stacks. Chains follow the hands at runtime.
clip('bell',106,106,82,(v,{t,wind:w,impact:h,breath})=>{
  const z=22+breath*2+9*w-12*h
  lathe(v,0,0,z,[[0,36],[6,34],[15,31],[37,25],[50,24],[55,18],[59,10]],patina)
  lathe(v,0,0,z-2,[[0,36],[4,38],[7,35]],brass)
  for(const [r,d] of [[34,8],[25,36],[25,43],[23,52],[14,57]])ring(v,0,0,z+d,r,2.4,brass,28)
  for(let i=0;i<8;i++){
    const a=i/8*tau,k=sin(a),j=cos(a)
    const p=(r,d,b)=>[r*k,r*j,z+d,b]
    v.chain([p(35,5,1.4),p(29,22,1.6),p(25,41,1.9),p(23,51,2.3)],brass)
    for(let s of signs)v.chain([p(29,18,1.5),[28*k+s*6*j,28*j-s*6*k,z+25,1.5],p(27,30,1.1)],brass)
    v.ball(...p(29,24).slice(0,3),2.6,2.5,3.7,w>.5?shine:ember)
    lathe(v,k*20,j*20,z+48,[[0,5],[12,6],[18+i%3*3,2]],stone,3)
    v.ball(22*k,22*j,z+60,3.4,3.4,3.4,brass)
    if(i%3===0)tuft(v,23*k,23*j,z+48,.98)
  }
  v.chain([[8,31,z+9,1.3],[3,31,z+17,1.2],[5,29,z+22,1.5],[1,28,z+31,.9]],hot)
  for(const k of signs){
    v.ball(k*27,1,z+46,6,9,9,brass)
    v.ball(k*30,2,z+46,5,7,7,ink)
  }
  v.rod([0,5,z+1],[breath*10,12,9],3.2,3,brass)
  v.ball(breath*10,12,9,7,7,8,ember)
  gem(v,breath*10,16,10,4,w>.5)
  lathe(v,0,0,z+57,[[0,10],[4,9],[12,5],[16,2]],brass,3)
})
clip('palm',62,64,32,(v,{wind:w,impact:h,breath})=>{
  const z=12+w*3-h*4
  v.ball(0,0,z+1,14,12,8,stone)
  lathe(v,0,-8,z,[[0,11],[6,11],[10,9],[15,7]],brass)
  ring(v,0,-8,z+13,7.8,1.6,patina)
  for(let i=0;i<4;i++){
    const k=i-1.5
    let a=[k*6.6,5,z],b=[k*(7.4+1.5*w),12,z+3.2*w+breath+1],d=[k*(8+3*w),19+6*w-2*abs(k),5+w*6]
    v.rod(a,b,3.45,3.15,stone);v.ball(...b,3.6,3.6,3.6,brass)
    v.rod(b,d,3.35,2.65,stone)
  }
  v.rod([-10,1,z],[-18,9,z-2],4.7,4.1,stone)
  v.rod([-18,9,z-2],[-16,16,5],4,3.4,stone)
  v.ball(0,2,z+8,6,6,2.4,brass)
  v.ball(0,2,z+10,4.1,4.1,1.7,ember)
})
clip('needle',16,16,21,v=>{
  lathe(v,0,0,0,[[0,.7],[16,2],[20,3],[23,1]],ivory)
  ring(v,0,0,18,3.3,1.5,silk)
  v.ball(0,0,24,2.6,2.6,3.6,hot)
},1)
clip('link',20,30,9,v=>{
  v.chain(Array.from({length:17},(_,i)=>[cos(i*PI/8)*5.5,sin(i*PI/8)*9,5,2.25]),brass)
},1)
clip('heart',34,34,25,(v,{t})=>{
  const z=14+2*sin(t)
  v.ball(0,0,z,9,9,9,0x55ffcc)
  v.ball(-1,4,z+4,5,4,4,shine)
  v.chain(Array.from({length:25},(_,i)=>[13*cos(i*PI/12),13*sin(i*PI/12),z+sin(i*PI/12+t)*6,1.3]),brass)
},8)
causeway(clip)
oldRoad(clip)
chapter(clip)
grove(clip)
const pack={refs:[{turn:35,t:1.3},{turn:200,t:2.7},{turn:0,t:0}],background:[26,31,39],objects}
writeFileSync(out+'objects.json',JSON.stringify(pack,null,1)+'\n')
console.log(objects.length+' Echo volumes, '+objects.reduce((n,x)=>n+x.paints[0].frames.length,0)+' poses')
