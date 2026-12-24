// Six full-size crops from actual gameplay. The nameplates come from the
// very same frames. Run after showcase.mjs to recompose without replaying.
import {execFileSync} from 'node:child_process'
const captures=[
  ['kumbaba',292, 22,68,156],
  ['skills',818, 263,63,156],
  ['abaraku',786, 200,78,173],
  ['colossus',327, 143,72,156],
  ['bekonto',217, 272,66,167],
  ['starboy',460, 249,63,156],
]
const ff=args=>execFileSync('ffmpeg',['-hide_banner','-v','error','-y',...args],{windowsHide:true,stdio:'inherit'})
for(const [i,[hero,n,x,y,width]] of captures.entries()){
  const graph=[
    "[0:v]select='eq(n,"+n+")',format=rgb24,split=2[view][ui]",
    "[ui]crop="+width+":46:12:12[tag]",
    "[view]crop=456:284:"+x+":"+y+"[action]",
    "[action][tag]overlay=9:9:format=rgb,pad=462:290:3:3:0x101725[card]"
  ]
  ff(['-i','out/review-'+hero+'.mkv','-filter_complex',graph.join(';'),'-map','[card]','-frames:v','1','out/hero-frame-'+i+'.png'])
}
ff(['-i','out/hero-frame-%d.png','-vf','tile=3x2','-frames:v','1','preview/Sahada.png'])
