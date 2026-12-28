// Liora's 144 x 272 crest column. Coordinates follow the same card, eight
// ability glyphs and face badge layout as the rest of the picker.
import {sculpt} from '../volume.mjs'
import {tiles} from './tiles.mjs'

export function card(model) {
  const w=144,h=272,col=new Uint32Array(w*h)
  const poly=(color,...p)=>{
    for(let y=0;y<168;y++){
      const cuts=[]
      for(let i=0,j=p.length-2;i<p.length;j=i,i+=2){
        if((p[i+1]>y)!=(p[j+1]>y))
          cuts.push(p[i]+(y-p[i+1])*(p[j]-p[i])/(p[j+1]-p[i+1]))
      }
      cuts.sort((a,b)=>a-b)
      for(let i=0;i<cuts.length;i+=2)
        for(let x=Math.max(0,Math.ceil(cuts[i]));x<Math.min(w,cuts[i+1]);x++)col[y*w+x]=color
    }
  }
  const light=0xfff3da,cream=0xe5cebb,silver=0xac95a0,shadow=0x63516b,ink=0x261d3c
  const blush=0xffb39f,rose=0xf46981,red=0xb93165,wine=0x69214d
  col.fill(0x201933,0,w*168)
  poly(0x473157,0,8,50,26,144,2,144,84,0,126)
  poly(0x854062,0,46,144,4,144,17,0,91)
  poly(0xfa8e9c,0,98,104,28,144,18,90,41,0,114)
  for(let i=0;i<74;i++){
    const x=(i*47)%w,y=i*i*31%167
    col[y*w+x]=i%2?blush:light
  }
  // Streamers, topknot and gilded hairpin.
  poly(red,61,36,31,26,8,37,-8,33,4,47,34,34,62,48)
  poly(rose,57,37,34,30,0,40,12,41,37,34)
  poly(shadow,39,33,30,20,33,7,54,1,72,13,71,36)
  poly(cream,35,29,32,12,48,1,67,8,73,20,62,15,45,13)
  poly(light,28,5,49,9,63,20,49,12,39,16,34,27,36,11)
  poly(silver,41,25,50,15,67,20,52,20,48,27)
  poly(rose,35,32,62,22,80,34,54,47)
  poly(0xffca77,37,35,84,12,87,14,61,29)
  // Three-quarter profile, cheek, neck and high collar.
  poly(ink,22,168,52,93,75,90,111,132,144,157,144,168)
  poly(0xb7555d,48,78,62,81,95,97,78,128,57,110)
  poly(0xf59079,62,83,92,105,82,108,72,102)
  poly(blush,52,68,89,44,119,68,112,85,115,96,108,97,97,113,86,110,63,91)
  poly(0xffdbc0,84,77,112,64,114,77,108,84,112,95,105,93,93,109,82,102)
  poly(0xd66a69,100,98,109,99,105,102,98,102)
  poly(wine,96,100,108,99,104,101)
  poly(0xfff1ce,107,85,115,95,110,94)
  poly(0xc56963,65,66,100,64,83,79,67,95)
  poly(0xe58177,83,88,99,90,96,94)
  poly(shadow,85,73,95,72,103,78,94,75)
  poly(light,86,80,101,82,97,87,91,86)
  poly(0x493453,92,81,99,82,97,87,93,86)
  poly(ink,81,77,91,79,102,83,90,82)
  poly(light,94,81,97,82,95,84)
  // Sweeping white locks and a ribbon crossing behind her shoulder.
  poly(shadow,38,40,63,26,94,29,117,47,126,77,103,59,79,75,56,96,38,84,26,66)
  poly(silver,30,73,27,50,43,35,82,25,104,39,85,64,64,79,55,93,49,69)
  poly(cream,21,54,42,33,73,25,101,32,119,50,125,74,111,61,97,44,60,54,29,75,43,53)
  poly(light,34,39,65,24,95,28,119,47,95,39,63,41,89,33,48,40,25,54)
  poly(shadow,10,92,50,77,83,51,100,43,85,69,53,81)
  poly(cream,-4,86,42,74,79,49,106,41,82,65,56,76,33,96,43,80)
  poly(light,12,85,50,71,81,49,105,43,78,55,61,71)
  poly(light,97,46,121,67,128,98,122,112,125,93,113,67)
  poly(cream,96,49,75,75,69,92,62,99,70,78)
  poly(0xffcf7e,51,78,57,85,51,97,48,87)
  poly(light,51,80,53,86,50,92)
  poly(wine,0,120,33,96,42,84,65,110,94,121,120,139,134,168,0,168)
  poly(red,0,124,35,94,43,87,65,108,108,127,123,147,84,134,39,111,13,146)
  poly(rose,0,118,39,87,54,101,83,122,48,110,28,106,0,126)
  poly(blush,0,118,38,86,43,91,21,105)
  poly(0x312339,0,145,31,111,60,121,99,146,120,168,0,168)
  poly(0x765065,0,151,29,111,53,125,20,133)
  poly(0xe59b79,2,136,29,109,66,123,30,114)
  poly(0x4e304b,0,164,34,131,50,138,24,164)
  poly(red,33,109,74,119,117,143,96,137,60,129)
  poly(rose,0,155,75,151,127,137,151,112,134,142,76,159)
  poly(light,27,157,109,145,144,130,124,142)
  poly(blush,98,121,114,119,144,104,144,110,124,118)
  const glyphs=tiles(model)
  for(const [i,start] of [40,72,232,136,104,168,264,200,0].entries()){
    const badge=i===8,n=badge?40:32
    for(let y=0;y<n;y++)for(let x=0;x<n;x++){
      const c=glyphs.readUInt32BE((y*296+start+x)*4)
      if(c)col[(168+32*Math.floor(i/4)+y)*w+32*(i%4)+x]=badge?c>>>8:0xffe6be
    }
  }
  sculpt(w,h,1,{col,size:{w,h,count:1}}).png('art/liora_ui.png')
  return col
}
