// Hand-built Susuki slice stacks for Twin Gates. From the project root:
// node art/siege.mjs. Coordinates are in the same units as hero sockets.
import {mkdirSync,writeFileSync} from 'node:fs'
import {sculpt,swatch} from './volume.mjs'
const out='assets/siege/'
mkdirSync(out+'sheets',{recursive:true})
const {PI,abs,sin,cos,hypot,floor,max,min,round}=Math, TAU=2*PI
const objects=[]
const stone=swatch('1d2534 303946 46515b 626c72 829099 a5b3b0 c6c6b8')
const marble=swatch('3c3b4b 5a5c66 7f858c 9da5a2 b8beb4 d9d5bd ede1be')
const dark=swatch('0f1524 161e2d 222d40 334354 475b68 72828a')
const brass=swatch('4c2b21 6c3e24 946029 b78138 dda64d f5cc77 ffeeb3')
const wood=swatch('291c25 402631 5a3733 78503a 9f7047 af8f64')
const iron=swatch('1c2032 354358 466078 698598 9eb4bb c0d4d1 f0eee1')
const grass=swatch('0f2a2e 164037 20533e 366746 51804f 73975b 92b967')
const moss=swatch('173035 225342 37725a 609558 93a451 cfbc60')
const jade=swatch('082b3d 0a4154 075a6a 07838a 0da8a1 2bceba 78edd2')
const coral=swatch('3a1830 5a1c31 841d38 ae2c3b d54342 f86b44 ff995c')
const lagoon=swatch('063c50 0a6b80 0897af 0ac6d5 2ce1dc 67ffeb a8fff4 eaFFFF')
const sunset=swatch('661533 a82048 e33746 fa5a36 ff8537 ffa857 ffda86 fff5c6')
const frost=[0xe6ffff,0xc0ebe4,0xfef5cd],light=0xfbffff
const lamp=swatch('ff8130 fdb534 ffe864 fff8c8')
const teams=[jade,coral], gems=[lagoon,sunset], names=['tide','sun']
const glow=[...lagoon.slice(4),...sunset.slice(4),...lamp,...frost,light]
function stack(id,w,h,n,draw,frames=1,shadow=0) {
  const sheets=[]
  for(let i=0;i<frames;i++) {
    const v=sculpt(w,h,n)
    draw(v,i)
    const sheet='sheets/'+id+(frames>1?'-'+i:'')+'.png'
    v.png(out+sheet);sheets.push(sheet)
  }
  objects.push({id:'tg-'+id,w,h,count:n,view:192,pos:[96,143],indexed:true,paletteBank:12,
    shadowSlice:shadow,lightScale:1,loop:frames/12,fps:12,rate:120,solid:0,parts:[],paints:[{
      blink:[],parts:[],emissive:glow.map(c=>[c>>16,c>>8&255,c&255]),frames:sheets}]})
}
function lathe(v,profile,mat,power=2,ox=0,oy=0) {
  v.loft(profile.map(([z,r,y=r])=>[z,ox,oy,r,y]),mat,power)
}
function box(v,x,y,z,w,h,d,m,b=9){
  v.loft([[z,x,y,w,h],[z+d,x,y,w,h]],m,b)
}
function ring(v,r,z,wide,m,start=0,end=TAU,steps=64) {
  const path=[]
  for(let i=0;i<=steps;i++){
    const a=start+(end-start)*i/steps
    path.push([cos(a)*r,sin(a)*r,z,wide])
  }
  v.chain(path,m)
}
function petal(v,a,r,z,size,m) {
  const c=cos(a),s=sin(a)
  v.loft([[z,r*c,r*s,size,size],[z+size*2,(r+1)*c,(r+1)*s,size*0.86,size*0.86],[z+size*4,(r+5)*c,(r+5)*s,.3,.3]],m,1.3)
}
function blocks(x,y,z,nx,ny,nz,u){
  const row=floor(z/10)
  const theta=(Math.atan2(y,x)/TAU+.5)*14+0.5*(row%2)
  if((z%10<1.24||theta-floor(theta)<.039)&&nz<0.7)return dark[2]
  return (floor(theta)+row*3)%5===0?marble:stone
}
// Ring walls with alternating quoins, bronze ribs, hanging team insignia
// and a cradle. Each tower carries a separate floating cut crystal.
for(let id=0;id<2;id++){
  const cloth=teams[id], gem=gems[id], key=names[id]
  stack('watch-'+key,96,96,76,v=>{
    lathe(v,[[0,41],[4,41],[7,38],[10,38],[12,34]],stone,3)
    lathe(v,[[6,39],[8,40],[10,38]],brass,3)
    lathe(v,[[11,34],[13,33],[21,31],[34,25],[62,21],[70,23]],blocks)
    lathe(v,[[25,31],[28,31],[30,28]],dark)
    lathe(v,[[31,27],[33,28],[35,26]],brass)
    lathe(v,[[60,22],[64,27],[66,28],[68,28]],brass)
    lathe(v,[[66,26],[72,32],[77,32],[80,29]],dark,2.4)
    lathe(v,[[71,32],[73,33],[76,32]],cloth,2.4)
    lathe(v,[[76,31],[78,32],[80,28]],brass,2.4)
    lathe(v,[[80,28],[83,25]],marble)
    lathe(v,[[82,20],[85,18]],dark)
    ring(v,16,85,1.25,gem[5])
    ring(v,10,86,1.15,gem[3])
    for(let i=0;i<8;i++){
      const a=i*PI/4,c=cos(a),s=sin(a)
      if(i%2===1){
        // Tapered skirting buttress and corner pinnacles.
        v.loft([[7,c*36,s*36,6,6],[14,c*35,s*35,6,6],[24,c*31,s*31,5,5],
          [35,c*27,s*27,4,4],[62,c*24,s*24,3.8,3.8],[73,c*29,s*29,5,5]],marble,1.6)
        for(const [z,r] of [[15,35],[35,27],[62,24]])v.ball(c*r,s*r,z,5.4,5.4,3.4,brass)
        lathe(v,[[75,6],[81,6],[85,5],[92,5],[95,3]],marble,3,c*27,s*27)
        lathe(v,[[92,5],[95,6],[98,4]],brass,3,c*27,s*27)
        petal(v,a,27,96,3.3,gem)
      }else{
        // Coloured, gold-trimmed heraldic cloth on all four facades.
        const panel=(low,hi,r,w,depth,mat)=>{
          const rows=[[low,r+0.65,w*.16],[low+8,r,w],[hi,r-3,w]]
          v.loft(rows.map(([z,q,b])=>[z,q*c,q*s,abs(s)*b+abs(c)*depth,abs(c)*b+abs(s)*depth]),mat,6)
        }
        panel(32,64,28,10,2.4,brass)
        panel(35,63,29,8,2.2,cloth)
        v.loft([[41,31*c,31*s,1,1],[49,30*c,30*s,2.1+3.3*abs(s),2.1+3.3*abs(c)],[56,29*c,29*s,0.5,0.5]],brass,1.6)
        v.ball(31*c,31*s,49,1.8,1.8,3.4,gem[5])
        v.ball(c*33,s*33,73,3.2,3.2,3.2,brass)
        v.ball(c*34,s*34,74,1.75,1.75,1.75,gem[6])
      }
    }
  })
  stack('prism-'+key,42,42,33,v=>{
    const facets=(x,y,z,nx,ny,nz)=>{
      const sector=(floor(4+Math.atan2(y,x)*4/PI)+8)%8
      let level=[4,5,3,2,4,6,3,5][sector]+(z>33?1:0)-(z<12?1:0)
      if(abs(x)+abs(y)<4)level=7
      return gem[min(7,max(0,level))]
    }
    lathe(v,[[1,.2],[14,12],[23,16],[29,14],[46,.35]],facets,1.45)
    for(let i=0;i<4;i++){
      let a=i*PI/2,c=cos(a),s=sin(a)
      v.rod([0,0,45],[c*14,s*14,28],.47,.85,gem[7])
      v.rod([c*16,s*16,22],[c*12,s*12,14],.65,.43,gem[6])
    }
    ring(v,15.2,23.,1.15,brass,0,TAU,8)
    for(let i=0;i<4;i++)v.ball(15*cos(i*PI/2),15*sin(i*PI/2),23,2,2,3.,gem[7])
  })
  // Core. Low wide stairs, curving golden braces, four energy braziers.
  stack('dais-'+key,152,152,52,v=>{
    lathe(v,[[0,69],[3,69],[7,65],[8,62],[12,62],[15,56],[17,56]],stone)
    lathe(v,[[9,63],[11,63]],brass)
    lathe(v,[[16,52],[19,53],[22,49]],dark)
    ring(v,46,22,2.6,cloth)
    ring(v,41,23,1.21,brass)
    lathe(v,[[21,36],[26,33],[29,31],[32,35],[34,32]],marble)
    lathe(v,[[32,31],[35,33],[38,27],[40,24]],brass)
    lathe(v,[[39,25],[43,23]],dark)
    ring(v,18,44,2.3,gem[5])
    for(let i=0;i<8;i++){
      const a=i*PI/4,c=cos(a),s=sin(a)
      if(i%2===0) {
        v.rod([c*65,s*65,9],[c*36,s*36,23],5.5,5.4,brass)
        v.rod([c*65,s*65,13],[c*36,s*36,27],2.7,2.7,cloth)
        v.ball(c*58,s*58,17,3.1,3.1,2.3,gem[6])
      } else {
        const radial=(profile,mat)=>v.loft(profile.map(([z,r,w])=>[z,c*r,s*r,w,w]),mat,1.33)
        radial([[3,62,15],[17,55,15],[29,48,13],[39,48,12],[54,53,8],[66,59,3]],marble)
        radial([[20,54,15],[23,52,16],[26,50,14]],brass)
        radial([[28,48,12],[32,49,13],[36,49,13]],cloth)
        radial([[36,49,13],[38,49,14],[42,50,11]],brass)
        radial([[58,53,8],[64,55,8],[75,59,.25]],gem)
        v.rod([c*57,s*57,27],[c*63,s*63,64],2.7,1.1,brass)
      }
    }
  })
}


// The first twelve poses form a full stride. The last six are the attack,
// including anticipation, the swept blade / bow release and the return.
for(let id=0;id<2;id++)for(let role=0;role<4;role++){
  const bow=role===1, captain=role===2, mega=role===3
  const cloth=teams[id], gem=gems[id], key=names[id]
  stack((bow?'archer-':captain?'captain-':mega?'mega-':'guard-')+key,64,mega?88:78,mega?45:captain?42:35,(v,i)=>{
    const strike=i>=12, phase=TAU*(i%12)/12, step=strike?0:sin(phase)
    const beat=strike?i-12:0
    const thrust=strike?[0,-.43,.44,1,.65,.1][beat]:0
    const spring=strike?[0,-.7,.0,.87,.49,.15][beat]:.6*abs(cos(phase))
    const z=17.4+spring, y=1.1+thrust*2.7
    // Boots and leather-clad knees face +Y, never mirror the shield.
    for(const s of [-1,1]){
      const foot=(strike?2:step*5.2)*s
      const lift=strike?0:max(0,s*cos(phase))*3.3
      const knee=[3.9*s,foot*.43+2.7,8.5+.55*lift]
      v.rod([3*s,0,z-2],knee,2.7,2.6,dark)
      v.rod(knee,[4*s,foot,3.+lift],2.65,2.2,wood)
      v.ball(4*s,foot+1.6,2.9+lift,2.85,4.2,2.7,dark)
      v.ball(4*s,knee[1]+1.6,knee[2],2.6,2.25,2.5,bow?wood:iron)
      v.rod([2.*s,-3.,z+6],[5.3*s,-8.6+step*1.7,z-6],3.7,2.1,cloth)
    }
    v.loft([[z-6,0,y,8.1,5.4],[z-1,0,y,6.,5.3],[z+5.8,0,y,7.3,5.0],
      [z+10.,0,y,8.3,5.7],[z+11.,0,y,5,4]],bow?cloth:iron,2.5)
    lathe(v,[[z-1.6,7.7,5.8],[z+.5,7.5,5.7]],wood,2.5,0,y)
    v.ball(0,y+5.7,z-.5,2.1,1.3,1.7,brass)
    v.ball(0,y,z+10.,8.,6.5,3.8,cloth)
    for(const s of [-1,1]){
      v.ball(8.15*s,y,z+7.6,3.8,4.25,4,bow?wood:brass)
      v.ball(8.3*s,y,z+8.9,3.7,4.22,3.54,cloth)
    }
    if(bow){
      // High pointed hood, glowing eyes, diagonal back quiver.
      v.loft([[z+10,0,y,7.6,6.6],[z+17.,0,y,8.4,7.65],[z+22,0,y-1.8,7.3,6.4],
          [z+26,0,y-4.,4.,4.],[z+29,0,y-8.,.3,.3]],cloth,2.2)
      v.ball(0,y+4.8,z+16.,6.,3.7,5.6,dark)
      v.rod([-4.,-5.,z-2],[7.3,-7.,z+17.],3.35,3.8,wood)
      v.rod([5.7,-6.8,z+14],[7.3,-7.,z+17.],4.,4.25,brass,true)
      for(let j=0;j<3;j++){
        const end=[8.+j*1.8,-7.,z+22+j]
        v.rod([6.+j,-7.,z+16],end,.84,.78,wood)
        v.rod(end,[end[0]+1.55,-7,end[2]+2.7],1.45,.78,gem[3])
      }
      for(const s of [-1,1])v.ball(s*2.9,y+8.3,z+16.9,1.6,1.12,1.26,gem[6])
      const front=12.4+(strike?-thrust*2:step*.9)
      v.rod([-7,y,z+7],[-2,front,z+3.1],2.4,2.35,wood)
      v.rod([7,y,z+7],[3,front-4,z+3.5],2.4,2.35,wood)
      v.rod([0,5,z+4],[0,front+4,z+5.5],2.4,1.55,brass)
      for(const s of [-1,1]){
        v.chain([[0,front+1,z+6,1.55],[s*6,front+1.8,z+6,1.6],[s*11,front,z+6,1.3],[s*14,front-4,z+6,.9]],brass)
        v.rod([s*14.,front-4,z+6],[0,front-(thrust>.6?2:7.),z+6],.6,.6,iron[5])
      }
      if(thrust<.55){
        v.rod([0,front-5.,z+6.6],[0,front+6,z+6.6],1.05,.82,wood)
        v.rod([0,front+4.,z+6.6],[0,front+9,z+6.6],2.1,.24,gem[6])
      }
    }else{
      // Slotted helm, cheek guards and a swept team plume.
      v.ball(0,y,z+17.5,8.05,7.52,8.45,iron)
      v.ball(0,y+5.3,z+16.3,7.,3.1,5.5,dark)
      for(const s of [-1,1]){
        v.ball(s*2.6,y+8.01,z+17.,1.61,1.,1.09,gem[6])
        v.rod([s*6.4,y+4.,z+20.],[s*6.1,y+5.2,z+12],1.89,2.12,iron)
      }
      v.rod([0,y+6.,z+21],[0,y+8.4,z+14],1.54,.8,brass)
      lathe(v,[[z+18.1,8.8,8.6],[z+20.,8.7,8.35]],brass,2.5,0,y)
      v.chain([[0,y+4,z+22,2.2],[0,y,z+26,3.],[0,y-5,z+28.,3.2],[0,y-12,z+27+step,2.],[0,y-16,z+22,.7]],cloth)
      if(mega) {
        // A broad mantlet, crenellated helm and two pennants. Its square
        // silhouette distinguishes the breach guard from the horned captain.
        for(const s of [-1,1]){
          v.chain([[s*3,-3,z+6,4.7],[s*6,-8,z,4.9],[s*7,-12+step,z-10,4.5]],cloth)
          v.rod([s*7,-5,z+6],[s*14,-7,z+33],1.2,1.3,brass)
          v.loft([[z+16,s*15,-8+step,1,1],[z+25,s*16,-7,4,2],
            [z+32,s*15,-7,3,1.9]],cloth,5)
          v.ball(s*14,-7,z+34,2,2,2.4,gem[5])
          v.ball(s*10,y,z+9,6.6,6.9,6.2,brass)
          v.ball(s*10,y,z+11,5.9,6.1,5,cloth)
          v.ball(s*12,y+4.8,z+12,2.9,2,2.9,gem[4])
        }
        lathe(v,[[z+11,8,7.3],[z+23,9.3,8.5],[z+25,8,7.3]],dark,4,0,y)
        lathe(v,[[z+20,10,9],[z+23,10,9],[z+25,8,7.3]],brass,4,0,y)
        box(v,0,y+8,z+16,6.5,1.4,2.2,gem[5])
        box(v,0,y+9.3,z+12,1.1,1.1,10,brass)
        for(const side of [-1,1])for(const end of [-1,1]){
          box(v,side*6.5,y+end*5.6,z+22,2.8,2.6,6,brass)
        }
        v.ball(0,y,z+26,5,5,6.3,gem)
      }else if(captain){
        // A broad split crest and gold-edged pauldrons. The heavy unit
        // remains recognisable from behind and at the long camera distance.
        for(const s of [-1,1]){
          v.ball(s*9.7,y,z+8,5.5,5.6,4.7,brass)
          v.ball(s*10,y,z+9.4,4.65,5.03,4.2,cloth)
          v.ball(s*10.4,y,z+12.2,2.1,2.72,2.6,gem[4])
          v.chain([[s*4,y+1,z+22,3.8],[s*7,y,z+26,3.6],[s*11.2,y-2,z+29,2.55],
                   [s*12.7,y-4,z+34,.9]],brass)
          v.chain([[s*4,y+1,z+23,1.8],[s*7,y,z+26,1.67],[s*11.7,y-3,z+31,.9]],gem[4])
          v.chain([[s*2,-4,z+6,3.9],[s*6,-8,z-1,4.1],[s*7,-11+step*1.5,z-9,3.1]],cloth)
        }
        v.chain([[0,y+3,z+25,3],[0,y,z+31,3.2],[0,y-7,z+33,3.5],[0,y-15,z+31,3.],
                 [0,y-20,z+21+step,1.3]],cloth)
        v.ball(0,y,z+34,2,2.8,2.4,gem[4])
        v.ball(0,y-7.5,z+17,5.4,2.8,7.7,brass)
      }
      // Kite shield. The small front boss stays readable at long distance.
      const sx=-9.2,fy=8.3-thrust*1.62
      v.rod([-8.,y,z+7],[sx,fy-1.65,z+2],2.5,2.3,dark)
      for(const [dy,w,mat] of [[0,7.5,brass],[1.0,6.,cloth]]){
        v.loft([[z-7+dy,sx,fy+dy,.8,1.3],[z-.5,sx,fy+dy,w,2.6],
          [z+10.-dy,sx,fy+dy,w,2.6],[z+12.-dy,sx,fy+dy,1.,1.2]],mat,4)
      }
      v.ball(sx,fy+3.5,z+4,2.34,1.13,3.66,brass)
      v.ball(sx,fy+4.2,z+4,1.42,.97,2.,gem[5])
      const hand=[9.4-3*thrust,6+thrust*6+step,z+2.+thrust*1.5]
      const theta=.67+thrust*1.08+step*.12
      const grip=q=>[hand[0]+(.108-thrust*.29)*q,hand[1]+sin(theta)*q,hand[2]+cos(theta)*q]
      v.rod([8.,y,z+8],hand,2.76,2.1,iron)
      v.ball(...hand,2.9,2.9,2.8,wood)
      v.rod(grip(-4),grip(4),1.2,1.33,brass)
      const g=grip(4)
      v.rod([g[0]-4,g[1],g[2]],[g[0]+4,g[1],g[2]],1.37,1.37,brass)
      if(mega) {
        box(v,sx-1,fy,z-8,8,2.6,22,brass)
        box(v,sx-1,fy+1.5,z-6,6.6,2.6,18,cloth)
        v.ball(sx-1,fy+4,z+3,3.8,1.8,5.4,gem)
        // Two steel faces on a counterweighted, crystal-cored maul.
        v.rod(grip(-6),grip(23),1.85,1.85,brass)
        const [mx,my,mz]=grip(17)
        v.rod([mx-8,my,mz],[mx+8,my,mz],6,6,dark,true)
        for(const s of [-1,1]){
          v.rod([mx+s*5,my,mz],[mx+s*7,my,mz],6.8,6.8,brass,true)
          v.rod([mx+s*7,my,mz],[mx+s*10,my,mz],6.,7.,iron,true)
          v.ball(mx+s*10,my,mz,1.3,4.3,4.3,gem[4])
        }
        v.ball(mx,my,mz,4,6.7,6.7,gem)
      } else if(captain) {
        v.rod(g,grip(18),1.68,1.6,brass)
        const [mx,my,mz]=grip(17)
        v.rod([mx-6,my,mz],[mx+6,my,mz],4.8,4.8,iron)
        for(const s of [-1,1]){
          v.rod([mx+s*5,my,mz],[mx+s*7,my,mz],5.35,5.,brass)
          v.ball(mx+s*7,my,mz,1.55,3.4,3.7,gem[4])
        }
        v.rod(grip(16),grip(23),2.8,.22,gem[5])
      } else {
        v.rod(g,grip(20),2.02,1.79,iron)
        v.rod(grip(19.),grip(24),1.96,.14,iron[5])
        v.rod(g,grip(22),.8,.85,frost[0])
      }
    }
  },18)
}


// Boundary stones, pennants, mooring posts and low growing river plants.
// Nothing sticks up in the lanes apart from the two armies and towers.
for(let id=0;id<2;id++){
  const cloth=teams[id], gem=gems[id], key=names[id]
  stack('standard-'+key,62,38,61,(v,i)=>{
    lathe(v,[[0,14],[4,14],[7,11],[15,9],[17,11],[20,10]],stone,4)
    lathe(v,[[17,11],[19,12]],brass,4)
    v.rod([0,0,14],[0,0,81],2.7,1.9,wood)
    v.rod([-19,0,73],[19,0,73],1.68,1.68,brass)
    v.ball(0,0,78,4.,4.,3.8,brass)
    petal(v,0,0,78,2.4,gem)
    for(let n=-13;n<=13;n++) {
      const curve=[]
      for(let j=0;j<=13;j++){
        const w=i*TAU/6-j*.45+n*.042
        const end=41+abs(n)*.69
        curve.push([n+sin(w)*j*.17,1+sin(w)*j*.21+j*.3,72+(end-72)*j/13,1.13])
      }
      for(let j=1;j<curve.length;j++){
        const border=abs(n)>11||j===13
        const seal=Math.abs((abs(n)*1.1 + abs(j-6.1)*2.1)-6.)<1.6
        v.rod(curve[j-1],curve[j],1.12,1.18,border||seal?brass:cloth)
      }
    }
  },6)
  stack('lamp-'+key,32,32,29,v=>{
    lathe(v,[[0,14],[4,14],[6,11],[22,9],[24,12],[27,12]],stone,4)
    lathe(v,[[18,10],[21,11],[22,10]],cloth,4)
    lathe(v,[[24,12],[26,13],[29,11]],brass,4)
    lathe(v,[[28,7],[32,8],[40,1]],gem,1.3)
    v.ball(0,0,35,3.8,3.8,5.6,gem[6])
    for(let j=0;j<4;j++)petal(v,j*PI*.5,9.,28.,1.95,brass)
  })
}
stack('crook',40,40,28,v=>{
  lathe(v,[[0,11],[4,11],[5,7],[26,6],[28,8],[32,8],[34,6]],wood,3)
  for(const z of [6,21,30])lathe(v,[[z,7],[z+2.,7.6]],brass,3)
  lathe(v,[[33,6],[35,5],[38,4]],dark,3)
  v.ball(0,0,38,3.7,3.7,3.,lamp[2])
})
stack('parapet',110,36,22,v=>{
  for(const i of [-1,0,1]){
    let x=i*34
    box(v,x,0,0,16.9,14,9,stone)
    box(v,x,0,8,16.,12,10,dark)
    box(v,x,0,18,16.85,15,4,stone)
    if(i===0)box(v,x,0,21,12,13,7,marble)
    else box(v,x,0,12,13,12.4,2,brass)
  }
})
stack('ruin',100,96,23,v=>{
  lathe(v,[[0,39],[3,40],[6,37],[7,35]],dark,2.7)
  for(let i=0;i<17;i++){
    const a=2.3999*i, z=5+(i*23%9)
    const r=12+(i*31%23)
    const x=r*cos(a),y=r*sin(a)
    lathe(v,[[0,9],[z,11],[z+4,7]],i%2===0?stone:dark,4,x,y)
  }
  v.rod([-22,-17,9],[20,11,15],2.8,2.2,brass)
  v.rod([18,-23,14],[27,-26,28],4.5,2.45,stone)
  v.ball(13,16,14,7,7,5,marble)
})
function rng(seed){
  return ()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
}
for(let n=0;n<3;n++)stack('bank'+n,94,74,25,v=>{
  const r=rng(731+13*n)
  for(let i=0;i<6;i++){
    const x=(r()-.5)*53,y=(r()-.5)*34,z=7.+r()*9.
    lathe(v,[[0,12,11],[z,x>0?14:11,10],[z+6,10,7],[z+9,4,4]],i%2?stone:dark,3,x,y)
    v.ball(x+2.,y,z+6,10,7,4.2,moss)
  }
  for(let i=0;i<52;i++){
    const x=(r()-.5)*76,y=(r()-.5)*53
    const z=8.8+r()*7.8
    v.ball(x,y,z,4.8,5.,4.+r()*5.,r()<.4?moss:grass)
    v.rod([x,y,z],[x+(r()-.5)*8,y+5*r(),z+r()*12],1.51,.45,grass)
    if(r()<.32)v.ball(x,y,z+6,1.75,1.73,1.97,n===0?0xffce69:n===1?0xf9a8a2:0xbad1e9)
  }
})
stack('fir',68,72,62,v=>{
  v.rod([0,0,6],[0,0,83],6.,1.9,wood)
  const r=rng(644)
  for(let i=0;i<10;i++){
    const z=15+i*6.6, w=25.-i*1.95
    for(let j=0;j<11;j++){
      const a=j*TAU/11+i*.5, s=(.42+r()*.3)*w
      const x=cos(a)*s,y=sin(a)*s
      v.loft([[z-3,x,y,1.,1.],[z+1,x,y,w*.43,w*.47],[z+7,x*.75,y*.75,w*.35,w*.35],[z+17.,0,0,.7,.7]],r()>.29?grass:moss,1.75)
    }
  }
})
stack('reed',40,44,21,v=>{
  let r=rng(1127)
  for(let i=0;i<23;i++){
    let x=(r()-.5)*22,y=(r()-.5)*28
    const end=[x+(r()-.5)*11.,y-6.,11.+r()*15.]
    v.rod([x,y,1.5],end,1.49,.38,moss)
    if(i%3===0)v.ball(...end,1.36,1.51,3.5,i%2?0xc7b373:0xd9c38b)
  }
})
stack('lily',62,56,7,v=>{
  for(const [x,y,r] of [[-12,-6,9],[8,6,12],[16,-8,6],[-8,10,7]]){
    v.ball(x,y,1.4,r,r*.75,1.5,grass)
    v.rod([x,y,3],[x+r*.5,y+r*.24,3],.65,.98,moss[4])
  }
  for(let k=0;k<8;k++)v.ball(8+cos(k*.785)*3.,6+sin(k*.785)*3.,4,1.94,1.97,1.81,frost[2])
  v.ball(8,6,5.,1.94,1.94,1.75,0xffb055)
})
// The river wardens are living chunks of the old causeway. The elder
// attacks with stone gauntlets. The smaller sprout carries a seed sling.
const bark=swatch('251d2b 4a3339 704533 935b37 b07d49 d7a365')
const fern=swatch('0f3036 1d4b44 2f7051 4c9560 6eaf64 a2cd71 dbe989')
const rust=swatch('492a35 763434 a84931 c96b36 ea9548 f6be65 f9d67a')
const amber=swatch('773923 b05724 e68528 ffba3d ffd474 ffedab fffbdb')
const nectar=swatch('075048 0d8c65 19b174 39df86 7fffa5 b9ffc6 ebfff3')
glow.push(...amber.slice(4),...nectar.slice(3))
// Siege workshops guard the outer passes. The sling pivots about a fixed
// brass axle while the four spoked wheels advance with distance travelled.
function firestone(v,x,y,z) {
  v.ball(x,y,z,6.7,6.7,6.6,dark)
  for(let j=0;j<5;j++){
    const a=TAU*j/5
    v.chain([[x,y,z+6,1.3],[x+cos(a)*5,y+sin(a)*5,z+4,1.1],
      [x+cos(a+.24)*6.5,y+sin(a+.24)*6.5,z,1.25]],amber[4])
  }
}
stack('shot',18,18,11,v=>firestone(v,0,0,7))
stack('catapult',64,84,42,(v,i)=>{
  const swing=i>=12, phase=swing?0:TAU*i/12
  const kick=swing?[0,-.5,.1,1,.65,.16][i-12]:0
  const z=13+abs(cos(phase))*.6
  for(const a of [-1,1]){
    v.rod([-21,a*13,10],[21,a*13,10],2.7,2.7,dark)
    for(const s of [-1,1]){
      const x=17*s,y=a*13
      v.rod([x-3.1,y,10],[x+3.1,y,10],10.,10.,iron,true)
      v.rod([x-3.4,y,10],[x+3.4,y,10],8.,8.,wood,true)
      for(let j=0;j<6;j++){
        const theta=j*PI/3+phase
        v.rod([x+3*s,y,10],[x+3*s,y+7.6*sin(theta),10+7.6*cos(theta)],1.27,1.1,brass)
      }
      v.ball(x+3.5*s,y,10,2.6,3.4,3.4,brass)
      v.ball(x+5.4*s,y,10,1.4,2,2,amber[4])
    }
  }
  box(v,0,0,z-2,14.,19.,5.,bark)
  for(const s of [-1,1]){
    box(v,11*s,0,z-4,2.7,22.,8.,wood)
    for(const a of [-1,1]){
      box(v,11*s,a*18,z-4,3.1,2.2,9.,brass)
      v.rod([11*s,a*15,z+3],[10*s,0,z+21],2.8,3.2,bark)
    }
    v.ball(10*s,0,z+21,4.7,4.7,4.7,brass)
    v.ball(14*s,0,z+21,2.5,2.65,2.65,amber)
    v.rod([10*s,11,z+3],[9*s,10,z+24],2.1,1.7,brass)
    v.ball(9*s,10,z+25,2.4,2.4,3.4,amber[5])
  }
  box(v,0,18,z,10.,3.,9.,brass)
  box(v,0,19,z+1,9.,3.,7.,rust)
  v.ball(0,22,z+5,3.9,2.7,4.,amber)
  v.rod([-11,0,z+21],[11,0,z+21],2.6,2.6,iron)
  const angle=.29+1.52*kick
  const arm=d=>[0,-cos(angle)*d,z+21+sin(angle)*d]
  v.rod(arm(-11),arm(19),3.3,2.3,bark)
  v.ball(...arm(-10),5.4,5.8,5.4,brass)
  const [x,y,h]=arm(18)
  v.ball(x,y,h,8.,8.,3.8,brass)
  v.ball(x,y,h+1.4,7.,7.,3.,dark)
  if(!swing||i<=14)firestone(v,x,y,h+5.)
},18)
for(const elder of [true,false]){
  stack(elder?'elder':'sprout',84,88,54,(v,i)=>{
    const swing=i>=12, phase=TAU*(i%12)/12
    const t=swing?[0,-.55,.21,1,.6,.15][i-12]:0
    const step=swing?0:sin(phase), bounce=swing?1.5*t:1.55*abs(cos(phase))
    const z=24+bounce, y=1+3*t
    for(const s of [-1,1]){
      const foot=step*6*s, h=swing?0:max(0,s*cos(phase))*4.
      v.rod([s*6,0,z],[s*7,foot,6+h],5.2,3.8,bark)
      v.ball(7*s,foot+2,5+h,6.3,7.8,4.7,stone)
      for(let j=-1;j<2;j++)v.ball(7*s+j*3,foot+7,2.7+h,1.9,3.,2.55,marble)
      v.ball(7*s,foot*.5+3,12+h,5,4.,5.,moss)
    }
    lathe(v,[[z-7,10,7],[z+2,14,9],[z+12,16,11],[z+16,11,8]],bark,2.9,0,y)
    for(let i=0;i<5;i++){
      const a=i*TAU/5+.3
      v.ball(10*cos(a),y+7.5*sin(a),z+8,7.3,5.7,8.,i%2?stone:dark)
    }
    // A brass setting, chest lantern and two carved eyes.
    v.ball(0,y+11.,z+8.,6.5,2.9,6.6,brass)
    v.ball(0,y+13.,z+8.,3.8,2.3,4.1,amber)
    v.ball(0,y+15.,z+8.,1.4,1.1,2.6,amber[6])
    v.ball(0,y,z+17,13,10.,7.,fern)
    v.ball(0,y+4,z+22,10.,9.,8.5,dark)
    v.ball(0,y+10,z+24.,11.,4.7,6.,elder?stone:wood)
    for(const s of [-1,1]){
      v.ball(4*s,y+14,z+23.,2.4,1.2,1.9,amber[5])
      v.ball(4*s,y+15,z+23.,1.,.8,1.4,amber[6])
      v.rod([1*s,y+14.,z+25.],[8*s,y+12.2,z+27.],1.3,2.35,moss)
      const off=elder?(s===1?t*17:-t*4):t*9
      const wrist=[s*(elder?22.:17.),y+7.-step*4.*s+off,z-4.+(s===1?10*t:2*t)]
      v.rod([s*13,y,z+12.],wrist,5.5,3.6,bark)
      v.ball(s*16,y,z+13,8.5,8,7.8,stone)
      v.ball(s*17,y,z+17,8.4,8.5,4.8,fern)
      for(let k=0;k<4;k++){
        const a=k*2.39
        v.ball(s*16+5*cos(a),y+6*sin(a),z+20,3.2,3.,3.4,k%2?moss:grass)
      }
      v.ball(...wrist,elder?8.7:5,elder?9.5:5,elder?9.5:5,stone)
      v.ball(wrist[0],wrist[1]+(elder?7:4),wrist[2],4.,2.,4.,brass)
      v.ball(wrist[0],wrist[1]+(elder?9:5),wrist[2],2.7,1.,2.7,amber[4])
      if(elder){
        v.chain([[s*6,y+1,z+24.,3.6],[s*14,y-3,z+31.,2.8],[s*19,y-5,z+40.,1.2]],bark)
        v.rod([s*12,y-2,z+31.],[s*11,y-5,z+39.],1.75,.7,marble)
        v.ball(s*19,y-5,z+40.,1.55,1.4,2.,amber[4])
      } else {
        const top=z+36.+t*4.
        v.rod([s*18,y+13,z-2],[s*19,y+13,top],1.8,1.6,bark)
        v.rod([s*18,y+13,top-5],[s*23,y+13,top+6],2.,.55,brass)
        v.ball(s*19,y+13,top,4.,4.,4.,amber)
      }
    }
    for(let j=0;j<8;j++){
      const a=j*TAU/8
      v.ball(cos(a)*7.,y+3+sin(a)*6.,z+29.,5.2,4.6,3.7,elder?fern:rust)
    }
    for(let j=0;j<5;j++)petal(v,j*TAU/5,3,z+30.,elder?2.45:3.2,elder?moss:rust)
  },18)
}
// Broad canopies and small coloured patches break the repeated evergreen edge.
for(let id=0;id<2;id++)stack('crown'+id,98,98,72,v=>{
  const r=rng(1134+id*57)
  v.rod([0,0,6],[1,-1,69],6.9,3.2,bark)
  for(let i=0;i<13;i++){
    const a=2.399*i, radius=23.-i*1.35
    const x=radius*cos(a),y=radius*sin(a),z=43+i*3.35
    v.rod([0.,0.,23+i*2.8],[x,y,z],3.7,1.8,bark)
    v.ball(x,y,z,18,18,13.4,id?rust:grass)
    for(let j=0;j<11;j++){
      const d=r()*TAU
      v.ball(x+12.*cos(d),y+12.*sin(d),z+5.+r()*5.,7.3,7.2,7.+r()*3.,id?rust:(r()<.4?fern:moss))
    }
  }
})
stack('flowers',60,52,10,v=>{
  const r=rng(439)
  for(let j=0;j<39;j++){
    const a=TAU*r(), d=20*r(), x=d*cos(a), y=d*sin(a)
    const tip=[x+4*r()-2.,y+4*r()-2.,4+r()*6.]
    v.rod([x,y,1.7],tip,1.4,.7,r()<.5?grass:fern)
    if(j%3===0)v.ball(...tip,1.84,1.77,1.49,j%2?0xffde81:0xf9a8a2)
  }
})
// The old doors are sealed with timber. Moss runs over the lintel and
// down the broken masonry. The pair sits entirely on impassable ground.
stack('old-gate',168,94,88,v=>{
  const r=rng(391)
  const lichen=swatch('1d3940 375058 4a6661 6e8475 919e7b b2b787')
  const aged=swatch('323339 45454b 5f666a 757b78 939989 b1ac89 cbc3a2')
  const timber=swatch('221f2a 352936 493736 59493e 6e5a44 8c7050')
  for(const s of [-1,1]){
    const x=45*s
    box(v,x,1,1,21,24,7,stone)
    box(v,x,1,8,19,21,5,aged)
    for(let i=0;i<5;i++){
      const off=[1,-1,.4,0,-.8][i]*s
      box(v,x+off,0,13+10*i,13.8+off*.4,16.3,9.5,i===2?stone:aged,5)
    }
    box(v,x,0,60,17,19,6,stone)
    box(v,x,0,66,19,21,4,aged)
    v.loft([[4,x+s*16,2,12,17],[16,x+s*16.,2,12,17],[49,x+s*11,1,4,8]],stone,4)
    for(let i=0;i<4;i++){
      const x=s*(4+i*8), z=61+Math.sqrt(33*33-x*x)
      box(v,x,0,1,3.8,7.7,z,dark)
      box(v,x,1,2,3.5,8,z-1,timber)
    }
    for(const z of [22,59]){
      box(v,s*20,0,z,12,10.,3.7,dark)
      for(const x of [12,25])for(const y of [-10.2,10.2])
        v.ball(s*x,y,z+1.9,1.58,1.1,1.7,brass)
    }
  }
  for(let j=0;j<15;j++){
    const tilt=(j+.5)*PI/15, x=cos(tilt), z=sin(tilt)
    const outer=50+(j===7?8:0)+(j===2||j===3?-6:0)
    const tint=j===7?marble:(j%3===0?stone:aged)
    for(const y of [-8,-1,6]){
      v.rod([x*34,y,64+z*34],[x*outer,y,64+z*outer],4,6.2,tint)
    }
    for(const y of [-14,12])v.rod([32*x,y,64+32*z],[38*x,y,64+38*z],3.7,4.2,stone)
  }
  for(const s of [-1,1]){
    const y=s*11
    v.chain([[0,y,32,1.9],[-12,y,47,1.9],[0,y,62,1.9],[12,y,47,1.9],[0,y,32,1.9]],brass)
    v.loft([[39,0,y,1,1],[47,0,y,6,3],[55,0,y,1,1]],lichen,1.3)
    v.ball(0,y+s*3,47,2.1,1.7,2.4,brass[4])
  }
  for(let j=0;j<29;j++){
    const a=TAU*r(), d=53+r()*18, x=d*cos(a), y=d*.48*sin(a)
    const h=3+r()*8
    v.ball(x,y,h,6+r()*5,5+r()*4,h*.98, j%4===0?aged:stone)
    if(j%3)v.ball(x,y,1.75*h,6.,5.,3.,lichen)
  }
  for(let i=0;i<27;i++){
    const a=PI*(.03+.48*r()+(i%3===1?.44:0.)), x=cos(a)*49.,y=-11.+r()*24.,z=63+sin(a)*49.
    v.ball(x,y,z,5+r()*3,4+r()*4,3.6,i%2?lichen:fern)
    if(i%3)continue
    for(let j=0;j<7+i%5;j++){
      v.ball(x+2*sin(.61*j),13+sin(.4*j),z-3*j,3-j*.14,2.6,3.3,j%3?fern:moss)
    }
  }
})
stack('bluebells',58,52,15,v=>{
  const r=rng(379)
  for(let j=0;j<31;j++){
    const a=TAU*r(),d=20*r(),x=d*cos(a),y=d*sin(a)
    const z=8+r()*10
    v.rod([x,y,1.4],[x+2,y,z],1.2,.6,fern)
    v.rod([x+1,y,4.],[x-3,y+2,9],1.3,.5,grass)
    if(j%2===0)for(let k=0;k<3;k++)v.ball(x+2+k%2,y,z-2*k,1.83,1.83,1.85,[0xbfc4f2,0x9284d0,0x66649d][k])
  }
})
stack('seed',36,36,23,v=>{
  v.ball(0,0,15,10.6,10.6,10.6,nectar)
  v.ball(-3,6,20,3,3,3,nectar[6])
  ring(v,11.8,14.,1.4,brass)
  for(let j=0;j<5;j++)petal(v,j*TAU/5,6.8,2.,1.84,fern)
  v.ball(0,0,26.,2.6,2.4,3.5,nectar[4])
})
stack('ward',64,60,55,v=>{
  lathe(v,[[0,18],[5,18],[9,13],[27,10],[34,12]],stone,3)
  lathe(v,[[28,12],[32,13],[34,11]],brass,3)
  for(const s of [-1,1]){
    v.chain([[s*9,0,29,4.2],[s*16,0,42,3.5],[s*15,0,52,2.4],[s*8,0,60,1.]],bark)
    v.ball(s*15,0,52,4,4,3.5,brass)
  }
  lathe(v,[[35,1],[47,9],[59,1]],amber,1.4)
  v.ball(0.,6.,47.,2.1,2.3,4.,amber[6])
})
// Two translucent discs ground feet without changing engine shadows.
stack('contact',46,42,2,v=>v.ball(0,0,0.5,20,17,1.12,dark[0]))
stack('lucent',12,12,5,v=>v.ball(0,0,2.8,4,4,2.45,light))

// Healing springs. The team enamel wraps the stone basin, while the
// water, floating cross and their animation have separate clocks.
for (let id=0;id<2;id++) {
  const cloth=teams[id], gem=gems[id]
  stack('spring-'+names[id],80,80,27,v=>{
    lathe(v,[[0,36],[4,36],[7,32],[9,32]],stone,2.35)
    lathe(v,[[6,33],[8,34],[10,32]],brass)
    lathe(v,[[9,32],[13,31],[15,34]],cloth)
    lathe(v,[[14,35],[16,35],[18,33]],marble)
    ring(v,31,18,1.4,brass)
    // Alternate cut stones, with bronze leaf spurs and coloured lenses.
    for(let i=0;i<8;i++){
      const a=i*PI/4, c=cos(a), s=sin(a)
      ring(v,34,17,1.6,i%2?stone:marble,a+.036,a+PI/4-.036,8)
      v.rod([c*34,s*34,4],[c*34,s*34,17],3.7,3.1,brass)
      v.ball(c*34,s*34,18,3.6,3.6,3.4,cloth)
      v.ball(c*34,s*34,19,2.35,2.35,2.8,gem[5])
      if(i%2)petal(v,a,30,17,2.15,brass)
    }
    // The part below the surface stays visible while recharging.
    lathe(v,[[16,29],[17.6,29]],dark)
    lathe(v,[[17,27],[18.4,27]],cloth)
    lathe(v,[[17,10],[22,9],[26,5],[29,6],[33,12],[35,12]],marble)
    lathe(v,[[21,10],[23,9],[24,7]],brass)
    lathe(v,[[27,6],[30,8],[32,11]],cloth)
    ring(v,11,35,1.85,brass)
    lathe(v,[[35,10],[37,9]],gem[3])
  })
}
// A single loop shared by both teams. Stagger foam passing through the
// parabolic streams so the streams remain continuous at the loop seam.
stack('spring-water',60,60,26,(v,i)=>{
  const t=i/12
  lathe(v,[[0,28],[1.6,28]],(x,y)=>{
    const r=hypot(x,y)
    if(r<9)return null
    const wave=sin(r*.82-t*TAU+2*sin(4*Math.atan2(x,y)))
    return lagoon[wave>.91?5:wave>.35?4:wave>-.72?3:2]
  })
  for(let j=0;j<4;j++){
    const angle=j*PI*.5+PI*.25, c=cos(angle), s=sin(angle)
    const jet=u=>{
      const r=5+18*u
      return [c*r,s*r,20*(1-u)+23*u*(1-u)*4]
    }
    const path=[]
    for(let k=0;k<=14;k++) path.push([...jet(k/14),2.25-.82*k/14])
    v.chain(path,lagoon[4])
    for(let k=0;k<4;k++){
      const u=(t+j*.37+k/4)%1
      const [x,y,z]=jet(u)
      v.ball(x,y,z+.9,1.78,1.78,1.55,k%2?lagoon[6]:light)
      const a=k*2.39+j
      const high=1+u*(1-u)*32
      v.ball(23*c+u*5*cos(a),23*s+u*5*sin(a),high,1.6,1.6,1.84,lagoon[6])
    }
  }
},12)
stack('spring-cross',32,12,22,v=>{
  for(const [w,d,y,mat] of [[5.6,14,0,dark],[4.4,12.5,1.8,brass],[3.3,11,3.4,light]]){
    box(v,0,y,15-w,d,1.65,w*2,mat)
    box(v,0,y,15-d,w,1.65,d*2,mat)
  }
})
writeFileSync(out+'objects.json',JSON.stringify({refs:[{turn:35,t:1.3},{turn:200,t:2.7},{turn:0,t:0}],background:[26,31,39],objects},null,1)+'\n')
console.log(objects.length+' Twin Gates sculpted objects, '+objects.map(o=>o.paints[0].frames.length).reduce((a,b)=>a+b)+' sheets')
