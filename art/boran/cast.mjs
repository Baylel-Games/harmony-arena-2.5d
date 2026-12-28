// Attack clips with four matched entries from the gallop. Keep the
// canonical clip's timing, wrist constraints and chain at the join.
import {cycle,gait,transition} from './fists.mjs'
import {simulate,settle} from './chain.mjs'
import {solve} from './motion.mjs'

const fps=60
const sample=(n,fn)=>Array.from({length:n},(_,i)=>fn(i))
export function take(poses,start,end){
  const links=simulate(poses,fps,false,{start,end})
  for(let i=1;i<poses.length-1;i++)for(const [j,l] of poses[i].limbs.entries())
    settle(links[i][j].joints,[l.pin,l.wrist,l.fist],[])
  links[0]=start
  links[poses.length-1]=end
  return {poses,links,fps}
}
export function cast(name,storm,last,join,action,pose=solve,hand){
  const rest=cycle(storm,'idle').links[0],run=cycle(storm,'run')
  const poses=sample(last+1,f=>pose(action(f,storm)))
  const out={[name]:take(poses,rest,rest)}
  for(let q=0;q<4;q++){
    const offset=q*run.poses.length/4
    const frames=sample(join+1,f=>{
      const src=gait(storm,'run',(offset+f)/run.poses.length),dest=action(f,storm)
      const p=transition(src,dest,f/join,poses[join].limbs)
      if(hand)for(const [j,l] of p.limbs.entries())hand(l,dest.limbs[j],f/join)
      return pose(p)
    })
    const clip=take(frames,run.links[offset],out[name].links[join])
    clip.poses.pop()
    clip.links.pop()
    out['run-'+name+(q?'-'+q:'')]=clip
  }
  return out
}
