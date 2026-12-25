// Elder's props use the same XY slice format and baked light as the court.
//   node art/elder_fx.mjs
import {mkdirSync,writeFileSync} from 'node:fs'
import {sculpt,swatch} from './volume.mjs'
const root='assets/grove/'
mkdirSync(root+'sheets',{recursive:true})
const {PI,cos,sin,abs}=Math,turn=PI*2,objects=[]
const wood=swatch('251520 38202a 502a28 6f3a29 915332 b7753f e2aa5f')
const grain=swatch('482022 642d27 874627 b06432 d79448 efbf73')
const moss=swatch('0b2026 123831 1b5535 2f7335 498f38 7db839 b1d946')
const lime=swatch('15392e 336838 629534 92bc36 bde842 e7fc83')
const vein=swatch('654626 987431 d6a62d f9cc42 fff095')
const petal=swatch('35132e 661435 9f1737 c7323e e95147 f57a50 ffac67')
const berry=swatch('27112b 530e42 8e1759 c82b66 f95170 ff9156')
const mouth=swatch('170e23 290e29 43132e 761c39')
const ivory=swatch('895b4f b98b67 efcc94 fff0b2 fff9da')
const stone=swatch('1d2332 3a3944 514b4c 776456 a38f73 d7c4a0')
const spark=0xfff0a3, sap=0xc6ff69
function asset(id,w,h,count,draw) {
  const v=sculpt(w,h,count),file='sheets/'+id+'.png'
  try { draw(v) } catch(e) { throw Error(id+' '+e.message) }
  v.png(root+file)
  objects.push({id:'fx-grove-'+id,w,h,count,view:192,pos:[96,128],indexed:true,paletteBank:13,shadowSlice:0,lightScale:1,loop:1,fps:1,rate:120,solid:0,parts:[],paints:[{
    blink:[],parts:[],emissive:[spark,sap].map(c=>[c>>16,(c>>8)&255,c&255]),frames:[file]}]})
}
// Fold two half-leaves along a raised midrib, with a second smaller pair of veins.
function blade(v,x,y,z,a,l,w,d,mat=moss){
  function point(t,s=0,above=0){
    const u=l*t,q=w*s
    return [x+cos(a)*u-sin(a)*q,y+sin(a)*u+cos(a)*q,z+t*d+sin(PI*t)*w*.55-abs(q)*.34+above]
  }
  for(const s of [-1,1]) for(let i=0;i<7;i++){
    const u=i/6
    v.rod(point(.06+u*.36,s*u*.83),point(1-u*.48,s*u*.95),1.25,1.05,mat)
  }
  v.rod(point(.02),point(.49,0,.7),.76,.88,mat===lime?vein:lime)
  v.rod(point(.49,0,.7),point(.95,0,.5),.88,.5,mat===lime?vein:lime)
  if(l>15)for(const s of [-1,1])v.rod(point(.27,0,.6),point(.52,s*.80,.55),.71,.6,lime)
}
function roots(v,n,r,z=1.5){
  for(let i=0;i<n;i++){
    const a=turn*i/n
    v.chain([[0,0,z+11,4],[cos(a)*r*.58,sin(a)*r*.58,z+3,3.8],
      [cos(a+.23)*r,sin(a+.23)*r,z,.8]],i%2?wood:grain)
  }
}
function curl(v,z,h,r,loops,mat){
  const path=[]
  for(let i=0;i<=36;i++){
    const a=i/36*turn*loops
    path.push([cos(a)*r,sin(a)*r,z+i*h/36,1.1+sin(i*PI/36)*.65])
  }
  v.chain(path,mat)
}
asset('leaf',32,16,8,v=>blade(v,-13,0,3,0,26,6,2,lime))
asset('seed',20,20,13,v=>{
  v.ball(0,0,8,7.5,7.4,7.5,grain)
  v.ball(0,0,10,7.1,7.1,6.6,lime)
  v.ball(0,0,14,4.2,4.2,3,sap)
})
asset('stone',28,28,18,v=>{
  v.loft([[0,0,1,4,5],[5,-1,1,10,9],[13,1,0,11,10],[21,1,-1,7,8],[23,1,-1,3,3]],stone,3)
  v.rod([-4,-6,9],[4,6,15],6,5,stone)
  v.chain([[-9,-2,15,2],[0,-3,19,3],[6,0,19,1]],moss)
  v.rod([-4,-5,20],[1,-1,23],1,1,sap)
})
asset('moss',32,32,21,v=>{
  v.ball(0,0,14,11,11,12,moss)
  for(let i=0;i<7;i++){
    const a=i*2.39
    v.ball(cos(a)*7,sin(a)*7,9+i*1.6,6,6,6,i%2?moss:lime)
  }
  curl(v,6,16,10,1.35,grain)
  v.ball(-2,1,23,4,3,2,sap)
})
asset('fruit',42,42,26,v=>{
  v.ball(0,0,17,12,12,12,berry)
  for(let i=0;i<10;i++){
    const a=i*2.4
    v.rod([cos(a)*8,sin(a)*8,17],[cos(a)*17,sin(a)*17,15+sin(i*1.66)*11],3.7,.45,vein)
    v.ball(cos(a)*8,sin(a)*8,19,3,3,5,petal)
  }
  v.rod([0,0,24],[0,2,34],4,.4,lime)
  curl(v,9,16,12,1.2,vein)
})
asset('spear',22,86,14,v=>{
  v.chain([[1,-39,8,1],[0,-19,8,3],[-1,3,8,4],[0,19,8,4],[0,41,8,.35]],grain)
  for(const s of [-1,1]) {
    v.rod([0,25,9],[s*7,11,8],3,.4,lime)
    v.rod([0,-13,9],[s*8,-29,9],2.7,.4,moss)
  }
  v.rod([0,-28,11],[0,28,11],.8,1.2,sap)
  v.rod([0,21,10],[0,41,8],2,.5,ivory)
})
asset('branch',42,42,61,v=>{
  roots(v,6,17)
  v.loft([[0,0,0,10,10],[7,0,0,10.5,10],[29,-2,0,7,8],[60,1,1,7,6],[76,0,2,4,4],[87,2,3,.6,.6]],wood,2.4)
  v.chain([[-5,-4,4,2],[-7,-3,34,1.7],[-2,-6,54,1.4],[2,-3,74,.4]],grain)
  v.chain([[0,0,26,4],[10,1,45,3],[15,5,61,.6]],grain)
  v.chain([[0,0,43,4],[-8,-1,55,3],[-14,-3,74,.6]],wood)
  curl(v,7,56,7.5,1.65,moss)
  for(let i=0;i<6;i++) blade(v,0,0,20+i*9,2.39*i,17,4,8,i%2?lime:moss)
  v.rod([1,1,71],[2,3,88],4.6,.5,ivory)
  v.ball(-1,6,55,3.2,2.2,5,vein)
  v.ball(-1,8,55,1.4,1.5,3,sap)
})
asset('spring',104,104,23,v=>{
  roots(v,7,32)
  for(let i=0;i<11;i++){
    const a=i*turn/11
    blade(v,0,0,6,a,47,12,5+(i%2)*2,i%3===0?lime:moss)
    blade(v,0,0,10,a+PI/11,30,7,4,lime)
    v.ball(cos(a)*20,sin(a)*20,15,2,2,2,sap)
  }
  v.ball(0,0,12,13,13,6,vein)
  v.ball(0,0,16,7,7,3,spark)
})
// Separate stem and head allow the head to lunge and close at the locked
// impact point, including an airborne prey, without scaling the plant.
asset('stem',64,64,28,v=>{
  roots(v,6,25)
  v.chain([[0,0,8,8],[0,-5,18,6],[1,-3,25,5],[0,2,33,4]],moss)
  for(let i=0;i<8;i++)blade(v,0,0,5,i*turn/8,28,8,i%2?7:4,i%2?lime:moss)
  for(const s of [-1,1])blade(v,0,-4,20,s*1.24,21,6,9)
})
for(const [id,gap] of [['bud',.5],['bloom',4],['maw',12]])asset(id,56,66,42,v=>{
  const z=29
  for(let i=0;i<9;i++){
    const a=turn*i/9
    v.rod([0,-3,z],[cos(a)*21,-15,z+sin(a)*21],6,1,i%2?lime:moss)
    v.ball(cos(a)*11,-7,z+sin(a)*11,6,7,6,petal)
  }
  v.ball(0,-4,z,15.2,12,16,berry)
  v.ball(0,5,z,13,9,10,mouth)
  for(const s of [-1,1]){
    const zz=z+s*(gap+4)
    v.rod([0,-6,z+5*s],[0,13,zz],12.6,9,petal)
    v.ball(0,9,zz,15.2,12.5,7.5,petal)
    v.ball(0,12,zz-3*s,13.4,11,4.7,mouth)
    for(let i=-5;i<=5;i++){
      const a=i/5*1.55,x=sin(a)*14,y=11+cos(a)*11
      v.ball(x,y,zz-3*s,3.8,3,2.7,vein)
      if(i%2===(s===1?0:1)||i===-3)
        v.rod([x,y,zz-3*s],[x*.86,y+.75,zz-(gap<2?6:10)*s],1.85,.42,ivory)
    }
    for(const k of [-1,1])
      v.ball(8*k,7,zz+s*5,2.2,3.4,1.8,ivory[3])
  }
})
asset('tendril',18,62,14,v=>{
  v.chain([[0,-27,6,2.7],[-2,-10,6,4],[1,8,7,4],[0,27,6,2.7]],moss)
  v.chain([[0,-27,7,1],[-4,-13,7,1.3],[1,1,10,1.6],[4,14,8,1.3],[0,26,6,.9]],lime)
  v.rod([0,5,9],[-6,-2,15],2.6,.35,vein)
})
asset('claw',54,72,32,v=>{
  v.chain([[0,-30,6,2],[0,-15,8,5],[0,4,10,6],[0,21,23,4],[0,26,41,.4]],moss)
  for(const s of [-1,1]){
    v.chain([[0,-9,7,5],[s*14,4,14,4.5],[s*16,17,29,3.2],[s*8,24,40,.5]],lime)
    v.rod([s*16,17,29],[s*8,24,40],3.2,.35,ivory)
    blade(v,0,-14,8,s===1?.44:PI-.44,21,5,7)
  }
  v.ball(0,7,16,6,6,7,berry)
  v.ball(0,9,21,3.5,3.5,3.5,spark)
})
asset('thorn',46,46,59,v=>{
  roots(v,5,18)
  v.loft([[0,0,0,13,13],[25,-1,1,9,9],[51,0,5,6,6],[72,0,5,3,3],[84,0,2,.6,.6]],moss,2.5)
  v.rod([0,4,58],[0,2,84],5,.18,vein)
  for(const s of [-1,1])v.rod([0,0,18],[s*17,4,48],6,.3,lime)
  curl(v,6,42,8,1.3,grain)
})
// A negative-space canopy keeps the forest edge legible at any camera turn.
asset('tree',106,102,93,v=>{
  roots(v,8,33)
  v.loft([[0,0,0,17,16],[13,1,1,11,12],[39,-5,0,8,9],[72,1,1,6,7],[105,9,5,2,2]],wood,2.7)
  for(let i=0;i<6;i++){
    const a=i*2.39,x=cos(a)*31,y=sin(a)*29,z=63+i*8
    v.chain([[0,0,z-26,5],[x*.77,y*.77,z-5,3.7],[x,y,z+7,2],[x*.91,y*.96,z+20,.8]],i%2?wood:grain)
    for(let j=0;j<5;j++) {
      const b=j*2.4
      v.ball(x+cos(b)*8,y+sin(b)*7,z+10+sin(b*i)*4,9,9,7,j===3?lime:moss)
    }
    v.ball(x,y,z+14,11,9,7,i%2?lime:moss)
    v.rod([x*.86,y*.86,z+5],[x*.85,y*.85,z-11],1.5,.4,moss)
    v.ball(x*.85,y*.85,z-11,1.8,1.8,2.8,spark)
  }
  curl(v,8,59,9,1.37,moss)
  for(let i=0;i<7;i++)v.ball(8+cos(i*2.4)*12,sin(i*2.4)*12,109+sin(i*4)*6,14,12,11,i%2?lime:moss)
  v.ball(8,0,120,14,13,9,lime)
})
writeFileSync(root+'objects.json',JSON.stringify({refs:[{turn:35,t:1.3},{turn:200,t:2.7},{turn:0,t:0}],background:[26,31,39],objects},null,1)+'\n')
