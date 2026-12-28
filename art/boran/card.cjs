// Run node art/boran/card.cjs with sharp and @napi-rs/canvas as in art/ghoul/ui.cjs.
// The base is the same idle pose as the court. Paint the fur, brow and eyes
// at portrait resolution so they also survive the 40 px HUD crop.
const fs=require('node:fs')
const sharp=require('sharp')
const {createCanvas,Path2D}=require('@napi-rs/canvas')
const scale=5,w=144,h=168
const canvas=createCanvas(w*scale,h*scale),g=canvas.getContext('2d')
g.scale(scale,scale)
function ramp(x,y,X,Y,...colors){
  const c=g.createLinearGradient(x,y,X,Y)
  colors.forEach((v,i)=>c.addColorStop(i/(colors.length-1),v))
  return c
}
function fill(path,color){g.fillStyle=color;g.fill(new Path2D(path),'evenodd')}
function line(path,color,width){
  g.lineWidth=width;g.strokeStyle=color;g.stroke(new Path2D(path))
}
function light(x,y,r,rgb,alpha=1){
  const c=g.createRadialGradient(x,y,0,x,y,r)
  c.addColorStop(0,rgb);c.addColorStop(1,rgb+'00')
  g.save();g.globalAlpha=alpha;g.fillStyle=c;g.fillRect(x-r,y-r,r*2,r*2);g.restore()
}
let seed=94812
function rnd(){seed=(seed*16807)%2147483647;return seed/2147483647}
function bolt(path,d=1){
  g.save();g.globalCompositeOperation='lighter'
  for(const [color,k] of [['#5920fc3a',8],['#8650ff59',4],['#c096ffdc',1.8],['#fbefff',.75]])line(path,color,d*k)
  g.restore()
}
async function base(){
  g.fillStyle=ramp(0,0,144,168,'#211641','#6352b8','#151027')
  g.fillRect(0,0,w,h)
  light(115,40,107,'#9b95ff')
  light(32,85,96,'#ba6cff')
  bolt('M-3 72L13 43 9 44 31 16 31 10 54 -3M11 45L15 26 9 32 17 10',1.15)
  bolt('M107 67L138 29 129 31 153 0M136 30L142 44 149 45',1.6)
  const {objects}=require('../../assets/boran/objects.json')
  const idle=objects.find(o=>o.id==='boran-idle')
  const rgba=await sharp('assets/boran/'+idle.paints[0].frames[0]).ensureAlpha().raw().toBuffer()
  const voxels=[]
  for(let z=29;z<idle.count;z++)for(let y=0;y<idle.h;y++)for(let x=0;x<idle.w;x++){
    let i=4*(idle.w*idle.count*y+z*idle.w+x)
    if(!rgba[i+3])continue
    let a=x-idle.w/2,b=y-idle.h/2,d=a*.21+b*.978
    let k=323/(96-d)
    let X=77+(a*.978-b*.21)*k,Y=79+(72-z*1.5118579+.09*(d-24))*k
    if(X< -7||Y< -10||X>149||Y>172)continue
    voxels.push([X,Y,d,k,'#'+rgba.toString('hex',i,i+3)])
  }
  voxels.sort((a,b)=>a[2]-b[2])
  for(let [x,y,d,k,c] of voxels){g.fillStyle=c;g.fillRect(x-k*.6,y-k*.84,k*1.26,k*1.78)}
  fill('M-4 98Q21 60 59 95L81 79Q120 44 150 88L151 174H-8Z',ramp(52,62,70,168,'#63509c75','#161533ee','#0c0b21'))
  // Heavy shoulder, chest and reflected lightning.
  fill('M71 101Q103 88 126 116L111 166 62 183 15 149Q12 112 31 94Z',ramp(54,91,78,172,'#20132f','#85515e','#43243b','#130d20'))
  fill('M67 133L84 111Q103 108 116 127L102 148 76 157 66 156Z',ramp(80,110,93,158,'#af7782','#754456','#3b2338'))
  fill('M86 132Q89 70 123 61Q151 63 172 109L151 190H100L115 141Z',ramp(103,64,146,153,'#594e96','#29294e','#151429','#0d0e25'))
  fill('M-6 69Q18 57 39 88L34 122 9 157 -9 169Z',ramp(-2,73,30,123,'#68629c','#302e57','#130f27'))
  bolt('M146 151L124 114 119 115 108 91M125 117L134 111 135 100 149 87M128 123L111 127 104 138 96 138 84 146',1.75)
  bolt('M-4 83L16 116 13 117 32 133 36 142 47 148M12 112L17 103 15 96 22 86',1.35)
}
function mane(){
  const silver=ramp(36,8,90,116,'#fff9ff','#c6cbf7','#807dcc','#383564')
  const deep=ramp(97,16,101,110,'#b3baff','#6873b9','#403972','#151630')
  fill('M28 117Q5 78 19 50L14 56Q24 20 57 16Q85 -5 109 10Q132 19 140 5Q133 31 117 37L145 31Q141 46 126 54L139 52Q116 76 111 113L105 101L88 128Z',deep)
  // Curl each tapered tuft back into itself and split it along a lit ridge.
  function lock(shape,spine,streak,grad=silver){
    fill(shape,grad);fill(spine,'#31376570');line(streak,'#f8f6ffba',.93)
  }
  lock('M27 89Q4 47 36 24L28 42Q37 24 52 21L41 58Z','M24 79Q13 61 24 44L25 61 43 44 33 73Z','M16 63Q12 44 32 29')
  lock('M24 74Q23 19 81 7L77 13Q106 -2 118 3Q79 17 80 37L42 61Z','M25 67Q36 28 71 22L57 23 85 11Q46 40 56 53Z','M24 57Q31 22 73 10')
  lock('M43 40Q58 6 104 11Q130 16 136 4Q132 27 96 31L67 55Z','M72 40Q81 24 111 23L94 21Q123 22 134 10Q132 32 75 40Z','M69 21Q86 7 110 13Q127 16 134 9')
  lock('M65 45Q79 27 111 25Q136 24 141 17Q136 43 114 49Q88 60 86 83L72 58Z','M85 65Q91 37 121 32L112 36Q130 32 139 23Q133 42 110 48L90 67Z','M86 36Q106 24 123 26Q132 26 139 20')
  lock('M85 69Q98 41 125 40L142 33Q140 47 120 58L126 53Q105 80 103 91Z','M97 82Q99 59 126 47L118 54 135 44 117 62Z','M103 53L121 42 137 37')
  lock('M98 71Q108 59 124 55Q109 74 111 94L105 89Q104 112 81 130L86 103Z','M87 116Q103 90 104 74L111 67Q105 82 109 89L104 83 99 107Z','M108 66L122 56 114 66')
  lock('M21 53Q7 82 30 110L30 101 48 124 35 71Z','M18 72Q23 94 32 95L26 84 36 90 35 106 26 100Z','M21 56Q13 72 22 89')
}

function face(){
  const ink='#0f0d22'
  g.save();g.translate(-3,4);g.translate(65,76);g.rotate(-.08);g.translate(-65,-76)
  // Brow peaks, temple guard hairs, jaw and split beard.
  fill('M26 64L34 50 30 35 44 43 50 24Q62 34 63 47L78 29 78 39 95 30 88 47 108 41 98 62Q113 73 90 86L96 95 87 93 86 110 75 119 74 114 54 133 43 118 36 115 26 96 17 89 21 84 15 68Z',ramp(57,23,67,118,'#373759','#212041','#09091a','#151731'))
  fill('M37 53L32 39 43 46 37 44 41 57 49 33 51 24 61 46 56 40 56 55 73 39 66 54 94 32 83 53 73 61 52 67Z',ramp(50,27,64,61,'#515a87','#2c3153','#191939'))
  fill('M24 64L18 60 17 73 23 84 34 81 31 76Z','#262239')
  fill('M86 63C97 49 110 55 102 73L91 79 83 72Z','#56334a')
  fill('M91 64Q104 53 99 68L94 72 92 68 87 74Z',ink)
  line('M94 58Q105 52 103 66','#e4bcf3',1)
  for(const [x,y,a] of [[85,73,-.28],[87,81,-.12],[82,90,.16],[76,99,.31],[68,108,.61]]){
    g.save();g.translate(x,y);g.rotate(a)
    fill('M-16 -2Q7 -9 20 -3L13 -3 23 3 6 8 12 7 -12 16Z',ramp(-2,-5,2,11,'#484f80','#252741','#171832','#0a0a1f'))
    fill('M0 0L13 -4 5 1 11 1 -4 5Z','#484d76');g.restore()
  }
  fill('M37 94L57 113 69 102 66 118 52 132 51 124 43 122Z',ramp(42,112,60,125,'#393858','#202139','#101026'))
  // Deep eye sockets under a continuous overhanging brow.
  fill('M28 58L43 62 50 66 54 64 79 55 84 65 78 78 69 87 73 98 65 108 46 110 31 103 29 86 22 76Z',ramp(25,70,78,92,'#8e5c6e','#593747','#442b35','#6b4452'))
  fill('M26 66L30 61 47 67 54 68 73 58 86 61 80 71 67 77 57 77 52 74 48 76 40 75 32 77Z',ink)
  fill('M27 58L40 58 49 64 53 63 59 59 81 53 76 62 60 69 50 67 46 69 34 65Z',ramp(49,54,51,70,'#ad737c','#754456','#462631'))
  fill('M32 58L41 58 49 64 38 61ZM56 63L64 57 77 54 66 59 64 62Z','#be8694')
  fill('M31 77L44 77 34 85 30 84ZM58 78L79 72 76 78 65 84Z','#9a626c')
  fill('M77 72L67 81 60 82 66 89 78 83 72 83Z','#5a3746')
  // Broad projecting muzzle. Two upward canines frame a closed snarl.
  fill('M32 85L40 78 57 78 69 85 74 99 67 108 44 110 32 105 27 96Z',ramp(38,77,49,111,'#c1827a','#99615f','#77494d','#361f31'))
  fill('M29 88L41 82 52 88 42 89 39 94 29 96Z','#be837c')
  fill('M50 86L60 81 69 89 70 98 65 92Z','#663b49')
  fill('M36 77Q43 73 47 70L56 74 63 79 56 86 49 89 39 86 33 82Z',ramp(45,73,48,88,'#a87583','#69404c','#372030'))
  fill('M36 79Q42 77 45 84L40 84ZM50 85Q52 78 59 79L57 82Z','#160f23')
  line('M42 77L48 75 54 77','#e8a7ae',1.25)
  fill('M28 97Q43 89 70 95L72 102 64 99 37 99 28 102Z','#1c1223')
  fill('M38 95Q51 92 62 95L60 97 55 96 54 97 48 97 47 96 46 97 39 97Z','#f1c89d')
  fill('M31 101Q47 97 66 101L62 105 47 106Z','#ad6c66')
  for(let x of [33,64]){
    g.save();g.translate(x,98);g.scale(x===33?-.8:1,1)
    fill('M-4 3L-2 -2 0 -12Q6 -4 4 3Z',ramp(-3,1,3,-2,'#98643f','#ffe1a3','#fff6db','#cb9460'));g.restore()
  }
  // Chain the highlights into the scar on Boran's left eyebrow.
  g.save();g.globalCompositeOperation='lighter'
  for(let [x,y] of [[38,69],[64,69]]){
    light(x,y,17,'#5720f9',.83);light(x,y,8,'#a971ff',.92)
  }
  g.restore()
  fill('M31 66L44 70Q39 76 32 70ZM56 70L74 65 69 71Q61 75 56 70Z','#fff7ff')
  bolt('M68 69L78 60 76 60 82 49 86 49 90 42M73 63L88 59 94 52M38 69L24 64 19 65 8 60',.62)
  g.restore()
}
function finish(){
  light(130,92,42,'#6723fa',.38)
  light(2,118,36,'#d53e9a',.28)
  // Splintered gold cuff on the foreshortened arm.
  fill('M-12 153Q21 129 54 184L-8 197Z','#151429')
  fill('M-5 151Q13 140 49 171L60 160 51 153 43 155 47 147 32 140 24 142 25 133 7 131 5 136 -5 134Z',ramp(-4,138,39,174,'#774134','#fdc577','#ad5e2e','#603338'))
  fill('M-4 136L9 133 23 136 12 137 11 143 7 137ZM30 142L45 148 40 152 39 149Z','#ffebb1')
  for(let i=0;i<64;i++){
    const x=rnd()*144,y=rnd()*168
    if(x>22&&x<99&&y>35&&y<128)continue
    light(x,y,2+rnd()*3,'#9b69f4',.39)
    line('M'+x+' '+y+'l'+(1+rnd()*2)+' -2','#e1e2ffbb',.3+rnd()*.65)
  }
}

// The same ICON order as the rest of the selection atlas.
const icons={
  0:'M3 8L8 7 9 16 4 17ZM9 5L14 3 15 15 11 15ZM16 3H21L21 14H17ZM23 5L28 7 27 15 23 14ZM3 19L13 17 18 18 15 22 21 21 25 17 30 18 27 24 22 27 20 30H9L8 26Z',
  1:'M1 7L8 10 14 16 7 23 1 25 6 16ZM31 7L25 10 18 16 25 23 31 25 26 16ZM9 1L16 4 22 1 16 13ZM9 31L16 27 23 31 16 19Z',
  2:'M2 25Q4 6 19 3L17 1 29 4 21 14 21 9Q9 9 2 25ZM8 28L16 14 15 22 25 17 22 23 31 25 25 28 27 31 17 28 13 31 10 29 2 31Z',
  4:'M1 10L8 14V19L1 23ZM31 10L24 14V19L31 23ZM8 8L9 2 16 6 22 2 24 9 20 14 16 12 12 14ZM10 15L16 14 22 15 21 26 16 31 11 26ZM13 18L14 24 18 24 19 18Z',
  6:'M18 1L6 18H14L10 31 27 12 18 13 26 1ZM4 5L2 17 10 7ZM28 16L21 26 28 24Z'
}
async function run(){
  await base();mane();face();finish()
  const source=sharp(canvas.toBuffer('image/png')).ensureAlpha()
  const raw=Buffer.alloc(144*272*4)
  const card=await source.clone().resize(144,168).raw().toBuffer()
  card.copy(raw)
  const badge=await source.clone().extract({left:7*scale,top:21*scale,width:102*scale,height:102*scale}).resize(40,40).raw().toBuffer()
  for(let y=0;y<40;y++)for(let x=0;x<40;x++){
    const a=4*(40*y+x),b=4*((232+y)*144+x)
    badge.copy(raw,b,a,a+3)
    raw[b+3]=Math.round(255*Math.max(0,Math.min(1,20.5-Math.hypot(x-19.5,y-19.5))))
  }
  for(const [slot,path] of Object.entries(icons)){
    const c=createCanvas(32,32).getContext('2d')
    c.fill(new Path2D(path),'evenodd')
    const pixels=c.getImageData(0,0,32,32).data
    for(let i=0;i<1024;i++)if(pixels[4*i+3]>109){
      const offset=4*((168+32*(slot>>2)+(i>>5))*144+(slot%4)*32+(i%32))
      raw.set([255,237,197,255],offset)
    }
  }
  fs.writeFileSync('assets/crest/boran.rgba',raw)
  if(process.argv.includes('--preview')){
    const dir='out/boran/validation'
    fs.mkdirSync(dir,{recursive:true})
    const old=fs.readFileSync('assets/crest/arena.rgba')
    const image=sharp(old,{raw:{width:old.length/(272*4),height:272,channels:4}})
    const sample=await image.extract({left:7*144,top:0,width:3*144,height:272}).extend({right:144,background:'#00000000'}).composite([{input:raw,raw:{width:144,height:272,channels:4},left:432,top:0}]).png().toBuffer()
    await sharp(sample).resize(1152,544,{kernel:'nearest'}).png().toFile(dir+'/boran-card.png')
  }
}
run().catch(e=>{console.error(e);process.exitCode=1})
