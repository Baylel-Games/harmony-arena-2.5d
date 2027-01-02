// Bake each pose to horizontal bottom-up Susuki XY slabs, never a camera image.
// Run from the repository root. See docs/ghoul.md for the source interchange format.
import {readFileSync as read, writeFileSync as write, mkdirSync} from 'node:fs'
import {load,setup,names} from './mesh.mjs'
import {master,settle} from './master.mjs'
import {ghoulStride} from './stride.mjs'
import {effects} from './effects.mjs'
import {tank,prepareTank,imp} from './minions.mjs'
import {sculpt,swatch,dz} from '../volume.mjs'
const {min,max,ceil,round,abs,hypot,floor}=Math
const root='assets/ghoul/'
mkdirSync(root+'sheets',{recursive:true})
const palette=swatch(read('art/voxelize.mjs','utf8').split('const palette=swatch(')[1].split(')')[0].match(/[0-9a-f]{6}/g).join(' '))
const channels=c=>[c>>>16,(c>>>8)&255,c&255]
const colors=palette.map(channels)
const clamp=(x,hi=255)=>max(0,min(hi,floor(x)))
const cache=new Uint32Array(1<<18)
function closest(r,g,b) {
  const idx = (clamp(r)>>2)*4096+(clamp(g)>>2)*64+(clamp(b)>>2)
  if (cache[idx]) return cache[idx]
  r = (clamp(r)&252)+2
  g = (clamp(g)&252)+2
  b = (clamp(b)&252)+2
  let best=Infinity, color=0
  for(let i=0;i<colors.length;i++){
    const c=colors[i], d=2*(r-c[0])**2+3*(g-c[1])**2+2*(b-c[2])**2
    if(d<best){best=d;color=palette[i]}
  }
  return cache[idx]=color
}
function shade(rgb, U, V, nx,ny,nz) {
  const i = (clamp(U*2048,2047) + 2048*clamp((1-V)*2048,2047))*3
  const r=rgb[i],g=rgb[i+1],b=rgb[i+2], lum=(r+g+b)/3
  const key=.79*nz-.48*nx+.34*ny, rim=max(0,(nx*.8-ny*.44+nz*.4-.48)*2)
  const light=(.84+.45*key+.25*rim)*1.04
  return closest((r*1.2-.2*lum)*light +6*rim,
                 (g*1.2-.2*lum)*light +8*rim,
                 (b*1.2-.2*lum)*light +16*rim+6)
}
function raster(mesh,points,size,path){
 const {faces,uv,rgb}=mesh,{w,h,count}=size
 const col=new Uint32Array(w*h*count),score=new Float32Array(col.length)
  const distance=(a,b)=>hypot(points[b]-points[a],points[b+1]-points[a+1],points[b+2]-points[a+2])
  // Sample every triangle at about two samples per world unit. Keep the
  // surface point nearest the voxel centre. UVs belong to corners, not vertices.
  for(let t=0;t<faces.length;t+=3){
    const a=faces[t]*6,b=faces[t+1]*6,c=faces[t+2]*6
    const steps=max(2,ceil(max(distance(a,b),distance(a,c),distance(b,c))*1.93))
    for(let i=0;i<=steps;i++)for(let j=0;j<=steps-i;j++){
      const u=i/steps,v=j/steps,l=1-u-v
      const interp=q=>points[a+q]*l+points[b+q]*u+points[c+q]*v
      const x=interp(0)+w/2,y=interp(1)+h/2,z=interp(2)/dz
      const X=floor(x),Y=floor(y),Z=round(z)
      if(X<0||Y<0||Z<0||X>=w||Y>=h||Z>=count)throw Error('Sample outside stack')
      const q=(Z*h+Y)*w+X
      const rank=1-(x-X-.5)**2-(y-Y-.5)**2-(z-Z)**2
      if(rank<=score[q])continue
      const coord=d=>uv[t*2+d]*l+uv[t*2+2+d]*u+uv[t*2+4+d]*v
      const nx=interp(3),ny=interp(4),nz=interp(5),mag=hypot(nx,ny,nz)||1
      col[q]=shade(rgb,coord(0),coord(1),nx/mag,ny/mag,nz/mag)
      score[q]=rank
    }
  }
  // Match AFOR's one-cell crack closure without cascading into the interior.
  for(let q=1;q<col.length-1;q++) if(!col[q]) {
    for(const d of [1,w,w*h])if(score[q-d]&&score[q+d]){
      col[q]=col[q-d]; break
    }
  }
 sculpt(w,h,count,{col,size}).png(root+path)
}
const actions=[
 {idle:40,run:24,walk:30,left:36,right:36,call:32,point:24,grasp:36,swarm:68,sink:14,rise:14,jump:34,scream:80,hit:16},
 {idle:40,run:30,punch:41,emerge:31},
 {run:24,burst:18}
]
const bones=[
 [[0,28,47],[-43,0,6],[43,0,6],[-42,2,20],[42,0,20],[0,28,44],[0,0,82]],
 // Head, striking knuckle, soles in -X/+X order. Imp core, then soles.
 [[14,19,84],[-32,22,22],[-27.9214,5.7238,.7392],[29.13,-14.4764,.7434]],
 [[0,7,40],[-27.6244,-5.7825,0],[29.3489,12.7161,.0441]]
]
const {refs,background}=JSON.parse(read('assets/roster/objects.json','utf8'))
const tracks={},objects=[]
function bakeClip(i,m,clip,n){
 const loop=['idle','run','walk'].includes(clip)
 const id=['gh-','be-','imp-'][i]+clip, scale=[.74,1.1,.26][i]
 const paths=[],marks=[],samples=[], animate=[master,tank,imp][i]
 let xx=0,yy=0,zz=0
 for(let f=0;f<n;f++){
  const pose=clip.endsWith('-ease')
    ? settle(animate,m,clip.split('-')[0],f)
    : animate(m,clip,f/(loop?n:n-1))
  const p=m.points.slice()
  for(let j=0;j<p.length;j+=6){
   const [x,y,z]=pose(p[j],p[j+1],p[j+2],j/6)
   xx=max(xx,abs(p[j]=x*scale)); yy=max(yy,abs(p[j+1]=y*scale))
   zz=max(zz,p[j+2]=max(0,z*scale))
  }
  samples.push(p)
  const sockets=bones[i].map(a=>pose(...a))
  if (id==='gh-run'||id==='gh-walk') {
    // Ankle positions use the leg label (the long claws share their X range).
    const leg=m.labels.indexOf(0)
    for (const x of [-31,31]) sockets.push(pose(x,-17,2,leg))
  }
  marks.push(sockets.map(a=>a.map(u=>round(u*scale*100)/100)))
 }
 const size={w:ceil(xx+1)*2,h:ceil(yy+1)*2,count:ceil(zz/dz)+1}
 if(size.w>4096||!Number.isFinite(xx+yy+zz))throw Error('Pose failed '+id)
 console.log(id,n,JSON.stringify(size))
 for(const [f,p] of samples.entries()){
  const path='sheets/'+id+'-'+f+'.png'
  paths.push(path)
  raster(m,p,size,path)
 }
 tracks[id]=marks
 objects.push({id,...size,indexed:true,paletteBank:13,view:256,pos:[128,180],shadowSlice:1,lightScale:1,loop:n/60,fps:60,rate:120,solid:10,parts:[],paints:[{emissive:[0x39dcff,0x7ceeff,0x9dfbff,0x56e7cd].map(channels),blink:[],frames:paths,parts:[]}]})
}
for(let i=0;i<3;i++){
 const mesh=load(names[i]);setup(mesh)
 if(i===1)prepareTank(mesh)
 for(const [clip,n] of Object.entries(actions[i]))bakeClip(i,mesh,clip,n)
 if(i===1)bakeClip(i,mesh,'run-ease',36)
}
const ghoul=load(names[0])
setup(ghoul)
for (const gait of ['walk','run']) bakeClip(0,ghoul,gait+'-ease',36)
effects(objects)
ghoulStride(objects,tracks)
write(root+'tracks.json',JSON.stringify(tracks)+'\n')
write(root+'objects.json',JSON.stringify({refs,background,objects},null,2)+'\n')
