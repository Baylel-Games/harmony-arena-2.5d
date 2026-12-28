// Rebuild the five extra hall animations with Node and sharp >= 0.35.
// Run from the repository root with node art/web/bake-idles.mjs.
// Project the game's XY voxel slices directly. The browser only needs WebP.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { dz } from "../volume.mjs";

const sharp = createRequire(import.meta.url)("sharp");
sharp.concurrency(1);
const size = 192, ground = 163, yaw = 0.24;
const clips = [
  ["roster", "saya-idle", 2500],
  ["varek", "varek-idle", 2500],
  ["ghoul", "gh-idle", 2500],
  ["boran", "boran-idle", 4000],
  ["wind", "wind-idle", 2500],
];
const json = path => JSON.parse(readFileSync(path, "utf8"));

// A shallow camera angle keeps the silhouette readable. Sample at pixel
// centers, as in Susuki's slices.wgsl. The nearest occupied voxel wins.
const tilt = .34, rise = Math.sqrt(1 - tilt * tilt), scale = 1.28;
function project(image, depth, sheet, {w,h,count}, offset = [0,0,0], angle = yaw) {
  const [u,v,height] = offset;
  const cx = size / 2 + scale * (u * Math.cos(yaw) - v * Math.sin(yaw));
  const cy = ground + scale * (tilt * (u * Math.sin(yaw) + v * Math.cos(yaw)) - rise * height);
  const c = Math.cos(angle), s = Math.sin(angle);
  const radius = scale * Math.hypot(w,h) / 2;
  const left = Math.max(0, Math.floor(cx-radius)), right = Math.min(size, Math.ceil(cx+radius));
  for (let z=0; z<count; z++) {
    // A voxel has height dz. Cover the full slab even when consecutive
    // slice centers project more than a screen pixel apart.
    const center = cy - scale * rise * dz * z;
    const top = Math.max(0, Math.floor(center-radius*tilt-1));
    const bottom = Math.min(size, Math.ceil(center+radius*tilt+1));
    for (let y=top; y<bottom; y++) {
      const dy = (y + .5 - center) / scale;
      const back = Math.ceil((dy - dz*rise/2) / tilt);
      const front = Math.floor((dy + dz*rise/2) / tilt);
      for (let x=left; x<right; x++) {
        const dx = (x + .5 - cx) / scale;
        for (let d=front; d>=back; d--) {
          const a = Math.floor(c*dx+s*d) + w/2;
          const b = Math.floor(c*d-s*dx) + h/2;
          if (a<0 || a>=w || b<0 || b>=h) continue;
          const index = 4*((b*count+z)*w+a);
          if (!sheet[index+3]) continue;
          const near = (height+z*dz)*tilt + (d+u*Math.sin(yaw)+v*Math.cos(yaw))*rise;
          const pixel = y*size+x;
          if (near>depth[pixel]) {
            depth[pixel] = near;
            image[pixel] = sheet.readUInt32LE(index) | 0xff000000;
          }
          break;
        }
      }
    }
  }
}

async function pixels(root, object, n) {
  const file = root + object.paints[0].frames[n];
  const {data,info} = await sharp(file).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  if (info.width !== object.w * object.count || info.height !== object.h) throw Error(file);
  return data;
}

// The hanging mace is a separate object. Follow the animated grip, using
// the short resting pose from roster/varek/model/chain.rs.
async function weapon(root, objects) {
  const {keys,parts} = json(root+"gear.json")["varek-idle"];
  const pieces = [];
  for (const id of ["fx-iron-0","fx-iron-1","fx-mace"]) {
    const part = objects.find(o=>o.id===id);
    pieces.push([await pixels(root,part,0),part]);
  }
  return (image,depth,n) => {
    const [x,y,z] = parts[keys[n]][0];
    const rest = Math.max(z-18,10.45);
    for (let i=0; i<3; i++) {
      const t = (i+.5)/3;
      project(image,depth,...pieces[i%2],[x-6.5*t, y-1.7*t, z+(rest-z)*t-2.5*dz]);
    }
    project(image,depth,...pieces[2],[x-6.5,y-1.7,rest-6.5*dz],yaw-.14);
  };
}

for (const [i,[pack,clip,duration]] of clips.entries()) {
  const root = "assets/"+pack+"/";
  const {objects} = json(root+"objects.json");
  const body = objects.find(o=>o.id===clip);
  const extra = pack==="varek" ? await weapon(root,objects) : null;
  const frames = body.paints[0].frames.length;
  const dest = "art/web/menu/idle/"+(i+7);
  const raw = {width:size,height:size,channels:4};
  const data = Buffer.alloc(size*size*4*frames);
  const at = n => Math.round(n*duration/frames);
  const delay = [];
  const depth = new Float32Array(size*size);
  for (let n=0; n<frames; ++n) {
    const image = new Uint32Array(data.buffer,data.byteOffset+n*size*size*4,size*size);
    depth.fill(-Infinity);
    project(image,depth,await pixels(root,body,n),body);
    extra?.(image,depth,n);
    if (!image.some(Boolean) || image.some((v,j) => v && (j<size || j>=size*(size-1) || j%size===0 || j%size===size-1))) {
      throw Error(clip+" frame "+n+" empty or clipped");
    }
    delay.push(at(n+1)-at(n));
  }
  await sharp(data.subarray(0,size*size*4),{raw}).webp({lossless:true}).toFile(dest+"-still.webp");
  await sharp(data,{raw:{...raw,pageHeight:size,height:size*frames}})
    .webp({lossless:true,loop:0,delay}).toFile(dest+".webp");
  console.log(clip,frames,"frames",duration,"ms");
}
