
let AC=null,master,musicBus,sfxBus,lp,hatHP,noiseBuf;
let muted=false,playing=false,timer=null,nextT=0,step=0,inten=0;
const SPB=60/132/4;
const BASS=[33,29,36,31];
const CH=[[57,60,64,72],[53,57,60,69],[60,64,67,72],[55,59,62,71]];
const PAT=[0,1,2,3,2,1,0,1,2,3,2,1,0,2,1,3];
function m2f(m){return 440*Math.pow(2,(m-69)/12);}
function env(g,t,peak,dur){g.gain.setValueAtTime(0,t);g.gain.linearRampToValueAtTime(peak,t+0.004);g.gain.exponentialRampToValueAtTime(0.0001,t+dur);}
function tone(dest,type,f0,f1,t,dur,peak){const o=AC.createOscillator(),g=AC.createGain();o.type=type;o.frequency.setValueAtTime(f0,t);if(f1!==f0)o.frequency.exponentialRampToValueAtTime(Math.max(1,f1),t+dur);env(g,t,peak,dur);o.connect(g);g.connect(dest);o.start(t);o.stop(t+dur+0.05);}
function noise(dest,t,dur,peak,type,freq){const s=AC.createBufferSource();s.buffer=noiseBuf;s.loop=true;const f=AC.createBiquadFilter();f.type=type;f.frequency.value=freq;const g=AC.createGain();env(g,t,peak,dur);s.connect(f);f.connect(g);g.connect(dest);s.start(t);s.stop(t+dur+0.05);}
export function audio_unlock(){
  if(AC){if(AC.state==='suspended')AC.resume();return;}
  try{AC=new (window.AudioContext||window.webkitAudioContext)();}catch(e){return;}
  const comp=AC.createDynamicsCompressor();comp.threshold.value=-18;comp.ratio.value=6;comp.connect(AC.destination);
  master=AC.createGain();master.gain.value=muted?0:0.9;master.connect(comp);
  lp=AC.createBiquadFilter();lp.type='lowpass';lp.frequency.value=700;lp.Q.value=0.7;lp.connect(master);
  musicBus=AC.createGain();musicBus.gain.value=0.6;musicBus.connect(lp);
  sfxBus=AC.createGain();sfxBus.gain.value=0.9;sfxBus.connect(master);
  hatHP=AC.createBiquadFilter();hatHP.type='highpass';hatHP.frequency.value=6500;hatHP.connect(musicBus);
  noiseBuf=AC.createBuffer(1,AC.sampleRate,AC.sampleRate);
  const d=noiseBuf.getChannelData(0);for(let i=0;i<d.length;i++)d[i]=Math.random()*2-1;
}
function playStep(s,t){
  const bar=(s>>4)&3,st=s&15;
  if(st%4===0){tone(musicBus,'sine',150,42,t,0.14,0.55);
    musicBus.gain.setValueAtTime(0.28,t);musicBus.gain.setTargetAtTime(0.6,t+0.02,0.09);}
  if(st%2===1)noise(hatHP,t,0.035,0.05+0.06*inten,'highpass',7000);
  if(st%8===0||st%8===5){const f=m2f(BASS[bar]);tone(musicBus,'square',f,f,t,0.24,0.15);tone(musicBus,'sine',f,f,t,0.26,0.22);}
  const n=CH[bar][PAT[st]]+(s%32>=16?12:0);
  tone(musicBus,'sawtooth',m2f(n),m2f(n),t,0.15,0.045+0.075*inten);
}
function sched(){if(!AC||!playing)return;while(nextT<AC.currentTime+0.24){playStep(step,nextT);step++;nextT+=SPB;}}
export function audio_music(on){playing=on;if(!AC)return;
  if(on){if(!timer){nextT=AC.currentTime+0.06;step=0;timer=setInterval(sched,80);}}
  else{clearInterval(timer);timer=null;}}
export function audio_set_muted(m){muted=m;if(AC)master.gain.setTargetAtTime(m?0:0.9,AC.currentTime,0.02);}
export function audio_intensity(v){inten=Math.max(0,Math.min(1,v));if(AC)lp.frequency.setTargetAtTime(600+5200*inten,AC.currentTime,0.35);}
export function audio_sfx(name){if(!AC)return;const t=AC.currentTime;
  switch(name){
    case 'pass':tone(sfxBus,'square',760,1050,t,0.07,0.10);break;
    case 'shard':tone(sfxBus,'sine',1318.5,1318.5,t,0.22,0.13);tone(sfxBus,'sine',1760,1760,t+0.06,0.28,0.12);break;
    case 'mini':tone(sfxBus,'sawtooth',240,980,t,0.2,0.14);tone(sfxBus,'sine',480,1960,t,0.2,0.07);break;
    case 'grow':tone(sfxBus,'sawtooth',980,240,t,0.2,0.14);break;
    case 'death':noise(sfxBus,t,0.45,0.5,'lowpass',1400);tone(sfxBus,'sine',220,38,t,0.4,0.45);
      if(playing){musicBus.gain.cancelScheduledValues(t);musicBus.gain.setValueAtTime(0.12,t);musicBus.gain.setTargetAtTime(0.6,t+0.25,0.5);}break;
    case 'best':[523.25,659.25,783.99,1046.5].forEach((f,i)=>tone(sfxBus,'triangle',f,f,t+i*0.09,0.3,0.16));break;
    case 'start':noise(sfxBus,t,0.28,0.16,'highpass',900);tone(sfxBus,'sawtooth',160,330,t,0.25,0.1);break;
    case 'click':tone(sfxBus,'square',330,330,t,0.045,0.07);break;
  }}
