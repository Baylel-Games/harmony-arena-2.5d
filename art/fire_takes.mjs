// Distil the latest character-space joint samples for the original Scorch
// sculpt. Run after sample_roster.py when the UE clips change.
import {readFileSync,writeFileSync} from "node:fs"
const read=path=>JSON.parse(readFileSync(path+".json"))
const bind=Object.keys(read("out/roster/fire.bind"))
const bones=read("art/skills").bones
function take(name,rate){
  const c=read("out/roster/"+name+".pose")
  const joints=bones.map(b=>c.indices.indexOf(bind.indexOf(b)))
  if(joints.includes(-1))throw Error("Missing animated joint in "+name)
  const count=Math.ceil(c.length*rate)
  return {duration:c.length,poses:Array.from({length:count+1},(_,i)=>{
    const at=i/count*(c.frames.length-1)
    const a=c.frames[Math.floor(at)],b=c.frames[Math.ceil(at)]
    return joints.map(j=>a[j].slice(0,3).map((v,k)=>+(v+(b[j][k]-v)*(at%1)).toFixed(5)))
  })}
}
writeFileSync('art/inferno.json',JSON.stringify(take('AS_Scorch_InfernoFist',24))+'\n')
