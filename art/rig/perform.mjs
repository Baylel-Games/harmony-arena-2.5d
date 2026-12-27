import {tau,ease,curve} from './math.mjs'
import {step,descend,leap} from './gait.mjs'
import {fight} from './fight.mjs'
import {stance,join,take} from './skeleton.mjs'
const {cos,sin,PI}=Math
const rootFoot=[[-9.16,-11.32,4.52],.88,0,0,[-.69,.75,.03]]
const leadFoot=[[8.33,10.48,4.52],.045,0,0,[.06,1,0]]
const guardR=[[-8.33,12.85,.45],[-.65,-.39,-1]]
const guardL=[[8.48,20.18,-.34],[.59,-.34,-1]]
const ready={hips:[-.9,-.85,43.21,.52,.06,-.016],body:[.61,.124,-.012],look:[.032,-.079,-.055],
  feet:[rootFoot,leadFoot],hands:[guardR,guardL]}
function idle(hero,u){
  const t=u*tau,s=sin(t),q=sin(t-.64),wave=cos(t*2-.38)
  // Boxer rhythm: slow weight shift across the stance, off-beat breath,
  // soft knees, a leading wrist feint and a following shoulder.
  const beat=sin(2*t-.44),hop=sin(4*t+.13),load=.72*beat+.28*hop
  const hips=[-.9+1.11*s,-.85+1.84*s,43.21+.91*load,.52+.061*q,.06+.019*wave,-.016-.024*s]
  const body=[.61+.083*sin(t-.95)+.032*beat,.124-.032*s-.041*load,-.012+.033*q]
  const look=[.032+.038*sin(t-1.8),-.079+.032*sin(2*t-1.2),-.055+.024*s]
  const hands=[[[-8.33+.44*q,12.85+.68*beat,.45+.77*wave],guardR[1]],
    [[8.48+.74*wave,20.18+1.54*sin(t-.52)+1.03*load,-.34+1.15*cos(2*t-1.1)],guardL[1]]]
  return stance(hero,{hips,body,look,feet:ready.feet,hands})
}
const neutral=h=>stance(h,ready)
export function perform(hero,key,u){
  const t=u*tau,run=key==='run'
  let pose,ground='plant',wind={back:.02,side:.24*sin(t-.72),flick:.57*sin(t-.9)+.22*cos(2*t),drop:0}
  if(key==='stride'){
    // A small 2D transition table: 16 foot phases at each of four
    // in-between weights. The engine can stop on either foot at any time.
    const index=Math.round(u*63),phase=index%16/16,amount=(1+Math.floor(index/16))/5
    pose=join(hero,neutral(hero),take(hero,'stride',phase*15),amount)
    ground='run'
    wind={back:amount*.92,side:.19*sin(phase*tau+.47),flick:.76*sin(phase*2*tau-1.24),drop:0}
  }else if(key==='idle')pose=idle(hero,u)
  else if(key==='walk'){
    pose=step(hero,ready,u)
    wind={back:.22,side:.24*sin(t-.71),flick:.64*sin(2*t+.45),drop:0}
  }else if(key==='jump'){
    pose=leap(hero,ready,u);ground='air'
    wind={back:.58*sin(PI*u),side:.18*sin(t-.4),flick:.76*sin(t-.9),drop:-.46*cos(PI*u)}
  }else if(key==='land'){
    pose=descend(hero,ready,u)
    wind={back:.23*sin(PI*u),side:.24*sin(t-.6),flick:.56*sin(t),drop:.47*cos(PI*u)*ease(1-u,0,.81)}
  }else if(run){
    pose=take(hero,'stride',u*15)
    ground='run';wind={back:.92,side:.19*sin(t+.47),flick:sin(2*t-1.24)*.95,drop:.02}
  }else if(key==='knock'||key==='getup'){
    ground='ground'
    if(key==='knock'){
      const input=take(hero,'stagger',curve(u,[0,0],[.15,4],[.45,12],[.62,17.4],[.78,22],[1,31.2]))
      pose=join(hero,neutral(hero),input,ease(u,0,.15))
    }else{
      const input=take(hero,'rise',curve(u,[0,0],[.15,13],[.4,25],[.64,36],[.9,48],[1,53]))
      pose=join(hero,input,neutral(hero),ease(u,.78,1))
    }
    const fall=key==='knock'?ease(u,.28,.63):1-ease(u,.17,.7)
    wind={back:0,side:.5*fall,flick:.43,drop:fall}
  }else ({pose,ground,wind}=fight(key,u,ready))
  return {...pose,ground,wind}
}
