// Shape vocabulary for the four kits and Inferno Fist. All pieces are
// independent Susuki objects so effects can be occluded at any camera yaw.
import {mkdirSync,writeFileSync} from 'node:fs'
import {sculpt,swatch} from './volume.mjs'
const root='assets/techniques/'
mkdirSync(root+'sheets',{recursive:true})
const objects=[], {PI,sin,cos,hypot,abs,max,floor}=Math
const TAU=2*PI
const white=0xffffff, glow=0xfffeff, dim=0xa799c7,lit=0xe6e1ff
const ice=swatch('0f2452 1d497d 1865a8 1f91d5 42bcf2 83ebff ccfcff')
const cold=swatch('0b203d 183152 245680 3275a9 77b6da b3ddff')
const frost=swatch('77ceff a4eeff b4f8ff ddfaff f5feff')
const stone=swatch('13182e 223044 334458 51677c 7691ac acbed4')
const umbra=swatch('060614 100823 180c31 311550 452068 653597')
const violet=swatch('432077 7846b2 ad77fa d396ff f5ddff')
const gold=swatch('634225 995c1c d99934 ffc650 fff495')
const steel=swatch('120f22 30203a 4f3544 866459 b69d82')
const flame=swatch('94151a d8370d f45e07 ff9612 ffd23b fff39b')
const beam=swatch('ffe4b2 fff4cf fffdfa')
function asset(id,w,h,count,draw,emit=[glow,lit,...beam,...violet.slice(-2),...flame.slice(-4),...frost.slice(-2)]){
  const v=sculpt(w,h,count),file='sheets/'+id+'.png'
  draw(v)
  v.png(root+file)
  objects.push({id:'fx-'+id,w,h,count,view:192,pos:[96,128],indexed:true,shadowSlice:0,lightScale:1,loop:1,fps:1,rate:120,solid:0,parts:[],paints:[{
    blink:[],parts:[],emissive:emit.map(c=>[c>>16,(c>>8)&255,c&255]),frames:[file]}]})
}
function arc(v,r,z,w,start=0,end=TAU,mat=glow,steps=Math.ceil((end-start)*r*.9)){
  const path=[]
  for(let i=0;i<=steps;i++){
    const t=i/steps,a=start+t*(end-start)
    path.push([cos(a)*r,sin(a)*r,z,typeof w==='function'?w(t):w])
  }
  v.chain(path,mat)
}
asset('ring',108,108,2,v=>arc(v,50,0,1.08))
asset('rim',216,216,2,v=>arc(v,104,0,.8))
asset('sweep',112,112,4,v=>{
  arc(v,50,2,t=>.5+t*2.3,-1.7,1.5)
  arc(v,45,1.5,t=>.45+t*.86,-.27,1.55)
})
asset('sight',116,116,3,v=>{
  arc(v,46,0,.9)
  for(let i=0;i<8;i++){
    let a=i*PI/4
    arc(v,50,0,1.38,a-.23,a+.23)
    v.rod([cos(a)*40,sin(a)*40,0],[cos(a)*54,sin(a)*54,1.5],.25,2.25,glow)
  }
  v.rod([-4,0,0],[4,0,0],.9,.9,glow)
  v.rod([0,-4,0],[0,4,0],.9,.9,glow)
})
asset('ray',6,104,4,({rod})=>rod([0,-50,1.51],[0,50,1.51],1.28,1.28,glow,true))
asset('laser',16,112,10,({rod})=>{
  rod([0,-50,6],[0,50,6],6,6,lit,true)
  rod([0,-50,10],[0,50,10],2,2,glow,true)
})
asset('dart',12,38,10,({rod})=>{
  rod([0,-14,6],[0,8,6],.6,4.6,lit)
  rod([0,8,6],[0,13,6],4.6,1,glow)
})
asset('nova',58,58,39,({rod,ball})=>{
  for(const [x,y,z] of [[25,0,0],[0,25,0],[0,0,26],[14,14,0],[14,-14,0]]){
    for(const s of [-1,1])rod([0,0,27],[x*s,y*s,27+z*s],6,.25,glow)
  }
  ball(0,0,27,8,8,8,glow)
})
asset('mote',8,8,5,({ball})=>ball(0,0,3,2.4,2.4,2.4,glow))
asset('orb',36,36,23,({ball})=>ball(0,0,15,14,14,14,glow))
asset('pearl',30,30,19,({ball})=>ball(0,0,13,12,12,12,[dim,lit,glow,glow]))
asset('halo',64,64,43,v=>{
  v.ball(0,0,31,29,29,29,(x,y,z,nx,ny,nz)=>abs(nz)>.93||abs(nx)>.92||abs(ny)>.94?glow:lit)
})
asset('shade',54,54,34,({ball})=>ball(0,0,24,24,24,24,umbra))
asset('void',110,110,4,v=>{
  v.ball(0,0,0,49,49,1.4,(x,y)=>{const a=Math.atan2(y,x),r=hypot(x,y)
    return r<27?umbra[0]:r<36?umbra[1]:r<45?umbra[2+floor(1.48+1.47*sin(a*5+r*.4))]:violet[2]})
  for(let i=0;i<3;i++){
    const pts=[]
    for(let j=0;j<=32;j++){
      const a=i*TAU/3+.065*j,r=22+j*.92
      pts.push([cos(a)*r,sin(a)*r,1.52,1.7-j*.034])
    }
    v.chain(pts,violet[3])
  }
})
asset('seal',124,124,3,v=>{
  arc(v,49,0,1.25)
  arc(v,43,0,.9)
  for(let i=0;i<12;i++){
    const a=TAU*i/12
    const p=(t,r,w)=>[cos(a+t)*r,sin(a+t)*r,0,w]
    v.chain([p(-.066,46,1),p(0,i%3?52:59,1.35),p(.066,46,1),p(0,40,.75),p(-.066,46,.7)],glow)
  }
})
asset('shard',28,28,30,v=>{
  v.loft([[0,0,0,3,3],[8,1,0,9,10],[26,-1,-1,8,7],[39,-6,3,.6,.8]],ice,1.35)
  v.rod([-6,2,6],[-6,3,39],1.5,.4,frost)
})
asset('icicle',64,64,79,v=>{
  const spike=(x,y,r,h,dx,dy,m)=>{
    v.loft([[0,x,y,r*.84,r*.9],[h*.29,x,y,r,r],[h*.68,x+dx*.5,y+dy*.5,r*.73,r*.8],[h,x+dx,y+dy,.5,.5]],m,1.28)
    v.rod([x-r*.66,y+r*.24,1],[x+dx,y+dy,h],1.8,.7,frost)
    v.rod([x+r*.1,y+r*.72,h*.33],[x+dx,y+dy,h],1.25,.25,frost)
  }
  spike(0,0,19,109,-4,16,ice)
  spike(14,0,10,63,12,14,cold)
  spike(-14,4,12,48,-10,5,ice)
  spike(1,-15,11,45,5,-11,frost)
})
// The rift runs along +Y. The bed stays on the paving as the banks kick
// outwards and the individual blades settle. These are separate assets so
// that all three envelopes can be timed from one moving row of Fault Line.
const trench=swatch('070f23 10243e 153159 156993 1ab9db 90fbfb d9ffff')
asset('rift',136,42,4,v=>{
  v.loft([[0,0,0,65,21],[1.6,0,0,65,21]],(x,y)=>{
    const r=abs(x+3.1*sin(y*.23)+1.55*sin(.56*y))
    const split=abs(r-19-2*sin(y*.4+1.3*x/(r+4)))
    const w=sin(.7*x+.21*y)+.73*sin(.3*y-.32*x)+.67*sin(.32*y+.28*x)
    if(r>54+w*6) return null
    if(split<1.6) return trench[5]
    if(r<17) return w>1.3?trench[2]:trench[0]
    if(r<25+w*4)return trench[3]
    return w>.68?trench[2]:stone[w<-.62?0:1]
  },12)
  for(const s of [-1,1]){
    v.chain([[s*21,-10,2,2],[s*31,-6,3,1.3],[s*42,-9,2,1.3],[s*51,2,2,1.1],[s*64,7,2,.4]],trench[5])
    v.chain([[s*33,16,2,1.2],[s*41,10,2,1.],[s*48,12,2,.6]],trench[4])
  }
},trench.slice(4))
asset('fault-slab',40,50,12,v=>{
  v.loft([[0,0,0,15,20],[6,0,0,18,22],[10,0,-1,18,21],[13,-1,0,15,20]],stone,4)
  v.loft([[12,-1,0,15,20],[14,-1,0,14,19]],cold,5)
  v.chain([[-16,-12,9,1.7],[-13,-5,13,1.3],[-1,0,14,1.],[1,8,14,.6],[10,10,14,.3]],frost[2])
  v.chain([[1,8,14,.65],[-4,12,14,.8],[-1,20,13,.4]],frost[4])
})
const glacier=swatch('0f255b 114889 1460af 1686c6 23b3d5 59daf1 99f7ff dcffff')
asset('fault-blade',54,78,66,v=>{
  const facets=(x,y,z,nx,ny,nz)=>{
    const edge=(x-z*.09)+(y-z*.35)*.38
    const vein=sin(.48*x-.26*y+.15*z)+.77*sin(.26*x+.075*z)+.27*sin(1.34*x+1.1*y)
    const band=z+1.22*x+.18*y
    if(z>86||abs(edge)<.77&&z>37)return glacier[7]
    if(band>66&&band<69||band>47&&band<49&&vein>-.25)return glacier[6]
    const side=nx<0?(ny>0?4:3):(ny>0?2:1)
    return glacier[Math.min(6,max(0,side+floor(z/35)+(vein< -1.12?-1:vein>1.47?1:0)))]
  }
  v.loft([[0,0,-9,18,21],[24,1,-7,22,22],[58,6,6,16,16],[78,9,17,10,11],[96,13,32,.5,.5]],facets,1.23)
  for(const s of [-1,1]){
    v.chain([[s*18,-9,2,1.7],[s*22+1,-7,24,1.2],[s*16+6,6,58,1.1],[s*10+9,17,78,1.1],[13,32,96,.4]],glacier[6])
  }
  v.chain([[1,-29,22,1],[6,-10,58,1.45],[9,6,78,1.2],[13,32,96,.5]],glacier[7])
  v.chain([[-3,-21,32,1.4],[4,-17,40,1.2],[3,-13,46,.8],[10,-5,52,.35]],glacier[6])
},glacier.slice(5))
asset('block',102,60,62,v=>{
  v.loft([[0,0,0,44,21],[14,0,0,46,23],[62,0,0,44,21],[74,-4,2,30,15]],cold,5)
  for(let i=-2;i<=2;i++){
    const h=87-abs(i)*9,x=i*17
    v.loft([[0,x,0,13,22],[51,x,0,13,24],[h-12,x+1,0,11,19],[h,x-3,1,1,2]],ice,1.6)
    for(const s of [-1,1]){
      v.chain([[x,24*s,8,1],[x,24*s,48,1.7],[x-3,1,h,.5]],frost)
      if(i!==-2)v.rod([x-9,15*s,1.5],[x-4,17*s,49],1.4,1,frost)
    }
  }
})
asset('boulder',94,94,63,v=>{
  v.ball(0,0,46,38,38,38,cold)
  for(let i=0;i<36;i++){
    const z=(i+.5)*2/36-1,a=i*2.39996,r=30*Math.sqrt(1-z*z)
    v.ball(cos(a)*r,sin(a)*r,46+z*30,14,14,14,i%4===0?ice:stone)
  }
  for(const a of [-1,1])arc(v,39,46+a*15,1.25,0,TAU,frost[4])
})
// Wind-worn powder, in local +Y. Broken outer threads stay visible
// edge-on as the bank rises off the floor.
asset('spindrift',32,82,9,v=>{
  v.chain([[9,-38,3,.4],[2,-17,3,2.1],[-3,5,4,4.7],[-2,19,6,3.8],[5,36,9,.4]],frost[0])
  v.chain([[8,-33,4,.2],[3,-14,5,1.3],[-1,4,6,2.7],[1,21,8,1.9],[6,33,10,.5]],frost[3])
  v.chain([[1,-32,2,.4],[-6,-11,2,1.6],[-8,4,3,1.4],[-6,20,5,.3]],ice[5])
  v.chain([[5,-16,3,.4],[7,2,5,1.1],[9,9,7,.35]],glow)
  for(let i=0;i<11;i++)v.ball(-10+18*sin(i*2.7)*.21,-25+i*5,2+(i*3)%8,1.,1.4,.9,frost[i%5])
})
// Frost fractures are stamped at the hero's feet and then melt in place.
asset('rime',112,112,3,v=>{
  const at=(a,r,z,w)=>[cos(a)*r,sin(a)*r,z,w]
  for(let i=0;i<9;i++){
    const a=TAU*i/9+.13*sin(i*3.1)
    const b=a+.28*cos(i*4.2)
    const r=39+11*cos(i*5.7)
    const line=[at(a,2,0,3.8),at(a,17,0,2.4),at(b,26,0,2.5),at(a+.1,r-4,0,1.3),at(a+.08,r,0,.4)]
    v.chain(line.map(([x,y,z,w])=>[x,y,.6,Math.min(w,1.9)]),ice[0])
    v.chain(line.map(([x,y,z,w])=>[x,y,1.55,w*.53]),i%3?frost[1]:ice[6])
    v.chain([at(b,26,1.5,1.1),at(b+.2,r*.89,1.55,.9),at(b+.36,r*.94,1.4,.4)],ice[5])
    v.chain([at(a,17,1.6,1.1),at(a-.28,23,1.55,.6),at(a-.31,30,1.4,.28)],frost[2])
  }
})
asset('snow',32,32,3,v=>{
  for(let i=0;i<6;i++){
    const a=TAU*i/6
    v.rod([0,0,0],[cos(a)*13,sin(a)*13,0],1.45,.6,glow)
    for(let s of [-1,1])v.rod([cos(a)*7,sin(a)*7,0],[cos(a+s*.37)*11,sin(a+s*.37)*11,0],1.3,.55,glow)
  }
})
asset('bolt',16,58,10,v=>{
  v.rod([0,-24,6],[0,21,6],1.5,1.7,steel)
  v.rod([0,17,6],[0,26,6],4.5,.3,glow)
  for(const s of [-1,1])v.rod([4*s,-23,6],[0,-12,6],2,.9,gold)
  v.rod([0,-19,8],[0,18,8],.75,1,glow)
})
// Hunter Net. These short sections follow moving knots at runtime. The
// ochre edge and the cream crown stay distinct against both ice and fur.
const twine=swatch('39232d 815033 c79358 ffdf9f fffdec')
const brass=swatch('41232a 86512b c68536 f7be51 ffeda5')
const gem=swatch('0f4e4c 159478 5adfa1 c9ffb4')
for(const [id,length] of [['net',24],['net-long',44],['net-lead',96]]){
  asset(id,6,length+6,5,v=>{
    const a=length*.5
    v.rod([0,-a,3.024],[0,a,3.024],1.52,1.52,twine)
    for(let i=1;i<length;i+=5){
      v.rod([-.8,i-a-1,4.35],[.8,i-a+.3,4.35],.65,.55,twine[4])
    }
  },[])
}
asset('net-bind',8,8,6,v=>{
  v.ball(0,0,3,2.4,2.4,2.6,brass)
  v.ball(0,0,4.6,1.35,1.35,1.36,twine[4])
},[])
asset('net-weight',14,14,9,v=>{
  v.loft([[0,0,0,4,4],[2,0,0,5.9,5.9],[5,0,0,4,4],[9,0,0,2,2]],steel,1.3)
  v.loft([[1,0,0,5.8,5.8],[3.3,0,0,5.5,5.5],[4.3,0,0,4.7,4.7]],brass,1.3)
  v.loft([[4.32,0,0,3.6,3.6],[7,0,0,3.5,3.5],[11,0,0,.4,.4]],gem,1.4)
},gem.slice(-2))
asset('trap',56,56,12,v=>{
  arc(v,22,3,3,0,TAU,steel)
  v.ball(0,0,2,11,11,3,gold)
  for(let i=0;i<12;i++){
    let a=TAU*i/12
    v.rod([21*cos(a),21*sin(a),4],[17*cos(a),17*sin(a),13],3.7,.45,gold)
  }
})
// Modular training cover. Each panel has its own collider. Cut stone,
// mortar, a bronze lip and a raised diamond read at both camera tilts.
asset('masonry',26,34,48,v=>{
  const basalt=swatch('212431 33394c 475069 626980 858999 b1a9a0')
  const brass=swatch('422828 6d4029 a86a39 d9934e f0bc72 f8dda3')
  const slab=(x,y,b,h,w,d,r,mat)=>v.loft([
    [b,x,y,w-r,d-r],[b+1.6,x,y,w,d],[b+h-1.6,x,y,w,d],[b+h,x,y,w-r,d-r]
  ],mat,9)
  slab(0,0,0,68,7.3,15.95,.5,stone[0])
  for(let i=0;i<5;i++){
    const z=5+i*11
    if(i%2===0)slab(0,0,z,10.6,9,16,1.4,basalt)
    else for(const sign of [-1,1])slab(0,sign*8,z,10.6,9,7.94,.9,stone)
  }
  slab(0,0,0,6,11.3,16,1.4,basalt)
  slab(0,0,60,4,10,16,.6,brass)
  slab(0,0,64,6,11,16,1.5,basalt)
  for(const s of [-1,1]){
    const x=s*9
    v.chain([[x,0,21,1.5],[x,-8,32,1.5],[x,0,43,1.5],[x,8,32,1.5],[x,0,21,1.5]],brass)
    v.ball(x,0,32,2.4,3.8,5.6,brass)
  }
})
asset('rubble',18,18,9,v=>v.loft([[0,0,0,5,4],[2,0,0,8,6],[9,0,1,6,6],[11,-1,1,4,5]],stone,4))
// Clenched fist. A shared sculpt keeps the four knuckles, curled fingers
// and thumb readable in both the forward and upward attacks.
const forge=swatch('590f22 9c1521 d72d0e f5530a ff8213 ffba22 ffdf56 fff7ae')
function clenched(v,forge){
  const molten=(x,y,z,nx,ny,nz)=>{
    const rim=(.42*ny+.77*nz-.54*nx)/(hypot(nx,ny,nz)||1)
    const vein=sin(x*.57+sin(y*.19+z*.13)*2)+.55*cos(y*.36-z*.51)+.38*sin(x*.93+z*.36-y*.37)
    const n=vein>1.5?6:vein< -1.12?1:floor(3.35+rim*1.52+vein*.83)
    return forge[max(0,n)]
  }
  v.rod([0,-15,34],[0,13,35],13,22,molten)
  v.ball(0,8,35,33,29,18,molten)
  for(let i=0;i<4;i++){
    const x=(i-1.5)*18, y=[28,34,37,33][i], z=[41,45,47,44][i]
    // Keep dark seams visible even under the brightest point light.
    v.rod([x*.78,-12,39],[x,y,z],11.2,10.5,forge[0])
    v.rod([x*.77,-16,41],[x,y,z+1.4],9.5,8.7,molten)
    v.rod([x,y,z],[x,y+1,25],9.45,8.35,molten)
    v.rod([x,y+1,25],[x,15,24],8.55,8.5,molten)
    v.ball(x,y,z,9.85,10.8,10.6,molten)
    v.chain([[x+2,y+10,z-8,1.1],[x+5,y+9,z+1,1.6],[x+1,y+6,z+9,1.8],
      [x-2,y-2,z+11,1.2],[x+2,y-8,z+10,1.3],[x*.82,-12,51,.55]],forge[7])
    v.chain([[x,y-2,z+9,2.4],[x*.83,-7,51,3.6],[x*.82-3,-16,47,2],[x-8,-31+i*3,45,.4]],forge[5])
    v.rod([x*.79,1,39],[x*.87,-33+3*(i%3),30+i*3],9,.15,molten)
  }
  v.chain([[28,-5,32,11],[34,16,24,10.5],[25,32,17,9],[5,35,17,9]],molten)
  v.chain([[36,-2,32,1],[44,16,25,2],[32,33,20,1.75],[10,40,13,.4]],forge[6])
}
asset('fist',96,136,51,v=>clenched(v,forge),forge.slice(2))
// Reorient the sculpt before voxelization so slices emerge from the
// ground at full width. The gauntlet's cuff anchors the wrist below it.
asset('ice-fist',96,84,66,v=>{
  const upright=([x,y,z])=>[x,34-z+y*.15,48+y]
  v.loft([[0,0,-8,29,25],[16,0,-6,26,21],[40,0,-3,21,16]],cold,4)
  v.loft([[6,0,-7,31,26],[11,0,-6,31,26],[16,0,-5,25,22]],glacier,4)
  clenched({
    rod:(a,b,...rest)=>v.rod(upright(a),upright(b),...rest),
    ball:(x,y,z,w,h,d,m)=>v.ball(...upright([x,y,z]),w,d,h,m),
    chain:(path,m)=>v.chain(path.map(p=>[...upright(p),p[3]]),m)
  },glacier)
},glacier.slice(5))
// A curling tongue seen edge-on in the wake. Sculpted in local +Y,
// tapering backwards so its leading edge can be attached to a knuckle.
asset('plume',36,98,22,v=>{
  v.chain([[-2,33,15,11],[2,13,13,9],[-6,-14,12,6],[-5,-31,17,2.6],[0,-47,19,.3]],forge[2])
  v.chain([[-3,37,20,8],[0,15,20,8],[-7,-9,16,4.7],[-7,-30,20,.4]],forge[4])
  v.chain([[-4,39,22,5],[0,19,25,4.1],[-5,-6,20,1.1],[-6,-15,21,.3]],forge[6])
  v.chain([[7,34,18,4.1],[11,7,18,2.3],[7,-14,14,.5]],forge[5])
},forge.slice(2))
// Cast filigree. Keep each piece readable over a dark ground plane, with
// a luminous cutting edge and a dimmer second hue. Local +Y is the tip.
// A hooked fleck of obsidian with two thin tongues of fire.
asset('cinder',20,30,12,v=>{
  v.chain([[-1,-13,4,.45],[-4,-4,5,2.4],[0,2,6,4.7],[1,8,7,3.8],[0,13,9,.5]],flame[1])
  v.chain([[3,-11,6,.45],[5,-5,8,1.7],[4,2,10,2.7],[2,9,10,1.7]],flame[3])
  v.chain([[-1,-6,8,.35],[0,-1,9,1.1],[0,4,10,2.45],[0,10,10,.5]],flame[5])
})
// A curved blade with turquoise inlay and a trail of grains.
asset('sirocco',32,30,8,v=>{
  v.chain([[-14,-10,2,.4],[-8,-1,2,1.55],[-2,5,3,3.2],[6,9,4,2.4],[14,11,4,.4]],gold[3])
  v.chain([[-13,-7,4,.33],[-6,3,5,1.3],[1,9,5,1.9],[13,11,5,.3]],beam[1])
  v.chain([[-5,-6,4,.23],[2,1,6,1.65],[8,4,6,.45]],frost[1])
  v.ball(6,-6,3,1.9,1.9,1.9,gold[4])
},[...beam,...gold.slice(-2),frost[1]])
// An impossible orbit around an unlit core.
asset('umbra-knot',26,30,14,v=>{
  v.ball(0,0,9,6.1,7.8,6.3,umbra)
  for(const s of [-1,1]){
    v.chain([[8*s,-11*s,4,.4],[9*s,0,8,2.3],[6*s,7*s,10,2.1],[-1*s,12*s,13,1.46],[-7*s,13*s,15,.3]],violet[2])
    v.chain([[10*s,0,8,.45],[7*s,7*s,12,1.15],[-1*s,12*s,14,1.1]],violet[4])
  }
  v.rod([0,-3,15],[0,3,15],1.3,.15,violet[3])
},violet.slice(2))
// A broken fork of ice. The exposed facet is almost white.
asset('ice-fork',28,34,11,v=>{
  v.chain([[0,-15,3,.4],[-1,-5,5,3.2],[0,6,7,4.2],[1,15,12,.51]],ice[3])
  for(const s of [-1,1]){
    v.chain([[0,-9,4,2.32],[s*7,-3,6,2.2],[s*11,6,6,.45]],ice[4])
    v.rod([s*7,-3,8],[s*11,6,7],1.3,.35,frost[2])
  }
  v.chain([[-1,-11,6,.34],[1,3,10,2.39],[1,14,13,.4]],frost[3])
})
// Notched fletching. Its two vanes separate on a roll or a cast.
asset('quill',22,36,9,v=>{
  v.rod([0,-15,5],[0,16,6],1.5,.51,gold[4])
  for(const s of [-1,1]){
    v.chain([[s*9,-14,3,.5],[s*7,-6,4,2.6],[s*2,4,5,1.95],[0,9,6,.6]],0x93bd32)
    v.chain([[s*8,-5,6,.3],[s*6,2,7,2.4],[s*1,10,7,1.2],[0,13,7,.2]],0xd7f774)
    v.rod([s*6,4,8],[0,12,8],1.03,.3,beam[1])
  }
},[gold[4],0xd7f774,beam[1]])
// A pierced four-pointed star, split into a warm and a cold half.
asset('sun-spear',28,36,9,v=>{
  for(const s of [-1,1]){
    const c=s===1?gold[4]:beam[0]
    v.chain([[0,-16,5,.3],[s*4,-4,5,1.93],[s*12,0,5,.5],[s*4,4,5,1.93],[0,16,5,.3]],c)
    v.chain([[0,-15,7,.2],[s*3,-4,7,1.1],[s*10,0,7,.9],[s*3,4,7,1.1],[0,15,7,.2]],glow)
  }
  v.ball(0,0,7,1.55,1.55,1.8,frost[0])
},[glow,gold[4],beam[0],frost[0]])
writeFileSync(root+'objects.json',JSON.stringify({refs:[{turn:35,t:1.3},{turn:200,t:2.7},{turn:0,t:0}],background:[26,31,39],objects},null,1)+'\n')
