// Four planted steps service all eight movement directions. The firing
// shoulder remains on target, even on a diagonal retreat. One full cycle
// covers 56 units (28 per planted foot); a reversal retraces the same step.
import {stance,anatomy,sides} from '../rig/skeleton.mjs'
import {at,rot,orient} from '../rig/math.mjs'
const {cos,sin,PI,sqrt,min,max}=Math
export const stride=56
export function footwork(axis,u){
 const a=anatomy.vigil
 const yaw=axis*PI/4
 const lateral=sin(yaw),front=cos(yaw),t=2*PI*u
 const sway=sin(t),step=cos(t*2)
 const hips=[1.29*sway,-.62*front*sway,39.7-.98*step,
    .22-.158*front*cos(t)+.15*lateral,.026,-.036*sway]
 const basis=orient(hips.slice(0,3),...hips.slice(3))
 const feet=sides.map((s,i)=>{
   const q=(u+.5*i)%1
   const lift=max(0,-sin(2*PI*q))
   // The stance boot is translated linearly backwards in actor space.
   // The other passes it on a shallow ellipse without clipping the knee.
   const k=q<.5?.25-q:(-.25+(1-cos((q-.5)*2*PI))*.25)
   const slide=stride*k
   const strideX=slide*lateral
   const strideY=slide*front
   const r=.2-s*.37-.24*lateral
   const toe=lift*(.41+.36*sin(2*PI*(q+.25)))
   const foot=[s*(7.6+lift*1.6)-strideX, strideY+s*(3.3+6.78*lateral),
                4.65+lift*6.33+sin(toe)*6.7]
   const hip=at(basis,s*a.hip)
   const flat=(hip[0]-foot[0])**2+(hip[1]-foot[1])**2
   hips[2]=min(hips[2],foot[2]+sqrt(max(0,(a.thigh+a.shin-.06)**2-flat))-(hip[2]-basis.p[2]))
   return [foot,r,toe,0,rot([s*.48,1,.05],r)]
 })
 const hands=sides.map(s=>[[s*16,6,-18]])
 return stance('vigil',{hips,feet,hands,body:[0,.13],look:[0,0]})
}