// Three independent stacks keep the currents locked to the same 3D
// centre as the dancer turns. All paths are in world units, before tilt.
import {dz} from '../volume.mjs'
const {PI,cos,sin,abs}=Math
const TAU=2*PI, mid=38*dz

export function windSphere(effect,strand,{cream,peach,pink,white,rose,blush}){
  // Broad, tapered strokes follow the latitudes of a hollow shell.
  // Leave slivers of sky between them so the wand stays readable.
  effect('wind-shell',122,122,77,v=>{
    for(let row=0;row<23;row++){
      const tilt=(row/22-.5)*2.96
      const n=abs(tilt)>1.15?2:3
      for(let j=0;j<n;j++){
        const seed=row*2.39996+j*1.73
        const start=row*1.45+j*TAU/n
        const span=(1.58+.43*sin(4*seed))*(3/n)
        const point=(u,off=0)=>{
          const phi=tilt+.092*(u-.5)+off+.018*sin(seed+4*u)
          const a=start+u*span
          const r=54.2+.81*sin(seed+5*u)
          return [r*cos(phi)*cos(a),r*cos(phi)*sin(a),mid+r*sin(phi)]
        }
        const swatch=[blush,peach,cream,white,peach][(row*3+j)%5]
        strand(v,64,u=>[...point(u),.48+(2+.46*cos(seed))*sin(PI*u)**.74],swatch)
        if((row+j)%3===1){
          strand(v,48,u=>[...point(.19+.66*u,.04),.39+.82*sin(PI*u)],white)
        }
      }
    }
  })
  // A nearly vertical great circle. Paired filaments follow the turning
  // edge of the long stroke, then peel away before its tapered ends.
  effect('wind-meridian',124,124,77,v=>{
    const orbit=(a,r,k)=>{
      const tilt=1.14+k
      return [r*cos(a),r*sin(a)*cos(tilt),mid+r*sin(a)*sin(tilt)]
    }
    for(let i=0;i<2;i++){
      const point=(u,gap,k,weight)=>{
        const a=i*PI-.4+u*3.24
        return [...orbit(a,56+gap+.85*sin(a*3),k+.03*sin(a*2)),.35+weight*sin(PI*u)**.73]
      }
      strand(v,103,u=>point(u,-.65,0,2.37),pink)
      strand(v,103,u=>point(u,.27,.008,1.82),peach)
      strand(v,103,u=>point(u,.88,.013,1.14),white)
      strand(v,88,u=>point(.16+.83*u,-2.4,-.054,1.06),cream)
      strand(v,81,u=>point(.26+.67*u,2,.071,.68),blush)
    }
  })
  // Fast warm jet at the equator. Offset tails flare beyond the globe.
  effect('wind-jet',146,146,23,v=>{
    for(let i=0;i<3;i++){
      const spot=(u,off,h,w)=>{
        const a=i*TAU/3+2.29*u, r=56+off+3.3*sin(PI*u+.27)
        return [r*cos(a),r*sin(a),11*dz+h+2.15*sin(3*a)+2.4*(u-.5),
          .35+w*sin(PI*u)**.77]
      }
      strand(v,91,u=>spot(u,0,-1,4.7),rose)
      strand(v,91,u=>spot(u,1,.4,3.95),pink)
      strand(v,91,u=>spot(u,1.8,1,3.25),peach)
      strand(v,91,u=>spot(u,2.82,1.65,2.1),cream)
      strand(v,91,u=>spot(u,3.84,1.72,1.12),white)
      strand(v,67,u=>spot(.14+.82*u,9-6*u,6.8*(1-u),1.45),peach)
      strand(v,62,u=>spot(.11+.61*u,7*sin(PI*u),-7.4,1.15),blush)
      for(let j=0;j<8;j++){
        const a=i*TAU/3+j*.73,rad=61+(j*11)%9
        const r=.81+(j%3)*.38
        v.ball(cos(a)*rad,sin(a)*rad,11*dz+7*sin(a*4),r,r,r,j%2?cream:blush)
      }
    }
  })
}
