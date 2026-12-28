import {dz} from '../volume.mjs'

// X spans the blade. +Y is travel. Wind peels back from a bright, solid
// leading edge. Keep these dimensions in sync with wind/crescent.rs.
export const halfWidth=240
export function pressureWave(v,u,{cream,peach,pink,white,rose,berry,blush}){
  const {PI,sin,cos}=Math, phase=u*2*PI, z=14*dz
  const lag=t=>70*t*t+26*t**6
  const stroke=(n,fn,c)=>v.chain(Array.from({length:n+1},(_,i)=>fn(i/n)),c)

  // The hollow between the horns must stay open, even from directly above.
  for(const [dy,dz0,r,c] of [
    [-8,-1,11,berry],[-6,0,12,rose],[-4,1,10,pink],[0,3,8,blush],
    [2,4,5,peach],[4,5,2.9,white]
  ]){
    stroke(192,k=>{
      const t=k*2-1,b=1-t*t
      return [halfWidth*t,-lag(t)+b*dy,z+dz0*b+3*sin(7*t+phase),.7+r*b]
    },c)
  }
  for(const s of [-1,1]){
    // Cutouts between the main blade, the streaming wisps, and a thin
    // overpressure arc make its forward direction legible from either side.
    for(const [i,c] of [rose,blush,peach].entries()){
      stroke(76,t=>{
        const w=sin(PI*t), x=.06+.87*t
        return [s*halfWidth*x,-lag(x)-7-(17+12*i)*w+3*sin(11*t+phase),
          z+6*cos(9*t+phase+2*i)+s*5*w,.54+(4.2-i)*w]
      },c)
    }
    stroke(68,t=>{
      const x=.91*t,b=1-x*x
      return [s*halfWidth*x,-lag(x)+16*b+2*sin(8*t+phase),z+5*b,1.68*b+.44]
    },cream)
    // Contrarotating eddies sit on the trailing edge of each wing.
    for(const [y,r,c] of [[-2,3.9,pink],[0,1.8,white]]){
      stroke(52,t=>{
        const a=PI*(.23+2.11*t)+.22*sin(phase),d=23*(1-t)+4
        return [s*(halfWidth*.52+cos(a)*d),-57+sin(a)*d+y,z+4*cos(a+phase),.53+r*(1-t)]
      },c)
    }
    for(let i=0;i<9;i++){
      const t=(i/9+u)%1, x=.19+t*.75
      v.ball(s*halfWidth*x,-lag(x)+8,z+6+sin(x*14)*3,1.8+1.4*sin(PI*t),1.38,1.4,white)
    }
  }
}

// A pair of tapered streamers per wing. The wave moves through them.
// Give the two sides different phases so the folds never line up.
export function slipstream(v,u,{peach,pink,blush}){
  const {PI,sin,cos}=Math, phase=u*2*PI
  for(const side of [-1,1]){
    const path=(t,offset)=>{
      const a=10*t-phase+side, wave=sin(PI*t)
      return [side*5*wave+5*sin(a)*t,53-t*(side<0?108:78),
        5*dz+offset+3.2*cos(a)*wave,(.55+2.2*(1-t))*(1-.4*t)]
    }
    v.chain(Array.from({length:50},(_,i)=>path(i/49,0)),side<0?pink:blush)
    v.chain(Array.from({length:28},(_,i)=>path(i/49,1.1)),peach)
    for(let i=0;i<3;i++){
      const t=(i/3+u)%1, [x,y,z]=path(t,0)
      v.ball(x+side*(5+3*t),y,z,1.5-t,3.6-2*t,1.4-t,blush)
    }
  }
}
