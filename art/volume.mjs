// Susuki reads a row of XY sections, bottom to top. Coordinates in the
// sculpt are isotropic. The conversion to the native slice height happens here.
import { deflateSync, crc32 } from 'node:zlib'
import { writeFileSync } from 'node:fs'

export const dz = 1 / Math.sqrt(1 - 0.75 ** 2)
const clamp = (x, a, b) => Math.min(b, Math.max(a, x))
export const swatch = s => s.split(' ').map(hex => parseInt(hex,16))
const word = n => { const b=Buffer.alloc(4); b.writeUInt32BE(n); return b }
function chunk(id,body) {
  const d=Buffer.concat([Buffer.from(id),body])
  return Buffer.concat([word(body.length), d, word(crc32(d))])
}

export function sculpt(w,h,count,rig=null) {
  const col = rig ? rig.col : new Uint32Array(w*h*count)
  // Materials are quantised light ramps, a single RGB, or a function giving
  // a material at a point. Light is baked into the surfaces of the stack.
  function put(x,y,z,mat,nx,ny,nz,u) {
    const i=Math.floor(x)+w/2, j=Math.floor(y)+h/2, k=Math.round(z/dz)
    if(i<0||i>=w||j<0||j>=h||k<0||k>=count)
      throw Error('Shape exceeds stack at '+[x,y,z])
    const q=(k*h+j)*w+i
    if(typeof mat==='function') mat=mat(x,y,z,nx,ny,nz,u,col[q])
    if(mat==null) return
    if(Array.isArray(mat)){
      const m=Math.sqrt(nx*nx+ny*ny+nz*nz)||1
      const d=(0.80*nz - 0.47*nx + 0.28*ny)/m
      const rim=Math.max(0,(nx*.92-ny*.34+nz*.14)/m-.65)
      const l=clamp(.405+.56*d+.68*rim,0,.999)
      mat=mat[Math.floor(l*mat.length)]
    }
    if(rig) rig.place(x,y,z,mat)
    else col[q]=mat
  }
  function fill(a,b,cb) {
    for(let k=Math.ceil(a[2]/dz);k<=Math.floor(b[2]/dz);k++)
      for(let j=Math.ceil(a[1]-.5);j<=b[1]-.5;j++)
        for(let i=Math.ceil(a[0]-.5);i<=b[0]-.5;i++) cb(i+.5,j+.5,k*dz)
  }
  // Loft of elliptical rings [height, x, y, x-radius, y-radius].
  function loft(rings,mat,power=2) {
    for(let i=1;i<rings.length;i++) {
      const [a,x0,y0,r0,t0]=rings[i-1], [b,x1,y1,r1,t1]=rings[i], d=b-a
      if(d<=0) throw Error('Ring order')
      fill([Math.min(x0-r0,x1-r1),Math.min(y0-t0,y1-t1),a],
           [Math.max(x0+r0,x1+r1),Math.max(y0+t0,y1+t1),b],(x,y,z)=>{
        const u=(z-a)/d, r=r0+(r1-r0)*u, t=t0+(t1-t0)*u
        const dx=(x-x0-(x1-x0)*u)/r, dy=(y-y0-(y1-y0)*u)/t
        if(Math.abs(dx)**power+Math.abs(dy)**power>1) return
        const nx=Math.sign(dx)*Math.abs(dx)**(power-1)/r, ny=Math.sign(dy)*Math.abs(dy)**(power-1)/t
        put(x,y,z,mat,nx,ny,-((x1-x0+dx*(r1-r0))*nx+(y1-y0+dy*(t1-t0))*ny)/d,u)
      })
    }
  }
  function ball(x,y,z,w,h,d,mat) {
    fill([x-w,y-h,z-d],[x+w,y+h,z+d],(X,Y,Z)=>{
      const a=(X-x)/w,b=(Y-y)/h,c=(Z-z)/d
      if(a*a+b*b+c*c<=1)put(X,Y,Z,mat,a/w,b/h,c/d,0)
    })
  }
  // Tapered segment with either flat or rounded end caps.
  function rod(a,b,r,s,mat,flat=false) {
    const v=b.map((x,i)=>x-a[i]), n=v.reduce((m,x)=>m+x*x,0)||1
    const l=a.map((x,i)=>Math.min(x-r,b[i]-s)), h=a.map((x,i)=>Math.max(x+r,b[i]+s))
    fill(l,h,(x,y,z)=>{
      const q=((x-a[0])*v[0]+(y-a[1])*v[1]+(z-a[2])*v[2])/n
      if(flat&&(q<0||q>1))return
      const t=clamp(q,0,1), dx=x-a[0]-t*v[0],dy=y-a[1]-t*v[1],dz=z-a[2]-t*v[2], rad=r+(s-r)*t
      if(dx*dx+dy*dy+dz*dz<=rad*rad) put(x,y,z,mat,dx,dy,dz,t)
    })
  }
  function chain(ps,mat) {
    for(let i=1;i<ps.length;i++)rod(ps[i-1].slice(0,3),ps[i].slice(0,3),ps[i-1][3],ps[i][3],mat)
  }
  function png(path) {
    if(rig) ({w,h,count}=rig.size)
    const width=w*count, stride=width*4+1, b=Buffer.alloc(stride*h)
    for(let k=0;k<count;k++)for(let j=0;j<h;j++)for(let i=0;i<w;i++){
      const c=col[(k*h+j)*w+i]
      if(c)b.writeUInt32BE(c*256+255,j*stride+(k*w+i)*4+1)
    }
    const header=Buffer.concat([word(width),word(h),Buffer.from([8,6,0,0,0])])
    writeFileSync(path,Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),
      chunk('IHDR',header),chunk('IDAT',deflateSync(b,{level:6})),chunk('IEND',Buffer.alloc(0))]))
  }
  return {loft,ball,rod,chain,png}
}
