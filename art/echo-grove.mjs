// The Weeping Grove. Shapes share the wood, stone and metal swatches used
// in Autumn Court. Pivots for hanging pieces stay independent of the roofs.
import {swatch} from './volume.mjs'
import {loft,slab,tile,dice,bark,bronze,basalt,night,ash,lacquer,bell} from './echo-road.mjs'

const {sin,cos,PI,floor,min,max,abs}=Math, tau=PI*2, pair=[-1,1]
const patina=swatch('1d2332 243940 2b5354 44716b 6c9982 bdd4a4')
const moss=swatch('1d2230 283533 394c38 565f33 737837 9c9845 cfbd57')
const lichen=swatch('28253b 3f3b4a 55515c 736a67 999081 c9bca1 e4d3ac')
const brass=swatch('492336 733c27 985625 c67b32 eaa14a ffd673 ffe8a6')
const rice=swatch('664338 9c6541 c98959 ebc582 ffe5aa fff3d8')
const cinnabar=swatch('321527 571f28 802125 a92a24 ce4725 f2692c ff9747')
const ochre=swatch('472430 723626 a7481e cb681d e38e25 f0af32 ffcd52 ffec8b')
const russet=swatch('361b30 621e25 862329 ab3320 cf411e e76120 f4842a ffa638')
const gold=0xffe26b, glow=0xffa02e, light=0xfff9cd, ghost=0x55ffcc

// Uneven boughs and little clusters of bright tips give the tree line
// several silhouettes even when the camera is looking along the stairs.
function crown(v,x,y,z,r,palette,rand){
  const tint=(a,b,c,nx,ny,nz)=>{
    const grain=sin(floor(a*.46)*83+floor(b*.55)*31+floor(c*.39)*66)
    const v=(.79*nz-.44*nx+.29*ny)/Math.max(.00001,Math.hypot(nx,ny,nz))
    const tier=(c-z)/r
    return palette[min(7,max(0,floor(2.6+2.32*v+tier*1.72+grain*.91)))]
  }
  v.ball(x,y,z,r,.82*r,.64*r,tint)
  for(let i=0;i<13;i++){
    const a=tau*i/13+.1, d=.68+.24*rand()
    const q=r*(.21+rand()*.21)
    const p=[x+r*d*cos(a),y+.79*r*d*sin(a),z+r*(rand()*.57-.22)]
    v.ball(...p,q,q*.89,q*.88,tint)
    v.ball(p[0]+cos(a)*q*.92,p[1]+sin(a)*q*.8,p[2]+q*.44,.37*q,.43*q,.46*q,tint)
  }
}
function tree(v,style){
  const dead=style===2, rand=dice(0x72013+style*67)
  const roots=dead?10:7
  loft(v,0,0,0,[[0,18,14],[9,12],[22,9]],bark)
  for(let i=0;i<roots;i++){
    const a=tau*i/roots+.14, r=19+16*rand()
    v.chain([[4*cos(a),4*sin(a),13,7],[15*cos(a),11*sin(a),5,4.1],[r*cos(a),r*sin(a),1.6,1.3]],bark)
    if(i%2)v.ball(11*cos(a),11*sin(a),5,7,5.1,3.8,moss)
  }
  v.chain([[0,0,9,10],[4,2,27,9.5],[-10,1,55,7.8],[-1,-5,74,6],[-5,1,93,3],[8,-1,118,1.3]],bark)
  for(let j=0;j<7;j++){
    const a=j*2.39+style*.91, r=22+rand()*10, h=54+7*j+rand()*8
    const x=r*cos(a), y=.87*r*sin(a)
    const arm=[[j<3?1:-7,0,h-34,5.4],[.59*x,.5*y,h-22,4.4],[.97*x,.7*y,h-19,3],[x,y,h-4,2]]
    v.chain(arm,bark)
    v.chain([arm[1],[.45*x-5,.74*y+4,h-11,2.4],[.54*x-6,.95*y,h-1,1.4]],bark)
    v.rod([x,y,h-6],[x*1.36,y*1.49,h+9],2,1.24,bark)
    if(!dead)crown(v,x,y,h+2,18+rand()*6,style?russet:ochre,rand)
    else if(j%3===1)crown(v,x,y,h,8.5,russet,rand)
  }
  if(!dead)crown(v,1,-1,110,23,style?russet:ochre,rand)
  for(let i=0;i<2;i++)loft(v,2,2,22+4*i,[[0,10.7],[1.8,11],[3.3,10.7]],dead?rice:cinnabar)
  for(const s of pair) v.chain([[5*s,11,25,2.1],[7*s,13,16,2.3],[9*s,12,10,1.9]],cinnabar)
}
function leafClump(v,x,y,z,w,d,seed){
  const rand=dice(seed)
  for(let i=0;i<43;i++){
    const a=rand()*tau, q=rand(), r=1.5+rand()*3.7
    v.ball(x+w*q*cos(a),y+d*q*sin(a),z+r*.6+rand(),r*1.28,r,r*.75,i%8?(i%4?moss:russet):ochre)
  }
}
// Low, water-worn shelves let roots spill into the shallows. They also
// cap the ledges that rise out of the mist higher up the mountain.
function shelf(v){
  const rand=dice(0x4072a)
  loft(v,0,0,0,[[0,48,38],[5,50,40],[14,42,36],[19,31,28]],basalt,2.4)
  for(let i=0;i<11;i++){
    const a=i*tau/11, x=38*cos(a), y=33*sin(a)
    const w=10+rand()*11, h=6+rand()*11
    loft(v,x,y,0,[[0,w,.86*w],[h*.52,w,.81*w],[h,w*.52,w*.45]],i%4?basalt:ash,3)
    if(i%3!==1){
      v.ball(x,y,h,w*.66,w*.53,2.8,moss)
      leafClump(v,x,y,h-1,8,7,i*97)
    }
  }
  loft(v,0,0,0,[[14,38,33],[17,36,32],[19,29,25]],moss)
  for(let i=0;i<37;i++){
    const a=tau*rand()
    v.ball(27*cos(a),25*sin(a),19,2+rand(),1.7,1.3,i%3?russet:ochre)
  }
}
function cliff(v){
  const stone=swatch('131324 1a192e 232337 362d40 574354 665563')
  const tint=(a,b,z,nx,ny,nz)=>z<29?stone[z<12?0:1]:stone
  loft(v,0,0,0,[[0,18,17],[51,36,36],[87,44,40],[105,42,42]],tint,5)
  for(let i=0;i<13;i++){
    const a=i*tau/13, r=36+4*cos(i*7.7)
    const x=r*cos(a), y=r*sin(a)
    const h=12+26*(1+sin(i*1.7))
    v.loft([[h,x*.8,y*.8,1,1],[h+17,x,y,9,10],[91,x,y,14,14],[102,x,y,11,12]],tint,4)
    if(i%3===0)v.chain([[x*1.31,y*1.31,101,2.1],[x*1.37,y*1.37,90,1.6],[x*1.35,y*1.35,76,1]],moss)
  }
  for(let i=0;i<3;i++){
    const r=i===1?44:49
    slab(v,0,0,99+i*4,r,r-2,4.2,i===1?bronze:basalt,6)
  }
}
function sill(v,x,y,z,size){
  tile(v,x,y,z,size,size*.89,9,ash)
  tile(v,x,y,z+8,size-2,size*.83,6,basalt)
  tile(v,x,y,z+14,size-3,size*.81,3.4,bronze)
  tile(v,x,y,z+17,size-6,size*.75,6,lichen)
}
function roofs(v,x,y,z,w,d,h,bands){
  for(let i=0;i<bands;i++){
    const base=z+h*i,a=w-i*7,b=d-i*5
    tile(v,x,y,base,a-4,b-4,4,cinnabar)
    tile(v,x,y,base+4,a,b,3,bronze)
    loft(v,x,y,base+7,[[0,a,b],[4,a-2,b-2],[10,a*.78,b*.76],[h,a*.47,b*.44]],night,8)
    for(const s of pair){
      for(const q of pair){
        const edge=[[x+q*a*.68,y+s*(b-4),base+6,2.9],[x+q*(a-1),y+s*b,base+9,3],[x+q*(a+5),y+s*(b+2),base+15,1.3]]
        v.chain(edge,bronze)
        v.ball(edge[1][0],edge[1][1],base+13,2.1,2.1,3.3,brass)
      }
      const n=floor(a/11)
      for(let j=-n;j<=n;j++){
        const f=j/n
        v.rod([x+f*a*.45,y+s*b*.32,base+6+h],[x+f*a*.95,y+s*b,base+9],1.4,2,basalt)
      }
    }
  }
  const ridge=z+bands*h+4
  tile(v,x,y,ridge,w*.47,d*.25,4,bronze)
  tile(v,x,y,ridge+4,w*.48,d*.2,4,night)
}
function petalSeal(v,x,y,z,k){
  for(let i=0;i<8;i++){
    const a=i*PI/4
    v.rod([x+2*k*cos(a),y,z+2*k*sin(a)],[x+8*k*cos(a),y,z+8*k*sin(a)],1.2*k,2.1*k,brass)
  }
  v.ball(x,y+1,z,3*k,2*k,3*k,gold)
}
function arch(v,small){
  const width=small?47:54, top=small?73:96
  for(const s of pair){
    const x=s*width
    tile(v,x,0,1,14,17,9,ash)
    tile(v,x,0,10,11,13,6,basalt)
    v.rod([x,0,16],[x,0,top+6],8.3,7.1,lacquer,true)
    for(const z of [16,24,top-16,top-5])slab(v,x,0,z,9,10,3.7,bronze)
    tile(v,x,0,top-1,13,12,6,lacquer)
    tile(v,x,0,top+4,18,13,5,brass)
    const b=s*(width+14)
    v.rod([b,0,top+5],[b,0,top-22],1.1,1.1,bronze)
    bell(v,b,0,top-39,.58)
    v.rod([b,1,top-38],[b+s,1,top-51],1.4,2.6,cinnabar)
  }
  tile(v,0,0,top-11,width+9,7,8,lacquer)
  tile(v,0,0,top-1,width+12,9,8,night)
  roofs(v,0,0,top+7,width+19,23,small?15:19,1)
  for(let i=-2;i<=2;i++){
    const k=i*16, z=top-13+i*i
    v.rod([k,10,z],[k+1,11,z-8],1.4,2.4,rice)
  }
  tile(v,0,13,top-17,12,3,29,bronze)
  tile(v,0,16,top-15,10,2,25,night)
  petalSeal(v,0,19,top-2,.98)
}
function guardian(v){
  sill(v,0,0,0,41)
  v.ball(0,-6,39,23,22,18,basalt)
  for(const s of pair){
    v.ball(s*17,-9,36,13,16,14,lichen)
    v.rod([s*13,9,51],[s*14,17,27],7,5.1,lichen)
    v.ball(s*14,20,26,7.7,10,4.2,basalt)
  }
  v.ball(0,-2,56,21,18,20,lichen)
  loft(v,0,-1,50,[[0,23,20],[5,24,21],[10,20,18]],cinnabar)
  v.chain([[-18,9,57,3],[0,20,46,3],[18,9,57,3]],bronze)
  v.ball(0,22,44,4.6,3,5.7,gold)
  v.ball(0,7,76,19,18,17.4,lichen)
  v.ball(0,20,70,12.6,14,11,ash)
  for(const s of pair){
    v.rod([s*5,25,81],[s*17,20,84],3.7,2.1,basalt)
    v.ball(s*11,24,78,2.3,1.7,2.4,glow)
    v.ball(s*5,33,69,2,2,1.6,night)
    const horn=[]
    for(let i=0;i<=24;i++){
      const a=i*.292+.12,r=22-i*.69
      horn.push([s*(17+r*sin(a)),7+i*.51,78+r*cos(a),8.1-i*.25])
    }
    v.chain(horn,bronze)
    for(let j=1;j<=16;j+=4){
      const [x,y,z,r]=horn[j]
      v.ball(x,y,z,.99*r,1.12*r,1.05*r,patina)
    }
  }
  leafClump(v,-17,-9,22,12,10,25)
  leafClump(v,4,-3,92,12,9,77)
}

// The large bell has two patinated panels, raised lips and a crown loop.
function templeBell(v){
  v.ball(0,0,9,7,7,8,brass)
  loft(v,0,0,6,[[0,38],[6,38],[11,33],[27,29],[51,27],[61,22],[69,9]],bronze)
  loft(v,0,0,21,[[0,33],[10,30],[34,28],[39,25]],patina)
  for(const [z,r] of [[6,40],[14,36],[22,34],[49,30],[58,29],[68,21]]){
    loft(v,0,0,z,[[0,r-1],[2.5,r],[5,r-1]],brass)
  }
  for(let i=0;i<8;i++){
    const a=tau*i/8
    for(const z of [30,39,48]){
      v.ball(29*cos(a),29*sin(a),z,2.4,2.4,2.6,brass)
    }
    v.ball(25*cos(a+.28),25*sin(a+.28),60,3.8,3.8,3.8,bronze)
  }
  for(const s of pair)v.rod([s*6,0,71],[s*6,0,85],4,3.6,bronze)
  v.rod([-6,0,85],[6,0,85],3.7,3.7,bronze)
  v.ball(0,30,38,12,2.8,12.8,night)
  petalSeal(v,0,33,38,1.08)
}
function stele(v){
  sill(v,0,0,0,37)
  loft(v,0,0,22,[[0,26,17],[42,24,17],[53,20,16],[59,10,14],[61,3,12]],lichen,6)
  tile(v,0,17,28,15,2,37,ash)
  petalSeal(v,0,20,53,1.03)
  for(const s of pair){
    for(let i=0;i<4;i++)tile(v,s*7,20,29+i*3,3-i%2,1.2,1.5,brass)
  }
  leafClump(v,10,-3,78,10,7,46)
  leafClump(v,-16,11,20,15,10,29)
  v.chain([[-31,-8,6,4.7],[-26,7,24,3],[-25,12,53,2.4],[-14,10,68,1.8]],bark)
}
function railing(v){
  for(const s of pair){
    const x=s*46
    tile(v,x,0,0,6.6,7.3,9,lichen)
    tile(v,x,0,9,5.1,5.1,28,lacquer)
    tile(v,x,0,36,6.1,6.1,4,brass)
    v.ball(x,0,43,3.6,3.6,5.4,bronze)
  }
  for(let i=-3;i<=3;i++)tile(v,i*12,0,8,1.9,1.9,21,bark)
  for(const z of [6,21,27])tile(v,0,0,z,46,3.4,5.5,lacquer)
  tile(v,0,0,32,46,3.9,2,brass)
}
function lantern(v,spirit){
  tile(v,0,0,0,17,17,6,ash)
  tile(v,0,0,6,14,14,5,lichen)
  loft(v,0,0,10,[[0,12],[6,9],[18,6],[24,12]],ash,6)
  tile(v,0,0,32,15,14,4,basalt)
  tile(v,0,0,36,13,13,3,brass)
  tile(v,0,0,39,10,10,18,spirit?ghost:glow)
  tile(v,0,0,43,10.3,10.3,10,spirit?0xb5fff1:0xffe26b)
  for(const s of pair){
    for(const q of pair)tile(v,10*q,10*s,38,1.7,1.7,22,night)
    for(const q of pair)tile(v,5*q,10*s,38,1,1,22,bronze)
  }
  roofs(v,0,0,56,17,16,12,1)
  v.ball(0,0,81,3.2,3.2,5.2,brass)
}
function tower(v){
  sill(v,0,0,0,46)
  tile(v,0,0,22,33,30,12,bark)
  tile(v,0,0,34,41,36,7,bronze)
  for(const s of pair){
    for(const q of pair){
      const x=28*s,y=24*q
      v.rod([x,y,40],[x,y,123],6.1,5.8,lacquer,true)
      for(const z of [43,52,111,118])tile(v,x,y,z,7.3,7.3,4,brass)
      tile(v,x,y,115,10,11,8,lacquer)
    }
    tile(v,34*s,0,97,5,30,9,bronze)
    tile(v,0,29*s,48,33,3,6,lacquer)
    tile(v,0,29*s,103,33,3,6,lacquer)
  }
  bell(v,0,0,51,1.33)
  v.rod([0,0,96],[0,0,128],2.1,2.1,bronze)
  roofs(v,0,0,119,49,44,21,2)
  loft(v,0,0,170,[[0,11],[5,11],[9,6],[24,2],[36,1]],brass)
  for(const z of [182,187,192])v.ball(0,0,z,5.5,5.5,2.2,bronze)
}
function rope(v){
  for(let i=0;i<48;i++){
    const x=i*3-72
    const a=x/72, z=15+a*a*18
    v.rod([x,0,z],[x+3,.3,z+1.5*a],3.1,3.1,i%3?bark:bronze)
    if(i%8===4){
      v.chain([[x,0,z,1.5],[x-3,1,z-5,1.5],[x+1,2,z-6,1.5],[x-3,2,z-12,1.5]],rice)
    }
  }
}
function altar(v){
  tile(v,0,0,0,40,30,8,ash)
  tile(v,0,0,8,38,29,6,basalt)
  tile(v,0,0,13,35,27,6,lacquer)
  for(const s of pair)tile(v,s*29,0,16,5.2,21,21,bronze)
  tile(v,0,0,17,31,20,16,bark)
  for(const i of [-2,-1,0,1,2])tile(v,i*10,20,17,2,1.8,15,brass)
  tile(v,0,0,33,39,26,6,lacquer)
  tile(v,0,0,39,40,27,4,brass)
  loft(v,0,0,43,[[0,12],[3,12],[6,9],[9,18],[15,21]],patina)
  loft(v,0,0,57,[[0,21],[2,22],[4,21]],brass)
  for(const i of [-2,-1,0,1,2]){
    v.rod([i*2,0,60],[i*5,1,74-i%2*4],.92,1.12,cinnabar)
    v.ball(i*5,1,74-i%2*4,1.56,1.56,1.7,glow)
  }
  for(const s of pair){
    tile(v,28*s,7,43,3.5,3.5,15,rice)
    v.ball(28*s,7,61,1.9,2.1,4.8,gold)
  }
}
function offering(v){
  tile(v,0,0,0,15,15,3,bark)
  tile(v,0,0,3,14,14,2,brass)
  tile(v,0,0,5,9,9,17,0xfba546)
  tile(v,0,0,8,9.3,9.3,10,gold)
  for(const a of pair)for(const b of pair)tile(v,a*9,b*9,4,1.4,1.4,19,cinnabar)
  tile(v,0,0,21,10,10,2,rice)
  v.ball(0,0,25,2.6,2.2,5,light)
}
function ribbon(v){
  v.rod([0,0,95],[0,0,87],1.7,1.7,bronze)
  bell(v,0,0,65,.66)
  for(let j=0;j<20;j++){
    const z=62-3*j
    const x=sin(j*.32)*2
    tile(v,x,0,z,6,1.5,3.6,j===1||j===16?brass:cinnabar)
    if(j>=4 && j<13)tile(v,x,1,z,1+(j%3),1.2,1.7,rice)
  }
}
export function grove(clip){
  const make=(key,w,h,n,f)=>clip('grove-'+key,w,h,n,f,1)
  make('ginkgo',148,138,90,v=>tree(v,0))
  make('copper',148,138,90,v=>tree(v,1))
  make('bare',112,110,85,v=>tree(v,2))
  make('gate',164,56,92,v=>arch(v,false))
  make('door',150,56,76,v=>arch(v,true))
  make('ram',96,86,75,guardian)
  make('bell',84,84,61,templeBell)
  make('stele',80,76,62,stele)
  make('rail',110,18,34,railing)
  make('lamp',50,46,60,v=>lantern(v,false))
  make('spirit',50,46,60,v=>lantern(v,true))
  make('tower',116,104,141,tower)
  make('cord',156,14,26,rope)
  make('altar',86,66,55,altar)
  make('float',34,34,23,offering)
  make('vow',28,26,66,ribbon)
  make('bank',84,50,12,v=>{
    for(let i=0;i<3;i++)leafClump(v,(i-1)*21,0,i===1?4:1,14,13,384+i*177)
  })
  make('leaf',20,16,5,v=>{
    for(let j=-2;j<=2;j++){
      const a=.64*j
      v.rod([0,2,2],[7*sin(a),1-7*cos(a),3],1.8,1.2,j%2?russet:ochre)
    }
    v.rod([0,2,2],[0,7,3],.86,.8,bark)
  })
  make('shelf',124,110,19,shelf)
  make('cliff',118,118,76,cliff)
}
