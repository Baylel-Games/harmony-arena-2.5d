// Orthonormal bone frames. X is the fighter's left, Y is forward, Z is up.
const {cos,sin,PI,min,max,hypot,floor}=Math
export const X=[1,0,0],Y=[0,1,0],Z=[0,0,1],O=[0,0,0], tau=2*PI
export const add=([a,b,c],[d,e,f])=>[a+d,b+e,c+f]
export const sub=([a,b,c],[d,e,f])=>[a-d,b-e,c-f]
export const mul=([a,b,c],f)=>[a*f,b*f,c*f]
export const dot=([a,b,c],[d,e,f])=>a*d+b*e+c*f
export const cross=([a,b,c],[d,e,f])=>[b*f-c*e,c*d-a*f,a*e-b*d]
export const mag=a=>hypot(...a)
export const unit=(a,backup=Z)=>{const l=mag(a);return l<.00001?backup:mul(a,1/l)}
export const go=(a,d,f)=>[a[0]+d[0]*f,a[1]+d[1]*f,a[2]+d[2]*f]
export const mix=(a,b,t)=>go(a,sub(b,a),t)
export const reject=(v,n)=>go(v,n,-dot(v,n))
export const clamp=(n,lo=0,hi=1)=>max(lo,min(hi,n))
export function ease(u,a=0,b=1){let f=clamp((u-a)/(b-a));return f*f*(3-2*f)}
export const bell=(u,a,b,c,d=b)=>ease(u,a,b)*(1-ease(u,d,c))
export function bez([a,b,c,d],u){
  const A=mix(a,b,u),B=mix(b,c,u),C=mix(c,d,u)
  return mix(mix(A,B,u),mix(B,C,u),u)
}
export const rot=([x,y,z],a)=>[x*cos(a)-y*sin(a),x*sin(a)+y*cos(a),z]
export const at=(o,x=0,y=0,z=0)=>go(go(go(o.p,o.x,x),o.y,y),o.z,z)
export function basis(p,z,x=X){
  z=unit(z)
  const y=unit(cross(z,x),unit(cross(z,Y),X))
  return {p,x:cross(y,z),y,z}
}
export function orient(p,yaw=0,pitch=0,lean=0){
  const z=rot([sin(lean),sin(pitch)*cos(lean),cos(pitch)*cos(lean)],yaw)
  const y=rot([0,cos(pitch),-sin(pitch)],yaw)
  return {p,x:cross(y,z),y,z}
}
export function blend(a,b,t){
  return basis(mix(a.p,b.p,t),mix(a.z,b.z,t),mix(a.x,b.x,t))
}
// Keys are nonuniform in time. Limit slopes at extrema so a wrist can
// change direction quickly without overshooting an impact or the floor.
export function spline(u,keys){
  if(u<=keys[0][0])return keys[0].slice(1)
  if(u>=keys.at(-1)[0])return keys.at(-1).slice(1)
  const j=keys.findIndex(k=>k[0]>=u)
  const a=keys[j-2],b=keys[j-1],c=keys[j],d=keys[j+1]
  const h=c[0]-b[0],t=(u-b[0])/h
  const slope=(a,b,c,k)=>{
    if(!a||!c)return 0
    const l=(b[k]-a[k])/(b[0]-a[0]),r=(c[k]-b[k])/(c[0]-b[0])
    return l*r>0?2*l*r/(l+r):0
  }
  return c.slice(1).map((v,i)=>{
    const k=i+1
    return b[k]+(v-b[k])*t*t*(3-2*t)+h*t*(1-t)*((1-t)*slope(a,b,c,k)-t*slope(b,c,d,k))
  })
}
export const curve=(u,...keys)=>spline(u,keys)[0]
export function sample(data,f,wrap=false){
  const n=data.length-1, i=floor(f), t=f-i
  const frame=k=>data[wrap?((k%n)+n)%n:clamp(k,0,n)]
  const a=frame(i-1),b=frame(i),c=frame(i+1),d=frame(i+2)
  return b.map((q,j)=>q.map((v,k)=>{
    const x=a[j][k],y=c[j][k],z=d[j][k]
    return v+.5*t*(y-x+t*(2*x-5*v+4*y-z+t*(3*(v-y)+z-x)))
  }))
}
