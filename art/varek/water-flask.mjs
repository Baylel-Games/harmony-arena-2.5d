import {sculpt,swatch} from '../volume.mjs'

// Local +Z points toward the stopper. With Susuki's section convention
// the centre of this 15-slice stack is tilt_at=6.5, as on the iron mace.
export function flask(root) {
  const id='holy-flask',file=id+'.png',w=16,h=16,count=15
  const col=new Uint32Array(w*h*count)
  const glass=sculpt(w,h,count,{col,size:{w,h,count}})
  // The deep and light stops echo the pair of blue bottles on his belt.
  const [ink,navy,deep,bottle,blue,water,sky,shine,white]=swatch(
    '0b0e1a 0f244b 113783 184da9 216fda 249efa 54cbff b2e1ff fff9e7')
  const brass=swatch('291c2b 593022 935121 c77a27 f5ad3a ffda71 fff2b0')
  const profile=[3.78,5.04,5.95,6.28,6.54,6.54,6.54,6.32,5.97,4.52,2.77,3.07,3.54,2.78,2.15]
  for(let k=0;k<count;k++)for(let j=0;j<h;j++)for(let i=0;i<w;i++){
    const x=i+.5-w/2,y=j+.5-h/2,ax=Math.abs(x),ay=Math.abs(y)
    const u=Math.min(ax,ay),v=Math.max(ax,ay),r=Math.hypot(x,y)
    // Four shallow facets give the white inlay a flat seat. The corners
    // are round so the vessel keeps a pear-shaped silhouette through turns.
    const inset=profile[k]-(k>=2&&k<=8?Math.max(v,r*.93):r)
    if(inset<0)continue
    const side=(-.84*x+.53*y)/r
    const edge=inset<.87
    let c
    if(k>=11){
      // Rolled brass lip, bright bevel and a small cross on the cap.
      const tone=[2,4,2,5][k-11]
      c=brass[Math.min(6,Math.max(0,Math.round(tone+1.67*side)))]
      if(k===14&&u<1)c=white
    }else if(k===10){
      c=side>.25?water:deep
    }else if(k===0){
      c=edge?ink:deep
      if(u<1&&v<3)c=white
    }else{
      // Spherical body with a beveled foot and a bright meniscus just
      // below the shoulder. The submerged core is visible in steep dives.
      c=[ink,navy,deep,bottle,blue,blue,water,sky,bottle,navy][k]
      if(side<-.48&&k>=3&&k<7)c=k<5?deep:bottle
      if(k===1&&side>.18)c=bottle
      if(k===8&&edge&&side>-.5)c=blue
      if(k===9)c=edge?deep:navy
      if(u>=2.5&&side>.16&&k>=3&&k<=4)c=sky
      if(u>=3.5&&side>.55&&k===7)c=shine
      if(u>=3.5&&k===8&&side>.52)c=white
      // Four markings are built into the shell, so the mark follows the
      // liquid's surface through the turn rather than facing the camera.
      if(k>=2&&k<=8&&inset<1.24){
        if(u<2||k>=4&&k<=7&&u<3)c=bottle
        if(k===5&&u<3)c=sky
        if(u<1||k===6&&u<3)c=white
      }
    }
    col[(k*h+j)*w+i]=c
  }
  glass.png(root+file)
  return {id,w,h,count,indexed:true,paletteBank:11,view:256,pos:[128,180],
    shadowSlice:1,lightScale:1,loop:1,fps:1,rate:120,solid:0,parts:[],
    paints:[{emissive:[[255,249,231],[84,203,255],[178,225,255]],blink:[],frames:[file],parts:[]}]}
}
