// The Final Ascent. Independent layered pieces allow the wheels, bells,
// shuttles, chains and drifting lights to move on the actual room clock.
import {swatch} from './volume.mjs'
import {loft,slab,tile,dice,bark,bronze,basalt,night,silver,canvas} from './echo-road.mjs'
const {cos,sin,PI,floor,max,min,abs}=Math, tau=2*PI
const pair=[-1,1]
const plum=swatch('1c132d 312048 44295f 653977 925699 c672b4 f3ace7')
const flower=swatch('481637 9e2460 cf4281 f4669b ff97c3 ffe3ef')
const patina=swatch('102138 143746 1a5363 208087 43b6a4 84deb2 e2ffb5')
const leaf=swatch('0f2730 133847 1b5649 2c7761 51a36f 9ac573 c2efa5')
const thread=swatch('112940 154565 206d89 37a0bc 76ceda bffffa edfff4')
const wine=swatch('271931 461f3a 701f34 982635 c3323c e45238 ff9a56')
const wheat=swatch('462938 684036 91532b c78647 f2ae58 ffda78 fff3b4')
const cold=swatch('13203c 263964 3b5f99 539bdf 83c4fc 97f5ff f8fbff')
const moon=swatch('171930 262742 454260 6e6988 9898aa d9cbc5 fff0cd')
const ember=swatch('421328 9e1d26 d7451f ff8e22 ffdf6c fffbcd')
const steel=swatch('171324 232132 383342 514851 6a5a58 968574 b1aca7')
const iron=swatch('170f22 281a2a 3d2630 59312f 81402b b36441 c98958')
const obsidian=swatch('080d21 101731 171d40 252d57 393a6b 60558b 9486ad')
const star=swatch('282453 423a7f 6253ae 8977da bbadff e1ceff ffffff')
const gold=0xffe26b, white=0xfff9cd, hot=0xff6542, mint=0x55ffcc, lilac=0xeb83ed
function loop(v,x,y,z,w,h,d,m,tilt=0){
  const n=28
  v.chain(Array.from({length:n+1},(_,i)=>{
    const a=tau*i/n
    return [x+cos(a)*w,y+sin(a)*tilt,z+sin(a)*h,d]
  }),m)
}
function drop(v,x,y,z,r,mat,core){
  loft(v,x,y,z,[[0,.5],[r*.75,r*.79],[r*1.14,r*.89],[r*2.35,.8]],mat,2.7)
  v.rod([x,y+r*.73,z+r*.67],[x,y+r*.43,z+r*1.67],r*.27,r*.12,core)
}
function petal(v,x,y,z,s,m,heart){
  for(let i=0;i<8;i++){
    const a=tau*i/8,r=14*s
    v.rod([x+cos(a)*r*.47,y+sin(a)*r*.47,z+3*s],[x+cos(a)*r,y+sin(a)*r,z+(i%2?7:10)*s],5.3*s,1.3*s,m)
  }
  v.ball(x,y,z+6*s,5*s,5*s,4*s,heart)
}
function willow(v){
  const rng=dice(4152)
  loft(v,0,0,0,[[0,18,14],[8,11],[21,9]],bark)
  v.chain([[0,0,11,11],[7,-5,26,9],[-6,-8,51,7],[1,1,77,5],[-3,1,98,2]],bark)
  for(let k=0;k<8;k++){
    const a=tau*k/8
    v.rod([cos(a)*6,sin(a)*6,13],[cos(a)*27,sin(a)*24,3],6,1.6,bark)
    const r=26+rng()*9, x=cos(a)*r,y=sin(a)*r,z=68+28*rng()
    v.chain([[0,-5,42,6],[x*.65,y*.7,z-7,4.6],[x,y,z,2.5]],bark)
    const pigment=k%3?plum:patina
    for(let i=0;i<5;i++){
      const t=a+sin(25*i)*1.1,dx=x+cos(t)*(4+i*3),dy=y+sin(t)*(4+i*3)
      v.ball(dx,dy,z+5*sin(i*3),12,11,12+i,pigment)
    }
    for(let j=0;j<20;j++){
      const a2=a+(rng()-.5)*2.1,h=12+rng()*44
      const x0=x+15*cos(a2),y0=y+15*sin(a2)
      const sway=sin(j*3.1)*4
      v.chain([[x0,y0,z+4,3.8],[x0+sway,y0+1,z-h*.51,2.6],[x0+sway*.5,y0+4,z-h,.75]],pigment)
      for(let f=0;f<6;f++){
        const s=rng(),k=1-s*.48
        v.ball(x0+sin(j*2.3)+sway*sin(s*2.3),y0+s*5,z-h*s,3*k,3*k,7*k, j%5?pigment:plum)
      }
      if(j%5===1)v.ball(x0+sway*.5,y0+4,z-h,1.6,1.6,2.1,lilac)
    }
  }
  for(let i=0;i<12;i++){
    const a=tau*i/12
    v.ball(cos(a)*14,sin(a)*16,102+6*cos(a*3),19,16,14,i%3===0?patina:plum)
  }
}
function lamp(v,x,y,z,s){
  for(const [h,r]of [[0,7],[4,10],[25,10],[29,7]])loft(v,x,y,z+h*s,[[0,r*s],[3*s,r*s]],bronze)
  loft(v,x,y,z+6*s,[[0,8*s],[5*s,11*s],[14*s,11*s],[20*s,8*s]],flower)
  for(let i=0;i<6;i++){
    const a=tau*i/6
    v.rod([x+10*s*cos(a),y+10*s*sin(a),z+8*s],[x+10*s*cos(a),y+10*s*sin(a),z+24*s],s,s,bronze)
  }
  v.ball(x,y+11*s,z+16*s,2.2*s,1.1*s,4*s,white)
}
function marsh(put){
  put('willow',132,130,86,willow)
  put('lily',62,58,18,v=>{
    for(const s of pair)v.ball(s*8,0,2,17,18,1.8,leaf)
    petal(v,0,2,3,1.38,flower,white)
  })
  put('rushes',72,68,34,v=>{
    const f=dice(6)
    for(let i=0;i<39;i++){
      const a=tau*f(), x=cos(a)*f()*23,y=sin(a)*f()*20,h=13+29*f()
      v.rod([x*.68,y*.68,2],[x+cos(a)*5,y+sin(a)*4,h],2,.65,i%3?leaf:patina)
      if(i%4===0)v.ball(x+cos(a)*5,y+sin(a)*4,h,2,2,6,plum)
    }
  })
  put('skiff',148,70,53,v=>{
    for(let j=-5;j<=5;j++){
      const x=j*11,z=2+j*j*.76,d=26-j*j*.72
      slab(v,x,0,z,6.1,d,5,bark)
      for(const s of pair){
        const y=s*d
        slab(v,x,y,z,6.1,2.5,12,bark)
        slab(v,x,y,z+12,6.3,2.6,3,wheat)
      }
    }
    for(const x of [-35,0,35])tile(v,x,0,15,4,19,3,bronze)
    for(const y of pair)v.rod([-25,16*y,19],[-21,16*y,65],2,2,bark)
    tile(v,-21,0,64,3,22,4,wheat)
    lamp(v,-19,0,28,1.07)
    petal(v,16,0,12,1,flower,white)
  })
  put('shoji',82,82,74,v=>{
    for(const [z,r,h,m]of [[0,36,7,basalt],[7,31,5,patina],[12,24,7,night],[19,16,20,plum],[38,23,6,bronze]]){
      slab(v,0,0,z,r,r,h,m)
    }
    for(const x of pair)for(const y of pair)tile(v,16*x,16*y,43,3,3,34,night)
    lamp(v,0,0,42,1.08)
    for(let i=0;i<4;i++)slab(v,0,0,75+5*i,32-i*6,32-i*6,6,i===0?bronze:patina)
    drop(v,0,0,94,6,bronze,mint)
  })
  put('reed-gate',190,88,99,v=>{
    for(const s of pair){
      const x=54*s
      slab(v,x,0,0,23,22,11,basalt)
      loft(v,x,0,11,[[0,18],[6,13],[72,12],[86,18]],plum)
      for(const z of [16,25,66,79])slab(v,x,0,z,16,18,4,bronze)
      for(const y of pair)v.rod([s*29,13*y,89],[x,13*y,54],4,6,bark)
      v.rod([s*74,0,84],[s*74,0,58],1.3,1.3,bronze)
      lamp(v,74*s,0,28,.98)
    }
    for(let i=0;i<7;i++){
      const x=83-i*8,z=79+i*5,d=26-i
      tile(v,0,0,z,x,d,7,i%3===0?plum:patina)
      for(const s of pair)v.rod([s*x*.59,d,z+1],[s*(x+6),d,z+14],3,1.5,i?patina:bronze)
    }
    tile(v,0,0,115,48,18,5,bronze)
    loop(v,0,26,106,18,18,3.2,bronze)
    drop(v,0,28,90,13,plum,lilac)
    for(let j=-3;j<=3;j++)v.rod([j*11,2,117],[j*11,1,132-abs(j)*4],4,1.7,j?plum:bronze)
  })
}

function spool(v,x,y,z,s,m){
  const ring=(layers,mat)=>loft(v,x,y,z,layers.map(([h,r])=>[h*s,r*s]),mat)
  ring([[0,27],[4,29],[9,27],[12,17],[53,17],[55,28],[62,29],[64,17]],bark)
  for(const k of [3,56]) ring([[k,29],[k+1,30],[k+5,30],[k+6,28]],bronze)
  for(let i=0;i<11;i++){
    const r=22+sin(i*2.7),h=10+i*4
    ring([[h,r-.5],[h+1,r+1],[h+4,r]],m)
  }
  for(const a of [-1,1])v.rod([x+11*a*s,y+19*s,z+13*s],[x-8*a*s,y+23*s,z+54*s],1.2*s,1.2*s,m[4])
  ring([[64,12],[68,9],[70,8],[73,6]],bronze)
}
function loom(put){
  put('spindle',82,82,82,v=>{
    slab(v,0,0,0,35,34,8,night)
    slab(v,0,0,8,32,31,5,bronze)
    spool(v,0,0,13,1.03,thread)
    drop(v,0,0,87,12,bronze,mint)
  })
  put('bobbin',104,94,49,v=>{
    spool(v,-10,-10,0,.92,wine)
    spool(v,18,14,0,.76,canvas)
    spool(v,-23,25,0,.53,thread)
  })
  // The rods are rotated about z on the room clock, one complete turn
  // per three seconds. Light silk ribbons lead out from their hubs.
  put('reel',112,112,23,v=>{
    for(let i=0;i<8;i++){
      const a=i*PI/4,x=45*cos(a),y=45*sin(a)
      v.rod([0,0,10],[x,y,10],4,2.4,bronze)
      v.rod([x,y,10],[45*cos(a+PI/4),45*sin(a+PI/4),10],3.7,3.7,bark)
      v.rod([x,y,5],[x,y,22],3.1,3.1,wheat)
      v.ball(x,y,23,2,2,1.8,mint)
    }
    loft(v,0,0,1,[[0,15],[3,15],[9,9],[19,10],[23,7]],bronze)
    v.ball(0,0,24,7,7,4,thread)
  })
  put('beam-loom',134,58,77,v=>{
    for(const s of pair){
      const x=54*s
      tile(v,x,0,0,9,20,11,bronze)
      tile(v,x,0,11,6,9,83,bark)
      drop(v,x,0,88,9,bronze,mint)
    }
    for(const z of [18,77,86])tile(v,0,0,z,62,7,6,z===86?bronze:bark)
    for(let i=-16;i<=16;i++){
      const x=i*3,h=28+abs(i%9)*3
      v.rod([x,1,22],[x,-1,83],1.1,1.1,canvas)
      for(let j=0;j<4;j++)tile(v,x,1,h+j*6,1.6,2,6,j===1?wheat:j===3?thread:patina)
    }
    tile(v,0,5,27,51,3,5,bronze)
  })
  put('warp',158,58,84,v=>{
    for(const s of pair){
      const x=58*s
      slab(v,x,0,1,16,19,9,basalt)
      slab(v,x,0,10,14,17,6,wheat)
      v.chain([[x,0,15,12],[x+s*7,0,52,10],[x,0,82,9],[x-s*12,0,101,7]],night)
      v.chain([[x,10,19,4],[x+s*7,10,51,3],[x,10,80,3],[x-s*13,10,97,2]],bronze)
      loop(v,x,12,66,9,14,2,wheat)
      drop(v,x,13,54,9,thread,mint)
      for(let j=0;j<3;j++){
        const q=43*s-s*j*6
        v.rod([x,0,79-j*4],[q,0,109-j*4],2.2,2.2,wheat)
        v.rod([q,0,109-j*4],[s*20,0,111-6*j],2.2,1,mint)
      }
    }
  })
  put('silk-gate',190,88,100,v=>{
    for(const s of pair){
      const x=56*s
      slab(v,x,0,0,25,24,10,night)
      spool(v,x,0,10,.79,thread)
      tile(v,x,0,64,15,18,26,bark)
      for(let i=0;i<5;i++){
        const y=12+i*2
        v.chain([[s*(38+i*4),y,75+i,2],[s*30,y,104+i*3,2],[0,y,114+i*5,2]],i%2?bronze:thread)
      }
    }
    tile(v,0,0,76,86,19,9,bronze)
    tile(v,0,0,85,81,18,11,bark)
    for(let i=-7;i<=7;i++){
      const x=i*11,z=91+4*(7-abs(i))
      drop(v,x,-3,z,9,bronze,i%2?thread[3]:mint)
    }
    loop(v,0,24,101,28,26,4,night)
    loop(v,0,27,101,24,22,2.1,bronze)
    for(const s of pair)v.chain([[0,29,79,2.1],[17*s,29,103,2.1],[0,29,123,2.1]],thread)
    drop(v,0,29,87,11,thread,mint)
  })
}
function spire(v,x,y,z,s,mat){
  for(const [h,w,r,m]of [[0,14,10,basalt],[10,12,29,mat],[39,14,6,bronze],[45,11,6,night]]){
    slab(v,x,y,z+h*s,w*s,w*s,r*s,m)
  }
  loft(v,x,y,z+51*s,[[0,14*s],[5*s,12*s],[31*s,4*s],[42*s,.1]],mat,5)
  v.ball(x,y,z+89*s,2.4*s,2.4*s,2.4*s,bronze)
}
function windowPane(v,x,y,z,w,h,m){
  for(const side of pair) v.chain([[x+w*side,y,z,2],[x+w*side,y,z+h*.66,2],[x,y,z+h,2]],bronze)
  loft(v,x,y,z,[[0,w-1,2],[h*.64,w-1,2],[h-2,1,2]],m,9)
  tile(v,x,y+2,z,1.3,1,h*.92,night)
  for(const f of [.33,.68])tile(v,x,y+2,z+f*h,w-1,1.3,1.8,night)
}
function cloister(put){
  put('vigil',88,88,93,v=>{
    for(const [z,r,h,m]of [[0,37,8,basalt],[8,34,8,silver],[16,29,5,bronze],[21,26,49,moon],[70,31,6,silver],[76,28,6,bronze]]){
      slab(v,0,0,z,r,r,h,m)
    }
    for(const s of pair){
      tile(v,s*23,22,16,3,6,54,basalt)
      tile(v,23*s,25,64,5,6,6,wheat)
    }
    windowPane(v,0,26,27,13,39,cold)
    loft(v,0,0,82,[[0,14],[4,24],[9,26],[12,25]],basalt)
    loft(v,0,0,94,[[0,26],[4,27]],wheat)
    for(let i=0;i<9;i++){
      const a=i*tau/9
      drop(v,14*cos(a),14*sin(a),96,8+(i%3)*2,cold,mint)
    }
    drop(v,0,0,95,16,cold,white)
  })
  put('crypt',96,80,54,v=>{
    for(const [z,r,h,m]of [[0,40,9,basalt],[9,36,6,silver],[15,32,31,moon],[46,38,7,silver],[53,31,5,wheat]]){
      tile(v,0,0,z,r,r*.79,h,m)
    }
    for(const x of [-21,0,21])windowPane(v,x,25,19,8,25,wine)
    for(const s of pair)for(const y of pair){
      const x=30*s
      v.rod([x,21*y,52],[x,21*y,65],3,3,canvas)
      v.ball(x,21*y,68,1.7,1.7,3,gold)
    }
    slab(v,0,0,58,24,18,4,basalt)
    petal(v,0,0,63,1.2,flower,gold)
  })
  put('apse',114,62,96,v=>{
    tile(v,0,0,0,53,21,11,basalt)
    tile(v,0,0,11,47,10,87,moon)
    for(const x of [-25,0,25])windowPane(v,x,11,23,10,55+(x===0?12:0),x===0?cold:wine)
    tile(v,0,0,98,47,14,7,bronze)
    for(const s of pair)spire(v,42*s,1,0,1,basalt)
    for(let i=0;i<7;i++)tile(v,0,0,105+4*i,44-i*6,16-i,5,i%2?night:wine)
    drop(v,0,14,110,12,wheat,gold)
  })
  put('cloister-gate',190,76,108,v=>{
    for(const s of pair){
      const x=56*s
      tile(v,x,0,0,23,22,10,basalt)
      tile(v,x,0,10,20,19,6,bronze)
      tile(v,x,0,16,17,16,68,moon)
      windowPane(v,x,16,22,12,58,cold)
      spire(v,75*s,-4,1,1.27,basalt)
      v.chain([[s*39,0,64,9],[s*31,0,83,9],[0,0,108,12]],basalt)
      v.chain([[s*42,17,72,3.3],[s*28,17,96,3.3],[0,17,112,3.3]],wheat)
    }
    for(let j=0;j<7;j++)tile(v,0,-1,86+j*8,65-j*8,17,9,j%2?wine:night)
    loop(v,0,17,113,24,24,4,bronze)
    v.ball(0,17,113,22,4,22,night)
    for(let i=0;i<10;i++){
      const a=tau*i/10
      v.rod([5*cos(a),23,113+5*sin(a)],[18*cos(a),23,113+18*sin(a)],4,2,i%2?cold:wine)
    }
    v.ball(0,24,113,5,3,5,gold)
    drop(v,0,0,137,9,bronze,white)
  })
}

function foundry(put){
  put('cog',118,118,20,v=>{
    for(let i=0;i<16;i++){
      const a=i*tau/16, b=a+tau/16
      const pt=(a,r)=>[cos(a)*r,sin(a)*r,11]
      v.rod(pt(a,40),pt(b,40),7,7,iron)
      v.rod(pt(a,42),pt(a,51),6,6,steel)
      v.rod(pt(a,39),pt(b,39),4.6,4.6,wheat)
      if(i%2===0)v.rod(pt(a,0),pt(a,39),6,4,iron)
      v.ball(40*cos(a),40*sin(a),17,2,2,1.8,silver)
    }
    loft(v,0,0,0,[[0,18],[6,20],[17,20],[21,16]],steel)
    loft(v,0,0,21,[[0,12],[2,13],[5,11]],bronze)
    v.ball(0,0,25,6,6,3,ember)
  })
  put('kiln',106,102,92,v=>{
    for(const [z,r,d,h,m]of [[0,47,44,10,iron],[10,44,42,6,steel],[16,39,39,39,iron],[55,42,40,9,steel],[64,39,36,6,bronze]]){
      tile(v,0,0,z,r,d,h,m)
    }
    for(const s of pair){
      tile(v,s*29,37,12,6,5,50,steel)
      tile(v,s*29,41,26,2,1,14,bronze)
    }
    tile(v,0,39,22,22,3,30,night)
    for(let i=-2;i<=2;i++)tile(v,8*i,42,26,2,1.6,21,ember)
    loft(v,0,0,70,[[0,33],[14,26],[18,26],[49,21]],steel,5)
    for(let i=-2;i<=2;i++)tile(v,8*i,21,88,2,4,29,wheat)
    slab(v,0,0,113,28,28,7,iron)
    slab(v,0,0,120,31,31,6,steel)
    slab(v,0,0,125,24,24,2.7,ember)
    v.ball(0,0,127,17,17,4,hot)
  })
  put('anvil',90,86,52,v=>{
    for(const [z,r,d,h,m]of [[0,40,36,9,steel],[9,36,32,8,iron],[17,31,30,19,bark],[36,36,31,7,bronze]]){
      tile(v,0,0,z,r,d,h,m)
    }
    loft(v,0,0,43,[[0,28,21],[4,20,16],[13,13,11],[21,29,18],[31,29,18]],steel,7)
    v.rod([-26,0,64],[-43,0,71],9,1,steel)
    tile(v,3,0,73,28,18,2,silver)
    tile(v,4,16,67,13,3,5,ember)
  })
  put('palisade',116,42,33,v=>{
    for(let j=-3;j<=3;j++){
      const x=j*15
      tile(v,x,0,0,7,7,31+j%2*4,iron)
      v.rod([x,0,27],[x,0,j%2?40:48],6.8,.5,steel)
      v.ball(x,13,19,2,2,2,bronze)
    }
    for(const z of [5,17])tile(v,0,9,z,55,4,5,steel)
  })
  put('press-gate',190,90,106,v=>{
    for(const s of pair){
      const x=s*56
      tile(v,x,0,0,27,26,12,iron)
      tile(v,x,0,12,24,22,10,steel)
      tile(v,x,0,22,20,18,62,iron)
      tile(v,x,16,22,16,5,49,night)
      for(let j=-1;j<=1;j++)tile(v,x+8*j,21,26,2,2,39,ember)
      for(const z of [25,61,73])tile(v,x,0,z,24,23,6,steel)
      for(const h of [90,117,129])slab(v,s*64,0,h,18,18,6,iron)
      slab(v,s*64,0,86,14,14,49,steel)
      drop(v,s*64,0,131,10,ember,hot)
    }
    tile(v,0,0,75,89,25,12,steel)
    tile(v,0,0,86,85,23,13,iron)
    for(let i=-5;i<=5;i++){
      tile(v,i*15,18,89,4,6,8,bronze)
      v.ball(i*15,26,81,2,2,2,silver)
    }
    for(let i=-3;i<=3;i++)v.rod([i*13,1,99],[i*14,-2,119-abs(i)*3],6,1,steel)
    loop(v,0,26,93,26,26,6,steel)
    v.ball(0,26,93,22,5,22,iron)
    for(const s of pair)v.rod([s*13,32,107],[-s*12,32,80],2.7,2.7,wheat)
    drop(v,0,34,81,10,ember,gold)
  })
}
function cathedral(put){
  put('anchor',104,92,102,v=>{
    for(const [z,r,h,m]of [[0,42,9,obsidian],[9,38,5,wheat],[14,35,7,obsidian],[21,27,14,night],[35,31,7,bronze]]){
      slab(v,0,0,z,r,r,h,m)
    }
    for(const s of pair){
      v.chain([[s*22,0,33,11],[s*33,0,62,9],[s*32,0,90,7],[s*26,0,128,2]],obsidian)
      v.chain([[s*19,8,34,4],[s*28,8,64,3],[s*26,8,98,1]],wheat)
      v.rod([s*24,-8,58],[s*42,-9,109],7,1,bronze)
    }
    loop(v,0,2,97,26,34,5,wheat)
    loop(v,0,0,97,32,39,3,obsidian)
    v.rod([0,2,134],[0,2,119],3,3,bronze)
    drop(v,0,1,74,16,star,lilac)
    for(let j=0;j<4;j++)slab(v,0,0,42+6*j,27-j*4,26-j*4,6,j%2?obsidian:bronze)
    drop(v,0,33,13,11,star,white)
  })
  put('shackle',38,24,34,v=>{
    loop(v,0,0,24,11,19,4.4,bronze)
    loop(v,0,2.2,24,11,19,1.6,wheat)
    tile(v,11,0,20,5,6,8,obsidian)
  })
  put('carillon',158,128,116,v=>{
    // A wide, flared lip, banded waist and twelve raised gilt ribs.
    v.ball(0,0,17,15,15,15,wheat)
    loft(v,0,0,19,[[0,59],[6,61],[19,49],[35,44],[83,40],[96,36],[109,23],[113,14]],bronze)
    for(const [h,r,m]of [[20,62,wheat],[29,57,obsidian],[38,51,wheat],[45,48,obsidian],
                          [88,44,obsidian],[95,43,wheat],[112,39,obsidian],[119,32,wheat],[130,20,bronze]]){
      loft(v,0,0,h,[[0,r-1],[1.5,r],[5,r],[6,r-1]],m)
    }
    for(let i=0;i<12;i++){
      const a=tau*i/12
      const pt=(r,z)=>[cos(a)*r,sin(a)*r,z]
      v.rod(pt(44,49),pt(40,89),2.1,2.1,wheat)
      v.rod(pt(50,41),pt(59,25),2,3,wheat)
      v.ball(...pt(43,94),3.7,3.7,4.2,bronze)
    }
    loop(v,0,43,69,21,21,3.6,obsidian)
    loop(v,0,44,69,18,18,2.1,wheat)
    v.ball(0,43,69,17,4,17,night)
    drop(v,0,48,54,13,star,white)
    loop(v,0,0,148,13,15,5,bronze)
    for(const s of pair)v.rod([s*34,0,116],[s*52,0,144],7,1.6,wheat)
  })
  put('pinnacle',78,78,129,v=>{
    slab(v,0,0,0,37,37,16,obsidian)
    for(let i=0;i<3;i++){
      const z=16+i*35,r=29-i*4
      slab(v,0,0,z,r,r,30,night)
      windowPane(v,0,r,z+3,7,25,i%2?star:cold)
      slab(v,0,0,z+30,r+3,r+3,5,bronze)
    }
    loft(v,0,0,121,[[0,25],[8,23],[11,24],[55,6],[70,1]],obsidian,6)
    for(const s of pair)v.rod([21*s,21,126],[0,1,189],2.3,1,wheat)
  })
}
export function chapter(clip){
  const put=(name,w,h,n,f)=>clip(name,w,h,n,f,1)
  put('reed-post',24,24,27,v=>{
    loft(v,0,0,0,[[0,8],[6,8],[7,6],[33,6],[35,4]],bark)
    for(const z of [8,12,24,28])loft(v,0,0,z,[[0,6],[1,8],[3.3,7]],z<14?wheat:bronze)
    v.ball(0,0,34,4,4,2,wheat)
  })
  // Twin cloister gardens, with tapered cedar branches and votive lights.
  put('cypress',96,94,117,v=>{
    const f=dice(829)
    slab(v,0,0,0,42,41,7,basalt)
    slab(v,0,0,7,39,39,4,bronze)
    slab(v,0,0,11,38,38,12,moon)
    slab(v,0,0,22,41,41,5,silver)
    slab(v,0,0,27,37,37,2,bark)
    const leaves=swatch('0f182d 15283a 1b403e 26564c 39725a 5c9865 8db66b')
    v.rod([0,0,31],[0,0,133],10,2,bark)
    for(let i=0;i<8;i++){
      const r=31-i*3.1,h=i*13+41
      loft(v,0,0,h,[[0,r*.44],[6,r],[14,r*.91],[35,2.4]],leaves)
      for(let j=0;j<15;j++){
        const a=tau*j/15+i*.43,rr=r*f()*.28+r*.65
        v.rod([cos(a)*rr,sin(a)*rr,h+7+f()*8],[cos(a)*r*.58,sin(a)*r*.58,h+24+f()*6],r*.25,1.3,leaves)
      }
    }
    for(let i=0;i<18;i++){
      const a=i*tau/18, x=31*cos(a), y=32*sin(a)
      v.ball(x,y,31,9,9,6,leaf)
      v.ball(x,y,36,3.8,3.8,3, i%3?flower:canvas)
    }
  })
  put('rose-window',130,66,117,v=>{
    for(const s of pair){
      tile(v,46*s,0,1,13,23,11,basalt)
      tile(v,46*s,0,12,10,15,97,moon)
      windowPane(v,46*s,11,23,8,66,cold)
      spire(v,48*s,0,75,1,basalt)
    }
    tile(v,0,0,1,45,13,56,basalt)
    tile(v,0,0,9,39,15,34,moon)
    for(const x of [-23,0,23])windowPane(v,x,15,12,10,29,wine)
    for(let j=0;j<2;j++){
      const r=49-j*6
      loop(v,0,14,92,r,r,5,j?bronze:moon)
    }
    v.ball(0,9,92,42,8,42,night)
    for(let i=0;i<12;i++){
      const a=tau*i/12
      const pt=(r,y)=>[cos(a)*r,y,92+sin(a)*r]
      v.rod(pt(7,18),pt(38,18),2.3,8.1,i%2?cold:wine)
      v.ball(...pt(33,24),2.5,2,2.5,i%2?mint:gold)
      v.rod(pt(14,22),pt(27,22),1.6,3,i%2?thread[4]:flower[4])
    }
    loop(v,0,23,92,12,12,2.8,wheat)
    drop(v,0,22,80,10,ember,white)
    for(const s of pair)v.rod([s*57,10,119],[0,8,162],4,4,bronze)
    drop(v,0,9,150,9,wheat,gold)
  })
  put('derrick',198,72,110,v=>{
    for(const [z,r,h,m]of [[0,31,8,steel],[8,29,6,iron],[14,26,6,bronze],[20,23,29,iron]]){
      tile(v,-59,0,z,r,r,h,m)
    }
    for(const s of pair){
      const y=s*13
      v.rod([-73,y,33],[-50,y,144],7,5,steel)
      v.rod([-39,y,33],[-50,y,144],6,5,steel)
      v.rod([-89,y,91],[86,y,121],6,5,iron)
      v.rod([-50,y,64],[48,y,112],5,4,bronze)
      for(let i=0;i<6;i++)v.rod([-73+i*25,y,95+i*4],[-60+i*25,y,97+i*4],4,3,steel)
      v.rod([-49,y,147],[82,y,127],2.1,2.1,silver)
      v.rod([-49,y,147],[-85,y,96],2,2,silver)
      for(const x of [-50,78]){
        const z=x<0?98:121
        v.ball(x,y*1.28,z,13,4,13,steel)
        v.ball(x,y*1.51,z,8,4,8,bronze)
        v.ball(x,y*1.76,z,3,2,3,ember)
      }
    }
    tile(v,-50,0,142,10,20,8,bronze)
    tile(v,-50,0,150,6,10,5,ember)
  })
  put('ladle',72,72,52,v=>{
    loft(v,0,0,0,[[0,16],[5,20],[39,28],[42,28]],iron)
    for(const [z,r] of [[5,22],[28,28],[39,30]])loft(v,0,0,z,[[0,r],[4,r]],steel)
    v.ball(0,0,43,26,26,3,ember)
    for(const s of pair){
      v.chain([[s*28,0,29,4],[s*28,0,51,3],[s*12,0,69,3],[0,0,69,3]],bronze)
      v.ball(s*25,2,30,6,6,6,wheat)
    }
    for(let j=0;j<9;j++){
      const a=tau*j/9
      v.rod([cos(a)*26,sin(a)*26,39],[cos(a)*23,sin(a)*23,16],1.9,1,ember)
    }
  })
  marsh(put)
  loom(put)
  cloister(put)
  foundry(put)
  cathedral(put)
}
