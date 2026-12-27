'use strict'

const hang=require('./judgment-chain.cjs')
const {sub,mag,mix,sample,spline,ease}=require('../rig/math.mjs')
const {max,abs,hypot}=Math
const links=22,pitch=7.5,reach=links*pitch,ground=1.6

// Each guide follows the bend travelling from the handle to the weight.
// The three bottle centres pin the weight at ticks 40, 42 and 44.
function arc(impact){
  const [left,centre,right]=impact
  const keys=[
    [22,[-31,14,3],[-37,-15,3],[-14,-34,3],[21,-25,4],[40,7,10.7]],
    [24,[-45,11,7],[-46,-24,3],[-20,-44,3],[16,-34,4],[36,-2,10.7]],
    [26,[-53,-2,14],[-60,-31,3],[-36,-52,3],[-3,-48,3],[21,-29,10.7]],
    [28,[-63,-17,27],[-77,-45,6],[-67,-67,3],[-42,-76,4],[-14,-61,10.7]],
    [30,[-72,-25,42],[-97,-50,21],[-107,-76,4],[-85,-93,4],[-55,-81,11]],
    [32,[-78,-12,64],[-105,-25,49],[-129,-47,30],[-132,-72,17],[-104,-71,20]],
    [34,[-67,12,83],[-97,16,75],[-126,11,67],[-152,-6,57],[-151,-37,45]],
    [35,[-59,29,85],[-89,39,81],[-119,42,76],[-150,31,69],[-166,4,62]],
    [36,[-49,49,85],[-76,67,86],[-108,77,79],[-140,73,75],[-165,48,79]],
    [37,[-35,64,84],[-56,88,86],[-84,104,82],[-118,102,80],[-149,90,91]],
    [38,[-12,77,82],[-30,106,81],[-57,124,76],[-90,123,80],[-122,121,101]],
    [39,[3,84,79],[1,113,77],[-20,131,72],[-55,133,83],[-86,144,107]],
    [40,[13,80,77],[19,111,71],[0,132,72],[-29,140,88],left],
    [42,[29,82,69],[49,107,64],[49,133,72],[27,151,88],centre],
    [44,[41,80,66],[66,103,66],[85,130,75],[89,158,90],right],
    [45,[49,79,61],[77,97,62],[99,120,67],[110,150,82],[104,181,103]],
    [46,[57,75,54],[88,90,54],[114,111,59],[130,138,72],[136,168,93]],
    [47,[63,66,45],[94,80,40],[123,97,44],[146,119,57],[160,145,78]],
    [48,[66,58,32],[98,66,26],[129,78,29],[156,94,42],[178,115,60]],
    [50,[65,48,20],[97,47,10],[129,45,9],[160,48,17],[189,62,29]],
    [52,[57,43,20],[88,35,8],[120,29,3],[152,29,5],[179,34,10.7]],
    [55,[43,42,13],[71,35,3],[102,32,3],[134,36,4],[153,49,10.7]],
    [58,[26,48,11],[56,41,3],[89,42,3],[117,55,4],[120,82,10.7]],
    [61,[4,63,12],[35,61,3],[65,65,3],[87,82,4],[80,111,10.7]],
    [64,[-11,61,12],[16,71,3],[42,85,3],[55,110,4],[31,128,10.7]],
    [67,[-33,50,11],[-12,69,3],[6,92,3],[8,120,4],[-20,125,10.7]],
    [70,[-42,33,8],[-34,63,3],[-25,89,3],[-36,114,4],[-64,100,10.7]],
    [73,[-46,28,8],[-57,58,3],[-56,87,3],[-78,90,4],[-95,62,10.7]],
    [76,[-51,23,7],[-78,37,3],[-89,63,3],[-114,48,4],[-108,17,10.7]],
    [79,[-55,15,6],[-83,26,3],[-110,33,3],[-117,4,4],[-96,-22,10.7]],
    [82,[-55,10,5],[-84,14,3],[-101,-11,3],[-85,-42,4],[-62,-56,10.7]],
    [85,[-50,9,5],[-79,-4,3],[-83,-38,3],[-59,-59,4],[-25,-67,10.7]],
    [88,[-44,9,4],[-64,-14,3],[-56,-45,3],[-26,-60,4],[7,-58,10.7]],
    [91,[-37,11,3],[-50,-19,3],[-30,-44,3],[2,-51,4],[30,-34,10.7]],
    [94,[-32,13,3],[-40,-17,3],[-17,-36,3],[17,-34,4],[39,-9,10.7]],
    [98,[-31,14,3],[-37,-15,3],[-14,-34,3],[21,-25,4],[40,7,10.7]]
  ]
  return keys.map(([f,...points])=>[f,...points.flat()])
}

function resample(curve){
  const distances=[0]
  for(let i=1;i<curve.length;i++)distances.push(distances[i-1]+mag(sub(curve[i],curve[i-1])))
  let j=0
  const q=[curve[0]]
  for(let i=1;i<links;i++){
    const at=i/links*distances.at(-1)
    while(distances[j+1]<at)j++
    q.push(mix(curve[j],curve[j+1],(at-distances[j])/(distances[j+1]-distances[j])))
  }
  q.push(curve.at(-1))
  return q
}

// Match the available slack by varying the bow about the chord first.
// Then solve local length constraints with both sockets pinned.
function fit(curve){
  const a=curve[0],b=curve.at(-1)
  const line=curve.map((_,i)=>mix(a,b,i/links))
  const bowed=k=>curve.map((v,i)=>{
    if(!i||i===links)return v
    const q=mix(line[i],v,k)
    q[2]=max(ground,q[2])
    return q
  })
  let lo=0,hi=5
  for(let j=0;j<20;j++){
    const m=(lo+hi)/2,p=bowed(m)
    let sum=0
    for(let i=1;i<=links;i++)sum+=mag(sub(p[i],p[i-1]))
    if(sum<reach)lo=m
    else hi=m
  }
  const p=resample(bowed(hi))
  for(let k=0;k<1200;k++){
    let error=0
    for(let j=0;j<links;j++){
      const i=k%2?links-1-j:j,l=p[i],r=p[i+1]
      const x=r[0]-l[0],y=r[1]-l[1],z=r[2]-l[2],d=hypot(x,y,z)
      const s=(d-pitch)/max(1e-8,d)*(i===0||i===links-1?1:.5)
      error=max(error,abs(d-pitch))
      if(i){l[0]+=s*x;l[1]+=s*y;l[2]=max(ground,l[2]+s*z)}
      if(i<links-1){r[0]-=s*x;r[1]-=s*y;r[2]=max(ground,r[2]-s*z)}
    }
    if(error<.00015)break
  }
  return p
}

module.exports=function solve(frames,rest,impact){
  const passive=hang(frames,rest),keys=arc(impact)
  const path=frames.map(({f,marks},i)=>{
    const weight=ease(f,22,28)*(1-ease(f,90,98))
    if(!weight)return passive[i]
    const hand=marks[6],g=spline(f,keys)
    const controls=[[hand]]
    for(let j=0;j<5;j++)controls.push([g.slice(3*j,3*j+3)])
    const q=resample(Array.from({length:101},(_,k)=>sample(controls,k/20)[0]))
    const curve=q.map((v,j)=>mix(passive[i][j],v,weight))
    curve[0]=hand.slice()
    const strike=impact[(f-40)/2]
    if(strike)curve[links]=strike.slice()
    const d=mag(sub(curve[links],hand))
    if(d>reach-.1){
      if(strike)throw Error('Bottle beyond the reach of the chain: '+d)
      curve[links]=mix(hand,curve[links],(reach-.1)/d)
    }
    return fit(curve)
  })
  // Relax the moving joints in time, not the weight or the attachment.
  return path.map((p,j)=>{
    const f=frames[j].f
    if(f<=22||f>=98)return p
    const q=p.map((v,i)=>!i||i===links?v:mix(v,mix(path[j-1][i],path[j+1][i],.5),.57))
    return fit(q)
  })
}

module.exports.fit=fit
