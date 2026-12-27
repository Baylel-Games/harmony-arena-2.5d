// Saya • Red Swallow. Run node art/saya.mjs at the repo root.
// The animations are selected by simulation phase. The number of baked
// samples therefore does not control how quickly any move can hit.
import {readFileSync,writeFileSync} from 'node:fs'
import {sculpt,swatch} from './volume.mjs'
import {build} from './rig/bake.mjs'
import {perform} from './rig/perform.mjs'

const root='assets/roster/'
const read=name=>JSON.parse(readFileSync(root+name+'.json','utf8'))
const manifest=read('objects'),tracks=read('tracks')
const objects=manifest.objects.filter(v=>!/^(fx-)?saya-/.test(v.id))
const clips={
  idle:[46,2.5],run:[36,164/252],walk:[26,56/66.15],stride:[64,.1],jump:[32,.85],land:[14,.25],
  jab:[20,.32],cross:[25,.41],stepjab:[20,.32],stepcross:[25,.41],dive:[15,.225],sweep:[26,.42],flip:[17,.27],
  guard:[22,.35],recover:[15,.25],counter:[20,.32],miss:[18,.32],
  throw:[15,.24],airthrow:[15,.24],dash:[12,.18],glide:[22,.40],drift:[22,.40],
  wheel:[35,.57],knock:[20,.56],getup:[20,.375]
}
for(const [key,[n,seconds]] of Object.entries(clips))
  build('saya',key,n,perform,{objects,tracks,seconds})
const D=[-1,1]
const red=swatch('350e28 600e29 9c1329 d1222a f43d27 ff6848 ff9681')
const gold=swatch('4f2524 7b3520 af6324 e6972c ffc750 ffe386 fff8c9')
// The projectile's direction matches facing(): its point follows local +Y.
{
 const w=12,h=34,count=6,id='fx-saya-feather',v=sculpt(w,h,count)
 const hot=0xffedb5
 for(const d of D){
  v.rod([0,-11,3],[d*4,-6,3],.9,1.3,red)
  v.rod([d*4,-6,3],[0,14,3],1.2,.35,red)
  v.rod([d*1,-10,3],[0,12,3],1.72,.52,gold)
 }
 v.rod([0,-15,3],[0,15,3],1,.76,hot)
 const file='sheets/'+id+'.png';v.png(root+file)
 objects.push({id,w,h,count,indexed:true,paletteBank:15,view:60,pos:[30,30],shadowSlice:0,lightScale:1,loop:1,fps:1,rate:120,solid:0,parts:[],paints:[{emissive:[[255,237,181]],blink:[],frames:[file],parts:[]}]})
}
const before=manifest.objects.map(v=>v.id)
objects.sort((a,b)=>(before.indexOf(a.id)+1||1e6)-(before.indexOf(b.id)+1||1e6))
writeFileSync(root+'tracks.json',JSON.stringify(tracks)+'\n')
writeFileSync(root+'objects.json',JSON.stringify({...manifest,objects},null,1)+'\n')
