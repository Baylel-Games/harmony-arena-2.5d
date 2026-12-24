// Silhouettes for Sandwhirl, Sand Cyclone and Sand Flurry. Dimensions here are
// in Susuki world pixels. Every object can be viewed from either camera tilt.
import {swatch} from './volume.mjs'
const {sin,cos,PI}=Math
const bed=swatch('693332 8f4b29 b96928 d99236 f8bc58')
const surf=swatch('a25526 ce7825 e59836 f3b445 ffc95c ffe492')
const flash=0xffef99, milk=0xffffe2, saffron=0xffbd36
const aqua=0x5ffadb, breeze=0xbffff1
const wind=swatch('176566 189187 40bdac 6ce5c0')
const ink=swatch('211933 351f40 652f41 93393a')
const glow=[milk,flash,saffron,aqua,breeze]

export function moves(asset){
  // A low rolling bow wave. The crest folds back over a packed dark bank.
  // The channels run down the length of the cast rather than around the hero.
  for(let n=0;n<6;n++){
    const t=n*PI/3
    asset('dune-'+n,112,158,38,({loft,ball,chain})=>{
      loft([[0,0,-1,36,47],[5,0,0,33,45],[10,0,5,26,34],[17,0,18,18,16],[19,0,19,10,8]],bed)
      for(const s of [-1,1]){
        for(let j=0;j<5;j++){
          const path=[],lip=[],phase=t+s*1.5+j*0.68
          for(let k=0;k<=27;k++){
            const u=k/27
            const a=phase-9*u
            const arc=sin(PI*u)
            const x=s*(2+u*(37-j*4.4)+9*arc+2*sin(a)*arc)
            const y=46-110*u+3*j*arc-2*j
            const z=4+arc*(8+3*j+6*cos(PI*u)+4*sin(a))
            const r=1+arc*4.5+3*(1-u)
            path.push([x,y,Math.max(r,z),r])
            lip.push([x+s*2,y,Math.max(r,z)+r-0.8,0.65+1.35*arc])
          }
          chain(path,j%2?bed:surf)
          chain(lip,j===0||j===3?flash:surf[5])
        }
        // Slender ejected streamers break away from the curling front.
        for(let j=0;j<4;j++){
          const a=t+2*j+s*1.3
          const x=s*(19+j*4)
          const z=24+5*sin(a)+j*2
          chain([[x,17,8,6],[x+s*2,9,z-7,5],[x+s*5,-6,z,3.8],
                 [x+s*7,-23,z+4*cos(a),1.9],[x+s*9,-37+6*sin(a),z-6,0.4]],surf)
          ball(x+s*9,-42+6*sin(a),z-8,1.8,2.4,1.8,flash)
        }
      }
      // Rolled lip of the dune. Step successively lighter ridges up the face.
      for(let j=0;j<3;j++){
        const edge=[]
        for(let i=-16;i<=16;i++){
          const u=i/16,high=1-u*u,wave=sin(t-4*u-j*1.6)
          const z=4+high*(7+j*6+wave*2.9)
          edge.push([u*(39-2*j),4+high*(44-j*5)+wave*2,z,1+high*3.2])
        }
        chain(edge,j===1?bed:surf)
        chain(edge.map(([x,y,z,r])=>[x,y+1,z+r*.88,r*.41]),j===2?flash:surf[4])
      }
    },glow)
  }
  asset('furrow',48,76,10,({chain})=>{
    chain([[-6,32,1,1],[-4,10,3,3],[2,-10,5,4],[12,-34,2,1]],bed)
    chain([[-6,32,2,0.8],[-4,10,6,1.7],[2,-10,9,1.2],[12,-34,3,0.6]],surf[5])
  },[])
  // A length of silk with two differently coloured faces. Link short
  // sections along a world-space curve from the launch point to the heels.
  asset('silk',14,34,8,({rod})=>{
    rod([0,0,4.5],[0,13,4.5],3.5,3.25,wind)
    rod([-1,0,6],[-1,13,6],1.85,1.55,aqua)
    rod([1,0,5],[1,13,5],1.4,1.3,breeze)
  },glow)
  asset('plume',20,48,9,({chain})=>{
    chain([[-3,-20,4.5,0.6],[0,-3,4.5,2.9],[1,6,4.5,3.6],[-3,20,4.5,0.4]],wind)
    chain([[-3,-19,6,0.6],[-1,2,7,1.6],[-3,18,6,0.6]],breeze)
  },glow)
  // A cut lies along local X. The warm and dark lips part for a few
  // frames, leaving a white-hot filament at the edge.
  asset('rift',204,20,14,({chain})=>{
    chain([[-92,0,9,0.4],[-44,0,9,5.6],[14,0,9,7],[79,0,9,0.7]],ink)
    chain([[-78,0,12,0.7],[2,0,13,4.7],[90,0,9,0.5]],saffron)
    chain([[-91,0,6,0.7],[-12,0,6,2.7],[70,0,9,0.7]],saffron)
    chain([[-99,0,9,0.55],[-20,0,9,3.8],[45,0,9,3.6],[100,0,9,0.5]],milk)
    chain([[-62,0,17,0.65],[-9,0,18,1.35],[33,0,16,0.6]],flash)
  },glow)
  asset('glint',48,12,33,({rod,ball})=>{
    for(const s of [-1,1]){
      rod([0,0,24],[s*22,0,24],3.5,0.45,saffron)
      rod([0,0,24],[0,0,24+s*23],3.5,0.45,flash)
      rod([0,-1,24],[s*16,-1,24],2.3,0.5,milk)
    }
    ball(0,0,24,4.8,4.8,5,milk)
  },glow)
}
