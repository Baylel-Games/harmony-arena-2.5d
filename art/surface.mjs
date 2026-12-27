// One mesh-to-Susuki surface pipeline for Harmony imports and hand-rigged
// heroes. All positions are in court units. +Y is forward and +Z is up.
import {dz,swatch} from './volume.mjs'
const {min,max,hypot,floor,ceil}=Math
const clip=(v,h=255)=>min(h,max(0,v))
const channels=c=>[c>>16,(c>>8)&255,c&255]
const minus=(a,b)=>a.map((v,k)=>v-b[k])
const unit=a=>{const h=hypot(...a)||1;return a.map(v=>v/h)}
const cross=([x,y,z],[u,v,w])=>[y*w-z*v,z*u-x*w,x*v-y*u]

// Colour ramps shared by the entire pack, one indexed palette bank. A key,
// a soft opposite fill and a cool rim keep the silhouettes legible at 1x.
export const palette=swatch(
  '090b19 111628 161b2d 22213a 2c2d45 3c3a54 5b5e74 717984 a6afbc b4cbd8 c8dae2 e3edf1 fff9e7 ffffff '+
  '160f26 21102a 301b39 381942 452a54 4e3267 522666 6c4583 825795 9d77b7 c69ddd e7d1fc 261541 321c56 46256b 5a3187 6337b4 724bcd 9967e1 b283fc caabff e5caff 29204a 3a3165 554481 6d5994 7665bd 968bdb b7a5ef c8c0fa '+
  '091326 0a213c 102e55 133c72 16468c 205aa2 2778cc 498ee6 6cacf8 96c9ff c6e5ff d9f9ff '+
  '0c2543 133153 204368 275680 32638f 3c77a8 518ec1 64a2d4 80b2db 97c6eb b1daf4 e4f3ff 102337 1f364b 27485f 385b70 4e778b 6994a9 77b2be a2cfdc c9fbff 064a7c 0864ad 0c93d2 19b5eb 39dcff 7ceeff 9dfbff '+
  '180f19 23131e 35181b 401b20 522126 66332b 79372b 914634 a95b3d bf6942 dc8550 f8a568 fdc497 fedaaf fff1ca '+
  '2a161a 452628 5b3632 734947 815447 99675a b97e65 db9073 dda48f fdc6a5 ffdfc3 fff1d9 fffff2 36160f 692614 8d2912 b83a0e e65610 ff7618 ff9036 ffc257 ffea7a '+
  '271918 33231e 47342d 533e35 6b5144 826657 987566 b99a7c c1a891 d3bcac ecd6bd fae6d3 fff6ed '+
  '402315 643621 784a23 915020 99581e ae6a28 c48135 dc9242 f4ab4e fbc56e ffdd94 ffe8b4 fff3d4 '+
  '47331f 645023 84662f 99722a b18c35 d39c2a f2ba31 ffd34e ffe97d fff1b6 '+
  '0f1916 12251a 22331a 2d491e 38551d 476822 527d2a 6b9032 90aa44 b7cd66 ddeb7a 182c24 213d2e 31543c 477043 5b8747 71a34e 86c883 114849 13837c 22b49b 56e7cd '+
  '130f1d 201824 26212a 312831 433741 675453 80746a 968a7e 97918e b4aba8 c8c7c3 dedbd5 e8e4de 182030 252938 33394b 3f4457 555972 666879 787987 908d9f a198a8 b6b1c1 e0d5da 142040 1e2c47 2e4361 486180 596c84 8695a3')
export function colorTable(palette){
  if(palette.length>255)throw Error('palette '+palette.length)
  const colors=palette.map(channels)
  const cache=new Uint32Array(1<<18)
  return function nearest(r,g,b){
    const ix=(r>>2)*4096+(g>>2)*64+(b>>2)
    if(cache[ix])return cache[ix]
    let best=Infinity,index=0
    r=(r&252)+2;g=(g&252)+2;b=(b&252)+2
    for(let i=0;i<colors.length;i++){
      const c=colors[i], d=2*(r-c[0])**2+3*(g-c[1])**2+2*(b-c[2])**2
      if(d<best){best=d;index=i}
    }
    return cache[ix]=palette[index]
  }
}
const nearestDefault=colorTable(palette)
export function raster(vox,part,size,nearest=nearestDefault){
  const [m,points]=part, {w,h,count}=size
  const {tex,faces,uv,id,colors}=m
  // Re-evaluate normals after skinning. Cross product order matches UE.
  const normals=points.map(()=>[0,0,0]), facets=[]
  for(const [i,j,k] of faces){
    const n=cross(minus(points[k],points[i]),minus(points[j],points[i]))
    for(const q of [i,j,k])for(let a=0;a<3;a++)normals[q][a]+=n[a]
    facets.push(unit(n))
  }
  const smooth=normals.map(unit)
  for(let t=0;t<faces.length;t++){
    const [ia,ib,ic]=faces[t],a=points[ia],b=points[ib],c=points[ic]
    // On a custom mesh, tints are vertex colours in texture space. The
    // normal calculation, coverage, key light, fill and rim remain shared.
    const [A,B,C]=colors?[colors[ia],colors[ib],colors[ic]]:uv[t]
    const n=facets[t],na=smooth[ia],nb=smooth[ib],nc=smooth[ic]
    const face=id==='ice'?.6:.24
    // Sub-voxel coverage at the same density in all three dimensions.
    const edge=max(hypot(...minus(b,a)),hypot(...minus(c,a)),hypot(...minus(b,c)))
    const steps=max(2,ceil(edge*1.93))
    for(let i=0;i<=steps;i++)for(let j=0;j<=steps-i;j++){
      const u=i/steps,v=j/steps,l=1-u-v
      const x=a[0]*l+b[0]*u+c[0]*v+w/2,y=a[1]*l+b[1]*u+c[1]*v+h/2,z=(a[2]*l+b[2]*u+c[2]*v)/dz+.5
      const X=floor(x),Y=floor(y),Z=floor(z),q=(Z*h+Y)*w+X
      const score=1-(x-X-.5)**2-(y-Y-.5)**2-(z-Z-.5)**2
      if(score<=vox.score[q])continue
      if(X<0||Y<0||Z<0||X>=w||Y>=h||Z>=count)throw Error(id+' outside '+[X,Y,Z,w,h,count])
      let r,g,b_
      if(colors){
        r=A[0]*l+B[0]*u+C[0]*v
        g=A[1]*l+B[1]*u+C[1]*v
        b_=A[2]*l+B[2]*u+C[2]*v
      }else{
        const U=floor(clip((A[0]*l+B[0]*u+C[0]*v)*768,767)),V=floor(clip((A[1]*l+B[1]*u+C[1]*v)*768,767))
        const offset=3*(V*768+U)
        r=tex[offset];g=tex[offset+1];b_=tex[offset+2]
      }
      const nx=n[0]*face+(1-face)*(na[0]*l+nb[0]*u+nc[0]*v)
      const ny=n[1]*face+(1-face)*(na[1]*l+nb[1]*u+nc[1]*v)
      const nz=n[2]*face+(1-face)*(na[2]*l+nb[2]*u+nc[2]*v)
      const d=.79*nz-.48*nx+.34*ny, rim=max(0,(nx*.8-ny*.44+nz*.4-.48)*2)
      const light=.84+.45*d+.25*rim
      const lum=(r+g+b_)/3
      if(id==='shadow'){
        const s=(.62*lum+41)*light+rim*84+27*d
        r=s*.96; g=s*.72; b_=s*1.68+12
      }else if(id==='ice'){
        const s=(lum*.87+23)*light+rim*30
        r=s*.56+d*26;g=s*.95+d*18;b_=s*1.34+8
      }else if(id==='hound'){
        // Preserve the dark coat. A warm grazing light outlines the ears,
        // shoulders and hocks when three silhouettes cross in the same lane.
        r=r*light*1.22+22+53*rim+23*d
        g=g*light*1.05+11+30*rim+13*d
        b_=b_*light+21+15*rim+17*d
      }else{
        const s=id==='hunt'||id==='bow'?1.14:1.04
        r=(r*1.2-.2*lum)*light*s+6*rim
        g=(g*1.2-.2*lum)*light*s+8*rim
        b_=(b_*1.2-.2*lum)*light*s+16*rim+6
      }
      vox.col[q]=nearest(clip(r),clip(g),clip(b_))
      vox.score[q]=score
    }
  }
}


export function seal(vox){
  const {size:{w,h},score}=vox
  // Close single-voxel cracks at the subpixel edges of fingers and cloth.
  const stride=w*h
  for(let j=1;j<score.length-1;j++){
    if(vox.col[j])continue
    for(const d of [1,w,stride]){
      if(score[j-d]&&score[j+d]){vox.col[j]=vox.col[j-d];break}
    }
  }
}
