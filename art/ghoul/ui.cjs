// Run from the repository root with sharp and @napi-rs/canvas available.
// The gameplay pose supplies the portrait, including the plume and shoulders.
const fs = require('node:fs');
const sharp = require('sharp');
const {createCanvas, Path2D} = require('@napi-rs/canvas');
const {objects} = require('../../assets/ghoul/objects.json');
const scale = 4;
const sw = 144, sh = 168, height = 272;
const scene = createCanvas(sw * scale, sh * scale);
const ctx = scene.getContext('2d');
ctx.scale(scale, scale);

function tint(x, y, radius, colour) {
  const g = ctx.createRadialGradient(x, y, 0, x, y, radius);
  g.addColorStop(0, colour);
  g.addColorStop(1, colour.slice(0, 7) + '00');
  ctx.fillStyle = g;
  ctx.fillRect(x - radius, y - radius, 2 * radius, 2 * radius);
}
let seed = 12;
function random() {
  seed = 16807 * seed % 2147483647;
  return seed / 2147483647;
}
function mist() {
  ctx.fillStyle = '#09132f';
  ctx.fillRect(0, 0, sw, sh);
  tint(114, 55, 96, '#069aab');
  tint(90, 75, 58, '#bafff7');
  tint(13, 88, 85, '#6d49eb');
  for (let i = 0; i < 80; i++) {
    ctx.save();
    ctx.translate(random() * sw, random() * sh);
    ctx.rotate(-.43);
    ctx.scale(1, .10);
    tint(0, 0, 18 + 45 * random(), '#bdfaff23');
    ctx.restore();
  }
  for (let i = 0; i < 120; i++) {
    const x = random() * sw, y = random() * sh, r = .1 + random() ** 3;
    tint(x, y, r * 2.4, '#47f6ff72');
    tint(x, y, r, '#cfffea');
  }
}

async function pose() {
  const {w, h, count, paints} = objects.find(o => o.id === 'gh-idle');
  const data = await sharp('assets/ghoul/' + paints[0].frames[22]).raw().toBuffer();
  const voxels = [];
  const dz = 1 / Math.sqrt(1 - .75 ** 2);
  const yaw = .17, c = Math.cos(yaw), s = Math.sin(yaw);
  for (let k = 0; k < count; k++) for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
    const src = 4 * (j * w * count + w * k + i);
    if (!data[src + 3]) continue;
    const x = i + .5 - w / 2, y = j + .5 - h / 2, z = k * dz;
    const depth = x * s + y * c;
    const zoom = 205 / (61 - depth);
    const sx = 71 + zoom * (x * c - (y - 31) * s);
    const sy = 91 + zoom * (34 - z - .47 * (depth - 31));
    const color = data.readUInt32BE(src) >>> 8;
    voxels.push({sx, sy, zoom, depth, color});
  }
  voxels.sort((a, b) => a.depth - b.depth);
  for (const {sx, sy, zoom, color} of voxels) {
    ctx.fillStyle = '#' + color.toString(16).padStart(6, '0');
    ctx.fillRect(sx - .60 * zoom, sy - .85 * zoom, zoom * 1.21, zoom * 1.82);
  }
}

function paint(shape, colour) {
  ctx.fillStyle = colour;
  ctx.fill(new Path2D(shape));
}
function ramp(x, y, X, Y, ...stops) {
  const g = ctx.createLinearGradient(x, y, X, Y);
  stops.forEach((v, i) => g.addColorStop(i / (stops.length - 1), v));
  return g;
}
function stroke(shape, width, colour) {
  ctx.lineWidth = width;
  ctx.strokeStyle = colour;
  ctx.stroke(new Path2D(shape));
}

// The mask only spans eight voxels in the game. Trace the brow, sockets,
// bone plates and fangs at portrait scale so the tiny badge reads too.
function details() {
  const night = '#090e24';
  const blue = ramp(33, 85, 97, 90, '#454276', '#569ecf', '#3b69a9', '#142448');
  const bone = ramp(45, 70, 99, 110, '#efe2cd', '#9381a2', '#583957');
  const steel = ramp(49, 80, 83, 112, '#4962a4', '#213668', '#161137');
  const aqua = ramp(62, 18, 54, 100, '#c2ffff', '#51ceff', '#2763b3');
  const light = ramp(77, 12, 118, 101, '#aaffff', '#4690d9', '#402967');
  // Echo the two shoulder masses and the plume lit by the mist.
  paint('M-3 170V89Q9 50 42 32L74 17L115 9Q143 11 154 33V170Z',
    ramp(16, 23, 12, 154, '#738bff19', '#00194437', '#080a20d9', '#050a1d'));
  paint('M52 48Q40 15 74 -11L114 -8Q128 2 154 6Q123 12 111 6Q134 15 142 30Q104 15 99 23L95 55Z', night);
  paint('M59 37Q64 -3 98 -1Q125 4 136 5Q112 6 93 4Q117 9 128 18Q95 9 84 30Z',
    ramp(70, 0, 98, 15, '#523675', '#282c57', '#0b132b'));
  paint('M-4 123Q9 98 21 86L37 91L33 110L20 127L-5 160Z', steel);
  paint('M-5 83Q6 39 48 24Q22 48 24 79Q18 89 -4 95Z',
    ramp(-5, 65, 24, 84, '#b8e4ff', '#6963ad', '#312959'));
  paint('M22 78Q22 39 53 24L61 28L42 61L39 80Q28 78 22 78Z', blue);
  paint('M24 64Q31 34 47 30L32 51Z', '#a8e8ff');
  paint('M73 33Q107 -11 138 17L154 40L153 95Q139 84 118 92L100 112L78 78Z', light);
  paint('M76 37Q101 6 127 13L145 23L153 33Q125 12 102 29L84 47Z',
    ramp(107, 12, 111, 40, '#aeffff', '#6edbff', '#4585d1'));
  paint('M102 32L117 22L112 32L135 21L128 35L141 32L128 57L116 59L107 75L99 70Z',
    ramp(105, 34, 128, 57, '#3e69a0', '#374275', '#1d2241'));
  paint('M126 53L131 39L122 49L116 68L136 52L149 48Q117 89 98 88L113 72Z', '#86c2f577');
  paint('M93 100Q120 97 142 76L152 64L153 89Q128 104 112 129L99 149Z', steel);
  for (const [path, colour] of [
    ['M69 59Q99 -8 129 15Q137 16 151 35', '#b6fffa'],
    ['M3 64Q17 36 42 29', '#86e6ff'],
    ['M109 93L128 73L154 62', '#6861be'],
    ['M-3 118L16 100L23 92', '#887fe1'],
  ]) stroke(path, 1, colour);
  tint(109, 18, 34, '#60eaff82');
  // Dark sinews anchor the jaw to the shoulders. The broken crest above
  // the head and the gold collar below it follow the idle model.
  paint('M16 165L25 116L22 98L29 69L32 84L40 53L51 48L78 18L91 36L102 70L112 62L107 88L122 81L111 112L123 157L103 134L111 178L41 177L26 130Z', night);
  paint('M34 134L37 81L47 63L49 105L62 131L54 173L47 131L45 151Z', steel);
  paint('M91 96L99 56L103 82L118 77L105 95L105 122L113 153L98 140L94 160L79 149L84 136Z', steel);
  paint('M60 52L66 32L62 11L71 18L78 -1L79 19L89 14L86 32L90 41L72 58Z', bone);
  paint('M70 46L75 24L78 17L80 35L75 40L78 46Z', '#250f3e');
  paint('M62 11L71 18L78 -1L75 12L70 30Z', '#fff0d4');
  paint('M41 94Q35 65 47 55L53 42L67 37L74 42L85 37L82 47L95 52L101 71L95 98L87 122L77 134L56 130L44 106Z', night);
  paint('M44 76L45 59L53 43L68 38L77 47L85 43L84 51L93 55L97 73L85 88L84 102L52 104L41 91Z', blue);
  paint('M46 63L53 45L67 40L75 47L64 45L60 57L51 57L56 62L59 73Z', aqua);
  paint('M56 47L64 42L59 52L57 49L51 55Z', '#c4f8ff');
  paint('M65 70L70 52L73 59L86 54L78 65L74 66L84 69L69 74Z', '#314279');
  paint('M78 52L88 47L83 52L97 55L100 68L91 86L87 72L73 78L68 72L91 60L83 60Z',
    ramp(73, 58, 101, 69, '#5289c1', '#315193', '#24244a'));
  // Recessed sockets, temple spikes and the lit bridge between them.
  paint('M41 60L49 69L60 76L56 86L45 86L41 79L39 68Z', night);
  paint('M65 77L78 70L91 68L85 80L77 85L68 86Z', night);
  paint('M33 59L47 70L53 68L62 76L56 76L47 74L45 79Z', aqua);
  paint('M63 76L73 66L81 66L99 58L87 71L72 74Z', '#579ad4');
  paint('M67 73L77 67L96 59L86 67Z', '#b2ecff');
  paint('M56 87L61 75L64 79L69 86L67 95L64 91L61 96L57 93Z', '#071127');
  paint('M51 92L62 75L61 84L57 88L56 97L52 96L46 90L47 85Z', aqua);
  paint('M41 77L47 87L53 90L50 95L40 89L38 78L31 68Z', '#484879');
  paint('M66 88L85 81L97 73L97 90L81 97L75 106L70 94Z', blue);
  paint('M64 87L80 84L94 76L78 90L72 98L72 91Z', '#518dc9');
  paint('M99 81L114 66L104 92L93 101L93 89Z', bone);
  paint('M99 81L114 66L104 84L96 89Z', '#ebe3da');
  // The signature extended, bone-lined grin.
  paint('M40 89L49 97L62 100L80 96L95 85L91 107L83 118L75 130L62 133L53 127L46 104Z', '#08091a');
  paint('M46 105L53 117L62 123L76 117L90 103L81 127L70 135L54 129Z', steel);
  paint('M51 120L61 124L72 123L66 130L56 127Z', '#474c89');
  paint('M43 94L53 101L70 101L93 91L85 101L76 106L73 104L69 107L66 105L63 109L61 106L58 109L55 106L52 108Z', bone);
  for (const [x, y, w, h] of [[45,97,5,13],[51,100,6,16],[57,101,4,8],[62,102,4,8],[67,100,6,10],[74,98,7,17],[83,95,5,13]]) {
    paint(`M${x} ${y}l${w} -1l${-w * .7} ${h}Z`, ramp(x, y, x + w, y + h, '#ffefc0', '#d2bcb3', '#57496a'));
  }
  paint('M50 110L57 118L54 112L63 119L68 111L68 118L75 113L73 119L65 123L55 121Z', bone);
  paint('M84 118L82 131L75 139L83 149L96 137L101 115L93 122L89 113Z', bone);
  paint('M83 131L95 123L90 140L81 137Z', night);
  paint('M75 143L82 152L79 169L70 153Z', '#56476b');
  // Cold light from the eyes also catches the edges of the cheekbones.
  ctx.globalCompositeOperation = 'screen';
  for (const [x, y] of [[51, 79], [75, 78]]) {
    tint(x, y, 22, '#09eade8c');
    tint(x, y, 9, '#1affffbe');
  }
  paint('M46 76L56 80L54 83L49 82Z M68 80L83 74L78 81L72 83Z', '#50fff1');
  paint('M48 78L55 80L53 82L50 81Z M70 80L80 76L76 81L72 82Z', '#ffffff');
  for (const [path, colour] of [
    ['M31 83Q46 77 63 81Q79 80 96 74', '#3bffe689'],
    ['M44 85L49 89L53 89', '#a0fff3'],
    ['M66 87L80 84L94 77', '#8cfedc'],
    ['M84 118L90 113L93 123', '#9d77ee'],
  ]) stroke(path, .65, colour);
  for (let i = 0; i < 38; i++) {
    const x = random() * 144, y = 33 + random() * 145;
    if (x > 40 && x < 97) continue;
    tint(x, y, 1 + random() * 4, '#47f6ff58');
    tint(x, y, 1.1, '#aaffff');
  }
  ctx.globalCompositeOperation = 'source-over';
}

// Physical cell order follows ICON in roster/hud.rs. Keep hard alpha
// edges on glyphs so the skill and cooldown tints survive at HUD scale.
function glyphs(tile) {
  const icon = createCanvas(32, 32);
  const pen = icon.getContext('2d');
  const glyph = (n, shape) => {
    pen.clearRect(0, 0, 32, 32);
    pen.fill(new Path2D(shape), 'evenodd');
    const data = pen.getImageData(0, 0, 32, 32).data;
    for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) {
      if (data[4 * (y * 32 + x) + 3] < 110) continue;
      const row = 168 + Math.floor(n / 4) * 32 + y, col = 32 * (n % 4) + x;
      tile.writeUInt32BE(0xffedc5ff, 4 * (row * sw + col));
    }
  };
  // Rake, Call / Recall, Hunt and Double Jump.
  glyph(0, 'M1 22Q3 10 17 2L15 7L13 7L12 11Q6 14 1 22ZM3 28Q7 11 25 1L21 8L19 9L18 13L9 19L10 21ZM9 31Q15 16 31 6L28 14L25 14L24 18L18 21L18 24Z');
  glyph(1, 'M4 13L1 3L12 9L16 5L20 9L31 3L28 13L25 17V23L21 24L19 30L16 26L13 30L11 24L7 23V17ZM8 14L10 19L14 18L13 16ZM24 14L22 19L18 18L19 16ZM14 23H18L16 20ZM2 17L5 20V25L11 30L2 27ZM30 17L27 20V25L21 30L30 27Z');
  glyph(2, 'M16 1L19 7L16 13L13 7ZM16 31L19 25L16 19L13 25ZM1 16L7 13L13 16L7 19ZM31 16L25 13L19 16L25 19ZM13 16L16 13L19 16L16 19ZM4 12Q5 6 12 4L11 8L8 11ZM28 12Q27 6 20 4L21 8L24 11ZM4 20Q5 26 12 28L11 24L8 21ZM28 20Q27 26 20 28L21 24L24 21Z');
  glyph(3, 'M2 14L16 1L30 14L22 13L16 8L10 13ZM2 25L16 12L30 25L21 23L16 19L11 23ZM9 25L12 24L11 31ZM15 23H18L16 30ZM20 24L23 25L21 31Z');
  // Black Grasp, Homecoming, Death Wail and Shadow.
  glyph(4, 'M2 14L5 12L10 17L7 8L8 3L11 8L13 14L12 5L15 1L16 13L19 5L23 3L21 9L20 15L25 10L29 10L24 17L20 24L23 29H9L12 24L7 20ZM2 24L8 26L4 28L10 31H1ZM26 23L30 21L31 30L23 31L28 27L24 26Z');
  glyph(5, 'M16 8L20 12L24 16L20 20L16 24L12 20L8 16L12 12ZM12 14L16 16L13 17ZM20 14L16 16L19 17ZM2 1L11 4L7 5L10 11L4 8L4 12ZM30 1L21 4L25 5L22 11L28 8L28 12ZM2 31L11 28L7 27L10 21L4 24L4 20ZM30 31L21 28L25 27L22 21L28 24L28 20ZM16 8L12 2H20ZM16 24L12 30H20Z');
  glyph(6, 'M16 4L22 8L23 15L20 24L16 30L12 24L9 15L10 8ZM11 10L15 13L12 14ZM21 10L17 13L20 14ZM13 19L16 16L19 19L16 25ZM9 6Q3 14 8 22Q-1 14 9 6ZM23 6Q29 14 24 22Q33 14 23 6ZM8 1Q-2 14 8 28Q-7 14 8 1ZM24 1Q34 14 24 28Q39 14 24 1Z');
  glyph(7, 'M16 1Q24 6 25 17L30 21L22 20L16 24L10 20L2 21L7 17Q8 6 16 1ZM16 8L10 14L13 19L16 21L19 19L22 14ZM12 14L15 15L14 17ZM20 14L17 15L18 17ZM8 22L5 25Q16 29 27 25L24 22Q41 27 16 31Q-9 27 8 22Z');
}

function stamp(tile) {
  // An incremental rebuild needs no external source portrait directory.
  const target = 'assets/crest/arena.rgba';
  const previous = fs.readFileSync(target);
  const width = previous.length / (4 * height);
  if (width !== sw * 9 && width !== sw * 10) throw Error('Unexpected UI sheet width');
  const atlas = Buffer.alloc(10 * tile.length);
  for (let y = 0; y < height; y++) {
    const offset = y * sw * 10 * 4;
    previous.copy(atlas, offset, y * width * 4, y * width * 4 + sw * 9 * 4);
    tile.copy(atlas, offset + sw * 9 * 4, y * sw * 4, (y + 1) * sw * 4);
  }
  fs.writeFileSync(target, atlas);
}

async function main() {
  mist();
  await pose();
  details();
  const source = sharp(scene.toBuffer('image/png'));
  const portrait = await source.clone().resize(sw, sh).ensureAlpha().raw().toBuffer();
  const tile = Buffer.alloc(sw * height * 4);
  portrait.copy(tile);
  const face = await source.clone()
    .extract({left: 19 * scale, top: 38 * scale, width: 96 * scale, height: 96 * scale})
    .resize(40, 40).ensureAlpha().raw().toBuffer();
  for (let y = 0; y < 40; y++) for (let x = 0; x < 40; x++) {
    const alpha = Math.min(1, Math.max(0, 20.5 - Math.hypot(x - 19.5, y - 19.5)));
    if (!alpha) continue;
    const i = 4 * (y * 40 + x), dest = 4 * ((232 + y) * sw + x);
    face.copy(tile, dest, i, i + 3);
    tile[dest + 3] = Math.round(alpha * 255);
  }
  glyphs(tile);
  await sharp(tile, {raw: {width: sw, height, channels: 4}}).png().toFile('art/ghoul_ui.png');
  if (process.argv.includes('--stamp')) stamp(tile);
}
main().catch(error => { console.error(error); process.exitCode = 1; });
