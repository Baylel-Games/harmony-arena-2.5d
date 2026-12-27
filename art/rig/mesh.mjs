import {X,at,sub,mul,go,mix,mag,basis,orient,bez,tau} from './math.mjs'
const {cos,sin,PI,min,max}=Math
export const rgb=c=>Array.isArray(c)?c:[c>>16,(c>>8)&255,c&255]
export const shade=(c,f)=>mul(rgb(c),f)
export const dye=(a,b,t)=>mix(rgb(a),rgb(b),t)
export const material=(m,u,v,i,j)=>rgb(typeof m==='function'?m(u,v,i,j):m)
// All pieces produce the same indexed triangle topology as an imported
// mesh. Seam vertices are shared for continuous normals. Cloth, leaf
// tips and the uncovered edges of garments have their own split normals.
export class Mesh{
  constructor(hero){
    this.id=hero
    this.points=[]
    this.colors=[]
    this.faces=[]
    this.features=[]
    this.marks=[]
  }
  vertex(p,c){
    this.points.push(p)
    this.colors.push(c)
    return this.points.length-1
  }
  grid(n,m,fn,paint,loop=true,flip=false){
    let last
    for(let i=0;i<=m;i++){
      const row=[]
      for(let j=0;j<(loop?n:n+1);j++){
        const u=i/m,v=j/n
        row.push(this.vertex(fn(u,v,i,j),material(paint,u,v,i,j)))
      }
      if(i)for(let j=0;j<n;j++){
        const k=(j+1)%row.length,a=last[j],b=last[k],c=row[k],d=row[j]
        if(flip)this.faces.push([a,b,c],[a,c,d])
        else this.faces.push([a,c,b],[a,d,c])
      }
      last=row
    }
  }
  // Body contour rings. An optional warp adds garment folds, a waved hem,
  // a directional taper or a slanted seam in local coordinates.
  sections(rings,paint,n=13,warp){
    this.grid(n,rings.length-1,(u,v,i,j)=>{
      const [f,a,b=a,dx=0,dy=0]=rings[i],t=tau*v
      const pt=[cos(t)*a+dx,sin(t)*b+dy,0]
      return at(f,...(warp?warp(pt,u,t,i,j):pt))
    },paint)
  }
  loft(frame,keys,paint,n=13,warp){
    this.sections(keys.map(([z,...rest])=>[{...frame,p:at(frame,0,0,z)},...rest]),paint,n,warp)
  }
  oval(c,x,y,z,paint,frame=orient(c),n=11,r=7){
    this.grid(n,r,(u,v)=>{
      const p=PI*(u-.5),t=v*tau
      return at({...frame,p:c},x*cos(t)*cos(p),y*sin(t)*cos(p),z*sin(p))
    },paint)
  }
  taper(a,b,x,y,paint,reference=X,n=9){
    const f=basis(a,sub(b,a),reference)
    this.sections([[f,x],[{...f,p:b},y]],paint,n)
  }
  // A parallel-transport frame follows a curved sweep; it doesn't flip
  // at vertical tangents the way a fixed world-up hair ribbon would.
  strand(points,profile,paint,axis=X,n=7,m=7){
    const path=typeof points==='function'?points:u=>bez(points,u)
    let ref=axis
    const rings=[]
    for(let i=0;i<=m;i++){
      const u=i/m, tangent=sub(path(min(1,u+.01)),path(max(0,u-.01)))
      const f=basis(path(u),tangent,ref)
      ref=f.x
      const q=typeof profile==='function'?profile(u):profile
      const [x,y=x,twist=0]=Array.isArray(q)?q:[q]
      const b=twist?basis(f.p,f.z,go(mul(f.x,cos(twist)),f.y,sin(twist))):f
      rings.push([b,x,y])
    }
    this.sections(rings,paint,n)
  }
  band(f,rx,ry,z,r,paint,slant=0,n=20){
    this.grid(7,n,(u,v)=>{
      const a=u*tau,b=v*tau
      return at(f,(rx+r*cos(b))*cos(a),(ry+r*cos(b))*sin(a),z+slant*sin(a)+r*sin(b))
    },paint,true,true)
  }
  // Direct colour marks for details at the single-voxel limit (eyes,
  // thread or gems). Sampled in the same bone frame as their surface.
  line(a,b,color){
    const n=max(1,Math.ceil(mag(sub(b,a))*2.5))
    for(let j=0;j<=n;j++)this.features.push([mix(a,b,j/n),color])
  }
}
