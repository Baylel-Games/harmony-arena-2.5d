// Standalone straight-alpha end card. Lettering is drawn in the final
// video pixel grid, including the two Turkish umlauts.
import fs from 'node:fs'
import {crc32,deflateSync} from 'node:zlib'
const {abs,min,max,hypot,floor,round,sqrt,cos}=Math
const W=1920,H=1080,C=546
const rgba=Buffer.alloc(W*H*4)
const clamp=u=>min(1,max(0,u))
const mix=(x,y,u)=>x+(y-x)*clamp(u)
const rgb=c=>[c>>16,(c>>8)&255,c&255]
const tint=(a,b,u)=>rgb(a).map((v,i)=>mix(v,rgb(b)[i],u))
function put(x,y,color,opacity=1){
  if(!(opacity>0)||x<135||x>960||y<315||y>775)return
  const i=(y*W+x)*4,a=clamp(opacity),b=rgba[i+3]/255*(1-a)
  const c=typeof color==='number'?rgb(color):color
  for(let j=0;j<3;j++)rgba[i+j]=max(0,min(255,round((c[j]*a+rgba[i+j]*b)/(a+b))))
  rgba[i+3]=round((a+b)*255)
}

// Each counter uses the even-odd rule. The extended feet echo the
// broken bands on Boran's wrists. The slash is cut into the central R.
const letters=[
  [
    [-17,-14, 14,0, 111,0, 138,24, 138,73, 123,88, 140,103, 140,163, 115,187, 28,198, -12,214, 0,187, 0,111, 6,102, 0,105, 0,14],
    [44,36, 84,36, 94,45, 94,65, 85,74, 44,74],
    [44,110, 86,110, 96,119, 96,143, 86,152, 44,157]
  ],
  [
    [0,26, 28,0, 112,0, 140,26, 140,154, 114,180, 27,186, 0,161],
    [45,47, 56,36, 84,36, 95,47, 95,134, 84,145, 56,147, 45,136]
  ],
  [
    [-4,0, 109,0, 138,25, 138,91, 109,117, 140,194, 89,176, 65,120, 45,120, 45,179, 0,182, 0,16],
    [45,36, 84,36, 95,46, 95,74, 83,84, 45,84]
  ],
  [
    [-3,183, 41,12, 35,0, 102,0, 144,190, 96,184, 90,151, 49,149, 42,182],
    [55,113, 70,51, 84,114]
  ],
  [
    [0,0, 44,0, 98,100, 98,0, 125,0, 158,-15, 140,18, 140,94, 132,104, 140,101, 140,187, 152,214, 101,194, 42,85, 42,189, 0,185]
  ]
]
// A signed distance field gives the carved faces, dark lip and several
// depths of metal the exact same silhouette, including inside the eyes.
const field=new Float32Array(W*H).fill(-100)
function stamp(shapes,x0,y0,scale=1){
  const edges=[]
  let l=W,r=0,t=H,b=0
  for(const path of shapes)for(let k=0;k<path.length;k+=2){
    const x=x0+scale*path[k],y=y0+scale*path[k+1]
    const dx=x0+scale*path[(k+2)%path.length]-x,dy=y0+scale*path[(k+3)%path.length]-y
    edges.push({x,y,dx,dy,inv:1/(dx*dx+dy*dy)})
    l=min(l,x);r=max(r,x);t=min(t,y);b=max(b,y)
  }
  for(let y=floor(t)-21;y<b+21;y++)for(let x=floor(l)-21;x<r+21;x++){
    let d=1e6,inside=false
    for(const e of edges){
      const a=x+.5-e.x,b=y+.5-e.y
      if((b>=0)!==(b>=e.dy)&&a<b*e.dx/e.dy)inside=!inside
      const u=clamp((a*e.dx+b*e.dy)*e.inv)
      d=min(d,(a-u*e.dx)**2+(b-u*e.dy)**2)
    }
    const i=y*W+x
    field[i]=max(field[i],(inside?1:-1)*sqrt(d))
  }
}
letters.forEach((g,i)=>stamp(g,172+152*i,434))

for(let y=392;y<685;y++)for(let x=135;x<=960;x++){
  const i=y*W+x,d=field[i]
  const depth=max(d,field[i-3*W],field[i-7*W],field[i-11*W])
  if(depth< -18)continue
  put(x,y,0x0b051c,.76*clamp((depth+18)/11)**2)
  put(x,y,0x7d4ce3,.9*clamp(depth+8))
  put(x,y,0x180f2e,depth+7)
  put(x,y,0x533179,depth+5)
  put(x,y,0x251739,depth+2)
  if(d< -7)continue
  const nx=.5*(field[i+1]-field[i-1]),ny=.5*(field[i+W]-field[i-W])
  const light=ny+.46*nx, u=(y-434)/186
  const rim=tint(0xa85927,0xffdb73,.57+.48*light+.21*cos(.031*x))
  put(x,y,0x281632,d+6.6)
  put(x,y,rim,d+4.9)
  put(x,y,0x573023,d+2.6)
  put(x,y,0xffefb4,d+.8)
  const bevel=light>.12?tint(0xffcd6c,0xfffef2,light):tint(0x9b4726,0xe9a64a,light+1.1)
  put(x,y,bevel,d-.9)
  put(x,y,light<0?0xffde87:0xd9a557,d-6.2)
  if(d<7)continue
  const fold=u+.00021*(x-C)
  const face=fold<.46?tint(0xffdf96,0xffffee,fold*2.7+.13):tint(0xf8e8c9,0xedb260,(fold-.48)*1.6)
  const grain=((x*18437^y*12149^(x*y*41))&31)/5-3
  const glint=clamp(1-abs(x+.67*y-709)/55)+clamp(1-abs(x+.67*y-1110)/54)
  put(x,y,face.map(v=>v+grain+glint*13),d-7.5)
}

function stroke(path,r,color,alpha=1,glow=false){
  for(let k=0;k+3<path.length;k+=2){
    const a=path[k],b=path[k+1],dx=path[k+2]-a,dy=path[k+3]-b
    const inv=1/(dx*dx+dy*dy)
    for(let y=floor(b+min(0,dy)-r-1);y<b+max(0,dy)+r+1;y++)
      for(let x=floor(a+min(0,dx)-r-1);x<a+max(0,dx)+r+1;x++){
        const u=clamp(((x+.5-a)*dx+(y+.5-b)*dy)*inv)
        const d=hypot(x+.5-a-u*dx,y+.5-b-u*dy)
        put(x,y,color,alpha*(glow?clamp(1-d/r)**2:r+.5-d))
      }
  }
}
function fissure(points,width){
  field.fill(-100)
  stamp([points],0,0)
  for(let y=393;y<669;y++)for(let x=452;x<622;x++){
    const d=field[y*W+x]
    if(d< -19)continue
    put(x,y,0x7323d8,.7*clamp((d+18)/18)**2)
    put(x,y,0x170928,d+width+1)
    put(x,y,0x763add,d+width-.5)
    put(x,y,0xbc85ff,d+.95)
    put(x,y,0xfcfaff,d-.2)
  }
}
fissure([549,493,524,474,535,453,529,474,550,486],.9)
fissure([516,558,495,562,469,592,496,565,515,564],.9)
fissure([596,405,554,486,577,478,519,558,539,551,476,654,525,562,511,567,561,488,542,495],2.65)

function gleam(x0,y0,r,angle){
  for(let y=y0-r;y<=y0+r;y++)for(let x=x0-r;x<=x0+r;x++){
    const dx=x-x0,dy=y-y0
    const u=abs(dx+angle*dy),v=abs(dy-angle*dx)
    const a=clamp(1-hypot(u,v)/r)
    put(x,y,0xffac33,.56*a*a)
    put(x,y,0xfffed6,a*clamp(1.7-min(u,v))+.98*a**6)
  }
}
gleam(209,441,18,.05)
gleam(716,435,14,.32)
gleam(889,621,16,-.16)
gleam(328,589,8,.27)

// Narrow display capitals, drawn at the same angles as the main cuts.
const small={
  A:[[0,28,8,0,14,0,22,28,17,28,15,21,7,21,5,28],[8,17,11,5,14,17]],
  D:[[1,0,15,0,21,6,21,22,15,28,1,28],[6,4,13,4,16,7,16,21,13,24,6,24]],
  F:[[1,0,20,0,18,4,6,4,6,12,17,12,17,16,6,16,6,28,1,28]],
  H:[[1,0,6,0,6,12,16,12,16,0,21,0,21,28,16,28,16,16,6,16,6,28,1,28]],
  I:[[1,0,6,0,6,28,1,28]],
  K:[[1,0,6,0,6,13,16,0,22,0,12,13,22,28,16,28,9,17,6,20,6,28,1,28]],
  M:[[1,28,1,0,6,0,14,17,22,0,27,0,27,28,22,28,22,10,15,24,13,24,6,10,6,28]],
  N:[[1,28,1,0,6,0,17,19,17,0,22,0,22,28,17,28,6,9,6,28]],
  O:[[0,6,6,0,17,0,23,6,23,22,17,28,6,28,0,22],[5,7,8,4,15,4,18,7,18,21,15,24,8,24,5,21]],
  R:[[1,28,1,0,16,0,21,5,21,13,16,18,22,28,16,28,10,18,6,18,6,28],[6,4,14,4,16,6,16,12,14,14,6,14]],
  T:[[0,0,22,0,22,4,14,4,14,28,8,28,8,4,0,4]],
  Ü:[[1,0,6,0,6,21,9,24,14,24,17,21,17,0,22,0,22,22,16,28,7,28,1,22],
    [4,-8,9,-8,9,-3,4,-3],[14,-8,19,-8,19,-3,14,-3]]
}
function inscription(text,y,scale,track){
  field.fill(-100)
  const advance=ch=>ch===' '?21:scale*({I:7,M:28,O:23,Ü:23}[ch]||22)+track
  let x=C-([...text].reduce((w,ch)=>w+advance(ch),0)-track)/2
  const edge=x
  for(const ch of text){
    if(ch!==' ')stamp(small[ch],x,y,scale)
    x+=advance(ch)
  }
  for(let j=y-15;j<y+28*scale+10;j++)for(let i=floor(edge)-8;i<x+8;i++){
    const d=field[j*W+i],t=(j-y)/28/scale
    put(i,j,0x100922,.92*clamp(field[(j-2)*W+i]+3))
    put(i,j,0x402643,d+1.4)
    put(i,j,tint(0xffefbb,0xf5b759,t),d+.55)
  }
  return C-edge
}
const top=inscription('AFOR',354,1.35,15)
const bottom=inscription('FIRTINA HÜKÜMDARI',687,1.09,11.3)
function jewel(x,y,w,h){
  for(let i=floor(x-w);i<=x+w;i++)for(let j=y-h;j<=y+h;j++){
    const t=abs(i-x)/w+abs(j-y)/h
    put(i,j,j<y?0xffeb9b:0xc88132,(1-t)*min(w,h)+.4)
  }
}
for(const side of [-1,1]){
  const x=u=>C+side*u
  const line=(u,y,v,z,r,c)=>stroke([x(u),y,x(v),z],r,c)
  jewel(x(top+30),373,8,9)
  line(top+43,373,304,373,.96,0xf8bd58)
  line(top+50,366,211,366,.6,0x96602d)
  line(274,373,288,366,1.2,0xf8bd58)
  line(288,366,308,366,.65,0xeaa946)
  jewel(x(319),373,6,4)
  line(bottom+22,702,341,702,.88,0xe9ab55)
  jewel(x(bottom+13),702,4,5)
}
function word(n){const p=Buffer.alloc(4);p.writeUInt32BE(n);return p}
function chunk(id,data){
  const payload=Buffer.concat([Buffer.from(id),data])
  return Buffer.concat([word(data.length),payload,word(crc32(payload))])
}
const raw=Buffer.alloc((W*4+1)*H)
for(let y=0;y<H;y++)rgba.copy(raw,y*(W*4+1)+1,y*W*4,(y+1)*W*4)
fs.mkdirSync('out/boran',{recursive:true})
fs.writeFileSync('out/boran/title.png',Buffer.concat([
  Buffer.from('89504e470d0a1a0a','hex'),
  chunk('IHDR',Buffer.concat([word(W),word(H),Buffer.from([8,6,0,0,0])])),
  chunk('IDAT',deflateSync(raw)),chunk('IEND',Buffer.alloc(0))
]))
