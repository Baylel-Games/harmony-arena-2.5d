// Run with node art/boran/check.mjs. Test the same support, pose and
// secondary motion samples that are sent to the stack rasterizer.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import {mag,sub,at,ease} from '../rig/math.mjs'
import {clips,transformations,entries,stances} from './motion.mjs'
import {motion} from './bake.mjs'
import {fists} from './fists.mjs'
import {clap} from './clap.mjs'
import {primal} from './primal.mjs'
import {cry} from './cry.mjs'
import {grab,haul} from './grab.mjs'
import {rampage} from './rampage.mjs'
import {brace} from './brace.mjs'

const normal=motion(),storm=motion(true,normal)
const catalog=dir=>JSON.parse(fs.readFileSync(dir+'/objects.json')).objects
const base='assets/boran',attacks='assets/boran_fists'
const collections={[base]:catalog(base),[attacks]:catalog(attacks)}
const marks=JSON.parse(fs.readFileSync(attacks+'/marks.json'))
const near=(a,b,tol=.00001)=>assert(Math.abs(a-b)<tol,`${a} vs ${b}`)
function points(clip,i){
  const {C,H,head,limbs}=clip.poses[i]
  const frames=[C,H,head,...limbs.flatMap(l=>[l.foot,l.hand,l.cuff])]
  return [...frames.flatMap(f=>[f.p,f.x,f.y,f.z]),...limbs.flatMap(l=>[l.hip,l.knee,l.shoulder,l.elbow,l.wrist]),
    ...clip.links[i].flatMap(c=>c.joints)]
}
function difference(a,i,b,j){
  const q=points(b,j)
  return Math.max(...points(a,i).map((p,k)=>mag(sub(p,q[k]))))
}
function checkSheet(id,frames,fps,dir){
  const obj=collections[dir].find(o=>o.id===id)
  assert(obj,`Missing ${id} in ${dir}/objects.json`)
  const {w,h,count,paints}=obj
  assert.equal(obj.fps,fps,id)
  near(obj.loop,frames/fps)
  const files=paints[0].frames
  assert.equal(files.length,frames,id)
  assert.equal(new Set(files).size,frames,`${id} repeats a frame path`)
  // The stack stores all Z slices side by side in one RGBA PNG.
  for(const file of files){
    const png=fs.readFileSync(dir+'/'+file)
    assert.equal(png.toString('hex',0,8),'89504e470d0a1a0a',file)
    assert.equal(png.toString('ascii',12,16),'IHDR',file)
    assert.equal(png.readUInt32BE(16),w*count,file)
    assert.equal(png.readUInt32BE(20),h,file)
    assert.equal(png.toString('ascii',png.length-8,png.length-4),'IEND',file)
  }
}
function checkClip(data,name,spec,attack=false){
  const clip=data[name]
  const {poses,links}=clip
  const {n,from,to,stride,fps}=spec
  const id=(data===storm?'boran-storm-':'boran-')+name
  assert.equal(poses.length,spec.target?n*(stances-1):from?n*4:n,id)
  assert.equal(links.length,poses.length,id)
  checkSheet(id,poses.length,fps,attack?attacks:base)
  if(attack)assert.equal(marks[id].length,poses.length,id)
  for(const [i,p] of poses.entries()){
    if(!transformations[name])near(p.power??0,data===storm&&name!=='gather'?1:0)
    assert.equal(p.limbs.length,2,id)
    assert.equal(links[i].length,2,id)
    for(const [side,limb] of p.limbs.entries()){
      near(mag(sub(limb.hip,limb.knee)),16.8)
      near(mag(sub(limb.knee,limb.ankle)),15.8)
      near(mag(sub(limb.shoulder,limb.elbow)),21.5)
      near(mag(sub(limb.elbow,limb.wrist)),21)
      if(attack){
        const [x,y,z]=limb.fist
        near(mag(sub(limb.wrist,limb.fist)),5.7)
        near(mag(sub(marks[id][i][side],[x,y,1.1*z+.19])),0,.001)
        if(name==='slam'&&i>=15&&i<=22){
          assert(limb.knuckle)
          near(mag(sub(limb.fist,[limb.s*(data===storm?18:17),36,5.86])),0)
        }
      }
      const c=links[i][side]
      assert.equal(c.s,limb.s,id)
      assert.equal(c.joints.length,4,id)
      near(mag(sub(c.joints[0],limb.pin)),0)
      for(let j=1;j<=3;j++){
        near(mag(sub(c.joints[j],c.joints[j-1])),4.1,.03)
        assert(c.joints[j][2]>0,`${id} frame ${i} chain below ground`)
      }
    }
  }
  if(attack&&spec.seams){
    const [src,at,dest,frame]=spec.seams
    assert(difference(clip,0,data[src],at)<.0001,id+' entry')
    if(dest)assert(difference(clip,n-1,data[dest],frame)<.0001,id+' exit')
  }else if(spec.target){
    const start=spec.target==='awaken'?normal.idle:storm.idle
    for(let j=1;j<stances;j++){
      assert(difference(clip,(j-1)*n,start,j*start.poses.length/stances)<.01,id+' entry')
      assert(difference(clip,j*n-1,storm[spec.target],n-1)<.01,id+' join')
    }
  }else if(transformations[name]){
    const entering=name==='awaken'
    const src=entering?normal.idle:storm.idle
    const dest=entering?storm.idle:normal.idle
    assert(difference(clip,0,src,0)<.01,`${id} start pose`)
    assert(difference(clip,n-1,dest,0)<.01,`${id} end pose`)
    near(poses[0].power,entering?0:1)
    near(poses[n-1].power,entering?1:0)
    for(const [i,p] of poses.entries()){
      assert(p.power>=0&&p.power<=1,`${id} frame ${i} power`)
      if(i)assert(entering?p.power>=poses[i-1].power:p.power<=poses[i-1].power,id)
      for(const [side,l] of p.limbs.entries()){
        assert(l.planted,`${id} frame ${i} unplanted foot`)
        near(mag(sub(l.ankle,poses[0].limbs[side].ankle)),0)
      }
    }
  }else if(name==='drop'||from){
    const src=data[from||'idle'],dest=data[to||(from?'idle':'run')]
    for(let i=0;i<poses.length/n;i++){
      assert(difference(clip,i*n,src,i*src.poses.length/4)<.01,`${id} start ${i}`)
      assert(difference(clip,i*n+n-1,dest,to?(i+1)%4*dest.poses.length/4:0)<.01,`${id} end ${i}`)
    }
  }else{
    // At the seam as well as within a stride, ground contacts must
    // cancel the root's horizontal travel exactly.
    let supports=0,hands=0
    for(let i=0;i<n;i++){
      const j=(i+1)%n
      const delta=difference(clip,i,clip,j)
      assert(delta>.02&&delta<7.5,`${id} frame ${i} jump ${delta}`)
      for(let s=0;s<2;s++){
        const a=poses[i].limbs[s], b=poses[j].limbs[s]
        for(const [contact,joint] of [['planted','ankle'],['knuckle','fist']]){
          if(a[contact]&&b[contact]){
            near(a[joint][1]-b[joint][1],stride/n)
            near(a[joint][0],b[joint][0])
            if(contact==='knuckle')hands++
            else supports++
          }
        }
      }
    }
    assert(supports>0)
    assert.equal(hands>0,name==='run')
  }
  console.log(id,poses.length,'frames OK')
}
for(const [name,spec] of Object.entries(clips))checkClip(normal,name,spec)
for(const [name,spec] of Object.entries({...clips,...transformations,...entries}))checkClip(storm,name,spec)
for(const data of [normal,storm]){
  Object.assign(data,fists(data===storm),clap(data===storm),primal(data===storm),cry(data===storm),grab(data===storm),rampage(data===storm),brace(data===storm))
  const check=(name,n,...seams)=>checkClip(data,name,{n,seams,fps:60},true)
  check('right',24,'idle',0,'backhand',0)
  check('backhand',25,'right',23,'slam',0)
  check('slam',32,'backhand',24,'idle',0)
  check('right-out',11,'right',23,'idle',0)
  check('backhand-out',11,'backhand',24,'idle',0)
  for(const name of ['idle-backhand','idle-slam'])check(name,9,'idle',0)
  for(let i=0;i<4;i++)check('run-right'+(i?'-'+i:''),9,'run',9*i)
  check('clap',49,'idle',0,'idle',0)
  for(let i=0;i<4;i++)check('run-clap'+(i?'-'+i:''),9,'run',9*i)
  check('primal',65,'idle',0,'idle',0)
  for(let i=0;i<4;i++)check('run-primal'+(i?'-'+i:''),7,'run',9*i)
  check('cry',79,'idle',0,'idle',0)
  for(let i=0;i<4;i++)check('run-cry'+(i?'-'+i:''),8,'run',9*i)
  check('snatch',29,'idle',0,'hold',0)
  check('hold',30,'snatch',28)
  checkClip(data,'carry',haul,true)
  check('throw',33,'hold',0,'idle',0)
  check('miss',17,'snatch',14,'idle',0)
  check('letgo',17,'hold',0,'idle',0)
  check('spring',61,'idle',0,'idle',0)
  for(let i=0;i<4;i++)check('run-spring'+(i?'-'+i:''),7,'run',9*i)
  check('brace',45,'spring',30,'idle',0)
  const spring=data.spring.poses,bound=data.brace.poses
  for(let i=0;i<8;i++){
    const name='brace-'+i
    check(name,6,'spring',10+i*5)
    const path=[...data[name].poses,...bound.slice(6)]
    for(let n=1;n<path.length;n++)for(const [j,l] of path[n].limbs.entries()){
      const prev=path[n-1].limbs[j]
      assert(mag(sub(l.cuff.x,prev.cuff.x))<.96,'cuff flips on second jump')
      assert(mag(sub(l.hand.x,prev.hand.x))<.96,'wrist flips on second jump')
      assert(mag(sub(l.elbow,prev.elbow))<17,'elbow pops on second jump')
      assert(mag(sub(l.fist,prev.fist))<20,'missed transition to shared bound')
      if(n<30)assert(!l.knuckle&&!l.planted)
    }
  }
  for(const f of [4,5,6,7,8,47,48,50,52])
    assert(spring[f].limbs.every(l=>l.knuckle&&l.planted))
  for(let f=11;f<46;f++)assert(spring[f].limbs.every(l=>!l.knuckle&&!l.planted))
  // The arms exchange leads over the crest as both legs trail the hips.
  assert(bound[11].limbs[0].fist[1]>70 && bound[11].limbs[1].fist[1]<-15)
  assert(bound[16].limbs.every(l=>l.ankle[1]<-25))
  assert(bound[23].limbs[1].fist[1]>60 && bound[23].limbs[0].fist[1]<23)
  for(let f=30;f<=44;f++)for(const [j,l] of bound[f].limbs.entries()){
    // Knuckles take the weight first. Each heel lowers over a fixed toe.
    assert.equal(l.knuckle,f<=36)
    if(l.knuckle)near(mag(sub(l.fist,[l.s*(data===storm?26:24),32,5.86])),0)
    assert.equal(l.planted,f>=32+j)
    if(l.planted){
      const toe=l=>at(l.foot,0,9.3,-5.15)
      near(mag(sub(toe(l),toe(bound[44].limbs[j]))),0)
    }
  }
  assert(bound[30].C.p[2]-bound[34].C.p[2]>20)
  assert(bound[41].head.p[2]-bound[34].head.p[2]>45)
  check('rampage',62,'idle',0,'idle',0)
  for(let i=0;i<4;i++)check('run-rampage'+(i?'-'+i:''),7,'run',9*i)
  const rush=data.rampage.poses
  for(const f of [5,6,7,54])assert(rush[f].limbs.every(l=>l.knuckle&&l.planted))
  for(let f=10;f<=49;f++){
    const [right,left]=rush[f].limbs
    assert(right.shoulder[1]>left.shoulder[1]+11)
    assert(right.shoulder[2]<left.shoulder[2]-2)
    for(const [j,l] of rush[f].limbs.entries()){
      const age=(f-10+13-j)%13
      assert.equal(l.knuckle,age<=3)
      assert.equal(l.planted,age>=6&&age<=8)
      if(l.knuckle)near(l.fist[2],5.86)
      if(l.knuckle&&age)near(rush[f-1].limbs[j].fist[1]-l.fist[1],192/13)
      if(l.planted&&age>6){
        const ball=foot=>at(foot,0,9.3,-5.15)
        near(ball(rush[f-1].limbs[j].foot)[1]-ball(l.foot)[1],192/13)
      }
    }
  }
  for(let f=49;f<=54;f++)for(const [i,l] of rush[f].limbs.entries()){
    const coast=24*(1-(Math.max(0,53-f)/4)**2)
    if(f>=49+i)near(l.fist[1]+coast,i?38:46)
  }
  assert(rush[59].C.p[2]-rush[54].C.p[2]>38)
  // Sample the hand that actually carries the second hero. All branches
  // pivot through the rear toe and the fingers open at contact and release.
  const toe=p=>at(p.limbs[0].foot,0,9.3,-5.15)
  for(const name of ['snatch','hold','throw','miss','letgo']){
    const {poses}=data[name]
    for(let i=0;i<poses.length;i++){
      const p=poses[i]
      near(mag(sub(toe(p),toe(data.idle.poses[0]))),0)
      if(i)for(const [j,l] of p.limbs.entries()){
        assert(mag(sub(l.cuff.x,poses[i-1].limbs[j].cuff.x))<.96,'cuff cannot flip on extension')
      }
    }
  }
  const palm=(name,f)=>data[name].poses[f].limbs[0]
  for(const [name,f] of [['snatch',14],['throw',14],['letgo',9]])near(palm(name,f).open,1)
  assert(palm('snatch',14).fist[1]>80)
  assert(palm('snatch',16).open<.3)
  assert(palm('hold',0).fist[2]-palm('snatch',16).fist[2]>53)
  assert(palm('throw',11).fist[2]>104&&palm('throw',14).fist[1]>76)
  assert(palm('throw',17).fist[2]<17)
  for(let i=0;i<30;i++){
    const hand=palm('hold',i),next=palm('hold',(i+1)%30)
    assert(hand.fist[2]>79&&hand.fist[0]<-32)
    assert(mag(sub(hand.fist,next.fist))<1.6)
  }
  // The loaded jog enters on the same hand and shoulder. Contact speed
  // is tested above, including the final step back across the seam.
  near(haul.stride*haul.fps/haul.n,220)
  assert(difference(data.carry,0,data.hold,0)<7.5)
  const stride=data.carry.poses
  for(const key of ['shoulder','fist'])near(mag(sub(palm('carry',0)[key],palm('hold',0)[key])),0)
  for(const s of [0,1])assert.equal(stride.filter(p=>p.limbs[s].planted).length,8)
  assert(stride.every(p=>p.limbs[0].fist[2]>82&&p.limbs[0].fist[0]<-32))
  assert(stride[10].limbs[1].fist[1]-stride[0].limbs[1].fist[1]>20)
  const cryPoses=data.cry.poses
  for(const [f,i] of [[12,0],[23,1],[33,0]]){
    const {C,limbs}=cryPoses[f],hand=limbs[i]
    const pec=at(C,hand.s*8.7,13.57,-3.3)
    const gap=mag(sub(hand.fist,pec))
    assert(gap>4&&gap<6, 'knuckles meet the chest')
    assert(mag(sub(limbs[1-i].fist,pec))>33,'opposite arm opens')
    assert(mag(sub(hand.fist,cryPoses[f-3].limbs[i].fist))>25)
    assert(limbs.every(l=>l.planted))
  }
  for(const p of cryPoses){
    const toe=p=>at(p.limbs[0].foot,0,9.3,-5.15)
    near(mag(sub(toe(p),toe(cryPoses[0]))),0)
  }
  assert(cryPoses[46].head.p[2]-cryPoses[38].head.p[2]>23)
  assert(cryPoses[46].roar>.9&&cryPoses[46].limbs.every(l=>l.s*l.fist[0]>48))
  const jump=data.primal.poses
  for(const [f,p] of jump.entries())for(const [i,l] of p.limbs.entries()){
    if(f<=13)near(mag(sub(at(l.foot,0,9.3,-5.15),at(jump[0].limbs[i].foot,0,9.3,-5.15))),0)
    if((f>=5&&f<=11)||(f>=45&&f<=54)){
      assert(l.knuckle)
      near(mag(sub(l.fist,jump[f<13?5:45].limbs[i].fist)),0)
      near(l.fist[2],5.86)
    }
    if(f===9)assert(l.knuckle&&l.planted)
    if(f===34)assert(l.fist[2]>p.head.p[2]+28 && !l.planted)
    if(f===45)assert(!l.planted)
    if(f===50)assert(l.planted&&l.knuckle)
  }
  assert(jump[13].H.p[2]-jump[9].H.p[2]>19)
  assert(jump[45].C.p[2]-jump[50].C.p[2]>18)
  const clapPoses=data.clap.poses
  const rear=p=>at(p.limbs[0].foot,0,9.3,-5.15)
  for(const p of clapPoses)near(mag(sub(rear(p),rear(clapPoses[0]))),0)
  assert(clapPoses[12].limbs[1].ankle[2]>18)
  assert(clapPoses[14].limbs.every(l=>l.fist[1]<-32 && l.open===1))
  assert(clapPoses[17].limbs.every(l=>l.s*l.fist[0]>59))
  assert(clapPoses[19].C.p[1]-clapPoses[14].C.p[1]>40)
  assert(clapPoses[19].C.p[2]-clapPoses[25].C.p[2]>12)
  for(const p of clapPoses.slice(19,23)){
    const [a,b]=p.limbs
    near(mag(sub(a.fist,b.fist)),6.08)
    assert(a.open===1 && b.open===1 && a.planted && b.planted)
    assert(mag(sub(a.cuff.p,b.cuff.p))>15)
  }
  // At normal speed both swings must already be extended on the first
  // damage frame. The overhand drops into it and the backhand rises.
  const {right:{poses:r},backhand:{poses:b},slam:{poses:s}}=data
  for(const [poses,side] of [[r,0],[b,1]]){
    const arm=poses[9].limbs[side]
    assert(mag(sub(arm.shoulder,arm.wrist))>37)
    assert(arm.fist[1]>70 && Math.abs(arm.fist[0])<13)
    assert(mag(sub(poses[10].limbs[side].fist,arm.fist))<4)
  }
  assert(r[5].C.p[2]-r[14].C.p[2]>20)
  assert(b[14].C.p[2]-b[5].C.p[2]>24)
  // Account for court travel while the rear toe and the supporting
  // knuckle are planted. Check the actual toe pivot, not the heel.
  for(let f=0;f<=9;f++){
    const toe=at(r[f].limbs[0].foot,0,9.3,-5.15)
    toe[1]+=18*ease(f,3,11)
    near(mag(sub(toe,at(r[0].limbs[0].foot,0,9.3,-5.15))),0)
  }
  for(let f=0;f<=6;f++){
    const support=b[f].limbs[0]
    assert(support.knuckle)
    near(support.fist[1]+20*ease(f,3,11),23)
    near(support.fist[2],5.86)
  }
  assert(s[10].limbs.every(l=>l.ankle[2]>20 && l.fist[2]>110))
  assert(s[15].C.p[2]-s[18].C.p[2]>12)
}
