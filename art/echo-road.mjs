// Original stacked scenery for the first half of the Old Road. +Y faces
// the camera. Moving parts have their own pivots and draw order in Susuki.
import {swatch} from './volume.mjs'
const {cos,sin,PI,floor,abs,max,min}=Math, tau=2*PI
const pair=[-1,1]
const dice=seed=>()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296)
const clay=swatch('463033 5b3931 84442c b85d31 db8946 fcb653 fff0a3')
const bark=swatch('1b1524 351e28 4c2b26 654030 945034 be7947 e1a362')
const straw=swatch('463028 76441d ad6627 d79435 ecb952 f2d97b fff0a4')
const canvas=swatch('623c36 946053 bb8c65 e3bb86 fce4ac fff2ce')
const teal=swatch('0f2736 14394a 235565 327f78 5bb699 c9e7b6')
const basalt=swatch('121327 1d203b 2f304c 3e415e 5e607b 7d7e98 a9aabc')
const ash=swatch('1d1828 302837 413548 67505a 866468 aa857b d9a494')
const night=swatch('0a1120 121c32 1d2645 293355 424770 666496')
const bronze=swatch('472128 71332a 9f5028 c67c32 eaa14a ffd673 fff2ad')
const silver=swatch('242232 3d404f 56556a 74768b 98a0a9 d4d8c6 fff6cf')
const violet=swatch('261539 431d6c 64359a 774bb9 ad78ec dd94ff f7d4ff')
const blue=swatch('152144 19346b 2b5794 3b80af 4aafda 69dcec b2fcfc')
const lacquer=swatch('341427 58152a 86202e b43628 d64825 f57637')
const gold=0xffe26b, white=0xfff9cd, hot=0xff6542, mint=0x55ffcc, lilac=0xeb83ed
function loft(v,x,y,z,levels,m,power=2){
  v.loft(levels.map(([u,r,d=r])=>[u+z,x,y,r,d]),m,power)
}
function slab(v,x,y,z,w,d,h,m,power=7){
  const b=min(1.7,h*.29,w*.38,d*.38)
  loft(v,x,y,z,[[0,w-b,d-b],[b,w,d],[h-b,w,d],[h,w-b,d-b]],m,power)
}
function tile(v,x,y,z,w,d,h,m){slab(v,x,y,z,w,d,h,m,12)}
function bell(v,x,y,z,s){
  const lathe=(layers,m)=>loft(v,x,y,z,layers.map(([h,r])=>[h*s,r*s]),m)
  v.ball(x,y,z+4*s,2.7*s,2.7*s,3.8*s,brassCore)
  lathe([[5,15],[8,15],[12,12],[23,11],[29,8],[32,3]],bronze)
  for(const [h,r]of [[4,15.5],[10,13],[25,11]]){
    lathe([[h,r-.8],[h+1,r],[h+2.6,r-.7]],h===10?brassCore:bronze)
  }
  v.chain([[x-3*s,y,z+30*s,1.9*s],[x-3*s,y,z+36*s,1.9*s],[x+3*s,y,z+36*s,1.9*s],[x+3*s,y,z+30*s,1.9*s]],bronze)
  v.ball(x,y+11*s,z+18*s,3.3*s,1.4*s,4.8*s,brassCore)
  v.ball(x,y+12*s,z+19*s,1.7*s,1.3*s,2.4*s,gold)
}
const brassCore=swatch('763119 b15319 ce8030 f8b040 ffd979 fff0ac')
function tree(v,red,seed){
  const roll=dice(seed)
  const leaves=red?[
    swatch('2b1425 511824 801e26 b83023 d94422 ee6c2a ffaf3e'),
    swatch('321725 56172d 8b202c ba302c dc4328 f4662c fda036'),
    swatch('341526 691e29 992421 ba3f1b e46122 f58a2a ffc24d'),
  ]:[
    swatch('182933 294533 43612e 638133 92a538 b5c84f e5e785'),
    swatch('172936 284233 3e6036 527f39 79a043 acc94f cddc78'),
    swatch('162d39 254335 3c6337 618b3d 8cb149 b9cf58 e6ec82')
  ]
  v.chain([[0,0,9,9],[-6,0,34,8],[2,-3,58,5],[0,-4,88,2]],bark)
  loft(v,0,0,0,[[0,18,14],[6,11,10],[23,8]],bark)
  for(let i=0;i<7;i++){
    const a=tau*i/7
    v.rod([cos(a)*6,sin(a)*6,11],[cos(a)*25,sin(a)*25,2.2],5,1.7,bark)
  }
  // Overlapping leaf pads use a speckled light ramp along each crown.
  const crown=(x,y,z,r,i)=>{
    const tint=leaves[i%3]
    const paint=(x,y,z,nx,ny,nz)=>{
      const grain=sin(floor(x/2)*61+floor(y/2)*17+floor(z/2)*57)
      return tint[min(6,max(0,floor(1.47+nz*3.1-nx*1.12+ny*.6+grain*.69+(z-73)*.024)))]
    }
    v.ball(x,y,z,r,r*.87,r*.77,paint)
    for(let j=0;j<7;j++){
      const a=tau*j/7,rr=r*(.26+roll()*.24)
      v.ball(x+r*.70*cos(a),y+r*.6*sin(a),z+(roll()-.23)*r*.83,rr,rr,rr*.8,paint)
    }
  }
  for(let i=0;i<7;i++){
    const a=tau*i/7+.13*roll(),r=23+roll()*9
    const x=cos(a)*r,y=sin(a)*r,z=56+roll()*18
    v.chain([[-4,0,28,5],[x*.65,y*.69,40,4],[x,y,z,1.5]],bark)
    crown(x,y,z,17+roll()*5,i)
  }
  for(let i=0;i<4;i++)crown(cos(1.57*i)*15,sin(1.57*i)*14,84+roll()*8,19+roll()*5,i)
  crown(-3,1,100,21,2)
}
export {loft,slab,tile,dice,bark,bronze,basalt,night,silver,canvas,ash,lacquer,bell}
export function oldRoad(clip){
  const still=(id,w,h,n,f)=>clip(id,w,h,n,f,1)
  still('ash-tree',128,124,91,v=>tree(v,false,74))
  still('maple',128,124,91,v=>tree(v,true,208))
  // Three lintels for the common moving portcullis. Keep the opening
  // clear to the same radius so a raised grille always reveals the path.
  still('farm-gate',188,80,103,v=>{
    for(const s of pair){
      const x=s*55
      tile(v,x,0,1,24,24,10,ash)
      tile(v,x,0,11,21,21,6,clay)
      tile(v,x,0,17,17,17,71,canvas)
      for(const i of pair){
        tile(v,x+13*i,16,15,3.8,4,73,bark)
        v.rod([x+11*i,18,23],[x-11*i,18,63],2.7,2.7,bark)
      }
      for(const z of [18,64,76])tile(v,x,0,z,19,21,5,bark)
      v.rod([x,1,67],[s*22,1,106],8,5,bark)
      v.rod([x,19,67],[s*22,19,106],3.7,3.7,clay)
      tile(v,x,22,44,6,3,14,bronze)
      tile(v,x,26,47,3,1,8,gold)
    }
    for(let i=0;i<5;i++){
      const z=80+i*6
      tile(v,0,0,z,82-i*5,26,6,i%2?teal:night)
      tile(v,0,24,z,82-i*5,3,2,i===0?bronze:teal)
    }
    tile(v,0,0,110,51,23,6,clay)
    for(let i=0;i<4;i++){
      const z=116+i*6
      tile(v,0,0,z,56-i*13,23-i*4,7,i%2?teal:night)
    }
    for(const s of pair)v.rod([s*57,23,117],[0,16,141],3,3,bronze)
    v.ball(0,26,113,16,4,16,bark)
    for(let j=0;j<4;j++){
      const a=j*PI*.5+.42
      v.rod([cos(a)*4,30,113+sin(a)*4],[cos(a)*13,30,113+sin(a)*13],3.5,2.3,straw)
    }
    v.ball(0,31,113,3,2,3,mint)
  })
  still('vault-gate',184,84,105,v=>{
    for(const s of pair){
      const x=s*54
      for(const [z,r,h,m] of [[0,25,9,basalt],[9,21,5,blue],[14,17,63,basalt],[77,21,6,bronze],[83,22,6,night]]){
        slab(v,x,0,z,r,r,h,m,3)
      }
      for(const j of pair)tile(v,x+j*11,15,14,2,2,59,night)
      tile(v,x,16,18,7,3,51,night)
      for(let j=0;j<3;j++){
        const z=28+j*15
        v.rod([x-4,20,z+4],[x,20,z],1,1,lilac)
        v.rod([x,20,z],[x+4,20,z+4],1,1,mint)
      }
      v.loft([[82,x,0,6,6],[97,x,0,12,12],[135,x+s*10,0,.7,.7]],violet,1.3)
      v.rod([x,10,97],[x+s*10,1,131],1.3,.8,lilac)
    }
    for(let j=0;j<15;j++){
      const a=(j+.5)*PI/15,point=(r,y)=>[cos(a)*r,y,79+sin(a)*r]
      for(let y=-13;y<=13;y+=6)v.rod(point(36,y),point(53,y),4.1,5.5,j%2?basalt:night,true)
      v.rod(point(36,16),point(40,16),3.7,4.2,blue)
      v.ball(...point(47,17),2.1,2.4,2.3,j%2?lilac:mint)
    }
    loft(v,0,18,103,[[0,1],[23,13],[47,.4]],bronze,1.3)
    loft(v,0,23,109,[[0,1],[17,9],[35,.5]],violet,1.3)
    v.ball(0,31,126,2.3,1.4,4,mint)
  })
  still('iron-gate',186,88,102,v=>{
    for(const s of pair){
      const x=s*56
      for(const [z,r,h,m] of [[0,24,8,basalt],[8,22,6,ash],[14,19,63,ash],[77,22,6,bronze],[83,24,10,basalt]]){
        tile(v,x,0,z,r,r,h,m)
      }
      for(let j=0;j<4;j++)tile(v,x,0,23+j*14,19.5,20,2,basalt)
      for(const j of pair)tile(v,x+j*15,19,13,3,3,64,basalt)
      tile(v,x,20,25,8,3,41,night)
      for(const j of [-1,0,1])tile(v,x+4*j,23,34,1,1,j===0?25:17,hot)
      for(const j of [-1,1])tile(v,x+j*14,13,92,7,9,19,ash)
      v.rod([s*44,18,73],[s*14,18,112],7,6,basalt)
      v.rod([s*44,22,73],[s*14,22,112],3.7,2.8,bronze)
    }
    tile(v,0,0,95,50,21,19,ash)
    tile(v,0,0,111,51,24,7,basalt)
    for(const j of [-1,0,1]){
      tile(v,j*36,12,118,11,12,14,ash)
      tile(v,j*36,12,131,12,13,5,basalt)
    }
    for(const s of pair)v.chain([[s*5,25,122,5],[s*19,25,128,4],[s*26,25,146,1]],bronze)
    v.ball(0,24,115,13,7,14,night)
    v.ball(0,31,114,5,2,7,hot)
  })
  still('watchtower',106,102,90,v=>{
    for(let j=0;j<6;j++)slab(v,0,0,j*14,33,33,13.8,j%2?ash:basalt,3)
    slab(v,0,0,0,40,40,9,basalt)
    slab(v,0,0,8,36,36,7,ash)
    slab(v,0,0,78,37,37,6,bronze)
    slab(v,0,0,84,42,42,10,basalt)
    slab(v,0,0,94,35,35,2,night)
    for(let j=0;j<8;j++){
      const a=j*PI/4,x=cos(a),y=sin(a)
      v.rod([x*33,y*33,32],[x*33,y*33,66],6,6,night)
      v.rod([x*39,y*39,37],[x*39,y*39,62],1.6,1.6,hot)
      tile(v,x*34,y*34,92,10,10,18,ash)
      slab(v,x*34,y*34,109,11,11,5,basalt)
    }
  })
  still('mill',104,108,100,v=>{
    loft(v,0,0,0,[[0,40],[6,41],[11,37],[17,36],[23,31]],ash,4)
    loft(v,0,0,18,[[0,33],[64,23],[74,24]],canvas,5)
    for(const z of [20,48,81])slab(v,0,0,z,37-z*.143,37-z*.143,4,bark,5)
    for(let i=0;i<8;i++){
      const x=cos(tau*i/8),y=sin(tau*i/8)
      v.rod([35*x,35*y,18],[25*x,25*y,86],2.65,2.14,bark)
    }
    for(const s of pair){
      v.rod([s*22,29,53],[s*3,26,80],2.25,2,bark)
      tile(v,14*s,31,34,3,1.8,8,teal)
      tile(v,14*s,33,36,1.55,1,3.4,gold)
    }
    slab(v,0,32,5,11,4,29,bark)
    slab(v,0,36,5,7.8,2,25,teal)
    v.ball(4,38,19,1.8,1.8,1.8,gold)
    for(let i=0;i<3;i++)tile(v,0,46-i*4,2+i*3,11,5,4,ash)
    for(let i=0;i<6;i++)loft(v,0,0,86+i*7,[[0,39-i*6],[3,40-i*6],[11,29-i*5]],i%2?teal:night,3.6)
    v.rod([0,0,124],[0,0,146],2.1,1.6,bronze)
    v.ball(0,0,132,4,4,4,bronze)
    v.rod([-1,0,141],[-23,0,138],5,1,clay,true)
    v.rod([0,15,85],[0,43,85],6,5,bark)
  })
  // A quarter revolution is seamless, including the cloth seams.
  clip('sails',148,18,99,(v,{i})=>{
    for(let k=0;k<4;k++){
      const a=tau*(k+i/16)/4, p=(d,u,y)=>[cos(a)*d-sin(a)*u,y,74+sin(a)*d+cos(a)*u]
      v.rod(p(1,0,1),p(69,0,1),3.7,2.4,bark)
      for(let j=0;j<13;j++){
        v.rod(p(20,j+2,0),p(66,j+2,0),1.2,1.35,j>=11?teal:canvas,true)
      }
      for(let r=20;r<=66;r+=11.5)v.rod(p(r,-2,1.5),p(r,15,1.5),1.3,1.3,r===66?bronze:bark)
    }
    v.ball(0,0,74,8,7.5,8,bronze)
    v.ball(0,6,74,4,2.1,4,teal)
  },16)
  still('hay',90,76,45,v=>{
    for(const [x,y,z]of [[-17,1,17],[16,-6,18],[0,0,45]]){
      v.rod([x,y-23,z],[x,y+23,z],16,16,straw,true)
      for(const o of [-13,12])v.rod([x,y+o,z],[x,y+o+4,z],17,17,bark,true)
      for(let i=0;i<26;i++){
        const a=i*.485,d=2+i*.43
        v.rod([x+cos(a)*d,y+23,z+sin(a)*d],[x+cos(a+.49)*(d+.43),y+23,z+sin(a+.49)*(d+.43)],1.08,1.06,bronze)
      }
    }
  })
  still('wheat',78,70,25,v=>{
    const roll=dice(244)
    for(let i=0;i<86;i++){
      const x=roll()*59-29,y=roll()*54-26,h=9+roll()*18
      v.rod([x,y,1],[x+5,y,h],1,1,straw)
      v.rod([x+4,y,h-4],[x+7,y,h+6],2.1,1.3,i%3?straw:canvas)
    }
  })
  still('fence',108,30,29,v=>{
    for(const i of [-1,0,1]){
      tile(v,i*44,0,0,4.5,4.5,34,bark)
      slab(v,i*44,0,31,5,5,4,bronze)
      v.ball(i*44,0,36,3.7,3.7,4.1,clay)
    }
    for(const z of [9,23])tile(v,0,-6,z,52,2.1,6,bark)
  })

  still('shard',98,92,91,v=>{
    const roll=dice(379)
    for(let i=0;i<11;i++){
      const a=i*tau/11,d=16+roll()*12
      v.ball(cos(a)*d,sin(a)*d,12,11+roll()*6,9+roll()*6,9+roll()*3,basalt)
    }
    for(let i=0;i<8;i++){
      const a=i*tau/7,r=i===7?0:19,x=cos(a)*r,y=sin(a)*r
      const d=r*.76,px=cos(a)*d,py=sin(a)*d
      const h=i===7?119:37+roll()*48,w=i===7?16:6+roll()*6
      const gems=i===7||i%3?violet:blue
      v.loft([[4,x,y,w*.55,w*.55],[h*.65,x+px*.56,y+py*.56,w,w],
        [h*.79,x+px*.75,y+py*.75,w*.9,w*.9],[h,x+px,y+py,.12,.12]],(x,y,z,nx,ny,nz)=>{
          const illum=ny*.23-nx*.49+nz*.47+z/h*.53+((x-z*.12>0)?0:-.08)
          return gems[min(6,max(0,1+floor(illum*5)))]
        },1.12)
      v.rod([x+px*.7,y+py*.7+w*.87,h*.74],[x+px,y+py,h],.9,.8,i%3?lilac:mint)
    }
  })
  still('portal',150,48,68,v=>{
    for(const s of pair){
      const x=59*s
      slab(v,x,0,0,14,16,6,basalt)
      slab(v,x,0,6,11,13,7,bronze)
      for(let j=0;j<5;j++){
        const point=(a,y)=>[s*(58*cos(a)+2),y,12+76*sin(a)]
        const a=j*.245
        v.rod(point(a,0),point(a+.234,0),10-j*.45,9.3-j*.5,night,true)
        v.rod(point(a,9),point(a+.234,9),2.3,1.8,violet,true)
        v.ball(...point(a+.14,11),1.6,1.6,1.85,j%2?mint:lilac)
        v.rod(point(a,0),point(a+.035,0),10.6-j*.45,10.6-j*.45,bronze,true)
      }
      v.rod([s*59,0,43],[s*46,0,73],1.2,1.1,lilac)
    }
    v.loft([[73,0,0,1,1],[84,0,0,9,6],[99,0,0,.4,.4]],violet,1.2)
    v.ball(0,6,85,2,1.4,4,mint)
  })
  still('vault-wall',88,82,82,v=>{
    loft(v,0,0,0,[[0,38],[10,36],[16,34],[100,23],[116,7]],night,4)
    for(let i=0;i<7;i++){
      const a=tau*i/7,b=cos(a),d=sin(a)
      v.rod([b*23,d*23,14],[b*25,d*25,48+(i*11)%49],11,8,basalt,true)
    }
    for(let i=0;i<5;i++){
      const x=i*9-18
      v.loft([[8,x,32,5,5],[19+x*.3,x,32,6,4],[32+x*.59,x-3,29,1,1]],i%2?blue:violet,1.1)
    }
  })
  still('warden',112,90,90,v=>{
    for(const [z,r,h,m] of [[0,42,7,night],[7,38,7,ash],[14,34,8,basalt],[22,32,25,ash],[47,34,9,bronze],[56,36,6,basalt]])
      slab(v,0,0,z,r,r*.91,h,m)
    for(const s of pair){
      slab(v,23*s,30,18,4,4,29,basalt)
      slab(v,23*s,33,22,1.5,2,20,bronze)
      v.rod([s*14,0,61],[s*37,0,81],15,9,basalt)
    }
    // A watchman carved into the masonry with a split bronze visor.
    loft(v,0,0,56,[[0,20,18],[15,26,25],[44,23,23],[58,8,8]],basalt,5)
    slab(v,0,21,68,17,5,27,night)
    for(const s of pair){
      v.rod([2*s,27,84],[17*s,27,87],2.2,2.4,hot)
      v.rod([2*s,28,90],[21*s,24,94],3,4,bronze)
      v.rod([23*s,18,87],[21*s,22,65],5,3,ash,true)
      v.chain([[s*19,1,92,7],[s*38,4,100,6],[s*47,4,122,1]],bronze)
      for(const x of [6,12])v.rod([s*x,26,66],[s*x,26,79],1.7,1.7,ash)
    }
    v.rod([0,28,70],[0,20,108],2.5,4,bronze)
    v.rod([0,19,104],[0,-19,114],5,6,bronze)
    v.loft([[108,0,-1,6,19],[121,0,-7,4,24],[129,0,-13,2,27]],lacquer,4)
    v.ball(0,31,34,7,4,9,night)
    v.ball(0,35,34,2,2,5,hot)
  })
  still('crenel',120,46,37,v=>{
    tile(v,0,0,0,58,18,28,ash)
    tile(v,0,0,23,59,20,8,basalt)
    for(const i of [-1,0,1]){
      tile(v,39*i,0,28,14,15,19,ash)
      tile(v,39*i,0,43,15,17,7,basalt)
      tile(v,39*i,19,9,5,2,8,night)
      v.ball(i*39,20,15,1.8,1.5,3.7,hot)
    }
  })
  still('spike',24,24,29,v=>{
    loft(v,0,0,0,[[0,11],[4,10],[6,9],[7,9]],bronze,4)
    loft(v,0,0,6,[[0,8],[6,8],[35,.1]],silver,1.1)
    v.rod([0,7,12],[0,0,40],1.1,.55,white)
  })
  still('forge',100,96,55,v=>{
    loft(v,0,0,0,[[0,41],[7,42],[13,32],[50,29],[59,39],[65,40]],basalt,4)
    for(const z of [8,25,58])slab(v,0,0,z,z===25?35:42,z===25?35:42,5,ash)
    for(let j=0;j<8;j++){
      const a=tau*j/8
      v.rod([36*cos(a),36*sin(a),15],[33*cos(a),33*sin(a),55],5,4,bronze)
      v.rod([34*cos(a),34*sin(a),32],[33*cos(a),33*sin(a),49],2,2,hot)
    }
    loft(v,0,0,62,[[0,38],[6,34],[7,31]],bronze)
    v.ball(0,0,65,29,29,5,hot)
    v.ball(0,0,68,24,24,6,gold)
  })
  still('chime',40,42,33,v=>bell(v,0,0,0,1.17))
  still('shrine',106,102,83,v=>{
    slab(v,0,0,1,43,39,9,ash)
    slab(v,0,0,9,38,33,9,night)
    slab(v,0,0,18,32,30,42,lacquer)
    for(const s of pair){
      for(const u of pair)v.rod([s*30,u*27,18],[s*30,u*27,62],4.7,4.7,bronze)
      tile(v,18*s,29,22,3,3,36,night)
    }
    tile(v,0,30,24,15,3,29,bark)
    for(const i of [-1,0,1])tile(v,i*8,33,27,2,2,23,i===0?gold:clay)
    for(let j=0;j<2;j++){
      const z=58+j*28,b=46-j*12
      slab(v,0,0,z,b-4,b-4,5,bronze)
      loft(v,0,0,z+4,[[0,b],[4,b+1],[9,b-11],[24,b-23]],night,7)
      for(const s of pair){
        for(let i=-1;i<=1;i++)v.rod([i*(b-20),s*(b-21),z+26],[i*(b-3),s*(b-4),z+10],1.75,2.1,basalt)
        for(const u of pair){
          v.rod([s*(b-11),u*(b-11),z+7],[s*(b+2),u*(b+2),z+13],3.1,1.6,bronze)
        }
      }
    }
    v.rod([0,0,108],[0,0,123],4,1,bronze)
    v.ball(0,0,117,4,4,4,gold)
  })
  still('belfry',190,68,97,v=>{
    for(const s of pair){
      slab(v,60*s,0,0,19,22,11,ash)
      slab(v,60*s,0,11,14,18,10,night)
      v.rod([s*60,0,16],[s*53,0,122],10,8,lacquer,true)
      for(const h of [25,31,93,103])slab(v,(61-.055*h)*s,0,h,11,11,4,bronze)
      bell(v,s*28,-3,58,.92)
      v.rod([s*28,-3,88],[s*28,-3,106],1.6,1.6,bronze)
      v.rod([s*83,2,106],[s*83,2,91],1.9,1.8,bronze)
      v.ball(83*s,2,85,5.1,5,8,clay)
      v.ball(83*s,6,85,2,2,6,gold)
    }
    tile(v,0,0,98,79,9,9,lacquer)
    tile(v,0,0,114,86,16,7,bronze)
    tile(v,0,0,119,87,20,8,night)
    for(const s of pair){
      v.rod([s*67,0,122],[s*91,0,132],6,2.5,night)
      v.rod([s*64,18,119],[s*90,14,130],2.1,1.9,bronze)
    }
    tile(v,0,19,94,12,6,28,bronze)
    tile(v,0,25,97,9,3,22,night)
    v.ball(0,28,108,5,2,8,gold)
  })
  still('petal',10,10,5,v=>{
    v.rod([-3,1,3],[2,-1,2],1.9,.75,clay)
    v.ball(0,0,3,2,2,1.4,lacquer)
  })
}
