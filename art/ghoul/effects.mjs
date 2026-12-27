// Matching voxel silhouettes for the Grasp, the shadow flame and the Wail.
// Materials below the emissive threshold stay black even against a lit floor.
import {sculpt,swatch} from '../volume.mjs'
import {readFileSync,writeFileSync} from 'node:fs'
const root='assets/ghoul/'
export function effects(objects){
 const {cos,sin,PI}=Math
 const ink=swatch('070817 101126 161939 292455 403381 6568b0')
 const mist=swatch('231f55 3b3883 5252ac 7d69e1 abb1ff')
 const ice=swatch('1d6ba5 1894ba 62dfeb c2fff9')
 const lit=0xfffeff
 function asset(id,w,h,count,draw){
  const v=sculpt(w,h,count),file='sheets/'+id+'.png'
  draw(v)
  v.png(root+file)
  objects.push({id,w,h,count,view:192,pos:[96,128],indexed:true,shadowSlice:0,lightScale:1,loop:1,fps:1,rate:120,solid:0,parts:[],paints:[{
   blink:[],parts:[],emissive:[lit,ice[2],ice[3],mist[4]].map(c=>[c>>16,(c>>8)&255,c&255]),frames:[file]}]})
 }
 asset('gh-talon',38,68,46,v=>{
   v.loft([[0,1,-1,12,10],[13,1,-7,9,10],[27,0,-8,7,7],[37,-1,-5,9,8],[49,-2,2,6,6],[55,-2,11,4,4],[59,0,24,0.6,0.8]],ink,1.37)
   v.chain([[-9,-4,1,1.9],[-6,-11,15,1.5],[-5,-10,28,1],[-8,-5,37,1.4],[-6,1,47,1.5],[-4,12,55,1],[-1,24,59,0.6]],mist)
   v.chain([[5,0,38,1],[2,5,47,1.1],[1,12,53,1.3],[0,24,59,0.7]],ice)
   v.rod([1,-7,28],[4,-23,41],5,0.45,ink)
   v.rod([5,-6,9],[9,-19,23],4,0.6,mist)
 })
 asset('gh-flame',26,28,26,v=>{
   v.chain([[0,1,4,4.7],[-2,1,9,5],[-4,2,14,4],[1,0,22,3],[3,0,27,2],[-2,1,34,0.48]],ink)
   v.chain([[-4,1,4,1.5],[-7,1,13,1.3],[-1,0,21,0.8],[1,0,25,0.4]],mist)
   v.chain([[-1,-1,7,2.1],[4,-3,12,1.2],[6,-4,18,0.5]],ink)
   v.rod([-4,1,5],[-7,2,11],0.8,0.6,ice[2])
 })
 asset('gh-echo',180,180,8,v=>{
   for(let j=0;j<12;j++){
    const p=(u,r,z,w)=>[cos(u+j*PI/6)*r,sin(u+j*PI/6)*r,z,w]
    const path=[]
    for(let i=0;i<22;i++){
     const u=i/21
     path.push(p(u*0.49,71+u*5,3+sin(u*PI)*3,0.5+u*0.95))
    }
    v.chain(path,lit)
    v.chain([p(0.39,68,1,0.52),p(0.49,74,5,0.96),p(0.50,83,8,0.6)],lit)
   }
 })
}
if(process.argv[1]?.endsWith('/effects.mjs')){
 const file=root+'objects.json',manifest=JSON.parse(readFileSync(file))
 manifest.objects=manifest.objects.filter(o=>!['gh-talon','gh-flame','gh-echo'].includes(o.id))
 effects(manifest.objects)
 writeFileSync(file,JSON.stringify(manifest,null,2)+'\n')
}
