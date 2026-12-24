// Extract the original Susuki Field scenery (no characters or city packs).
// node art/meadow.mjs path/to/susuki/assets
import {join} from 'node:path'
import {readFileSync,writeFileSync,mkdirSync,copyFileSync} from 'node:fs'
import {sculpt} from './volume.mjs'
const source=process.argv[2]
const out='assets/meadow'
mkdirSync(join(out,'sheets'),{recursive:true})
const manifest=JSON.parse(readFileSync(join(source,'objects.json'),'utf8'))
manifest.objects=manifest.objects.filter(o=>/^(grass|pampas|maple|pine|rock|lantern|torii|shrine|fence|banner)(@|$)/.test(o.id))
for(const object of manifest.objects)for(const p of object.paints)
 for(const sheet of [...p.frames,...p.parts.flat()])copyFileSync(join(source,sheet),join(out,sheet))
// Flowers beside the paths, and tiny bright flecks following the staff.
function add(id,w,h,count,colors,emit,draw){
 const paints=colors.map((c,i)=>{
    const shape=sculpt(w,h,count),file='sheets/'+id+i+'.png'
    draw(shape,c);shape.png(join(out,file))
    return {frames:[file],parts:[],blink:[],emissive:emit?[[c>>16,(c>>8)&255,c&255]]:[]}
 })
 manifest.objects.push({id,w,h,count,view:32,pos:[16,19],loop:1,fps:1,rate:1,
   shadowSlice:count-1,lightScale:1,parts:[],paints,sway:id==='blossom'?.8:0})
}
add('blossom',16,16,10,[0xffd065,0xffeee0,0xff6856],false,({rod,ball},c)=>{
 for(const [x,y,z] of [[-3,1,7],[1,3,5],[2,-3,10]]){
   rod([0,0,1],[x,y,z],.85,.62,0x446030)
   ball(x,y,z,1.98,1.94,1.4,c)
   ball(x+.5,y+.5,z+.4,.91,.94,1.1,0xe8792a)
 }
})
add('spark',4,4,3,[0xffce52,0xff681f,0xffef9d],true,({ball},c)=>ball(.5,.5,0,.7,.7,.9,c))
add('dust',6,6,3,[0xefc88e,0xd59862,0xc0ad73],false,({ball},c)=>ball(0,0,0,1.65,1.65,1.15,c))
for(const prop of manifest.objects){
  if(prop.id.startsWith('maple'))prop.indexed=true
  if(/^(pine|shrine)/.test(prop.id)){prop.indexed=true;prop.paletteBank=8}
  if(/^(torii|lantern|fence)/.test(prop.id)){prop.indexed=true;prop.paletteBank=9}
  if(/^(rock|grass|banner)/.test(prop.id)){
    prop.indexed=true
    prop.paletteBank=prop.id.startsWith('banner')?11:10
  }
}
writeFileSync(join(out,'objects.json'),JSON.stringify(manifest)+'\n')
