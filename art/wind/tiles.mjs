// Source tiles for the portrait badge and eight ability glyphs.
import {dz} from '../volume.mjs'
export function tiles({w,h,count,col}){
  const width=296, out=Buffer.alloc(width*40*4), depth=new Float32Array(40*40).fill(-1000)
  const {sin,cos,round,PI,hypot}=Math
  const pixel=(x,y,c)=>out.writeUInt32BE(c*256+255,(y*width+x)*4)
  for(let y=0;y<40;y++)for(let x=0;x<40;x++){
    pixel(x,y,hypot(x-8,y-24)<18?0x663047:0x381e36)
  }
  const a=-.61
  for(let k=0;k<count;k++)for(let j=0;j<h;j++)for(let i=0;i<w;i++){
    const c=col[(k*h+j)*w+i]
    if(!c)continue
    const x=i-w/2+.5,y=j-h/2+.5,v=x*sin(a)+y*cos(a)
    const X=round(19+1.57*(x*cos(a)-y*sin(a))),Y=round(23+(76-dz*k)*1.53+v*.27)
    for(let b=-1;b<2;b++)for(let d=0;d<2;d++){
      if(X+d<0||Y+b<0||X+d>=40||Y+b>=40)continue
      const q=(Y+b)*40+X+d, z=v+k*.24
      if(z>depth[q]){pixel(X+d,Y+b,c);depth[q]=z}
    }
  }
  const brush=(x,y,r,offset=40)=>{
    for(let i=0;i<32;i++)for(let j=0;j<32;j++)
      if(hypot(x-i,y-j)<=r)pixel(i+offset,j,0xffffff)
  }
  for(let k=0;k<=120;k++){
    const t=k/120,a=t*PI*2.07,r=1+10*t
    brush(19+r*cos(a-.8),12+r*sin(a-.8),1.43+.61*cos(a))
    brush(1+16*t,22-12*t+2*sin(t*PI),.35+1.35*t)
    brush(4+20*t,29-9*t+1.6*sin(t*PI),.42+.93*t)
  }
  for(let k=0;k<=80;k++){
    const t=k/80, a=t*2.84-1.42
    brush(7+15*cos(a)+5*sin(a),16+13*sin(a),.45+2.35*sin(PI*t),72)
    brush(4+10*cos(a)+5*sin(a),15+9*sin(a),.23+sin(PI*t),72)
    brush(5+8*t,23-t*3,.38+1.03*sin(PI*t),72)
  }
  // Two winds cross a round, open silhouette, with breaks at the waist.
  for(let k=0;k<=130;k++){
    const t=k/130,a=2*PI*t
    if(Math.abs(sin(a))>.29)brush(15.5+12*cos(a),15.5+12.3*sin(a),1.31,104)
    const x=5*cos(a),y=15*sin(a)
    if(Math.abs(y) > 3)brush(15.5+.85*x+.52*y,15.5-.52*x+.85*y,1.04,104)
    brush(.5+30*t,16.5-3*t+sin(PI*t),.58+1.27*sin(PI*t),104)
  }
  // A rising turn ending in an arrow, with two trailing streamers.
  for(let k=0;k<=112;k++){
    const t=k/112, a=.64+5.3*t
    brush(16+8*cos(a),16+4.7*sin(a)-4*t,.6+1.2*t,136)
    brush(1+28*t,26-18*t+4*sin(PI*t),.62+1.35*t,136)
    brush(6+13*t,30-t*7,.45+.82*t,136)
    brush(21+8*t,7+t,1.37,136)
    brush(29-2*t,8+8*t,1.37,136)
  }
  // A breaking gust rolling over two low horizontal wind lines.
  for(let k=0;k<=120;k++){
    const t=k/120,a=2*PI*t
    const b=a*.88-3,r=10-6*t
    brush(21+r*cos(b),14+r*sin(b),1.12+.65*sin(PI*t),168)
    brush(1+12*t,21-9*t*t,.61+1.26*t,168)
    brush(2+28*t,25-2.2*sin(a-.47),.61+1.16*sin(PI*t),168)
    brush(1+7*t,15-3*t*t,.51+.7*sin(PI*t),168)
  }
  // A leaping figure over a broken arc of air.
  brush(17,6,2.8,200)
  for(let k=0;k<=60;k++){
    const t=k/60
    brush(16-2*t,10+6*t,1.9,200)
    brush(16+12*t,10-7*t,1.4-t*.6,200)
    brush(15-12*t,11-2*t+3*t*t,1.3-t*.5,200)
    brush(14+15*t,16-3*t+2*t*t,1.65-t*.75,200)
    brush(14-12*t,16+6*t,1.65-t*.75,200)
    brush(3+26*t,28-5*Math.sin(t*PI),1.1,200)
  }
  // Two anchors linked by an intertwined pair of wind ribbons.
  for(let k=0;k<=96;k++){
    const t=k/96,a=2*PI*t
    for(const [x,y] of [[6,23],[25,8]]){
      brush(x+4.7*cos(a),y+4.7*sin(a),1.39,232)
    }
    for(const sign of [-1,1]){
      const wave=sign*2.55*sin(a)
      brush(9+13*t+wave,21-11*t+wave,1.13,232)
    }
  }
  // A widening jet with three streaming ribbons and a curling crest.
  for(let k=0;k<=80;k++){
    const t=k/80
    for(const sign of [-1,0,1]){
      brush(3+23*t,24-15*t+sign*(2+6*t)+1.4*sin(PI*2*t),1.5-.73*t,264)
    }
    const a=t*PI*1.57
    brush(21+7*sin(a),11+7*cos(a),1.37,264)
  }
  brush(4,24,3.1,264)
  return out
}
