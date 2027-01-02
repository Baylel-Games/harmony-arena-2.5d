// Run from the project root with @napi-rs/canvas to refresh assets/crest/realm.rgba.
// The committed sheet keeps the Rust build independent of Node and the installed fonts.
const fs = require('node:fs');
const { createCanvas, GlobalFonts, loadImage } = require('@napi-rs/canvas');
const W = 144 * 12, iconTop = 64 + 144 + 16 * 24, cell = 36;
const H = iconTop + 2 * cell;
// Hero IDs and the eight input slots are shared with Rust and the web guide.
const roster = [
  'kumbaba','scorch','abaraku','colossus','bekonto','starboy',
  'elder','saya','varek','ghoul','boran','liora',
];
const sheet = createCanvas(W,H), ctx = sheet.getContext('2d');
const menu = 'art/web/menu/';
const sizes = [7,8,9,10,11,12,14,16];
// Snap the very frequent health and cooldown numerals to whole pixels.
// The diagonal through the regular menu zero closes its counter at 7px.
const digits = [
  [14,17,17,17,17,17,14], [4,12,4,4,4,4,14],
  [14,17,1,6,8,16,31], [30,1,1,14,1,1,30],
  [2,6,10,18,31,2,2], [31,16,16,30,1,1,30],
  [7,8,16,30,17,17,14], [31,1,2,4,4,8,8],
  [14,17,17,14,17,17,14], [14,17,17,15,1,2,28],
  [0,4,4,0,4,4,0]
];
// Face crops in each fighter's 144px menu cell. The shoulder and background
// padding on the roster cards would hide most of a face at map scale.
const heads = [
  [24,10,98], [31,21,91], [24,5,96], [34,14,92],
  [22,13,99], [33,4,82], [28,22,93], [36,5,84],
  [30,6,92], [15,11,101], [10,10,98], [37,15,94],
];
// Keep the glowing eyes legible when the source art falls below one pixel.
const eyes = {
  1: [2,5,5,'#ffde72'], 2: [2,5,5,'#e5b3ff'], 3: [4,7,5,'#87fcff'],
  9: [3,6,6,'#80ffff'], 10: [2,5,6,'#ebbaff'],
};
function mapFaces(face, index, offset) {
  const [x,y,side] = heads[index];
  // Two native strikes in the blank space beside the fighter portraits.
  for (const [size,top] of [[10,0],[8,10]]) {
    const left = 1056 + index * size;
    ctx.drawImage(face, offset+x, y, side, side, left, top, size, size);
    const tile = ctx.getImageData(left, top, size, size);
    const pixels = tile.data;
    for (let i=0; i<pixels.length; i+=4) {
      // Lift low values for the darker heroes against the fog of war.
      for (let c=i; c<i+3; c++) {
        pixels[c] = 270 * Math.pow(pixels[c]/255, 0.80) - 6;
      }
      const u = (i/4) % size, v = Math.floor(i/(4*size));
      if ((u===0 || u===size-1) && (v===0 || v===size-1)) pixels[i+3] = 0;
    }
    ctx.putImageData(tile, left, top);
    if (eyes[index]) {
      const [a,b,row,colour] = eyes[index];
      const pos = n => Math.floor((n+0.5)*size/10);
      ctx.fillStyle = colour;
      for (const col of [a,b]) ctx.fillRect(left+pos(col), top+pos(row), 1, 1);
    }
  }
}
// Use a weighted 3x3 sample per game pixel. A single sample drops small
// details (eyes, arrows and lightning), while a plain average dulls the rim.
function skillTile(src, dst, image, x, y, w, h, dx, dy) {
  const side=3*cell;
  src.drawImage(image,x,y,w,h,0,0,side,side);
  const pixels=src.getImageData(0,0,side,side).data;
  const tile=dst.createImageData(cell,cell);
  for(let i=0;i<cell*cell;i++){
    const at=(Math.floor(i/cell)*side+i%cell)*3*4;
    for(let c=0;c<3;c++){
      let sum=2*pixels[at+4*(side+1)+c];
      for(let v=0;v<3;v++)for(let u=0;u<3;u++){
        sum+=pixels[at+4*(v*side+u)+c];
      }
      tile.data[i*4+c]=sum/11*1.15-9;
    }
    tile.data[i*4+3]=255;
  }
  dst.putImageData(tile,dx,dy);
}
async function bake() {
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = 'high';
  const faces = await loadImage(menu+'faces.webp');
  const extra = ['saya','varek','ghoul','boran','liora'];
  for(let i=0;i<12;i++){
    const face = i<7 ? faces : await loadImage('art/'+extra[i-7]+'_ui.png');
    ctx.drawImage(face,(i<7?144*i:0)+11,4,122,122,i*64,0,64,64);
    mapFaces(face, i, i<7 ? 144*i : 0);
    ctx.drawImage(await loadImage(menu+'idle/'+i+'-still.webp'), i*144,64,144,144);
  }
  // Crop each source square independently to avoid sampling the next skill.
  // Use one 8x12 grid for the guide, then pack the same bytes six kits across.
  const guide=createCanvas(8*cell,roster.length*cell), g=guide.getContext('2d');
  const sampler=createCanvas(cell*3,cell*3).getContext('2d');
  g.imageSmoothingEnabled=true;
  g.imageSmoothingQuality='high';
  for(const [id,hero] of roster.entries()){
    const icons=await loadImage('art/realm/'+hero+'.png');
    const w=icons.width/4, h=icons.height/2;
    if(Math.abs(w-h)>1) throw Error('Expected a 4x2 square grid for '+hero);
    for(let i=0;i<8;i++){
      const x=Math.round((i%4)*w), y=Math.round(Math.floor(i/4)*h);
      const crop=[x+2,y+2,Math.floor(w)-4,Math.floor(h)-4];
      // Keep the original sampling for Varek's approved set.
      if(hero==='varek') g.drawImage(icons,...crop,i*cell,id*cell,cell,cell);
      else skillTile(sampler,g,icons,...crop,i*cell,id*cell);
    }
    const strip=g.getImageData(0,id*cell,8*cell,cell);
    ctx.putImageData(strip,(id%6)*8*cell,iconTop+Math.floor(id/6)*cell);
  }
  fs.writeFileSync(menu+'abilities.png',guide.toBuffer('image/png'));
  for(const [index,name] of ['ui','title'].entries()){
    if(!GlobalFonts.registerFromPath(menu+name+'.woff2',name)) throw Error('missing '+name);
    const glyph=createCanvas(180,240),g=glyph.getContext('2d');
    for(const [n,size] of sizes.entries()){
      const y=208+(index*8+n)*24;
      const fontSize=size*12.8;
      g.font=fontSize+'px '+name;
      g.fillStyle='white';
      for(let j=0;j<95;j++){
        if(j>=16 && j<=26) {
          const w=[5,5,6,7,8,9,10,12][n];
          ctx.fillStyle='white';
          for(let dy=0;dy<size;dy++)for(let dx=0;dx<w;dx++){
            const bits=digits[j-16][Math.floor((dy+.5)*7/size)];
            if(bits & (16 >> Math.floor((dx+.5)*5/w)))ctx.fillRect(j*18+dx,y+3+dy,1,1);
          }
          continue;
        }
        g.clearRect(0,0,180,240);
        g.fillText(String.fromCharCode(32+j),0,30+size*10);
        ctx.drawImage(glyph,j*18,y,18,24);
      }
    }
  }
  const pixels=ctx.getImageData(0,0,W,H);
  // Preserve the pixel strokes and a small coverage ramp on diagonals.
  for(let i=208*W*4;i<iconTop*W*4;i+=4){
    pixels.data[i]=pixels.data[i+1]=pixels.data[i+2]=255;
    pixels.data[i+3]=(pixels.data[i+3]-82)*2.1+110;
  }
  fs.writeFileSync('assets/crest/realm.rgba',pixels.data);
  if(process.argv.includes('--preview')){
    ctx.putImageData(pixels,0,0);
    const demo=createCanvas(800,1260),d=demo.getContext('2d');
    d.fillStyle='#0a0d21';d.fillRect(0,0,800,1260);d.imageSmoothingEnabled=false;
    for(let id=0;id<roster.length;id++){
      const y=380+id*73;
      d.drawImage(sheet,id*64,0,64,64,6,y+4,64,64);
      for(let i=0;i<8;i++)d.drawImage(guide,i*cell,id*cell,cell,cell,94+i*88,y,72,72);
    }
    for(let i=0;i<8;i++){
      const s=sizes[i];
      for(let k=0;k<2;k++){
        let dx=6+k*412;
        for(let l of (k?'VAREK 03:15':'Silver 24689')){
          d.drawImage(sheet,(l.charCodeAt(0)-32)*18,208+(k*8+i)*24,18,24,Math.round(dx),73+i*38,36,48);
          dx+=2*s*(l===' '?0.55:k&&/[A-Z]/.test(l)?1:0.854);
        }
      }
    }
    fs.writeFileSync('out/atlas.png',demo.toBuffer('image/png'));
  }
}
bake();
