// Code-drawn model. In a standing pose, boots fill z0–20, breeches 18–43,
// fitted wrap and sleeves 40–68, face 68–83, topknot 82–93.
// Drape, ribbon tails and the wand are built after posing the joints.
import {sculpt,dz,swatch} from '../volume.mjs'
import {add,sub,mul,mix,pitch,turn,pose,unit,cross} from './pose.mjs'
const {sin,cos,PI,round,abs,max,min,floor}=Math
const rose=swatch('56203c 862d51 b84664 d95770 f07984 fd968f ffc2ac')
const blush=swatch('77374d 9a475a b8616c d5797b f69087 ffa495 ffc2a6')
const pearl=swatch('725052 946960 c4947c eab89a ffdbb8 fff2d8 fff9f1')
const hair=swatch('474151 696171 968a8b bcaeaa d4c7c5 ece2d6 fff9ea')
const silk=swatch('141824 1d2734 26363e 324746 49615a 68796a 93a380')
const leather=swatch('1b1520 30212a 483038 633f3c 845743 b78159 dfac77')
const metal=swatch('352530 634138 9b6848 d39457 f2c679 ffe5ab fff6cf')
const skin=swatch('63353a 8e5044 b36b52 dc8867 eda17c ffc395 ffddb0')
const shade=swatch('371533 591f40 862c4c ac3751 d74861 f8737a fa9985')
const ember=0xff987b, shine=0xfff7db
export const emissive=[ember,shine]

// Sample at twice final resolution before writing the rotated, nearest
// gameplay voxel. Dense surface samples keep the wand solid at a diagonal.
function brush(out,place){
  const {w,h,count,col}=out
  let bone=(x,y,z)=>[x,y,z]
  const S=2, Z=56, best=new Uint8Array(col.length)
  const rig={col,place(x,y,z,c){
    const [a,b,hgt]=place(bone(x/S,y/S,z/S-Z))
    const i=floor(a)+w/2, j=floor(b)+h/2, k=round(hgt/dz)
    if(k<0)return
    if(i<0||i>=w||j<0||j>=h||k>=count)throw Error('Pose outside volume '+[a,b,hgt])
    const index=(k*h+j)*w+i
    const dx=a-floor(a)-.5,dy=b-floor(b)-.5,zoff=hgt/dz-k
    const score=round(128*(1-dx*dx-dy*dy-zoff*zoff))+(c===shine||c===ember?64:0)
    if(score>=best[index]){
      col[index]=c
      best[index]=score
    }
  }}
  const V=sculpt(512,512,256,rig)
  const xyz=([x,y,z])=>[x*S,y*S,(z+Z)*S]
  return {
    local(fn){bone=fn??((x,y,z)=>[x,y,z])},
    ball(p,x,y,z,c){V.ball(...xyz(p),x*S,y*S,z*S,c)},
    rod(a,b,r,s,c,flat=false){V.rod(xyz(a),xyz(b),r*S,s*S,c,flat)},
    chain(points,c){V.chain(points.map(p=>[...xyz(p),p[3]*S]),c)},
    loft(rings,c,power=2){V.loft(rings.map(([z,x,y,r,d])=>[(z+Z)*S,x*S,y*S,r*S,d*S]),
      typeof c==='function'?(x,y,z)=>c(z/S-Z):c,power)}
  }
}

function head(b,p){
  const {ball,loft,chain,rod}=b
  b.local(p.head)
  // Collar, neck, tapered chin, cheekbones, ears and earrings.
  rod([0,0,-6],[0,0,4],3.3,3.8,skin)
  loft([[-.7,0,3.4,1.6,1.6],[1.4,0,1,4,4.8],[5,0,.3,6.5,6.2],
    [9.5,0,0,6.6,6.6],[14,0,-1,4.5,4.4]],skin)
  for(const s of [-1,1]){
    ball([s*6,-.4,5.6],1.4,1.8,2,skin)
    rod([s*6.7,.1,4.5],[s*6.9,.1,1.6],.65,.38,metal)
    ball([s*6.9,.1,1.7],.83,.82,1,ember)
    rod([s*1.1,6.4,6.6],[s*4.5,5.4,7.5],.66,.62,0x30202d)
    rod([s*1.55,6.5,5.5],[s*4.1,5.7,6.1],.7,.58,0x402233)
    ball([s*2.7,6.3,5.5],.76,.68,.72,0x713944)
    ball([s*2.,6.78,5.4],.49,.55,.54,0xffe1ac)
  }
  rod([0,6,6.2],[0,7.25,4.2],.55,.75,0xffc08d)
  rod([-1,5.8,2.45],[1,5.8,2.45],.54,.48,0x9d4143)
  // Silver hair lifts off the nape into a high knot and two windswept bangs.
  ball([0,-2.5,9.5],7.65,6.8,7.35,hair)
  ball([0,-4.2,5.4],6.2,4.8,5.2,hair)
  for(const s of [-1,1]){
    chain([[s*5.2,3,9.4,2.1],[s*6.6,-.8,10.3,1.7],[s*4.3,-6,13.6,1.9],[s*1,-6,16.5,1.4]],hair)
    chain([[s*7,-1,6,1.1],[s*6.5,-5.4,9.6,1.2],[s*2.5,-7.7,14.6,.6]],hair[4])
    chain([[s*2,6.2,11,1.6],[s*5,5,10,1.65],[s*6.6,3.4,6.8,1.3],
      [s*6.8,4.2,3.9,1],[s*5.3,6.6,1+.5*p.flutter,.34]],hair)
  }
  chain([[-5,-1,12,2.7],[-2,4,12.6,2.6],[2,6.3,10.6,2.1],[5.7,5.45,8.3,1.28],[7.6,3,4,.4]],hair)
  chain([[-4,3.6,13.5,.72],[-1,6.5,13,.76],[4,6.1,10,.53]],hair[6])
  ball([0,-5.3,15.8],4.6,4,2.2,rose)
  ball([0,-6.6,19.2],5.9,5.25,4.8,hair)
  chain([[-4.6,-4.2,18.9,1.14],[-2,-3.2,21.3,1.26],[2.6,-3.2,22.6,1.26],[5,-5,20.6,.93]],hair[3])
  chain([[-4,-5.4,20,1],[-2.7,-6.1,22.5,1],[1.6,-6.6,22.7,1.3],[4.6,-6.6,20,.73]],hair[6])
  rod([-5.5,-4.6,15.8],[6,-5,17.1],.78,.58,metal)
  ball([-5.9,-4.4,15.8],1.5,1.4,1.45,rose)
  // Different frequencies and lengths keep the two ends distinct in profile.
  for(const s of [-1,1]){
    const len=s===1?20:31
    for(let j=0;j<3;j++){
      const path=[]
      for(let k=0;k<=14;k++){
        const t=k/14, f=sin(t*7+s+p.flutter)*t
        const x=-2+s*2.6+(-11+7*s+p.ribbon*.62)*t+t*3*f
        path.push([x+(j-1)*(.65+t*.52),-5-t*(len+p.speed*6),
          16.2-t*(6+2*s-p.speed*4)+3.6*f+(j-1)*cos(t*6),.82-.44*t**6])
      }
      chain(path,j===2?blush:rose)
    }
  }
  b.local()
}

function legs(b,p){
  const {rod,ball,loft}=b
  for(const {s,root,mid,ankle,flex,rot} of p.limbs){
    rod(root,mix(root,mid,.68),5.45,5.38,silk)
    rod(mix(root,mid,.55),mid,5.83,4.2,silk)
    rod(mix(root,mid,.76),mix(root,mid,.92),5.4,4.8,silk,true)
    rod(mid,ankle,3.94,2.65,leather)
    for(const [u,v,r,c] of [[.02,.145,4.88,leather],[.12,.17,4.58,metal],
      [.29,.38,4.14,leather],[.75,.83,3.54,leather],[.87,.94,3.19,metal]]){
      rod(mix(mid,ankle,u),mix(mid,ankle,v),r,r-.16,c,true)
    }
    ball(add(mid,[s*1.4,2,.2]),3,2.1,3.1,leather)
    b.local((x,y,z)=>add(ankle,turn(pitch([x,y,z],flex),rot)))
    loft([[-4,0,2.6,3.65,6.1],[-2.4,0,2.7,3.72,6.43],[-.7,0,2.4,3.56,6.2],
      [1,0,1,3.4,4.5],[4,0,0,2.9,3.2]],z=>z<-2.6?0x291926:leather,2.65)
    ball([0,6.5,-1.7],3.15,2.97,1.72,leather)
    rod([-2.6,4.1,-.25],[2.6,4.1,-.25],.68,.64,metal)
    b.local()
  }
}

// Folded cloth panels flare from the belt. Draw each panel as lofted ribs,
// so the two sides read as separate folds from above and from behind.
function drapery(b,p){
  b.local(p.belt)
  // The hem opens to nearly twice its normal radius in the turn. Fill
  // the space between ribs and let the cloth lag behind the waist.
  const ribs=p.spin?42:14
  for(const s of [1,-1]){
    for(let rib=0;rib<=ribs;rib++){
      const j=rib/ribs,i=round(14*j),a=j*2.58-.48,cs=cos(a),sn=sin(a)
      const length=21+12*cs+5*sin(PI*j*3+.65)+s*2
      const path=[]
      for(let k=0;k<=12;k++){
        const t=k/12, wave=sin(4*t+3*j+p.flutter)
        const shift=(p.ribbon*.56+wave*2.2-5.2)*t*t
        const flare=t*(6+3*wave+p.speed*3+11*p.spin)
        const xyz=[s*sn*(10+flare)+shift,-cs*(7+flare)-t*t*(10+p.speed*17),
          2-t*length+(p.speed*11+2*p.flutter+abs(p.ribbon)*.38+9*p.spin)*t*t]
        path.push([...(p.spin?turn(xyz,-.68*p.spin*t*t):xyz),1.35-.37*t])
      }
      b.chain(path,i<5?pearl[i%4===0?3:4]:i===5?metal:i%5===3?shade[4]:i<11?rose[4]:blush[5])
    }
    // Flying, forked tails on either side, clear of the boots.
    for(let j=0;j<4;j++){
      const path=[]
      for(let k=0;k<=13;k++){
        const u=k/13, wave=sin(6*u+.7*s+p.flutter*1.1)
        const xyz=[s*(8+u*(14+3*wave))+p.ribbon*u*.87,
          -3-u*(27+8*p.speed+3*s+j*1.4),2-u*(18+3*s-p.speed*7)+u*wave*4+(j-2)*.93]
        path.push([...(p.spin?turn(xyz,-.94*p.spin*u*u):xyz),1-u**5*.56])
      }
      b.chain(path,j===3?blush:rose)
    }
  }
  b.local()
}

function body(b,p){
  b.local(p.trunk)
  const {rod,ball,chain,loft}=b
  loft([[-4,0,0,8.8,6.4],[4,0,0,8.4,6.5],[9,0,0,7.9,6.6],
    [18,0,.3,10.3,7.5],[23,0,0,11.4,6.8],[26,0,0,7,5.9],[30,0,0,4.9,4.5]],pearl)
  // Double-breasted wrap, high collar and scarf.
  for(let i=0;i<5;i++){
    chain([[7,3,23-i,1.1],[4,6.4,21-i,1.3],[-2,7.4,16-i,1.2],[-7,4,10-i,1]],i===0?blush:pearl)
  }
  loft([[22,0,0,9,6.7],[26,0,0,6.3,5.7],[31,0,-.6,6.4,5.6]],shade)
  chain([[-9,-2,20,1.6],[-6,-6.5,19,2],[-1,-7.3,16,2],[6,-5.9,19,2.2],[9,-3,22,2.3]],rose)
  chain([[-8,-4.1,22,1.7],[0,-7.4,19.2,2.5],[8,-5,22,2.2]],blush)
  ball([0,-8.6,19],2,1,2.4,metal)
  for(let j=0;j<4;j++){
    chain([[-12,0,24-j,1.65],[-8,5,26-j,1.8],[-4,6,26-j,1.7],
      [2,7.3,23-j,1.5],[9,5,19-j,1.53],[11,1,17-j,1]],j===0?blush:rose)
    chain([[11,0,23-j,1.65],[6,-5.3,26-j,2],[0,-7.7,26-j,2],
      [-8,-6,23-j,1.85],[-12,-1,22-j,1.5]],j===2?shade:rose)
  }
  // Single scalloped bronze shoulder clasp anchors the shorter side.
  for(let j=0;j<3;j++){
    chain([[-5,-3,27-j*1.4,1.26],[-10,-4,27-j*1.5,1.36],
      [-14,0,25-j*1.5,1.8],[-12,5,23-j*1.6,1.32],[-8,5.6,22-j*1.5,.6]],j===1?leather:metal)
  }
  ball([-10,5.9,22.9],1.65,1.37,1.95,metal)
  ball([-10,7.1,22.9],1.1,.47,1.29,ember)
  b.local(p.belt)
  loft([[-4,0,0,9.4,6.9],[0,0,0,10.4,7.4],[6,0,0,9.2,7.9],[8,0,0,8.7,7.6]],silk)
  for(const j of [0,1]){
    chain([[-10,0,2+j*1.5,1.03],[-6,6.7,1+j*1.5,.9],[1,8,3+j*1.5,.94],
      [7,5.9,5+j*1.5,.9],[10,0,5.6+j*1.5,.7]],j?leather:metal)
  }
  ball([-2.4,8.3,3.4],2,1.1,2,metal)
  chain([[-2,9,3,1.27],[-4,10,-2,1],[-6,10.8,-7,1.4],[-9.7,10,-8,.5]],metal)
  b.local()
}

function arms(b,p){
  const {ball,rod,chain}=b
  for(const {s,shoulder,elbow,hand} of p.limbs){
    const fore=u=>mix(elbow,hand,u)
    rod(shoulder,elbow,4.6,4.15,blush)
    rod(shoulder,mix(shoulder,elbow,.59),5.4,6.1,rose)
    rod(mix(shoulder,elbow,.5),mix(shoulder,elbow,.84),6.3,5.65,blush,true)
    rod(mix(shoulder,elbow,.91),elbow,4.28,4.7,shade)
    rod(elbow,fore(.59),4.25,4.85,pearl)
    rod(fore(.47),hand,3.1,1.95,leather)
    for(const t of [.61,.87])rod(fore(t),fore(t+.095),3.28,3.1,metal,true)
    ball(hand,2.18,2.17,2,skin)
    if(s>0){
      // Bare, slightly cupped palm aligned to the moving forearm.
      const axis=unit(add(sub(hand,elbow),[1.2,1.2,1.5]))
      const side=unit(cross(axis,[-.32,0,1])), normal=cross(side,axis)
      const palm=(x,y,z)=>add(hand,add(mul(side,x),add(mul(axis,y),mul(normal,z))))
      rod(hand,palm(0,1.6,0),2.03,1.86,skin)
      for(const [i,len] of [2.65,3,2.65,2.1].entries()){
        const x=i-1.5
        rod(palm(x,1.34,0),palm(x*1.32,1.65+len,-.28*x-.48),.91,.63,skin)
      }
      rod(palm(-1,0,.45),palm(-2.84,2,.63),1.12,.78,skin)
    }else{
      const at=t=>add(hand,mul(p.wand,t))
      rod(at(-3.5),at(27),1.52,1.05,leather)
      rod(at(3),at(8),1.94,1.57,metal)
      rod(at(18),at(27),1.43,1.13,metal)
      ball(at(27.7),1.93,1.93,1.98,ember)
      ball(at(28),1.32,1.37,1.34,shine)
      for(const n of [-1,0,1])ball(add(hand,[n*1.05,1.52,-.03]),.82,1,1.63,skin)
    }
  }
}

export function frame(id,u,part='full'){
  const p=pose(id,u)
  const w=148,h=id==='wind-knock'||id==='wind-getup'?224:148,count=82
  const out={w,h,count,col:new Uint32Array(w*h*count),marks:p.marks}
  const b=brush(out,p.place)
  if(part!=='upper'){
    legs(b,p)
    drapery(b,p)
  }
  if(part!=='feet'){
    arms(b,p)
    body(b,p)
    head(b,p)
  }
  return out
}
