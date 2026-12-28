// +Y is forward. Only the first bank of steam can hit a target.
// A separate jet lets the plume unroll from the wand as the head travels.
const {PI,cos,sin,abs}=Math, tau=PI*2

export function steamBlast(effect,strand,{rose,pink,blush,peach,white}){
  const mist=0xffdce4, dusk=0xea4789
  const lights=[pink,blush,peach,mist,white]
  const shades=[dusk,rose,pink,blush,peach,mist,white]

  // Round, overlapping lobes with a lit upper rim and a rose underside.
  // A little unevenness along each contour breaks up the spherical shapes.
  function puff(v,x,y,z,w,d,h,a,shine=0){
    const sx=sin(a)*.09,sy=cos(a)*.08
    z=Math.max(z,h)
    v.ball(x,y,z,w,d,h,(X,Y,Z)=>{
      const i=(X-x)/w, j=(Y-y)/d, k=(Z-z)/h
      const p=i+sx*k, q=j+sy*i
      const b=.08*sin(6*p+4*q+a)*sin(5*k-a)+.044*cos(9*q-4*k+2*a)
      const r=p*p+q*q+k*k
      if(r>.86+b)return
      const l=.17+.54*k+.28*q-.05*p+.23*b+shine
      const rim=(q>.46||k>.65)&&r>.71+b
      return shades[Math.max(0,Math.min(6,Math.floor(6*l)+(rim?1:0)))]
    })
  }
  function jet(v,fn,r){
    for(const [lift,size,c] of [[0,1,pink],[.41,.72,peach],[.75,.35,white]]){
      strand(v,80,t=>{
        const [x,y,z]=fn(t),s=r*sin(PI*t)**.65
        return [x,y,z+s*lift,.42+s*size]
      },c)
    }
  }
  // At release only a short cloud fits between the caster and the lip.
  // Compress the rear along +Y while leaving the width and bowed edge in
  // place. The final three poses are used once, before the ten-frame loop.
  function opening(v,k){
    const depth=y=>48+(y-48)*k
    const lift=.45+.55*k
    return {
      ball(x,y,z,w,d,h,mat){
        const y0=depth(y)
        v.ball(x,y0,z*lift,w,d*k,h*lift,(X,Y,Z)=>mat(X,y+(Y-y0)/k,Z/lift))
      },
      chain(points,c){
        v.chain(points.map(([x,y,z,r])=>[x,depth(y),z*lift,r*lift]),c)
      }
    }
  }
  effect('wind-wave',208,208,62,(v,u)=>{
    const frame=Math.round(u*13)
    const phase=tau*(frame<10?frame:frame-9)/10
    if(frame>=10)v=opening(v,[.49,.62,.78][frame-10])
    // Keep the bowed leading edge centred at +48, in step with Front::at.
    // Several puffs roll into one another across the width of the blast.
    for(let i=-3;i<=3;i++){
      const k=abs(i)/3,x=i*24,a=phase+i*1.61
      const y=48-20*k*k
      puff(v,x,y-24,23-8*k,26-3*k,34,21-7*k,a)
      puff(v,x-3*sin(a),y-43,29+4*cos(a)-12*k,28-5*k,38,25-12*k,a+.7,.04)
      puff(v,x,y-10,16-k*5,21,19,13-4*k,a+3,.035)
    }
    // Lofted, rolling crown. The middle rises above the lower wings.
    for(let i=-2;i<=2;i++){
      const a=phase-i*1.54,k=abs(i)/2
      const x=30*i+5*sin(a)
      const y=-8-3*k+14*cos(a)
      const z=39-6*k+9*sin(a)
      puff(v,x,y,z,29-3*k,36-7*k,24-6*k,a,.02)
      puff(v,x+9*sin(a),y-31,z+3,21,26,17,a+2)
      puff(v,x+16*cos(a),y-38,z+14,14,18,12,a+1,.06)
      puff(v,x-13*cos(a),y+24,z-9,19,19,16,a-.7,.035)
    }
    // Roll the outer eddies back into the bright core.
    for(const s of [-1,1]){
      const a=phase+2*s
      for(let i=0;i<4;i++){
        const t=(u+i/4)%1,m=sin(PI*t)
        puff(v,s*(64+11*m),8-89*t,19+19*m+7*sin(a),
          1+17*m,1+23*m,1+15*m,a+t*tau,.02)
      }
      for(let j=0;j<3;j++){
        const h=j*13
        jet(v,t=>[s*(87+j*2.4-16*t*t+4*sin(a+6*t+j)),
          31-j*9-(123-j*6)*t,9+h+9*sin(PI*t)+3*sin(7*t+a+j)],j===1?4.8:2.7)
      }
      // A curl of steam peels off the shoulder and streams back.
      jet(v,t=>{
        const b=t*5.74-1.43
        const r=30-22*t
        return [s*(94-6*t),-31+cos(b)*r+7*cos(a),37+sin(b)*r+3*sin(a)]
      },4.6)
      for(let j=0;j<3;j++){
        const t=(u+j/3)%1
        const b=sin(PI*t)**.64
        puff(v,s*(85-22*t),-15-t*81,24+32*t+9*sin(8*t+j),1+9*b,1+10*b,1+9*b,a+4*t,.1)
      }
    }
    // Winding filaments tilt up the face then fold over the crown.
    for(let j=-2;j<=2;j++){
      const k=abs(j)*.5, a=phase+j*2.1
      jet(v,t=>{
        const h=sin(PI*t)
        return [j*(31+11*h)+h*(12*sin(5*t+a)+9*t),
          46-19*k*k-(138-16*k)*t,18+7*k+(52-12*k)*h**.64+5*cos(10*t+a)+t*10]
      },3.2)
    }
    // A slim, bright line across the low lip reads even when aimed at camera.
    for(let j=0;j<2;j++)jet(v,t=>{
      const k=2*t-1
      return [k*(96-4*j),55-21*k*k-11*j+2*sin(11*t+phase),
        6+11*j+2*sin(13*t+phase+2*j)]
    },j?2.2:3.4)
  },13,lights)

  // A tapering stream crosses the soft clouds, then tears into threads.
  // The nose nests inside the main cloud, 60 units behind its front.
  effect('wind-steam',148,268,46,(v,u)=>{
    const phase=tau*u
    for(let i=-2;i<=2;i++){
      const k=abs(i)/2, a=phase+i*1.89
      puff(v,i*19,77,24-7*k,25-6*k,56,22-7*k,a)
      puff(v,i*11,38,19-6*k,23-5*k,65,18-5*k,a+.5,.05)
      for(let j=0;j<4;j++){
        const t=(u+(j+.33*i)/4+1)%1
        const s=sin(PI*t)**.8*(1-.47*t)
        const x=i*(22-16*t)+8*sin(6*t+i)
        const z=22-7*k+10*sin(PI*t)+5*cos(i*1.55+t*4)
        puff(v,x,102-t*203,z,1+21*s,1+35*s,1+19*s,a+3*t,.09)
      }
      jet(v,t=>[i*(28-14*t)+6*sin(9*t+a),119-(247-k*42)*t,
        36+15*(1-k)+5*cos(5*t+a)-19*t],i?3:5)
    }
    for(const s of [-1,1]){
      for(let i=0;i<4;i++){
        const t=(u+i/4+.21*s+1)%1, m=sin(PI*t)**.6
        const a=9*t+s*1.67
        const x=s*(51-19*t+4*cos(a)), y=100-212*t
        const z=31-7*t+14*sin(a)
        puff(v,x,y,z,1+16*m,1+21*m,1+15*m,a,.05)
        puff(v,x-s*11,y-11,z+7,1+12*m,1+17*m,1+11*m,a+2,.1)
        puff(v,x+s*9,y-15,z+15,1+6*m,1+9*m,1+6*m,a+3,.14)
      }
      for(let j=0;j<3;j++){
        const a=phase+s*2.8+j*1.91
        jet(v,t=>[s*(65-51*t*t-9*j+3*sin(7*t+a)),116-(163+35*j)*t,
          9+18*j+5*sin(6*t+a)-j*9*t+5*t*t],3.7+j)
      }
    }
  },10,lights)
  effect('wind-puff',48,62,23,v=>{
    puff(v,0,1,12,16,22,11,2,.08)
    puff(v,-8,6,18,14,14,13,1,.1)
    puff(v,10,-7,13,13,14,10,3,.06)
    puff(v,3,-18,17,9,11,8,0,.14)
  },1,lights)
}

// Smaller detached wakes are also used under targets lifted by the gust.
export function wisp(v,strand,{rose,pink,peach}){
  for(let j=0;j<3;j++){
    strand(v,32,t=>[6*(j-1)+3*sin(t*PI*1.67+j),30-60*t,4+2.5*sin(t*PI+j),
      .51+(j===1?2.15:1.22)*sin(t*PI)], [rose,peach,pink][j])
  }
}
