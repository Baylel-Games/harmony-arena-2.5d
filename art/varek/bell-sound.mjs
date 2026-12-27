// node art/varek/bell-sound.mjs <isolated bronze toll.wav>
// Keep the transients aligned to the two seal states. Resample offline so
// the mixer can play the second, heavier stroke at its normal device rate.
import {execFileSync} from 'node:child_process'
import {writeFileSync} from 'node:fs'
const rates=[[.954,1.08],[.736,1.55]]
const bank=rates.flatMap(([ratio,seconds])=>{
  const filter='atrim=start=0.077,asetpts=N/SR/TB,highpass=f=58,lowpass=f=13900,'+
    'aformat=channel_layouts=mono,volume=8dB,asetrate='+Math.round(48000*ratio)+
    ',aresample=44100,afade=t=out:st='+(seconds-.32)+':d=0.32'
  const bytes=execFileSync('ffmpeg',['-v','error','-i',process.argv[2],'-af',filter,
    '-t',String(seconds),'-f','s16le','-ac','1','pipe:1'])
  const size=Buffer.alloc(4)
  size.writeUInt32LE(bytes.length)
  if(bytes.length!==Math.round(seconds*44100)*2)throw Error('Incomplete bell sample')
  return [size,bytes]
})
writeFileSync('assets/audio/varek-bell.pcm',Buffer.concat(bank))
