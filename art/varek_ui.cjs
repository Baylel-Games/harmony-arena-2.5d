// node art/varek_ui.cjs  ->  local source tile for art/crest.mjs
const {createCanvas,Path2D}=require('@napi-rs/canvas');
const sharp=require('sharp');
const tile=createCanvas(144,272),ui=tile.getContext('2d');

// Draw a hard-edged monochrome glyph into the appropriate AFOR input cell.
const icon=createCanvas(32,32),p=icon.getContext('2d');
function glyph(n,shape){
  p.clearRect(0,0,32,32);p.fill(new Path2D(shape),'evenodd');
  const pixels=p.getImageData(0,0,32,32);
  for(let i=0;i<4096;i+=4) pixels.data.set(pixels.data[i+3]>=110?[255,237,197,255]:[0,0,0,0],i);
  ui.putImageData(pixels,(n%4)*32,168+32*Math.floor(n/4));
}
// Chain Lash, Chain Snare, Silver Stake, Vault, Divine Judgment,
// Holy Water, Doom Bell (painted below), Hunter's Pursuit.
glyph(0,'M2 21Q-1 6 16 3L14 7Q5 8 2 21ZM3 28L9 19L13 23L6 31ZM10 17Q20 11 10 11Q19 6 20 13Q21 17 14 21ZM26 1L26 5L31 6L28 10L31 14L26 14L24 19L21 15L22 10L16 7L21 6L21 2L24 4ZM23 8L24 12L27 9ZM17 24L23 20L19 27L12 30Z');
glyph(1,'M11 1L13 5Q22 -2 29 6Q35 16 25 25L19 28L15 25L23 20Q29 15 25 9Q20 5 15 9L20 12L4 15ZM9 20L14 15Q19 11 22 17L19 20L17 18L13 22L15 24L12 27Q7 25 9 20ZM2 24L6 20L7 24L4 27L6 29L10 26L12 29L8 32H3Q-2 30 2 24Z');
glyph(2,'M3 30L8 18L17 9L23 15L14 24ZM7 26L18 14L18 17ZM12 7L17 4L19 7L24 2L26 3L29 1L31 5L28 8L26 7L23 11L27 14L25 19L22 15L17 10ZM2 4L6 9L12 10L6 12L3 17L4 11L0 9L4 8ZM22 23L29 20L24 25L22 30Z');
glyph(3,'M3 22Q-1 17 2 10H0L7 1L9 12L6 11Q4 14 6 19ZM18 3A3 3 0 1 1 24 3A3 3 0 1 1 18 3ZM11 12L15 7L20 7L23 10L28 10L27 13L21 13L19 11L17 15L22 15L21 23L17 23L18 19L15 19L12 24L6 28L4 25L9 21L13 15L16 10L13 14ZM29 11Q34 16 28 22L26 19Q30 16 29 11ZM27 20L28 25L32 27L27 28L26 32L24 28L19 28L23 25L23 21L25 23ZM9 27L19 30L12 31Z');
glyph(4,'M16 0L22 4L19 9L25 8L28 6L32 12L28 18L25 16L19 15L21 25L16 32L11 25L13 15L7 16L4 18L0 12L4 6L7 8L13 9L10 4ZM16 7L13 12L16 18L19 12ZM7 19L10 18L6 25L1 27ZM25 19L22 18L26 25L31 27Z');
glyph(5,'M11 1H21V4H11ZM9 5H23V8H21V11Q30 15 28 23L23 30H9L4 23Q2 15 11 11V8H9ZM14 8V13L8 17L8 20L14 17L24 19L18 13V8ZM15 19V21H12V23H15V27H17V23H20V21H17V19ZM2 4L4 8L8 9L4 11L3 14L2 11L0 9L2 8ZM28 3L29 7L32 8L29 9L28 13L27 9L24 8L27 7Z');
glyph(7,'M3 5H12L20 15L7 27H0L12 15ZM16 4H24L32 15L18 28H10L24 15ZM0 10H5L8 13H2ZM0 16H8L4 20H0Z');

// Keep the painting and small badge on the same source. The circular
// portrait excludes the pendant so the eyes stay legible in the lobby.
async function build(){
  const source=sharp(__dirname+'/varek-portrait.png');
  const portrait=await source.clone().resize(144,168).ensureAlpha().raw().toBuffer();
  const badge=await source.clone().extract({left:292,top:94,width:620,height:620})
    .resize(40,40).ensureAlpha().raw().toBuffer();
  const stride=144*4;
  const atlas=Buffer.from(ui.getImageData(0,0,144,272).data);
  portrait.copy(atlas);
  // Preserve the gold cross and the broken silver links at native HUD scale.
  const bell=await sharp(__dirname+'/varek-bell.png')
    .resize(32,32,{kernel:sharp.kernel.nearest}).ensureAlpha().raw().toBuffer();
  for(let y=0;y<32;y++)bell.copy(atlas,(200+y)*stride+64*4,y*128,(y+1)*128);
  for(let y=0;y<40;y++)for(let x=0;x<40;x++){
    const i=4*(40*y+x),dst=(232+y)*stride+4*x;
    const alpha=Math.min(1,Math.max(0,20.5-Math.hypot(x-19.5,y-19.5)));
    if(alpha>0){
      badge.copy(atlas,dst,i,i+3);
      atlas[dst+3]=Math.round(255*alpha);
    }
  }
  await sharp(atlas,{raw:{width:144,height:272,channels:4}}).png().toFile(__dirname+'/varek_ui.png');
}
build().catch(e=>{console.error(e);process.exitCode=1;});
