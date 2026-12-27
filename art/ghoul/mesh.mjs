import {readFileSync as read} from 'node:fs'
const {abs}=Math
export const names=['Abyssal','Frostbone','Voidbone']
export function load(name){
 const d=read('out/ghoul/'+name+'.bin'),rgb=read('out/ghoul/'+name+'.rgb')
 if(rgb.length!==2048*2048*3)throw Error('Expected 2048-square RGB albedo for '+name)
 const u=(o,n)=>new Uint32Array(d.buffer,d.byteOffset+o,n)
 const f=(o,n)=>new Float32Array(d.buffer,d.byteOffset+o,n)
 const [n,k]=u(0,2),points=f(8,n*6),faces=u(8+n*24,k*3),uv=f(8+n*24+k*12,k*6)
 return {name,n,k,points,faces,uv,rgb}
}
// Below the shoulder line, use surface connectivity to distinguish long
// forearms from adjacent knees. A spatial cutoff alone tears the fingertips.
export function setup(mesh){
 const {faces,points:v,n,name}=mesh, seen=new Set(),adj=Array.from({length:n},()=>[])
 for(let b=0;b<faces.length;b++){
  let a=faces[b],c=faces[b%3===2?b-2:b+1]
  adj[a].push(c);adj[c].push(a)
 }
 let threshold={Abyssal:55,Frostbone:60,Voidbone:63}[name]
 const labels=new Int8Array(n).fill(-1)
 for(let i=0;i<n;i++){
 let ids=[],todo=[i]
 while(todo.length){let j=todo.pop();if(seen.has(j)||v[6*j+2]>threshold)continue;seen.add(j);ids.push(j);todo.push(...adj[j])}
 if(!ids.length)continue
 let x=0,y=0,z=0;for(let j of ids){x+=v[6*j];y+=v[6*j+1];z+=v[6*j+2]}
 x/=ids.length;y/=ids.length;z/=ids.length
 let isArm=name==='Abyssal'?(abs(x)>30&&y>-16):name==='Frostbone'?x<-24:abs(x)>19&&z>20
 for(let j of ids)labels[j]=isArm?1:0
 }
 mesh.labels=labels
}
