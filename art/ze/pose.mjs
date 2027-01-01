// +Y is forward, height is in world units. Keep the stride phases in sync
// with the practice controller. A key at u=1 closes each locomotion cycle.
const {PI, sin, cos, abs, max, min, hypot} = Math
const tau = PI * 2
export const add = (a,b) => a.map((x,i)=>x+b[i])
export const sub = (a,b) => a.map((x,i)=>x-b[i])
export const mul = (a,s) => a.map(x=>x*s)
export const mix = (a,b,t) => add(mul(a,1-t),mul(b,t))
export const unit = a => mul(a,1/(hypot(...a)||1))
export const cross = ([x,y,z],[a,b,c])=>[y*c-z*b,z*a-x*c,x*b-y*a]
export const rotate = (p,yaw,lean=0,roll=0)=>{
  const [x,y,z]=p, r=x*cos(roll)-z*sin(roll), h=x*sin(roll)+z*cos(roll)
  const d=y*cos(lean)+h*sin(lean)
  return [r*cos(yaw)-d*sin(yaw),r*sin(yaw)+d*cos(yaw),h*cos(lean)-y*sin(lean)]
}
const clamp = t=>max(0,min(t,1))
const smooth = t=>clamp(t)**2*(3-2*clamp(t))
const ramp = (t,a,b)=>smooth((t-a)/(b-a))
const bump = (t,a,b,c)=>ramp(t,a,b)*ramp(t,c,b)
export const clips = [
  ['idle',2,33],['walk',.72,21],['run',.4,17],['rush',.35,17],
  ['dash',.18,11],['jump',.60,19],['slash-1',.23,13],['slash-2',.23,13],
  ['slash-3',.23,13],['slash-4',.41,19],
  ['swing-left',.65,13],['swing-right',.65,13]
]

// The lead paw trails the chest turn. A short recovery lets the player
// take a single swipe or hold through to a two-handed X-shaped finish.
export function pose(name,u) {
  const t=u*tau, walk=name==='walk', run=name==='run', rush=name==='rush'
  const move=walk||run||rush, beat=Number(name.split('-')[1]||0)
  const running=run||rush
  const air=name==='jump'?bump(u,0,.42,1):0
  const dash=name==='dash'?bump(u,0,.38,1):0
  const rest=name==='idle'
  const bank=name==='swing-left'?-1:name==='swing-right'?1:0
  const breath=rest?sin(t):0
  const recoil=beat?bump(u,0,.20,.45):0
  const hit=beat?bump(u,.20,.51,.86):0
  const settle=beat?bump(u,.46,.71,1):0
  const sign=beat===2?1:-1, both=beat===4
  const sway=move?sin(t):0
  const rise=running?2.5* -cos(2*t):walk?-.8*cos(2*t):0
  const twist=(both?0:sign)*(-.5*recoil+.46*hit+.77*settle)
  const lean=rush?1.28+.13*cos(t):run?.45:walk?.17:.035+.84*dash+.23*air+.28*hit+.19*settle-.13*recoil
  const yaw=twist-(rush?.08:.19)*sway+.06*breath
  const hips=[-sway*.94,rush?-13:3*dash+4*hit-1.3*recoil,13+rise+.49*breath-3*dash-1.65*hit+.9*recoil+air*1.5]
  const body=(x,y,z)=>add(hips,rotate([x,y,z],yaw,lean-.26*abs(bank),.048*sway-.27*bank))
  const neck=body(0,0,24)
  const headCenter=add(neck,[0,2+5*lean,10-4*lean+.4*breath])
  const nod=.05*(move?cos(2*t):breath)+.11*hit-.12*recoil+lean*.12
  const head=(x,y,z)=>add(headCenter,rotate([x,y,z],yaw*.32,nod,-.07+.05*breath-.04*sway+.14*twist))
  const sides=[-1,1].map(s=>{
    // The hind feet push back in stance and recover in a high arc.
    const phase=rush?t+s*.44:t+(s<0?0:PI)
    const lift=move?max(0,cos(phase)):0
    const step=move?(rush?15:run?12:7)*sin(phase):0
    const foot=[s*(6+2.5*hit),step+(rush?-13:0)+s*(dash*11+air*7)-s*sign*hit*4,
      1.6+(running?9:4)*lift+air*(s<0?6:10)+dash*(s<0?4:0)]
    if(bank) {
      foot[0]-=bank*(8+2*cos(t))
      foot[1]=s*bank*6-6
      foot[2]+=6+3*s*bank+1.5*sin(t)
    }
    const hip=body(5*s,-1,0)
    const knee=add(mix(hip,foot,.46),[s*1.1,3.5+lift*3,1+lift*2])
    const ankle=add(foot,[0,-2,1.3+lift])
    const shoulder=body(s*7,0,19)
    let paw=body(s*17,4,9.6+.42*breath)
    let direction=unit([s*.73, .67, -.63])
    if (rush) {
      const phase=t+PI+s*.44
      paw=[s*9,19+12*sin(phase),4.7+7*max(0,cos(phase))]
      direction=unit([s*.06,1,-.34])
    } else if (move) {
      const forward=-s*sway
      paw=add(shoulder,[s*(6+abs(sway)*2),3+forward*(run?15:10),-11+forward*forward*5+(run?4:2)*forward])
      direction=unit([s*.48,forward*1.35+.22,-.59])
    }
    paw=mix(paw,[s*21,7+s*4,33+s*7],air)
    paw=mix(paw,[s*15,-11+s*5,19+s*3],dash)
    direction=mix(direction,[s*.35,-1,.12],dash)
    if(bank){
      // Cable socket is fixed relative to the body pivot. The trailing arm
      // and rear leg counterbalance the inward pull through the turn.
      if (s===bank) {
        paw=[s*7,17,34]
        direction=[0,1,.04]
      } else {
        paw=add(shoulder,[s*13,-7+3*cos(t),-5+4*sin(t)])
        direction=[s*.85,-.45,-.2]
      }
    }
    if (beat) {
      const lead=s===sign || both
      const level=beat===3?1:-1
      if (lead) {
        const span=both?1:.94
        const swipe=ramp(u,.22,.71)
        const angle=(1.24-2.15*swipe)*s
        const arc=[sin(angle)*18,cos(angle)*18,level*(swipe-.45)*(both?34:21)]
        const target=add(shoulder,arc)
        paw=mix(paw,add(shoulder,[s*14,-6,-level*10]),recoil)
        const cut=bump(u,.16,.42,.98)
        paw=mix(paw,target,cut)
        direction=mix(direction,[sin(angle-.38*s)*span,cos(angle-.38*s),level*.19],cut)
      } else {
        paw=mix(paw,add(shoulder,[s*9,-11,-8]),bump(u,.15,.59,1))
        direction=mix(direction,[s*.56,-.8,-.2],bump(u,.12,.62,1))
      }
    }
    const elbow=add(mix(shoulder,paw,.47),[s*2.6,-3.7,rush?1.4:-2.1])
    const flick=rest?bump(u,s<0?.19:.62,s<0?.23:.68,s<0?.33:.8):0
    const flare=(s<0?.54:.91)+.045*breath+.09*sway-.32*flick+.12*hit
    const fold=(rush?1.26:run?.8:walk?.34:.03)+.08*sin(t*2+s)*Number(move)+.26*air+1.14*dash+.4*hit
    // Local longitudinal axis follows the ear. The tip bends back a
    // little more than its base, including a delayed spring on landing.
    const ear=(x,y,z)=>{
      const sweeps=(fold+abs(bank)*(.69+.13*sin(t+s)))*(.83+.17*z/27)
      const r=rotate([x,y,z],0,-sweeps,s*-flare)
      return head(8*s+r[0],r[1]-1,r[2]+5)
    }
    return {s,foot,hip,knee,ankle,shoulder,elbow,paw,direction:unit(direction),ear,tether:s===bank}
  })
  return {body,head,hips,sides,rush,blink:rest?bump(u,.42,.46,.50):0,
    tail:sin(t+.34)+.8*sway,lean,claw:rush?.05:1-.56*dash}
}
