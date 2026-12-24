// Sample a compact additive bend and twist instead of baking a new copy of
// each attack, walk and jump for every direction of incoming damage.
// Run sample_roster.py -RosterReactionsOnly in the editor before this step.
import { readFileSync, writeFileSync } from 'node:fs'

const json = key => JSON.parse(readFileSync('out/roster/' + key + '.json', 'utf8'))
const names = Object.keys(json('fire.bind'))
const curves = []
const delta = (a,b) => a.map((v,i)=>v-b[i])
for (const tier of ['Medium','Heavy']) {
  for (const [direction,ax,ay] of [['F',0,-1],['B',0,1],['L',-1,0],['R',1,0]]) {
    const {frames,indices} = json('chest_'+tier+'_'+direction+'.pose')
    const index = name => {
      const i = indices.indexOf(names.indexOf(name))
      if (i<0) throw new Error('Untracked '+name)
      return i
    }
    const pose = frames.map(row=>{
      const [x,y,z] = delta(row[index('head')],row[index('pelvis')])
      const [dx,dy] = delta(row[index('upperarm_r')],row[index('upperarm_l')])
      return [x,y,z,Math.atan2(dy,dx)]
    })
    const angles = pose.map(p=>{
      const [x,y,z,r] = delta(p,pose[0])
      return [ax*x+ay*y, ax*y-ay*x, Math.atan2(Math.sin(r),Math.cos(r)),z]
    })
    // Time-warp contact to the first quarter of the response. The whole
    // recovery remains asymmetric, including the overshoot of the shoulders.
    const impact = angles.slice(0, Math.ceil(angles.length*.53))
    const peak = Math.max(...impact.map(k=>k[0]))
    const at = angles.findIndex(k=>k[0]===peak)
    if (peak<10 || at<=0) throw new Error(tier+' '+direction+' has no recoil')
    const keys = Array.from({length:17}, (_,i)=>{
      const f = i<=4 ? i*at/4 : at+(i-4)*(angles.length-1-at)/12
      const w = Math.max(0, Math.min(1,(16-i)/4))
      const [forward,side,twist,drop] = angles[Math.floor(f)].map((a,j)=>
        (a+(angles[Math.ceil(f)][j]-a)*(f%1))*w)
      const clamp = (x,k) => Math.min(k,Math.max(-k,x))
      return [clamp(forward/peak,1),clamp(side/peak,.65),
              clamp(twist,.55),clamp(-drop/peak,.7)].map(x=>+x.toFixed(5))
    })
    curves.push(keys)
  }
}
writeFileSync('assets/roster/recoil.json',JSON.stringify(curves)+'\n')
console.log('Baked',curves.length,'additive reaction curves')
