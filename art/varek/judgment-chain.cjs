'use strict'

// The passive chain keeps its original drape on the paving stones. Solve
// at the animation's half-ticks, in world space, independently of camera.
const N=22, length=7.5, floor=1.6, minSpan=10.35
const {abs,min,max,hypot}=Math
const smooth=t=>(t=min(1,max(0,t)),t*t*(3-2*t))
const copy=chain=>chain.map(p=>p.slice())

// Each end has infinite mass. The floor resists dragging the heavy end
// more strongly than lifting the first few links off the ground.
function constrain(chain,mobility,foot){
  for(let iter=0;iter<1600;iter++){
    let error=0
    for(let j=0;j<N;j++){
      const i=iter%2?N-1-j:j
      const a=chain[i],b=chain[i+1],wa=mobility[i],wb=mobility[i+1]
      const x=b[0]-a[0],y=b[1]-a[1],z=b[2]-a[2]
      const d=hypot(x,y,z),s=(d-length)/(max(d,1e-8)*(wa+wb))
      error=max(error,abs(d-length))
      a[0]+=wa*s*x;a[1]+=wa*s*y;a[2]+=wa*s*z
      b[0]-=wb*s*x;b[1]-=wb*s*y;b[2]-=wb*s*z
    }
    for(let i=1;i<N;i++){
      // When the hand drops, don't let an eyelet turn back through its
      // neighbour. A minimum chord also keeps the first links legible.
      const a=chain[i-1],b=chain[i+1]
      const wa=mobility[i-1],wb=mobility[i+1]
      const dx=b[0]-a[0],dy=b[1]-a[1],dz=b[2]-a[2]
      const span=hypot(dx,dy,dz)
      if(span<minSpan){
        const s=(span-minSpan)/(max(span,1e-8)*(wa+wb))
        error=max(error,minSpan-span)
        a[0]+=wa*s*dx;a[1]+=wa*s*dy;a[2]+=wa*s*dz
        b[0]-=wb*s*dx;b[1]-=wb*s*dy;b[2]-=wb*s*dz
      }
    }
    for(let i=1;i<N;i++){
      const p=chain[i]
      p[2]=max(floor,p[2])
      for(const boot of foot){
        const x=p[0]-boot[0],y=(p[1]-boot[1]-1.8)*.68,z=p[2]-boot[2]
        const d=hypot(x,y,z)
        if(d>0&&d<7.2){
          const s=7.2/d-1
          p[0]+=s*x;p[1]+=s*y/.68;p[2]=max(floor,p[2]+s*z)
          error=max(error,7.2-d)
        }
      }
    }
    if(error<.00012)break
  }
}

module.exports=function solveChain(frames,rest){
  const poses=[copy(rest)]
  let prev=rest,older=rest
  for(let j=1;j<frames.length-1;j++){
    const {marks,foot,f}=frames[j],hand=marks[6],p=copy(rest)
    const settle=smooth((f-72)/24)
    const mobility=[0]
    p[0]=hand.slice()
    for(let i=1;i<N;i++){
      const free=smooth((prev[i][2]-3)/8)
      const drag=(.48+.33*free)*(1-settle)
      const influence=(1-smooth(i/7))**2
      // One tick of lag per loose link. Only this end follows the
      // gesture. Tension is transmitted by the length solve below.
      const lag=frames[max(0,j-2*i)].marks[6]
      const spring=.024+.046*influence+.55*settle
      mobility.push((.52+.48*free)/(1+.025*i*i))
      for(let k=0;k<3;k++){
        const sway=influence*(lag[k]-rest[0][k])*(1-settle)
        const x=prev[i][k],v=x-older[i][k]
        const bend=prev[i-1][k]+prev[i+1][k]-2*x
        const neutral=rest[i-1][k]+rest[i+1][k]-2*rest[i][k]
        p[i][k]=x+drag*v+spring*(rest[i][k]+sway-x)+.14*(bend-neutral)
        if(k===2)p[i][k]-=.09*smooth((x-rest[i][k])/5)
      }
    }
    mobility.push(0)
    constrain(p,mobility,foot)
    // Keep the baked socket bit-exact, including a signed zero.
    p[0]=hand.slice()
    p[N]=rest[N].slice()
    poses.push(p)
    older=prev;prev=p
  }
  poses.push(copy(rest))
  return poses
}
