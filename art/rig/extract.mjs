// Optional refresh of the joint curves used for retargeting. The regular
// per-hero bake reads motion.json and needs neither UE nor external tools.
// Run after art/sample_roster.py from the repo root.
import {readFileSync,writeFileSync} from 'node:fs'
const load=id=>JSON.parse(readFileSync('out/roster/'+id+'.json','utf8'))
const names=Object.keys(load('star.bind'))
const joints=['pelvis','spine_05','neck_01','head',...['r','l'].flatMap(
  s=>['thigh','calf','foot','ball','upperarm','lowerarm','hand'].map(k=>k+'_'+s))]
const sources={
  stride:'AS_Radiant_Run_Fwd_600', leap:'star_Jump', aerial:'AS_Radiant_Volley_Kick',
  stagger:'star_knock_Launch_F', rise:'star_knock_GetUp_Supine'
}
const clips={joints}
for(const [id,source] of Object.entries(sources)){
  const {indices,frames,length}=load(source+'.pose')
  const slots=joints.map(name=>indices.indexOf(names.indexOf(name)))
  if(slots.some(i=>i<0))throw Error('Missing joints in '+source)
  // Same centimetre conversion as Starcaster. Keep only the trajectories
  // needed by the arm/leg and spine solvers. No mesh or texture dependency.
  const data=frames.map(f=>slots.map(i=>f[i].slice(0,3).map((v,k)=>
    Math.round(1000*(v-f[indices.indexOf(0)][k])*.465)/1000)))
  clips[id]={source,length,data}
}
writeFileSync(new URL('motion.json',import.meta.url),JSON.stringify(clips)+'\n')
