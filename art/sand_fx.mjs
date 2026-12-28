import {mkdirSync,writeFileSync} from 'node:fs'
import {moves} from './kumbaba_moves.mjs'
import {sculpt,swatch} from './volume.mjs'
const root='assets/sand/'
mkdirSync(root+'sheets',{recursive:true})
const objects=[], {PI,sin,cos}=Math
const black=swatch('0f0d1f 21192d 342942 554357 746577')
const sand=swatch('703533 a25529 cb7229 eca337 ffc958 fff09c')
const sun=swatch('dc6120 ff9721 ffb620 ffe255 fffcd0')
const rock=swatch('572332 813525 a4552c cf7839 eda34b ffd36a')
const glass=swatch('062d42 025061 008789 10cac6 73ffee edfff2')
const amber=0xffdb51, white=0xfffbc2
function asset(id,w,h,count,draw,emit=[amber,white,...sun, ...glass.slice(-3)]){
  const v=sculpt(w,h,count),file='sheets/'+id+'.png'
  draw(v)
  v.png(root+file)
  objects.push({id:'kum-'+id,w,h,count,view:192,pos:[96,128],indexed:true,shadowSlice:0,lightScale:1,loop:1,fps:1,rate:120,solid:0,parts:[],paints:[{
    blink:[],parts:[],emissive:emit.map(c=>[c>>16,(c>>8)&255,c&255]),frames:[file]}]})
}
// The grip lies at slice 6. The mid-blade bends toward local +X.
asset('blade',36,112,14,({ball,rod,chain})=>{
  rod([0,-10,9],[0,9,9],1.6,2,sand)
  ball(0,-10,9,3,3,3,sand)
  chain([[-7,10,9,1.3],[-5,7,9,2],[0,6,9,3],[6,7,9,2],[8,5,9,1]],sand)
  const edge=[[-1,8,9,1],[1,17,9,1.6],[3.5,29,9,1.6],[3,38,9,1.4],[0,47,9,.9]]
  for(let i=0;i<5;i++){
    const u=i/4
    chain([[5*u,8,9,2],[1+u*5,17,9,2],[4+u*6,29,9,2],[3+u*4,38,9,2],[0,47,9,1]],black)
  }
  chain(edge,amber)
  chain([[4,9,10,1.6],[8,18,10,1.3],[11,29,10,1],[8,38,10,.85],[0,47,10,.8]],white)
  for(const z of [7,11]) {
    ball(1,8,z,3.8,4,1.6,sand);ball(1,8,z+(z<9?-1:1),2,2,1.3,glass)
    chain([[2,11,z,1.4],[5,18,z,1.1],[6,24,z,.7]],sand)
  }
})
// A streak along the sampled blade. Taper at both ends.
asset('edge',12,104,8,({chain})=>{
  chain([[0,8,4.5,.9],[0,29,4.5,2.4],[0,45,4.5,3],[0,48,4.5,.5]],sun)
})
asset('grit',12,12,8,({ball})=>ball(0,0,4.5,4,4,4,sand))
asset('spike',62,64,55,({loft,rod})=>{
  for(const [x,y,a,b,h,w] of [[-12,-6,-10,7,36,8],[13,1,6,9,46,9],[-6,8,6,8,58,8],[0,-4,4,14,78,13]]){
    loft([[0,x,y,w,w],[h*.47,x+a*.32,y+b*.51,w*.85,w*.9],[h*.79,x+a*.7,y+b*.83,w*.51,w*.5],[h,x+a,y+b,.3,.3]],
      (X,Y,Z,nx,ny)=>{
         const seam=(Z+.32*X-.22*Y+102)%14
         if(seam<1.6||Z>h*.91)return amber
         if(seam<3.6)return rock[1]
         return Math.abs(nx)>.9*Math.abs(ny)?sand:rock
      },4)
    rod([x-w*.88,y+w,4],[x+a,y+b,h-2],1.7,.7,amber)
  }
})
asset('ring',104,104,5,({chain})=>{
  for(let j=0;j<6;j++){
    const p=[]
    for(let i=0;i<=22;i++){
      const a=PI/3*(j+i/24)
      p.push([47*sin(a),47*cos(a),1.5,1.45])
    }
    chain(p,sun)
  }
})
// Offset sweeping strands climb in a spiral. Runtime layers counter-rotate.
asset('spiral',108,108,27,({chain})=>{
  for(let j=0;j<3;j++){
    const p=[],q=[]
    for(let i=0;i<=40;i++){
      const u=i/40,a=2*PI*j/3+u*2.7,r=30+17*u
      p.push([r*cos(a),r*sin(a),5+26*u,1+3*sin(PI*u)])
      q.push([(r+2)*cos(a),(r+2)*sin(a),8+26*u,1+sin(PI*u)])
    }
    chain(p,sand);chain(q,sun)
  }
})
asset('sweep',128,128,10,({chain})=>{
  for(let j=0;j<4;j++){
    const p=[]
    for(let i=0;i<=52;i++){
      const u=i/52,a=(u-.5)*(3.65-.22*j),r=58-(j*5+.5)*sin(u*PI)
      p.push([r*sin(a),r*cos(a),6+1.5*j,.7+(j===0?1:2.6)*sin(PI*u)])
    }
    chain(p,[white,amber,sun,sand][j])
  }
})
moves(asset)
writeFileSync(root+'objects.json',JSON.stringify({refs:[{"turn":35,"t":1.3},{"turn":200,"t":2.7},{"turn":0,"t":0}],background:[26,31,39],objects},null,1)+'\n')
