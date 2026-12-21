use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement, HtmlInputElement, KeyboardEvent};
#[wasm_bindgen(inline_js = r#"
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
"#)]
extern "C" {
    fn audio_unlock();
    fn audio_music(on: bool);
    fn audio_set_muted(m: bool);
    fn audio_intensity(v: f64);
    fn audio_sfx(name: &str);
}


#[wasm_bindgen(inline_js = r##"
const LB_URL = "https://flappy-wave-lb.senan-novruzov.workers.dev";
window.__LB_URL = LB_URL;
const PALETTE = [
  "#FFB3B3", "#FFD0A6", "#FFF1A8", "#E4FFAD", "#B7F5C5", "#A8F0E5", "#B5F1FF", "#B9D4FF", "#C7C5FF", "#DEC2FF", "#FFC0EF", "#FFFFFF",
  "#FF4D4D", "#FF9A3D", "#FFD84D", "#B7F34A", "#4CD977", "#36CFC9", "#4DDCF5", "#5795FF", "#818CF8", "#B06CFF", "#F45BD5", "#A3A3A3",
  "#F5222D", "#FF7A00", "#FFC400", "#8BD900", "#16A34A", "#00A89D", "#00B8D9", "#2563EB", "#4F46E5", "#8B3DFF", "#D926A9", "#525252",
  "#8F1018", "#9A3F00", "#8A6500", "#456B00", "#14532D", "#075B57", "#075B7A", "#163B8C", "#292078", "#4C1D95", "#80145E", "#111111"
];
function withSid(cb){
  let s = null;
  try { s = JSON.parse(localStorage.getItem('fw_session') || 'null'); } catch(e){}
  if (!s) return;
  if (s.sid) { cb(s.sid); return; }
  if (!s.token) return;
  fetch(LB_URL + '/login', { method:'POST', headers:{'Content-Type':'application/json'}, body: JSON.stringify({ token: s.token }) })
    .then(r => r.json())
    .then(o => { if (o.sid) { s.sid = o.sid; localStorage.setItem('fw_session', JSON.stringify(s)); cb(o.sid); } })
    .catch(()=>{});
}
export function lb_submit(diff, score, wave_col, icon_col, face_col, name){
  withSid(sid => {
    fetch(LB_URL + '/submit', { method:'POST', headers:{'Content-Type':'application/json'},
      body: JSON.stringify({ sid, diff: String(diff), score, colors: [wave_col, icon_col, face_col], name }) }).catch(()=>{});
  });
}
export function lb_update(name, wave, icon, face){
  withSid(sid => {
    fetch(LB_URL + '/update', { method:'POST', headers:{'Content-Type':'application/json'},
      body: JSON.stringify({ sid, name, colors: [wave, icon, face] }) }).catch(()=>{});
  });
}
export function lb_render(diff, mode){
  const list = document.getElementById('lb-list');
  if (!list) return;
  list.innerHTML = '<div class="lb-empty">LOADING…</div>';
  let meSub = '';
  try { meSub = (JSON.parse(localStorage.getItem('fw_session')||'null')||{}).sub || ''; } catch(e){}
  fetch(LB_URL + '/top?diff=' + diff + '&mode=' + mode)
    .then(r => r.json())
    .then(rows => {
      if (!rows.length) { list.innerHTML = '<div class="lb-empty">NO SCORES YET</div>'; return; }
      list.innerHTML = '';
      rows.forEach((r, i) => {
        const row = document.createElement('div');
        row.className = 'lb-row' + (r.sub === meSub ? ' you' : '');
        const rank = document.createElement('span'); rank.className='lb-rank'; rank.textContent = '#' + (i+1);
        const avatar = document.createElement('div');
        avatar.className = 'lb-avatar';
        const colors = r.colors || [11, 11, 47];
        const wave = PALETTE[colors[0]] || '#FFFFFF';
        const prim = PALETTE[colors[1]] || '#FFFFFF';
        const sec  = PALETTE[colors[2]] || '#111111';
        avatar.innerHTML =
          '<svg viewBox="0 0 44 28" aria-hidden="true">' +
            '<polyline points="2,20 9,8 16,20 23,8" fill="none" stroke="' + wave + '" stroke-width="6" stroke-linecap="butt" stroke-linejoin="miter"/>' +
            '<g transform="translate(30,14)">' +
              '<polygon points="-6.75,-4.5 -1.98,0 -6.75,4.5 -11.25,6.48 -7.2,0 -11.25,-6.48" fill="' + sec + '" stroke="#0d0d14" stroke-width="2" stroke-linejoin="miter" stroke-miterlimit="6"/>' +
              '<polygon points="10.35,0 -6.3,7.2 -2.25,0 -6.3,-7.2" fill="' + prim + '" stroke="#0d0d14" stroke-width="2" stroke-linejoin="miter" stroke-miterlimit="6"/>' +
            '</g>' +
          '</svg>';
        const nm = document.createElement('span'); nm.className='lb-name'; nm.textContent = r.name;
        const sc = document.createElement('span'); sc.className='lb-score'; sc.textContent = r.total;
        row.append(rank, avatar, nm, sc); list.append(row);
      });
    })
    .catch(() => { list.innerHTML = '<div class="lb-empty">OFFLINE</div>'; });
}
"##)]
extern "C" {
    fn lb_submit(diff: u32, score: u32, wave_col: u32, icon_col: u32, face_col: u32, name: &str);
    fn lb_update(name: &str, wave: u32, icon: u32, face: u32);
    fn lb_render(diff: u32, mode: u32);
}

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------
type Ctx = CanvasRenderingContext2d;
const VIEW_W: f64 = 960.0;
const PX: f64 = 288.0; // player screen x in world units
const RAIL: f64 = 16.0;
const GATE_W: f64 = 72.0;
const SIZE_N: f64 = 30.0;
const SIZE_M: f64 = 18.0;
const HB_N: f64 = 7.0;
const HB_M: f64 = 4.5;
const TAN_M: f64 = 2.0;
const MINI_MULT: f64 = 1.18;

const CYAN: &str = "#25e2ff";
const VIOLET: &str = "#8a5cff";
const MAGENTA: &str = "#ff3ddb";
const GREEN: &str = "#8dff4a";
const AMBER: &str = "#ffb02e";
const RED: &str = "#ff3355";
const INK: &str = "#eef4ff";
const WHITE: &str = "#ffffff";
const BLACK: &str = "#0d0d14";
const CONFETTI: [&str; 6] = [CYAN, MAGENTA, GREEN, AMBER, VIOLET, INK];

struct Diff {
    name: &'static str,
    base: f64,
    gap: f64,
    ramp: f64,
    cap: f64,
    sp: f64,
    mini: f64,
    cool: u32,
}
const DIFFS: [Diff; 4] = [
    Diff { name: "CHILL",   base: 250.0, gap: 218.0, ramp: 4.0, cap: 150.0, sp: 352.0, mini: 0.0,  cool: 3 },
    Diff { name: "CLASSIC", base: 295.0, gap: 196.0, ramp: 5.0, cap: 185.0, sp: 332.0, mini: 0.22, cool: 3 },
    Diff { name: "TURBO",   base: 345.0, gap: 180.0, ramp: 6.0, cap: 205.0, sp: 316.0, mini: 0.42, cool: 2 },
    Diff { name: "MINI WAVE", base: 290.0, gap: 200.0, ramp: 4.0, cap: 160.0, sp: 340.0, mini: 0.0, cool: 3 },
];

struct Theme {
    name: &'static str,
    field: &'static str,
    field2: &'static str,
    pattern: u8,
    rail: &'static str,
    rail2: &'static str,
    trim1: &'static str,
    trim2: &'static str,
    gate: &'static str,
    gate_edge: &'static str,
    lip: &'static str,
    lip_mini: &'static str,
    trail: &'static str,
    trail_core: &'static str,
    icon: &'static str,
    icon_face: &'static str,
    shard: &'static str,
    portal_mini: &'static str,
    portal_grow: &'static str,
}
const THEMES: [Theme; 3] = [
    Theme {
        name: "DEADLOCKED",
        field: "#e01226", field2: "#c00e20", pattern: 0,
        rail: "#7a1fd0", rail2: "#0d0d14", trim1: "#aaff00", trim2: "#ffe600",
        gate: "#0d0d14", gate_edge: "#7a1fd0", lip: "#aaff00", lip_mini: "#ffe600",
        trail: "#ff2fd6", trail_core: "#ffffff", icon: "#25e2ff", icon_face: "#ff2fd6",
        shard: "#8dff4a", portal_mini: "#ffe600", portal_grow: "#25e2ff",
    },
    Theme {
        name: "TOE 2",
        field: "#1746c8", field2: "#123a9a", pattern: 1,
        rail: "#062049", rail2: "#04122b", trim1: "#35e835", trim2: "#a4ff4f",
        gate: "#062049", gate_edge: "#35e0ff", lip: "#b6ff5e", lip_mini: "#ffe600",
        trail: "#45e93a", trail_core: "#d8ff9a", icon: "#45e93a", icon_face: "#ffffff",
        shard: "#9ff3ff", portal_mini: "#ffe600", portal_grow: "#9ff3ff",
    },
    Theme {
        name: "BLAST PROC",
        field: "#3ec91c", field2: "#49d624", pattern: 2,
        rail: "#0d0d14", rail2: "#262626", trim1: "#ffe600", trim2: "#b6ff5e",
        gate: "#0d0d14", gate_edge: "#ffffff", lip: "#ffe600", lip_mini: "#7dff4f",
        trail: "#ffffff", trail_core: "#ffffff", icon: "#ffffff", icon_face: "#0d0d14",
        shard: "#ffe600", portal_mini: "#ffe600", portal_grow: "#ffffff",
    },
];

const PALETTE: [&str; 48] = [
    "#FFB3B3", "#FFD0A6", "#FFF1A8", "#E4FFAD", "#B7F5C5", "#A8F0E5", "#B5F1FF", "#B9D4FF", "#C7C5FF", "#DEC2FF", "#FFC0EF", "#FFFFFF",
    "#FF4D4D", "#FF9A3D", "#FFD84D", "#B7F34A", "#4CD977", "#36CFC9", "#4DDCF5", "#5795FF", "#818CF8", "#B06CFF", "#F45BD5", "#A3A3A3",
    "#F5222D", "#FF7A00", "#FFC400", "#8BD900", "#16A34A", "#00A89D", "#00B8D9", "#2563EB", "#4F46E5", "#8B3DFF", "#D926A9", "#525252",
    "#8F1018", "#9A3F00", "#8A6500", "#456B00", "#14532D", "#075B57", "#075B7A", "#163B8C", "#292078", "#4C1D95", "#80145E", "#111111",
];
const FAMILIES: [&str; 12] = ["RED", "ORANGE", "YELLOW", "LIME", "GREEN", "TEAL", "CYAN", "BLUE", "INDIGO", "VIOLET", "MAGENTA", "NEUTRAL"];
const VARIANTS: [&str; 4] = ["LIGHT", "STANDARD", "VIVID", "DARK"];
fn pal_name(i: usize) -> (&'static str, &'static str) {
    (FAMILIES[i % 12], VARIANTS[i / 12])
}

#[derive(Clone)]
struct Binds {
    hold: [String; 3],
    pause: String, restart: String, mute: String,
    fps: String, vsync: String, cps: String, confirm: String,
}
impl Binds {
    fn default() -> Self {
        Binds {
            hold: ["Space".into(), "ArrowUp".into(), "KeyW".into()],
            pause: "KeyP".into(), restart: "KeyR".into(), mute: "KeyM".into(),
            fps: "KeyF".into(), vsync: "KeyU".into(), cps: "KeyC".into(), confirm: "Enter".into(),
        }
    }
    fn load() -> Self {
        let mut b = Binds::default();
        if let Some(v) = ls_get("fw_k_hold0") { b.hold[0] = v; }
        if let Some(v) = ls_get("fw_k_hold1") { b.hold[1] = v; }
        if let Some(v) = ls_get("fw_k_hold2") { b.hold[2] = v; }
        if let Some(v) = ls_get("fw_k_pause") { b.pause = v; }
        if let Some(v) = ls_get("fw_k_restart") { b.restart = v; }
        if let Some(v) = ls_get("fw_k_mute") { b.mute = v; }
        if let Some(v) = ls_get("fw_k_fps") { b.fps = v; }
        if let Some(v) = ls_get("fw_k_vsync") { b.vsync = v; }
        if let Some(v) = ls_get("fw_k_cps") { b.cps = v; }
        if let Some(v) = ls_get("fw_k_confirm") { b.confirm = v; }
        b
    }
    fn save(&self) {
        ls_set("fw_k_hold0", &self.hold[0]);
        ls_set("fw_k_hold1", &self.hold[1]);
        ls_set("fw_k_hold2", &self.hold[2]);
        ls_set("fw_k_pause", &self.pause);
        ls_set("fw_k_restart", &self.restart);
        ls_set("fw_k_mute", &self.mute);
        ls_set("fw_k_fps", &self.fps);
        ls_set("fw_k_vsync", &self.vsync);
        ls_set("fw_k_cps", &self.cps);
        ls_set("fw_k_confirm", &self.confirm);
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Rebind { Hold(usize), Pause, Restart, Mute, Fps, Vsync, Cps, Confirm }
fn key_label(code: &str) -> String {
    match code {
        "Space" => "SPACE".into(), "Enter" => "ENTER".into(), "Escape" => "ESC".into(),
        "ArrowUp" => "UP".into(), "ArrowDown" => "DOWN".into(),
        "ArrowLeft" => "LEFT".into(), "ArrowRight" => "RIGHT".into(),
        "ShiftLeft" => "L-SHIFT".into(), "ShiftRight" => "R-SHIFT".into(),
        "ControlLeft" => "L-CTRL".into(), "ControlRight" => "R-CTRL".into(),
        "Tab" => "TAB".into(), "Backspace" => "BKSP".into(),
        c if c.starts_with("Key") => c[3..].to_string(),
        c if c.starts_with("Digit") => c[5..].to_string(),
        c => c.to_uppercase(),
    }
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------
struct Rng(u64);
impl Rng {
    fn new() -> Self {
        Rng((js_sys::Date::now() as u64) ^ 0x9E37_79B9_7F4A_7C15 | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }
}

fn fill(c: &Ctx, s: &str) {
    c.set_fill_style_str(s);
}
fn stroke(c: &Ctx, s: &str) {
    c.set_stroke_style_str(s);
}
fn rr(c: &Ctx, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    c.begin_path();
    c.move_to(x + r, y);
    c.line_to(x + w - r, y);
    let _ = c.quadratic_curve_to(x + w, y, x + w, y + r);
    c.line_to(x + w, y + h - r);
    let _ = c.quadratic_curve_to(x + w, y + h, x + w - r, y + h);
    c.line_to(x + r, y + h);
    let _ = c.quadratic_curve_to(x, y + h, x, y + h - r);
    c.line_to(x, y + r);
    let _ = c.quadratic_curve_to(x, y, x + r, y);
    c.close_path();
}
fn doc() -> web_sys::Document {
    web_sys::window().unwrap().document().unwrap()
}
fn el(id: &str) -> web_sys::Element {
    doc().get_element_by_id(id)
        .unwrap_or_else(|| panic!("missing element #{}", id))
}
fn txt(id: &str, s: &str) {
    el(id).set_text_content(Some(s));
}
fn show(id: &str, on: bool) {
    let cl = el(id).class_list();
    let _ = cl.toggle_with_force("gone", !on);
}
fn ls_get(k: &str) -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(k)
        .ok()?
}
fn ls_set(k: &str, v: &str) {
    if let Ok(Some(s)) = web_sys::window().unwrap().local_storage() {
        let _ = s.set_item(k, v);
    }
}
fn click(id: &str, f: impl FnMut() + 'static) {
    let e = el(id);
    let cb: Closure<dyn FnMut()> = Closure::new(f);
    let _ = e.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
    cb.forget();
}
macro_rules! listen {
    ($target:expr, $name:expr, $ty:ty, $body:expr) => {{
        let cb: Closure<dyn FnMut($ty)> = Closure::new($body);
        let _ = $target.add_event_listener_with_callback($name, cb.as_ref().unchecked_ref());
        cb.forget();
    }};
}

// ---------------------------------------------------------------------------
// Entities
// ---------------------------------------------------------------------------
struct Gate { x: f64, center: f64, gap: f64, passed: bool, mini: bool, hue: usize }
struct Portal { x: f64, to_mini: bool, done: bool }
struct Shard { x: f64, y: f64, taken: bool }
struct Particle {
    x: f64, y: f64, vx: f64, vy: f64,
    life: f64, max: f64, size: f64,
    col: &'static str, kind: u8, rot: f64, vr: f64,
}
struct Popup { x: f64, yf: f64, text: String, col: &'static str, t: f64, dur: f64, size: f64 }
struct BgShape { x: f64, yf: f64, size: f64, par: f64 }
#[derive(Clone, Copy, PartialEq)]
enum State { Menu, Playing, Paused, Dead }

// ---------------------------------------------------------------------------
// Game
// ---------------------------------------------------------------------------
struct Game {
    canvas: HtmlCanvasElement,
    ctx: Ctx,
    cw: f64, ch: f64,
    scale: f64, h: f64,
    rng: Rng,
    state: State,
    diff: usize,
    muted: bool,
    bests: [u32; 4],
    t: f64,
    last_ts: f64,
    world_x: f64,
    speed_cur: f64,
    player_y: f64,
    hold: bool,
    auto_up: bool,
    ptr_count: i32,
    held_keys: HashSet<String>,
    held_logged: bool,
    show_cps: bool,
    cps_shown: u32,
    tap_times: Vec<f64>,
    flips: Vec<(f64, bool)>,
    mini: bool,
    size_cur: f64,
    wave_ang: f64,
    mini_left: u8,
    normal_since: u32,
    spawned: u32,
    next_spawn_x: f64,
    last_center: f64,
    score: u32,
    gates_passed: u32,
    shards_got: u32,
    score_pulse: f64,
    nb_flag: bool,
    last_nb: bool,
    dead_t: f64,
    dead_shown: bool,
    shake: f64,
    flash: f64,
    flash_col: &'static str,
    trail: Vec<(f64, f64, bool)>,
    gates: Vec<Gate>,
    portals: Vec<Portal>,
    shards: Vec<Shard>,
    particles: Vec<Particle>,
    popups: Vec<Popup>,
    shapes: Vec<BgShape>,
    theme: usize,
    wave_col: usize,
    icon_col: usize,
    icon_face_col: usize,
    cust_tab: usize,
    binds: Binds,
    rebind: Option<Rebind>,
    font_score: String,
    font_score_pulse: String,
    font_small: String,
    font_pop: String,
    font_pop_big: String,
    perf_ms: f64,
    perf_worst: f64,
    fps: f64,
    fps_shown: i32,
    ms_shown: f64,
    meter_acc: f64,
    show_perf: bool,
    uncapped: bool,
    flip_pop: f64,
    last_hold: bool,
    profile_id: String,
    player_name: String,
    player_pic: String,
    lb_diff: usize,
    lb_mode: usize,
}

impl Game {
    fn new() -> Self {
        let canvas = el("game").dyn_into::<HtmlCanvasElement>().unwrap();
        let ctx = canvas
            .get_context("2d").unwrap().unwrap()
            .dyn_into::<Ctx>().unwrap();
        let mut rng = Rng::new();
        let mut shapes = Vec::new();
        for i in 0..14 {
            shapes.push(BgShape {
                x: rng.range(0.0, 1300.0),
                yf: rng.range(0.05, 0.95),
                size: if i < 7 { rng.range(60.0, 150.0) } else { rng.range(24.0, 50.0) },
                par: if i < 7 { 0.28 } else { 0.52 },
            });
        }

        let bests = [
            ls_get("fw_best_0").and_then(|s| s.parse().ok()).unwrap_or(0),
            ls_get("fw_best_1").and_then(|s| s.parse().ok()).unwrap_or(0),
            ls_get("fw_best_2").and_then(|s| s.parse().ok()).unwrap_or(0),
            ls_get("fw_best_3").and_then(|s| s.parse().ok()).unwrap_or(0),
        ];
        let diff = ls_get("fw_diff").and_then(|s| s.parse::<usize>().ok()).unwrap_or(1).min(3);
        let muted = ls_get("fw_muted").map(|s| s == "1").unwrap_or(false);
        let theme = ls_get("fw_theme").and_then(|s| s.parse::<usize>().ok()).unwrap_or(0).min(2);
        audio_set_muted(muted);
        let wave_col = ls_get("fw_wave48").and_then(|s| s.parse::<usize>().ok()).unwrap_or(11).min(PALETTE.len() - 1);
        let icon_col = ls_get("fw_icon48").and_then(|s| s.parse::<usize>().ok()).unwrap_or(11).min(PALETTE.len() - 1);
        let icon_face_col = ls_get("fw_face48").and_then(|s| s.parse::<usize>().ok()).unwrap_or(47).min(PALETTE.len() - 1);

        let mut g = Game {
            canvas, ctx,
            cw: 0.0, ch: 0.0, scale: 1.0, h: 540.0,
            rng,
            state: State::Menu,
            diff, theme, wave_col, icon_col, icon_face_col, cust_tab: 0,
            binds: Binds::load(), rebind: None,
            profile_id: String::from("guest"), player_name: String::from("PLAYER"), player_pic: String::new(),
            lb_diff: 0, lb_mode: 0,
            font_score: String::new(), font_score_pulse: String::new(),
            font_small: String::new(), font_pop: String::new(), font_pop_big: String::new(),
            perf_ms: 0.0, perf_worst: 0.0, show_perf: false, fps: 60.0, uncapped: false, muted, bests,
            fps_shown: 60, ms_shown: 0.0, meter_acc: 0.0,
            flip_pop: 0.0, last_hold: false,
            t: 0.0, last_ts: 0.0,
            world_x: 0.0, speed_cur: 240.0,
            player_y: 0.5, hold: false, auto_up: false,
            ptr_count: 0, held_keys: HashSet::new(), held_logged: false, flips: Vec::new(),
            show_cps: false, cps_shown: 0, tap_times: Vec::new(),
            mini: false, size_cur: SIZE_N, wave_ang: std::f64::consts::FRAC_PI_4,
            mini_left: 0, normal_since: 99, spawned: 0,
            next_spawn_x: 720.0, last_center: 0.5,
            score: 0, gates_passed: 0, shards_got: 0, score_pulse: 0.0,
            nb_flag: false, last_nb: false,
            dead_t: 0.0, dead_shown: false,
            shake: 0.0, flash: 0.0, flash_col: RED,
            trail: Vec::new(), gates: Vec::new(), portals: Vec::new(),
            shards: Vec::new(), particles: Vec::new(), popups: Vec::new(),
            shapes,
        };
        g.profile_id = ls_get("fw_active").unwrap_or_else(|| "guest".into());
        {
            let pk = |k: &str| format!("fw_p_{}_{}", g.profile_id, k);
            g.player_name = ls_get(&pk("name")).unwrap_or_else(|| "PLAYER".into());
            g.player_pic = ls_get(&pk("pic")).unwrap_or_default();
        }
        g.sync_static_ui();
        g.sync_pause_btn();
        g
    }

    fn save_profile(&self) {
        let id = self.profile_id.clone();
        let p = |k: &str| format!("fw_p_{}_{}", id, k);
        ls_set(&p("name"), &self.player_name);
        ls_set(&p("pic"), &self.player_pic);
        ls_set(&p("wave"), &self.wave_col.to_string());
        ls_set(&p("icon"), &self.icon_col.to_string());
        ls_set(&p("face"), &self.icon_face_col.to_string());
        ls_set(&p("theme"), &self.theme.to_string());
        ls_set(&p("b0"), &self.bests[0].to_string());
        ls_set(&p("b1"), &self.bests[1].to_string());
        ls_set(&p("b2"), &self.bests[2].to_string());
        ls_set(&p("b3"), &self.bests[3].to_string());
    }
    fn swap_profile(&mut self, id: &str) {
        self.save_profile();
        self.profile_id = id.to_string();
        let p = |k: &str| format!("fw_p_{}_{}", id, k);
        self.player_name = ls_get(&p("name")).unwrap_or_else(|| "PLAYER".into());
        self.player_pic = ls_get(&p("pic")).unwrap_or_default();
        self.wave_col = ls_get(&p("wave")).and_then(|s| s.parse().ok()).unwrap_or(11).min(PALETTE.len() - 1);
        self.icon_col = ls_get(&p("icon")).and_then(|s| s.parse().ok()).unwrap_or(11).min(PALETTE.len() - 1);
        self.icon_face_col = ls_get(&p("face")).and_then(|s| s.parse().ok()).unwrap_or(47).min(PALETTE.len() - 1);
        self.theme = ls_get(&p("theme")).and_then(|s| s.parse().ok()).unwrap_or(0).min(2);
        self.bests = [
            ls_get(&p("b0")).and_then(|s| s.parse().ok()).unwrap_or(0),
            ls_get(&p("b1")).and_then(|s| s.parse().ok()).unwrap_or(0),
            ls_get(&p("b2")).and_then(|s| s.parse().ok()).unwrap_or(0),
            ls_get(&p("b3")).and_then(|s| s.parse().ok()).unwrap_or(0),
        ];
        ls_set("fw_wave48", &self.wave_col.to_string());
        ls_set("fw_icon48", &self.icon_col.to_string());
        ls_set("fw_face48", &self.icon_face_col.to_string());
        ls_set("fw_theme", &self.theme.to_string());
        ls_set("fw_best_0", &self.bests[0].to_string());
        ls_set("fw_best_1", &self.bests[1].to_string());
        ls_set("fw_best_2", &self.bests[2].to_string());
        ls_set("fw_active", id);
        self.sync_static_ui();
    }
    fn sign_in(&mut self, sub: &str, name: &str, pic: &str) {
        self.swap_profile(sub);
        self.player_name = name.to_string();
        self.player_pic = pic.to_string();
        self.save_profile();
        audio_unlock();
        audio_sfx("best");
        self.sync_static_ui();
    }
    fn sign_out(&mut self) {
        self.swap_profile("guest");
        audio_sfx("click");
        self.sync_static_ui();
    }

    // ------------------------------ UI sync ------------------------------
    fn sync_static_ui(&self) {
        txt("hdr-best", &self.bests[self.diff].to_string());
        txt("hdr-diff", DIFFS[self.diff].name);
        txt("m-best", &self.bests[self.diff].to_string());
        for (i, id) in ["diff-chill", "diff-classic", "diff-turbo", "diff-mini"].iter().enumerate() {
            let _ = el(id).class_list().toggle_with_force("active", i == self.diff);
        }
        for (i, id) in ["theme-0", "theme-1", "theme-2"].iter().enumerate() {
            let _ = el(id).class_list().toggle_with_force("active", i == self.theme);
        }
        for (i, id) in ["tab-wave", "tab-primary", "tab-secondary"].iter().enumerate() {
            let _ = el(id).class_list().toggle_with_force("active", i == self.cust_tab);
        }
        let cur = match self.cust_tab { 0 => self.wave_col, 1 => self.icon_col, _ => self.icon_face_col };
        for i in 0..PALETTE.len() {
            let _ = el(&format!("pal-{}", i)).class_list().toggle_with_force("active", i == cur);
        }
        let (fam, var) = pal_name(cur);
        txt("pal-readout", &format!("{} · {} · {}", fam, var, PALETTE[cur]));
        let _ = el("prev-trail").set_attribute("stroke", PALETTE[self.wave_col]);
        let _ = el("prev-icon").set_attribute("fill", PALETTE[self.icon_col]);
        let _ = el("prev-face").set_attribute("fill", PALETTE[self.icon_face_col]);
        let mb = el("btn-mute");
        let _ = mb.class_list().toggle_with_force("muted", self.muted);
        let _ = mb.set_attribute("aria-pressed", if self.muted { "true" } else { "false" });
        let _ = mb.set_attribute("title", if self.muted { "Unmute (M)" } else { "Mute (M)" });
    }
    fn sync_pause_btn(&self) {
        let b = el("btn-pause");
        let on = matches!(self.state, State::Playing | State::Paused);
        let _ = b.class_list().toggle_with_force("off", !on);
        let _ = b.class_list().toggle_with_force("paused", self.state == State::Paused);
    }

    // ------------------------------ transitions ------------------------------
    fn start_run(&mut self) {
        if self.customize_open() || self.leaderboard_open() || self.settings_open() || self.keybinds_open() { return; }
        audio_unlock();
        audio_music(true);
        audio_sfx("start");
        audio_intensity(0.0);
        self.state = State::Playing;
        self.world_x = 0.0;
        self.player_y = 0.5;
        self.mini = self.diff == 3;
        self.size_cur = if self.mini { SIZE_M } else { SIZE_N };
        self.wave_ang = if self.mini { TAN_M.atan() } else { std::f64::consts::FRAC_PI_4 };
        self.mini_left = 0;
        self.normal_since = 99;
        self.spawned = 0;
        self.next_spawn_x = 720.0;
        self.last_center = 0.5;
        self.score = 0;
        self.gates_passed = 0;
        self.shards_got = 0;
        self.score_pulse = 0.0;
        self.nb_flag = false;
        self.last_nb = false;
        self.dead_t = 0.0;
        self.dead_shown = false;
        self.shake = 0.0;
        self.flash = 0.0;
        self.trail.clear();
        self.gates.clear();
        self.portals.clear();
        self.shards.clear();
        self.particles.clear();
        self.popups.clear();
        self.flips.clear();
        self.hold = self.ptr_count > 0 || !self.held_keys.is_empty();
        self.last_hold = self.hold;
        self.flip_pop = 0.0;
        self.held_logged = self.hold;
        show("menu", false);
        show("customize", false);
        show("leaderboard", false);
        show("settings", false);
        show("keybinds", false);
        show("death", false);
        show("pause", false);
        txt("hdr-best", &self.bests[self.diff].to_string());
        let _ = el("hdr-best-chip").class_list().remove_1("pulse");
        self.sync_pause_btn();
        if let Some(a) = doc().active_element() {
            if let Ok(h) = a.dyn_into::<HtmlElement>() {
                let _ = h.blur();
            }
        }
    }

    fn goto_menu(&mut self) {
        self.state = State::Menu;
        self.world_x = 0.0;
        self.player_y = 0.5;
        self.auto_up = false;
        self.hold = false;
        self.last_hold = false;
        self.flip_pop = 0.0;        
        self.ptr_count = 0;
        self.held_keys.clear();
        self.mini = false;
        self.size_cur = SIZE_N;
        self.speed_cur = 240.0;
        self.shake = 0.0;
        self.flash = 0.0;
        self.trail.clear();
        self.gates.clear();
        self.portals.clear();
        self.shards.clear();
        self.popups.clear();
        show("menu", true);
        show("customize", false);
        show("leaderboard", false);
        show("settings", false);
        show("keybinds", false);
        show("death", false);
        show("pause", false);
        self.sync_static_ui();
        self.sync_pause_btn();
    }

    fn pause(&mut self) {
        if self.state != State::Playing { return; }
        self.state = State::Paused;
        self.ptr_count = 0;
        self.held_keys.clear();
        self.hold = false;
        self.held_logged = false; self.flips.clear();
        audio_music(false);
        show("pause", true);
        self.sync_pause_btn();
    }
    fn resume(&mut self) {
        if self.state != State::Paused { return; }
        self.state = State::Playing;
        audio_music(true);
        audio_sfx("click");
        show("pause", false);
        self.sync_pause_btn();
    }
    fn toggle_pause(&mut self) {
        match self.state {
            State::Playing => self.pause(),
            State::Paused => self.resume(),
            _ => {}
        }
    }
    fn auto_pause(&mut self) {
        self.ptr_count = 0;
        self.held_keys.clear();
        self.held_logged = false; self.flips.clear();
        if self.state == State::Playing { self.pause(); }
    }
    fn kick_pump(&self) {
        if self.uncapped {
            PUMP.with(|p| {
                if let Some(port) = p.borrow().as_ref() {
                    let _ = port.post_message(&JsValue::UNDEFINED);
                }
            });
        }
    }
    fn toggle_uncapped(&mut self) {
        self.uncapped = !self.uncapped;
        audio_unlock();
        audio_sfx("click");
        if self.uncapped { self.kick_pump(); }
    }
    fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        audio_unlock();
        audio_set_muted(self.muted);
        ls_set("fw_muted", if self.muted { "1" } else { "0" });
        self.sync_static_ui();
    }
    fn set_diff(&mut self, i: usize) {
        self.diff = i;
        ls_set("fw_diff", &i.to_string());
        audio_unlock();
        audio_sfx("click");
        self.sync_static_ui();
    }
    fn set_theme(&mut self, i: usize) {
        self.theme = i;
        ls_set("fw_theme", &i.to_string());
        audio_unlock();
        audio_sfx("click");
        self.save_profile();
        self.sync_static_ui();
    }
    fn settings_open(&self) -> bool { !el("settings").class_list().contains("gone") }
    fn keybinds_open(&self) -> bool { !el("keybinds").class_list().contains("gone") }
    fn open_settings(&mut self) {
        audio_unlock(); audio_sfx("click");
        show("menu", false); show("settings", true);
        self.sync_settings_ui();
    }
    fn close_settings(&mut self) {
        audio_sfx("click");
        show("settings", false); show("menu", true);
    }
    fn open_keybinds(&mut self) {
        audio_sfx("click");
        show("settings", false); show("keybinds", true);
        self.rebind = None; self.sync_keybinds_ui();
    }
    fn close_keybinds(&mut self) {
        audio_sfx("click"); self.rebind = None;
        show("keybinds", false); show("settings", true);
        self.sync_settings_ui();
    }
    fn start_rebind(&mut self, t: Rebind) {
        self.rebind = Some(t); audio_sfx("click"); self.sync_keybinds_ui();
    }
    fn toggle_perf(&mut self) { self.show_perf = !self.show_perf; audio_sfx("click"); self.sync_settings_ui(); }
    fn toggle_cps(&mut self) { self.show_cps = !self.show_cps; audio_sfx("click"); self.sync_settings_ui(); }
    fn toggle_vsync(&mut self) { self.toggle_uncapped(); self.sync_settings_ui(); }
    fn sync_settings_ui(&self) {
        let set = |id: &str, on: bool| {
            let b = el(id);
            let _ = b.class_list().toggle_with_force("active", on);
            b.set_text_content(Some(if on { "ON" } else { "OFF" }));
        };
        set("set-fps", self.show_perf);
        set("set-vsync", !self.uncapped);
        set("set-cps", self.show_cps);
    }
    fn sync_keybinds_ui(&self) {
        let rows: [(&str, Rebind, String); 10] = [
            ("kb-hold0", Rebind::Hold(0), self.binds.hold[0].clone()),
            ("kb-hold1", Rebind::Hold(1), self.binds.hold[1].clone()),
            ("kb-hold2", Rebind::Hold(2), self.binds.hold[2].clone()),
            ("kb-pause", Rebind::Pause, self.binds.pause.clone()),
            ("kb-restart", Rebind::Restart, self.binds.restart.clone()),
            ("kb-mute", Rebind::Mute, self.binds.mute.clone()),
            ("kb-fps", Rebind::Fps, self.binds.fps.clone()),
            ("kb-vsync", Rebind::Vsync, self.binds.vsync.clone()),
            ("kb-cps", Rebind::Cps, self.binds.cps.clone()),
            ("kb-confirm", Rebind::Confirm, self.binds.confirm.clone()),
        ];
        for (id, target, code) in rows {
            let listening = self.rebind == Some(target);
            let label = if listening { "PRESS KEY…".to_string() } else { key_label(&code) };
            el(id).set_text_content(Some(&label));
            let _ = el(id).class_list().toggle_with_force("listening", listening);
        }
    }
    fn set_name(&mut self, raw: String) {
        let clean: String = raw
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.'))
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(16)
            .collect();
        let clean = if clean.is_empty() { "PLAYER".to_string() } else { clean };
        self.player_name = clean;
        self.save_profile();
        txt("who-name", &self.player_name);
        self.push_profile_to_board();
        audio_unlock();
        audio_sfx("click");
    }
    fn push_profile_to_board(&self) {
        lb_update(&self.player_name, self.wave_col as u32, self.icon_col as u32, self.icon_face_col as u32);
    }
    fn set_tab(&mut self, i: usize) {
        self.cust_tab = i.min(2);
        audio_unlock();
        audio_sfx("click");
        self.sync_static_ui();
    }
    fn set_pal(&mut self, i: usize) {
        let i = i.min(PALETTE.len() - 1);
        match self.cust_tab {
            0 => { self.wave_col = i; ls_set("fw_wave48", &i.to_string()); }
            1 => { self.icon_col = i; ls_set("fw_icon48", &i.to_string()); }
            _ => { self.icon_face_col = i; ls_set("fw_face48", &i.to_string()); }
        }
        audio_unlock();
        audio_sfx("click");
        self.push_profile_to_board();
        self.sync_static_ui();
    }
    fn open_customize(&mut self) {
        audio_unlock();
        audio_sfx("click");
        show("menu", false);
        show("customize", true);
        if let Ok(inp) = el("name-input").dyn_into::<HtmlInputElement>() {
            inp.set_value(&self.player_name);
        }
        self.sync_static_ui();
    }
    fn close_customize(&mut self) {
        audio_sfx("click");
        show("customize", false);
        show("menu", true);
    }
    fn open_leaderboard(&mut self) {
        audio_unlock();
        audio_sfx("click");
        show("menu", false);
        show("leaderboard", true);
        self.render_leaderboard();
    }
    fn close_leaderboard(&mut self) {
        audio_sfx("click");
        show("leaderboard", false);
        show("menu", true);
    }
    fn set_lb_diff(&mut self, i: usize) {
        self.lb_diff = i.min(3);
        audio_sfx("click");
        self.render_leaderboard();
    }
    fn set_lb_mode(&mut self, i: usize) {
        self.lb_mode = i.min(1);
        audio_sfx("click");
        self.render_leaderboard();
    }
    fn render_leaderboard(&self) {
        let list_el = el("lb-list");
        list_el.set_inner_html("");
        for (i, id) in ["lb-diff-0", "lb-diff-1", "lb-diff-2", "lb-diff-3"].iter().enumerate() {
            let _ = el(id).class_list().toggle_with_force("active", i == self.lb_diff);
        }
        for (i, id) in ["lb-mode-daily", "lb-mode-alltime"].iter().enumerate() {
            let _ = el(id).class_list().toggle_with_force("active", i == self.lb_mode);
        }
        let doc = doc();
        lb_render(self.lb_diff as u32, self.lb_mode as u32);
    }
    fn shuffle_colors(&mut self) {
        let n = PALETTE.len() as f64;
        self.wave_col = (self.rng.f() * n) as usize;
        self.icon_col = (self.rng.f() * n) as usize;
        self.icon_face_col = (self.rng.f() * n) as usize;
        ls_set("fw_wave48", &self.wave_col.to_string());
        ls_set("fw_icon48", &self.icon_col.to_string());
        ls_set("fw_face48", &self.icon_face_col.to_string());
        audio_sfx("shard");
        self.push_profile_to_board();
        self.save_profile();
        self.sync_static_ui();
    }
    fn customize_open(&self) -> bool {
        !el("customize").class_list().contains("gone")
    }
    fn leaderboard_open(&self) -> bool {
        !el("leaderboard").class_list().contains("gone")
    }
    fn press_action(&mut self) {
        if self.customize_open() || self.leaderboard_open() || self.settings_open() || self.keybinds_open() { return; }
        match self.state {
            State::Menu => self.start_run(),
            State::Dead if self.dead_t > 0.45 => self.start_run(),
            _ => {}
        }
    }

    // ------------------------------ input handlers ------------------------------
    fn on_key_down(&mut self, e: KeyboardEvent) {
        let code = e.code();
        let in_field = e.target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("input, textarea").ok().flatten())
            .is_some();
        if in_field {
            if code == "Escape" {
                if let Ok(h) = el("name-input").dyn_into::<HtmlElement>() { let _ = h.blur(); }
            }
            return;
        }
        if let Some(target) = self.rebind {
            let _ = e.prevent_default();
            if code != "Escape" {
                match target {
                    Rebind::Hold(i) => self.binds.hold[i] = code.clone(),
                    Rebind::Pause => self.binds.pause = code.clone(),
                    Rebind::Restart => self.binds.restart = code.clone(),
                    Rebind::Mute => self.binds.mute = code.clone(),
                    Rebind::Fps => self.binds.fps = code.clone(),
                    Rebind::Vsync => self.binds.vsync = code.clone(),
                    Rebind::Cps => self.binds.cps = code.clone(),
                    Rebind::Confirm => self.binds.confirm = code.clone(),
                }
                self.binds.save();
            }
            self.rebind = None;
            self.sync_keybinds_ui();
            audio_sfx("click");
            return;
        }
        let on_btn = e.target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("button, a").ok().flatten())
            .is_some();
        let is_hold = self.binds.hold.iter().any(|k| *k == code);
        if is_hold {
            if on_btn && code == "Space" { return; }
            let _ = e.prevent_default();
            audio_unlock();
            self.held_keys.insert(code.clone());
            self.sync_input();
            if !e.repeat() { self.press_action(); }
        }
        if code == self.binds.confirm && !is_hold {
            if on_btn { return; }
            audio_unlock();
            self.press_action();
        }
        if code == "Escape" {
            if !e.repeat() {
                if self.keybinds_open() { self.close_keybinds(); }
                else if self.settings_open() { self.close_settings(); }
                else if !el("leaderboard").class_list().contains("gone") { self.close_leaderboard(); }
                else if self.customize_open() { self.close_customize(); }
                else { self.toggle_pause(); }
            }
            return;
        }
        if !e.repeat() {
            if code == self.binds.pause { self.toggle_pause(); }
            if code == self.binds.restart { self.start_run(); }
            if code == self.binds.mute { self.toggle_mute(); }
            if code == self.binds.fps { self.toggle_perf(); }
            if code == self.binds.vsync { self.toggle_vsync(); }
            if code == self.binds.cps { self.toggle_cps(); }
        }
    }

    fn on_key_up(&mut self, e: KeyboardEvent) {
        let code = e.code();
        if self.binds.hold.iter().any(|k| *k == code) {
            self.held_keys.remove(&code);
            self.sync_input();
        }
    }

    fn sync_input(&mut self) {
        let h = self.ptr_count > 0 || !self.held_keys.is_empty();
        if h != self.held_logged {
            self.held_logged = h;
            let now = js_sys::Date::now();
            self.flips.push((now, h));
            if self.flips.len() > 64 { self.flips.remove(0); }
            if h { self.tap_times.push(now); }
        }
    }

    // ------------------------------ effects ------------------------------
    fn popup(&mut self, x: f64, yf: f64, text: &str, col: &'static str, size: f64) {
        self.popups.push(Popup { x, yf, text: text.into(), col, t: 0.0, dur: 0.95, size });
    }
    fn burst(&mut self, x: f64, y: f64, col: &'static str, n: usize, spd: f64) {
        for _ in 0..n {
            let a = self.rng.range(0.0, 6.2832);
            let v = spd * self.rng.range(0.35, 1.0);
            self.particles.push(Particle {
                x, y,
                vx: a.cos() * v - self.speed_cur * 0.2,
                vy: a.sin() * v,
                life: self.rng.range(0.45, 0.9), max: 0.9,
                size: self.rng.range(2.0, 5.0),
                col, kind: 0, rot: 0.0, vr: 0.0,
            });
        }
    }
    fn ring(&mut self, x: f64, y: f64, col: &'static str) {
        self.particles.push(Particle {
            x, y, vx: 0.0, vy: 0.0, life: 0.5, max: 0.5,
            size: 0.0, col, kind: 2, rot: 0.0, vr: 0.0,
        });
    }
    fn confetti(&mut self) {
        for _ in 0..70 {
            let col = CONFETTI[(self.rng.f() * 6.0) as usize];
            self.particles.push(Particle {
                x: self.world_x + self.rng.range(0.0, VIEW_W),
                y: self.rng.range(-60.0, -10.0),
                vx: self.rng.range(-70.0, 70.0),
                vy: self.rng.range(40.0, 170.0),
                life: self.rng.range(1.6, 2.6), max: 2.6,
                size: self.rng.range(4.0, 8.0),
                col, kind: 1,
                rot: self.rng.range(0.0, 6.28), vr: self.rng.range(-6.0, 6.0),
            });
        }
    }

    fn apply_portal(&mut self, to_mini: bool, px: f64, py: f64) {
        self.mini = to_mini;
        let col = if to_mini { THEMES[self.theme].portal_mini } else { THEMES[self.theme].portal_grow };
        audio_sfx(if to_mini { "mini" } else { "grow" });
        self.popup(px + 30.0, self.player_y - 0.07,
            if to_mini { "MINI WAVE!" } else { "NORMAL" }, col, 24.0);
        self.burst(px, py, col, 18, 220.0);
        self.ring(px, py, col);
        self.flash = 0.12;
        self.flash_col = col;
    }

    fn check_newbest(&mut self, px: f64) {
        if !self.nb_flag && self.bests[self.diff] > 0 && self.score > self.bests[self.diff] {
            self.nb_flag = true;
            self.popup(px + 40.0, self.player_y - 0.12, "NEW BEST!", AMBER, 28.0);
            audio_sfx("best");
            let _ = el("hdr-best-chip").class_list().add_1("pulse");
        }
        if self.nb_flag {
            txt("hdr-best", &self.score.to_string());
        }
    }

    fn die(&mut self, px: f64, py: f64) {
        self.state = State::Dead;
        self.dead_t = 0.0;
        self.dead_shown = false;
        self.ptr_count = 0;
        self.held_keys.clear();
        self.hold = false;
        self.shake = 16.0;
        self.flash = 0.55;
        self.flash_col = RED;
        self.held_logged = false; self.flips.clear();
        let col = PALETTE[self.wave_col];
        self.burst(px, py, col, 44, 330.0);
        self.burst(px, py, INK, 10, 260.0);
        self.ring(px, py, col);
        for _ in 0..12 {
            let a = self.rng.range(0.0, 6.2832);
            let v = self.rng.range(80.0, 260.0);
            self.particles.push(Particle {
                x: px, y: py, vx: a.cos() * v, vy: a.sin() * v - 60.0,
                life: self.rng.range(0.6, 1.1), max: 1.1,
                size: self.rng.range(3.0, 6.0),
                col, kind: 1, rot: self.rng.range(0.0, 6.28), vr: self.rng.range(-8.0, 8.0),
            });
        }
        audio_sfx("death");
        let nb = self.score > self.bests[self.diff] && self.score > 0;
        self.last_nb = nb;
        if nb {
            self.bests[self.diff] = self.score;
            ls_set(&format!("fw_best_{}", self.diff), &self.score.to_string());
            self.confetti();
        }
        txt("d-score", &self.score.to_string());
        txt("d-best", &self.bests[self.diff].to_string());
        txt("d-shards", &self.shards_got.to_string());
        txt("hdr-best", &self.bests[self.diff].to_string());
        let _ = el("d-newbest").class_list().toggle_with_force("hidden", !nb);
        lb_submit(self.diff as u32, self.score, self.wave_col as u32, self.icon_col as u32, self.icon_face_col as u32, &self.player_name);
        self.save_profile();
        self.sync_pause_btn();
    }

    // ------------------------------ spawning ------------------------------
    fn gap_for(&self, mini: bool) -> f64 {
        let d = &DIFFS[self.diff];
        let g = d.gap - (self.gates_passed as f64 * 1.15).min(48.0);
        if mini { g * 0.9 } else { g }
    }
    fn spacing(&self, mini: bool) -> f64 {
        let d = &DIFFS[self.diff];
        let s = d.sp - (self.gates_passed as f64 * 1.3).min(58.0);
        if mini { s * 1.12 } else { s }
    }
    fn ensure_spawns(&mut self) {
        let horizon = self.world_x + VIEW_W + 500.0;
        while self.next_spawn_x < horizon {
            let x = self.next_spawn_x;
            if self.mini_left == 0
                && self.normal_since >= DIFFS[self.diff].cool
                && self.spawned >= 4
                && self.rng.chance(DIFFS[self.diff].mini)
            {
                self.mini_left = 3 + (self.rng.f() * 2.0) as u8;
                self.normal_since = 0;
                let sp0 = self.spacing(false);
                self.portals.push(Portal { x: x - sp0 * 0.55, to_mini: true, done: false });
            }
            let section = self.mini_left > 0;
            let mini = section || self.diff == 3;
            let warm = if self.spawned < 3 { 28.0 } else { 0.0 };
            let tight = !mini && self.spawned > 5 && self.rng.chance(0.18);
            let gap = (self.gap_for(mini) * if tight { 0.62 } else { 1.0 } + warm).min(self.h * 0.6);            let sp = self.spacing(mini);
            let tan = if mini { TAN_M } else { 1.0 };
            let warmk = if self.spawned < 3 { 0.5 } else { 1.0 };
            let maxd = (sp * tan * 0.62).min(0.30 * self.h) * warmk;
            let mut c = self.last_center + self.rng.range(-maxd, maxd) / self.h;
            let lo = (RAIL + 18.0 + gap * 0.5) / self.h;
            let hi = 1.0 - lo;
            c = if lo >= hi { 0.5 } else { c.clamp(lo, hi) };
            self.last_center = c;
            self.gates.push(Gate {
                x, center: c, gap, passed: false, mini,
                hue: (self.spawned % 3) as usize,
            });
            if self.spawned > 0 && self.rng.chance(0.5) {
                self.shards.push(Shard { x: x + GATE_W * 0.5, y: c, taken: false });
            }
            self.spawned += 1;
            if section {
                self.mini_left -= 1;
                self.normal_since = 0;
                if self.mini_left == 0 {
                    let spn = self.spacing(false);
                    self.portals.push(Portal {
                        x: x + GATE_W + (spn - GATE_W) * 0.5,
                        to_mini: false, done: false,
                    });
                    self.next_spawn_x = x + spn;
                } else {
                    self.next_spawn_x = x + sp;
                }
            } else {
                self.normal_since += 1;
                self.next_spawn_x = x + sp;
            }
        }
    }

    fn cull(&mut self) {
        let wx = self.world_x;
        self.gates.retain(|g| g.x + GATE_W > wx - 240.0);
        self.portals.retain(|p| p.x > wx - 160.0);
        self.shards.retain(|s| s.x > wx - 160.0);
        let cut = self.trail.iter().take_while(|p| p.0 < wx - 70.0).count();
        if cut > 0 { self.trail.drain(0..cut); }
        if self.trail.len() > 600 {
            let n = self.trail.len() - 600;
            self.trail.drain(0..n);
        }
    }

    // ------------------------------ updates ------------------------------
    fn update_fx(&mut self, dt: f64) {
        if self.state != State::Dead && self.hold != self.last_hold {
            self.last_hold = self.hold;
            self.flip_pop = 1.0;
            let px = self.world_x + PX;
            let py = self.player_y * self.h;
            self.burst(px, py, PALETTE[self.wave_col], 4, 140.0);
        }
        self.flip_pop = (self.flip_pop - dt * 7.0).max(0.0);
        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += match p.kind { 1 => 300.0, 0 => 60.0, _ => 0.0 } * dt;
            p.rot += p.vr * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        if self.particles.len() > 400 {
            let n = self.particles.len() - 400;
            self.particles.drain(0..n);
        }
        for p in &mut self.popups { p.t += dt; }
        self.popups.retain(|p| p.t < p.dur);
        self.shake *= (-7.0 * dt).exp();
        self.flash *= (-5.5 * dt).exp();
        self.score_pulse *= (-8.0 * dt).exp();
        let target = if self.mini { SIZE_M } else { SIZE_N };
        self.size_cur += (target - self.size_cur) * (12.0 * dt).min(1.0);
        let slope = if self.mini { TAN_M } else { 1.0 };
        let ang_target = if self.hold { -slope.atan() } else { slope.atan() };
        self.wave_ang += (ang_target - self.wave_ang) * (1.0 - (-22.0 * dt).exp());
    }

    fn update_menu(&mut self, dt: f64) {
        self.t += dt;
        self.world_x += 240.0 * dt;
        self.speed_cur = 240.0;
        let prev_up = self.auto_up;
        if self.player_y > 0.60 { self.auto_up = true; }
        if self.player_y < 0.40 { self.auto_up = false; }
        self.hold = self.auto_up;
        let vy = 240.0 * if self.auto_up { -1.0 } else { 1.0 };
        self.player_y += vy * dt / self.h;
        let px = self.world_x + PX;
        let corner = self.auto_up != prev_up;
        let far_enough = match self.trail.last() {
            Some(lp) => (px - lp.0).abs() >= 3.0,
            None => true,
        };
        if corner || far_enough {
            self.trail.push((px, self.player_y, false));
        }
        self.cull();
        self.update_fx(dt);
    }

    fn update_dead(&mut self, dt: f64) {
        self.t += dt * 0.35;
        self.dead_t += dt;
        if !self.dead_shown && self.dead_t > 0.45 {
            self.dead_shown = true;
            show("death", true);
            if self.last_nb { audio_sfx("best"); }
        }
        self.update_fx(dt);
    }

    fn update_playing(&mut self, dt: f64) {
        self.t += dt;
        let d = &DIFFS[self.diff];
        let sp = (d.base + (self.gates_passed as f64 * d.ramp).min(d.cap))
            * if self.mini { MINI_MULT } else { 1.0 };
        self.speed_cur = sp;
        let tan = if self.mini { TAN_M } else { 1.0 };
        let hb = if self.mini { HB_M } else { HB_N };

        let now = js_sys::Date::now();
        let start = now - dt * 1000.0;
        let mut hold = self.hold;
        let mut pending: Vec<(f64, bool)> = Vec::new();
        for f in self.flips.drain(..) {
            if f.0 <= start { hold = f.1; } else { pending.push(f); }
        }
        pending.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

        let mut passed = 0u32;
        let mut got = 0u32;
        let mut portal = None;
        let mut died = false;
        let mut dir = if hold { -1.0 } else { 1.0 };
        let mut t_cur = start;
        let mut idx = 0;
        loop {
            let seg_end = if idx < pending.len() { pending[idx].0.min(now) } else { now };
            let seg_dt = ((seg_end - t_cur) / 1000.0).max(0.0);
            let dx = sp * seg_dt;
            let n = ((dx / 7.0).ceil() as usize).max(1);
            for _ in 0..n {
                let prev = self.world_x + PX;
                self.world_x += dx / n as f64;
                self.player_y += sp * tan * dir * (seg_dt / n as f64) / self.h;
                let px = self.world_x + PX;
                let py = self.player_y * self.h;
                for p in self.portals.iter_mut() {
                    if !p.done && p.x > prev && p.x <= px { p.done = true; portal = Some(p.to_mini); }
                }
                if py - hb <= RAIL || py + hb >= self.h - RAIL { died = true; break; }
                for g in self.gates.iter_mut() {
                    if px + hb > g.x && px - hb < g.x + GATE_W {
                        let gt = g.center * self.h - g.gap * 0.5;
                        let gb = g.center * self.h + g.gap * 0.5;
                        if py - hb < gt || py + hb > gb { died = true; break; }
                    }
                    if !g.passed && g.x + GATE_W < px - hb { g.passed = true; passed += 1; }
                }
                if died { break; }
                for s in self.shards.iter_mut() {
                    if !s.taken {
                        let ddx = px - s.x;
                        let ddy = py - s.y * self.h;
                        if ddx * ddx + ddy * ddy < 26.0 * 26.0 { s.taken = true; got += 1; }
                    }
                }
                let far_enough = match self.trail.last() {
                    Some(lp) => (px - lp.0).abs() >= 3.0 || lp.2 != self.mini,
                    None => true,
                };
                if far_enough {
                    self.trail.push((px, self.player_y, self.mini));
                }
            }
            if died { break; }
            if idx < pending.len() {
                let px = self.world_x + PX;
                self.trail.push((px, self.player_y, self.mini));
                hold = pending[idx].1;
                dir = if hold { -1.0 } else { 1.0 };
                idx += 1;
                t_cur = seg_end;
                if t_cur >= now { break; }
            } else { break; }
        }
        self.hold = hold;

        let px = self.world_x + PX;
        let py = self.player_y * self.h;
        if died { self.die(px, py); return; }
        if let Some(m) = portal { self.apply_portal(m, px, py); }
        if passed > 0 {
            self.gates_passed += passed;
            self.score += passed;
            self.score_pulse = 1.0;
            self.popup(px + 20.0, self.player_y - 0.04, "+1", WHITE, 20.0);
            audio_sfx("pass");
            audio_intensity((self.gates_passed as f64 / 40.0).min(1.0));
        }
        if got > 0 {
            self.shards_got += got;
            self.score += 2 * got;
            self.popup(px + 20.0, self.player_y - 0.08, "+2", THEMES[self.theme].shard, 20.0);
            audio_sfx("shard");
            self.burst(px, py, THEMES[self.theme].shard, 14, 180.0);
            self.ring(px, py, THEMES[self.theme].shard);
        }
        if passed > 0 || got > 0 { self.check_newbest(px); }
        self.ensure_spawns();
        self.cull();
        self.update_fx(dt);
    }

    // ------------------------------ frame ------------------------------
    fn tick(&mut self, ts: f64) {
        if self.last_ts == 0.0 { self.last_ts = ts; }
        let raw = (ts - self.last_ts) / 1000.0;
        let dt = raw.clamp(0.0, 1.0 / 30.0);
        self.last_ts = ts;
        if raw > 0.0 {
            let inst = (1.0 / raw).clamp(1.0, 1000.0);
            let a = 1.0 - (-3.0 * raw).exp();
            self.fps += (inst - self.fps) * a;
        }
        let t0 = js_sys::Date::now();
        match self.state {
            State::Menu => self.update_menu(dt),
            State::Playing => self.update_playing(dt),
            State::Paused => {}
            State::Dead => self.update_dead(dt),
        }
        self.render();
        let ms = js_sys::Date::now() - t0;
        let am = 1.0 - (-3.0 * raw.max(0.0001)).exp();
        self.perf_ms += (ms - self.perf_ms) * am;
        if ms > self.perf_worst { self.perf_worst = ms; } else { self.perf_worst *= (-0.7 * raw).exp(); }
        let now_ms = js_sys::Date::now();
        self.tap_times.retain(|t| now_ms - t < 1000.0);
        self.meter_acc += raw;
        if self.meter_acc >= 0.125 {
            self.meter_acc = 0.0;
            self.fps_shown = self.fps.round() as i32;
            self.ms_shown = self.perf_ms;
            self.cps_shown = self.tap_times.len() as u32;
        }
    }

        fn resize_check(&mut self) {
        let cw = self.canvas.client_width() as f64;
        let ch = self.canvas.client_height() as f64;
        if cw <= 0.0 || ch <= 0.0 { return; }
        if cw != self.cw || ch != self.ch {
            self.cw = cw; self.ch = ch;
            let pw = (cw / 3.0).round().clamp(160.0, 480.0);
            let ph = (pw * ch / cw).round().max(60.0);
            self.canvas.set_width(pw as u32);
            self.canvas.set_height(ph as u32);
            self.scale = pw / VIEW_W;
            self.h = ph / self.scale;
            self.ctx.set_image_smoothing_enabled(false);
            let u = 1.0 / self.scale;
            self.font_score = format!("{}px 'Press Start 2P', monospace", 16.0 * u);
            self.font_score_pulse = format!("{}px 'Press Start 2P', monospace", 24.0 * u);
            self.font_small = format!("{}px 'Press Start 2P', monospace", 8.0 * u);
            self.font_pop = self.font_small.clone();
            self.font_pop_big = self.font_score.clone();
        }
    }

    fn snap(&self, v: f64) -> f64 {
        (v * self.scale).round() / self.scale
    }

    fn render(&self) {
        let c = &self.ctx;
        let h = self.h;
        let _ = c.set_transform(self.scale, 0.0, 0.0, self.scale, 0.0, 0.0);
        c.set_global_alpha(1.0);
        let _ = c.set_global_composite_operation("source-over");
        c.set_shadow_blur(0.0);
        c.set_text_align("left");
        c.set_text_baseline("alphabetic");
        self.draw_bg(c, h);
        c.save();
        if self.shake > 0.05 {
            c.translate(
                ((self.t * 61.0).sin() * self.shake).round(),
                ((self.t * 47.0).cos() * self.shake * 0.8).round(),
            );
        }
        self.draw_rails(c, h);
        self.draw_portals(c, h);
        self.draw_gates(c, h);
        self.draw_shards(c, h);
        let fade = if self.state == State::Dead { (1.0 - self.dead_t / 0.9).max(0.0) } else { 1.0 };
        if fade > 0.0 {
            self.trail_pass(c, h, 1.0, fade, false);
        }
        if self.state != State::Dead { self.draw_wave(c, h); }
        self.draw_particles(c);
        self.draw_popups(c, h);
        c.restore();
        if self.flash > 0.005 {
            c.set_global_alpha(self.flash.min(0.6));
            fill(c, self.flash_col);
            c.fill_rect(0.0, 0.0, VIEW_W, h);
            c.set_global_alpha(1.0);
        }
        if self.state != State::Menu { self.draw_hud(c, h); }
        if self.show_perf { self.draw_fps(c); }
        if self.show_cps { self.draw_cps(c); }
    }

    fn draw_cps(&self, c: &Ctx) {
        let u = 1.0 / self.scale;
        c.set_font(&self.font_small);
        c.set_text_align("left");
        c.set_text_baseline("alphabetic");
        let label = format!("CPS {}", self.cps_shown);
        let x = self.snap(14.0);
        let y = self.snap(self.h - 24.0);
        fill(c, BLACK);
        let _ = c.fill_text(&label, x + 2.0 * u, y + 2.0 * u);
        fill(c, if self.cps_shown >= 10 { MAGENTA } else if self.cps_shown >= 6 { AMBER } else { GREEN });
        let _ = c.fill_text(&label, x, y);
    }

    fn draw_fps(&self, c: &Ctx) {
        let u = 1.0 / self.scale;
        c.set_font(&self.font_small);
        c.set_text_align("left");
        c.set_text_baseline("alphabetic");
        let f = self.fps_shown;
        let label = format!("FPS {} · {:.1}MS{}", f, self.ms_shown, if self.uncapped { " · VSYNC OFF" } else { "" });      let x = self.snap(14.0);
        let y = self.snap(42.0);
        fill(c, BLACK);
        let _ = c.fill_text(&label, x + 2.0 * u, y + 2.0 * u);
        fill(c, if f >= 55 { GREEN } else if f >= 30 { AMBER } else { RED });
        let _ = c.fill_text(&label, x, y);
    }

    fn draw_bg(&self, c: &Ctx, h: f64) {
        let th = &THEMES[self.theme];
        fill(c, th.field);
        c.fill_rect(0.0, 0.0, VIEW_W, h);
        fill(c, th.field2);
        match th.pattern {
            0 => {
                for s in &self.shapes {
                    let sx = (s.x - self.world_x * s.par).rem_euclid(1300.0) - 170.0;
                    if sx < -220.0 || sx > 1180.0 { continue; }
                    let r = (s.size * 0.5).round();
                    c.fill_rect((sx - r).round(), (s.yf * h - r).round(), r * 2.0, r * 2.0);
                }
            }
            1 => {
                let cell = 48.0;
                let off = (self.world_x * 0.5).rem_euclid(cell * 2.0);
                let cols = (VIEW_W / cell) as i32 + 3;
                let rows = (h / cell) as i32 + 1;
                for ry in 0..rows {
                    for cx in -1..cols {
                        if (ry + cx).rem_euclid(2) == 0 { continue; }
                        c.fill_rect(cx as f64 * cell - off, ry as f64 * cell, cell, cell);
                    }
                }
            }
            _ => {
                let rw = 56.0;
                let rh = 48.0;
                let off = (self.world_x * 0.5).rem_euclid(rw);
                stroke(c, th.field2);
                c.set_line_width(3.0);
                let rows = (h / rh) as i32 + 2;
                let cols = (VIEW_W / rw) as i32 + 2;
                for ry in 0..rows {
                    let yo = if ry % 2 == 0 { 0.0 } else { rw * 0.5 };
                    for cx in -1..cols {
                        let x = cx as f64 * rw - off + yo;
                        let y = ry as f64 * rh;
                        c.begin_path();
                        c.move_to(x + rw * 0.25, y);
                        c.line_to(x + rw * 0.75, y);
                        c.line_to(x + rw, y + rh * 0.5);
                        c.line_to(x + rw * 0.75, y + rh);
                        c.line_to(x + rw * 0.25, y + rh);
                        c.line_to(x, y + rh * 0.5);
                        c.close_path();
                        c.stroke();
                    }
                }
            }
        }
    }

    fn draw_rails(&self, c: &Ctx, h: f64) {
        let th = &THEMES[self.theme];
        fill(c, th.rail);
        c.fill_rect(0.0, 0.0, VIEW_W, RAIL);
        c.fill_rect(0.0, h - RAIL, VIEW_W, RAIL);
        fill(c, th.rail2);
        let off = self.world_x.rem_euclid(32.0);
        let mut x = -off - 32.0;
        while x < VIEW_W + 32.0 {
            c.begin_path();
            c.move_to(x, 0.0);
            c.line_to(x + 16.0, RAIL - 6.0);
            c.line_to(x + 32.0, 0.0);
            c.close_path();
            c.fill();
            c.begin_path();
            c.move_to(x, h);
            c.line_to(x + 16.0, h - RAIL + 6.0);
            c.line_to(x + 32.0, h);
            c.close_path();
            c.fill();
            x += 32.0;
        }
        fill(c, th.trim1);
        c.fill_rect(0.0, RAIL - 4.0, VIEW_W, 2.0);
        c.fill_rect(0.0, h - RAIL + 2.0, VIEW_W, 2.0);
        fill(c, th.trim2);
        c.fill_rect(0.0, RAIL - 2.0, VIEW_W, 2.0);
        c.fill_rect(0.0, h - RAIL, VIEW_W, 2.0);
    }

    fn draw_gates(&self, c: &Ctx, h: f64) {
        let th = &THEMES[self.theme];
        for g in &self.gates {
            let sx = (g.x - self.world_x).round();
            if sx + GATE_W < -20.0 || sx > VIEW_W + 20.0 { continue; }
            let gt = (g.center * h - g.gap * 0.5).round();
            let gb = (g.center * h + g.gap * 0.5).round();
            let top_h = (gt - RAIL).max(0.0);
            let bot_h = (h - RAIL - gb).max(0.0);
            fill(c, th.gate);
            c.fill_rect(sx, RAIL, GATE_W, top_h);
            c.fill_rect(sx, gb, GATE_W, bot_h);
            stroke(c, th.gate_edge);
            c.set_line_width(2.0);
            c.stroke_rect(sx + 1.0, RAIL, GATE_W - 2.0, top_h);
            c.stroke_rect(sx + 1.0, gb, GATE_W - 2.0, bot_h);
            fill(c, if g.mini { th.lip_mini } else if g.gap < 130.0 { WHITE } else { th.lip });
            c.fill_rect(sx - 2.0, gt - 4.0, GATE_W + 4.0, 4.0);
            c.fill_rect(sx - 2.0, gb, GATE_W + 4.0, 4.0);
        }
    }

    fn draw_shards(&self, c: &Ctx, h: f64) {
        let th = &THEMES[self.theme];
        for s in &self.shards {
            if s.taken { continue; }
            let sx = (s.x - self.world_x).round();
            if sx < -30.0 || sx > VIEW_W + 30.0 { continue; }
            let sy = (s.y * h).round();
            let pulse = if (self.t * 4.0 + s.x) as i32 % 2 == 0 { 2.0 } else { 0.0 };
            fill(c, th.shard);
            c.fill_rect(sx - 8.0 - pulse, sy - 8.0 - pulse, 16.0 + pulse * 2.0, 16.0 + pulse * 2.0);
            fill(c, WHITE);
            c.fill_rect(sx - 3.0, sy - 3.0, 6.0, 6.0);
        }
    }

    fn draw_portals(&self, c: &Ctx, h: f64) {
        for p in &self.portals {
            let sx = (p.x - self.world_x).round();
            if sx < -40.0 || sx > VIEW_W + 40.0 { continue; }
            let col = if p.to_mini { THEMES[self.theme].portal_mini } else { THEMES[self.theme].portal_grow };
            let blink = if (self.t * 6.0) as i32 % 2 == 0 { 1.0 } else { 0.55 };
            c.set_global_alpha(0.25);
            fill(c, col);
            c.fill_rect(sx - 2.0, RAIL, 4.0, h - RAIL * 2.0);
            c.set_global_alpha(blink);
            let cy = (h * 0.5).round();
            c.fill_rect(sx - 10.0, cy - 34.0, 4.0, 68.0);
            c.fill_rect(sx + 6.0, cy - 34.0, 4.0, 68.0);
            c.fill_rect(sx - 10.0, cy - 34.0, 20.0, 4.0);
            c.fill_rect(sx - 10.0, cy + 30.0, 20.0, 4.0);
            if p.to_mini {
                c.fill_rect(sx - 4.0, cy - 6.0, 8.0, 12.0);
            } else {
                c.fill_rect(sx - 8.0, cy - 10.0, 16.0, 20.0);
            }
            c.set_global_alpha(1.0);
        }
    }

    fn trail_pass(&self, c: &Ctx, h: f64, w_mult: f64, alpha: f64, core: bool) {
        let pts = &self.trail;
        let n = pts.len();
        if n < 2 { return; }
        c.save();
        c.set_line_cap("butt");
        c.set_line_join("miter");
        c.set_miter_limit(10.0);
        let mut start = 0;
        while start < n - 1 {
            let mini = pts[start].2;
            let mut end = start + 1;
            while end < n - 1 && pts[end].2 == mini { end += 1; }
            c.begin_path();
            for k in start..=end {
                let p = &pts[k];
                if k == start { c.move_to(p.0 - self.world_x, p.1 * h); }
                else { c.line_to(p.0 - self.world_x, p.1 * h); }
            }
            let base = if mini { 7.0 } else { 20.0 };
            c.set_line_width(base * w_mult);
            c.set_global_alpha(alpha);
            stroke(c, if core { WHITE } else { PALETTE[self.wave_col] });
            c.stroke();
            start = end;
        }
        c.restore();
    }

        fn draw_wave(&self, c: &Ctx, h: f64) {
        let px = self.snap(PX);
        let py = self.snap(self.player_y * h);
        let s = self.size_cur * 0.6;
        let ow = (0.22 * s).max(1.2 / self.scale);
        c.save();
        c.translate(px, py);
        c.rotate(self.wave_ang);
        let pop = 1.0 + 0.22 * self.flip_pop;
        c.scale(pop, pop);
        c.set_line_join("miter");
        c.set_miter_limit(6.0);
        c.set_line_width(ow);
        stroke(c, BLACK);
        // secondary chevron, tucked under the dart (no gap)
        fill(c, PALETTE[self.icon_face_col]);
        c.begin_path();
        c.move_to(-0.75 * s, -0.5 * s);
        c.line_to(-0.22 * s, 0.0);
        c.line_to(-0.75 * s, 0.5 * s);
        c.line_to(-1.25 * s, 0.72 * s);
        c.line_to(-0.8 * s, 0.0);
        c.line_to(-1.25 * s, -0.72 * s);
        c.close_path();
        c.fill();
        c.stroke();
        // primary dart, drawn last so it caps the chevron seam
        fill(c, PALETTE[self.icon_col]);
        c.begin_path();
        c.move_to(1.15 * s, 0.0);
        c.line_to(-0.7 * s, 0.8 * s);
        c.line_to(-0.25 * s, 0.0);
        c.line_to(-0.7 * s, -0.8 * s);
        c.close_path();
        c.fill();
        c.stroke();
        c.restore();
    }

    fn draw_particles(&self, c: &Ctx) {
        for p in &self.particles {
            let a = (p.life / p.max).clamp(0.0, 1.0);
            let sx = (p.x - self.world_x).round();
            let sy = p.y.round();
            c.set_global_alpha(a);
            match p.kind {
                0 => {
                    fill(c, p.col);
                    let s = (p.size * a.max(0.3)).round().max(2.0);
                    c.fill_rect(sx - s / 2.0, sy - s / 2.0, s, s);
                }
                2 => {
                    stroke(c, p.col);
                    c.set_line_width(2.0);
                    let r = ((1.0 - a) * 60.0 + 8.0).round();
                    c.stroke_rect(sx - r, sy - r, r * 2.0, r * 2.0);
                }
                _ => {
                    c.save();
                    c.translate(sx, sy);
                    c.rotate((p.rot / 1.5708).round() * 1.5708);
                    fill(c, p.col);
                    c.fill_rect(-p.size * 0.5, -p.size * 0.5, p.size, p.size);
                    c.restore();
                }
            }
        }
        c.set_global_alpha(1.0);
    }

    fn draw_popups(&self, c: &Ctx, h: f64) {
        let u = 1.0 / self.scale;
        c.set_text_align("center");
        c.set_text_baseline("middle");
        for p in &self.popups {
            let k = (p.t / p.dur).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - k) * (1.0 - k);
            c.set_font(if p.size >= 26.0 { &self.font_pop_big } else { &self.font_pop });
            c.set_global_alpha((1.0 - k).powf(1.4));
            let x = self.snap(p.x - self.world_x);
            let y = self.snap(p.yf * h - 46.0 * ease);
            fill(c, BLACK);
            let _ = c.fill_text(&p.text, x + 2.0 * u, y + 2.0 * u);
            fill(c, p.col);
            let _ = c.fill_text(&p.text, x, y);
        }
        c.set_global_alpha(1.0);
    }

    fn draw_hud(&self, c: &Ctx, h: f64) {
        let u = 1.0 / self.scale;
        c.set_font(if self.score_pulse > 0.5 { &self.font_score_pulse } else { &self.font_score });
        c.set_text_align("center");
        c.set_text_baseline("middle");
        let label = self.score.to_string();
        let (x, y) = (self.snap(480.0), self.snap(60.0));
        fill(c, BLACK);
        let _ = c.fill_text(&label, x + 2.0 * u, y + 2.0 * u);
        fill(c, WHITE);
        let _ = c.fill_text(&label, x, y);
        c.set_font(&self.font_small);
        c.set_text_baseline("alphabetic");
        c.set_text_align("right");
        let m = format!("x{:.2}", self.speed_cur / DIFFS[self.diff].base);
        fill(c, BLACK);
        let _ = c.fill_text(&m, self.snap(942.0) + 2.0 * u, self.snap(46.0) + 2.0 * u);
        fill(c, if self.mini { THEMES[self.theme].lip_mini } else { WHITE });
        let _ = c.fill_text(&m, self.snap(942.0), self.snap(46.0));
        if self.mini {
            c.set_text_align("center");
            c.set_text_baseline("middle");
            fill(c, BLACK);
            let _ = c.fill_text("MINI", self.snap(480.0) + 2.0 * u, self.snap(92.0) + 2.0 * u);
            fill(c, THEMES[self.theme].lip_mini);
            let _ = c.fill_text("MINI", self.snap(480.0), self.snap(92.0));
        }
        if self.show_perf {
            c.set_font(&self.font_small);
            c.set_text_align("left");
            c.set_text_baseline("alphabetic");
            let label = format!("MS {:.1} MAX {:.0}", self.perf_ms, self.perf_worst);
            fill(c, BLACK);
            let _ = c.fill_text(&label, self.snap(18.0) + 2.0 * u, self.snap(70.0) + 2.0 * u);
            fill(c, if self.perf_ms > 8.0 { AMBER } else { GREEN });
            let _ = c.fill_text(&label, self.snap(18.0), self.snap(70.0));
        }
        let _ = h;
    }
}

// ---------------------------------------------------------------------------
// Wiring + main loop
// ---------------------------------------------------------------------------
fn wire(game: &Rc<RefCell<Game>>) {
    let win = web_sys::window().unwrap();
    let document = doc();
    let arena = el("arena");

    // Re-anchor UI nodes so nesting mistakes in index.html can't hide them:
    // pencil belongs to the menu panel, customize overlay belongs to the arena.
    if let (Some(btn), Ok(Some(mp))) = (
        doc().get_element_by_id("btn-customize"),
        el("menu").query_selector(".menu-panel"),
    ) {
        let _ = mp.append_child(&btn);
    }
    if let Some(cz) = doc().get_element_by_id("customize") {
        let _ = arena.append_child(&cz);
    }

    {
        let g = game.clone();
        listen!(&arena, "pointerdown", web_sys::Event, move |e: web_sys::Event| {
            let on_btn = e.target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| {
                    el.closest("button").ok().flatten()
                        .or_else(|| el.closest("#gis-row").ok().flatten())
                        .or_else(|| el.closest("input, textarea").ok().flatten())
                        .or_else(|| el.closest("a").ok().flatten())
                })
                .is_some();
            if on_btn { return; }
            let _ = e.prevent_default();
            audio_unlock();
            let mut gm = g.borrow_mut();
            gm.ptr_count += 1;
            gm.sync_input();
            gm.press_action();
        });
    }
    {
        let g = game.clone();
        listen!(&win, "pointerup", web_sys::Event, move |_e: web_sys::Event| {
            let mut gm = g.borrow_mut();
            gm.ptr_count = (gm.ptr_count - 1).max(0);
            gm.sync_input();
        });
    }
    {
        let g = game.clone();
        listen!(&win, "pointercancel", web_sys::Event, move |_e: web_sys::Event| {
            let mut gm = g.borrow_mut();
            gm.ptr_count = (gm.ptr_count - 1).max(0);
        });
    }
    listen!(&arena, "contextmenu", web_sys::Event, |e: web_sys::Event| {
        let _ = e.prevent_default();
    });
    listen!(&arena, "selectstart", web_sys::Event, |e: web_sys::Event| {
        let _ = e.prevent_default();
    });
    listen!(&arena, "gesturestart", web_sys::Event, |e: web_sys::Event| {
        let _ = e.prevent_default();
    });
    {
        let cb: Closure<dyn FnMut(web_sys::Event)> = Closure::new(move |e: web_sys::Event| {
            let on_ui = e.target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.closest("button, a, input, textarea, #gis-row").ok().flatten())
                .is_some();
            if !on_ui { let _ = e.prevent_default(); }
        });
        let _ = arena.add_event_listener_with_callback("touchstart", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    {
        let g = game.clone();
        listen!(&win, "keydown", KeyboardEvent, move |e: KeyboardEvent| {
            g.borrow_mut().on_key_down(e);
        });
    }
    {
        let g = game.clone();
        listen!(&win, "keyup", KeyboardEvent, move |e: KeyboardEvent| {
            g.borrow_mut().on_key_up(e);
        });
    }
    {
        let g = game.clone();
        listen!(&document, "visibilitychange", web_sys::Event, move |_e: web_sys::Event| {
            if doc().hidden() { g.borrow_mut().auto_pause(); } else { g.borrow().kick_pump(); }
        });
    }
    {
        let g = game.clone();
        listen!(&win, "blur", web_sys::Event, move |_e: web_sys::Event| {
            g.borrow_mut().auto_pause();
        });
    }
    {
        let g = game.clone();
        listen!(&win, "resize", web_sys::Event, move |_e: web_sys::Event| {
            g.borrow_mut().resize_check();
        });
    }
    {
        let g = game.clone();
        listen!(&win, "orientationchange", web_sys::Event, move |_e: web_sys::Event| {
            g.borrow_mut().resize_check();
        });
    }

    // hold-to-launch: pressing these buttons also counts as a hold
    for id in ["btn-launch", "btn-retry"] {
        let g = game.clone();
        listen!(&el(id), "pointerdown", web_sys::Event, move |_e: web_sys::Event| {
            audio_unlock();
            let mut gm = g.borrow_mut();
            gm.ptr_count += 1;
            gm.sync_input();
        });
    }
    for (i, id) in ["theme-0", "theme-1", "theme-2"].iter().enumerate() {
        let g = game.clone();
        click(id, move || { g.borrow_mut().set_theme(i); });
    }
        for (i, id) in ["tab-wave", "tab-primary", "tab-secondary"].iter().enumerate() {
        let g = game.clone();
        click(id, move || { g.borrow_mut().set_tab(i); });
    }
    for i in 0..PALETTE.len() {
        let g = game.clone();
        click(&format!("pal-{}", i), move || { g.borrow_mut().set_pal(i); });
    }
    {
        let g = game.clone();
        click("btn-customize", move || { g.borrow_mut().open_customize(); });
    }
    {
        let g = game.clone();
        click("btn-back", move || { g.borrow_mut().close_customize(); });
    }
    {
        let g = game.clone();
        click("btn-leaderboard", move || { g.borrow_mut().open_leaderboard(); });
    }
    {
        let g = game.clone();
        click("btn-settings", move || { g.borrow_mut().open_settings(); });
    }
    {
        let g = game.clone();
        click("set-fps", move || { g.borrow_mut().toggle_perf(); });
    }
    {
        let g = game.clone();
        click("set-vsync", move || { g.borrow_mut().toggle_vsync(); });
    }
    {
        let g = game.clone();
        click("set-cps", move || { g.borrow_mut().toggle_cps(); });
    }
    {
        let g = game.clone();
        click("btn-keybinds", move || { g.borrow_mut().open_keybinds(); });
    }
    {
        let g = game.clone();
        click("btn-set-back", move || { g.borrow_mut().close_settings(); });
    }
    {
        let g = game.clone();
        click("btn-kb-back", move || { g.borrow_mut().close_keybinds(); });
    }
    for (id, t) in [
        ("kb-hold0", Rebind::Hold(0)), ("kb-hold1", Rebind::Hold(1)), ("kb-hold2", Rebind::Hold(2)),
        ("kb-pause", Rebind::Pause), ("kb-restart", Rebind::Restart), ("kb-mute", Rebind::Mute),
        ("kb-fps", Rebind::Fps), ("kb-vsync", Rebind::Vsync), ("kb-cps", Rebind::Cps), ("kb-confirm", Rebind::Confirm),
    ] {
        let g = game.clone();
        click(id, move || { g.borrow_mut().start_rebind(t); });
    }
    {
        let g = game.clone();
        click("btn-lb-back", move || { g.borrow_mut().close_leaderboard(); });
    }
    for (i, id) in ["lb-diff-0", "lb-diff-1", "lb-diff-2", "lb-diff-3"].iter().enumerate() {
        let g = game.clone();
        click(id, move || { g.borrow_mut().set_lb_diff(i); });
    }
    for (i, id) in ["lb-mode-daily", "lb-mode-alltime"].iter().enumerate() {
        let g = game.clone();
        click(id, move || { g.borrow_mut().set_lb_mode(i); });
    }
    {
        let g = game.clone();
        click("btn-shuffle", move || { g.borrow_mut().shuffle_colors(); });
    }
        {
        let g = game.clone();
        click("btn-name-save", move || {
            if let Ok(inp) = el("name-input").dyn_into::<HtmlInputElement>() {
                let v = inp.value();
                g.borrow_mut().set_name(v);
            }
        });
    }
    {
        let g = game.clone();
        let inp = el("name-input");
        let cb: Closure<dyn FnMut(KeyboardEvent)> = Closure::new(move |e: KeyboardEvent| {
            if e.key() == "Enter" {
                let _ = e.prevent_default();
                if let Ok(i) = el("name-input").dyn_into::<HtmlInputElement>() {
                    let v = i.value();
                    g.borrow_mut().set_name(v);
                }
                if let Ok(h) = el("name-input").dyn_into::<HtmlElement>() { let _ = h.blur(); }
            }
        });
        let _ = inp.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    {
        let g = game.clone();
        click("btn-launch", move || { g.borrow_mut().start_run(); });
    }
    {
        let g = game.clone();
        click("btn-retry", move || { g.borrow_mut().start_run(); });
    }
    {
        let g = game.clone();
        click("btn-menu", move || { audio_sfx("click"); g.borrow_mut().goto_menu(); });
    }
    {
        let g = game.clone();
        click("btn-resume", move || { g.borrow_mut().resume(); });
    }
    {
        let g = game.clone();
        click("btn-prestart", move || { g.borrow_mut().start_run(); });
    }
    {
        let g = game.clone();
        click("btn-pmenu", move || { audio_sfx("click"); g.borrow_mut().goto_menu(); });
    }
    {
        let g = game.clone();
        click("btn-mute", move || { g.borrow_mut().toggle_mute(); });
    }
    {
        let g = game.clone();
        click("btn-pause", move || { g.borrow_mut().toggle_pause(); });
    }
    {
        let g = game.clone();
        click("btn-restart", move || { g.borrow_mut().start_run(); });
    }
    for (i, id) in ["diff-chill", "diff-classic", "diff-turbo", "diff-mini"].iter().enumerate() {
        let g = game.clone();
        click(id, move || { g.borrow_mut().set_diff(i); });
    }
}

thread_local! {
    static PUMP: RefCell<Option<web_sys::MessagePort>> = RefCell::new(None);
    static GAME: RefCell<Option<Rc<RefCell<Game>>>> = RefCell::new(None);
}

fn spawn_pump(game: &Rc<RefCell<Game>>) {
    let chan = web_sys::MessageChannel::new().unwrap();
    let port1 = chan.port1();
    let port2 = chan.port2();
    let g = game.clone();
    let poster = port2.clone();
    let cb: Closure<dyn FnMut(web_sys::MessageEvent)> = Closure::new(move |_e: web_sys::MessageEvent| {
        if doc().hidden() { return; }
        if !g.borrow().uncapped { return; }
        let ts = web_sys::window().unwrap().performance().unwrap().now();
        g.borrow_mut().tick(ts);
        let _ = poster.post_message(&JsValue::UNDEFINED);
    });
    let _ = port1.set_onmessage(Some(cb.as_ref().unchecked_ref()));
    cb.forget();
    PUMP.with(|p| *p.borrow_mut() = Some(port2));
}

fn spawn_loop(game: &Rc<RefCell<Game>>) {
    let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let f2 = f.clone();
    let g = game.clone();
    *f.borrow_mut() = Some(Closure::new(move |ts: f64| {
        if !g.borrow().uncapped {
            g.borrow_mut().tick(ts);
        }
        let _ = web_sys::window().unwrap()
            .request_animation_frame(f2.borrow().as_ref().unwrap().as_ref().unchecked_ref());
    }));
    let _ = web_sys::window().unwrap()
        .request_animation_frame(f.borrow().as_ref().unwrap().as_ref().unchecked_ref());
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    let game = Rc::new(RefCell::new(Game::new()));
    GAME.with(|g| *g.borrow_mut() = Some(game.clone()));
    wire(&game);
    game.borrow_mut().resize_check();
    spawn_loop(&game);
    spawn_pump(&game);
}

#[wasm_bindgen]
pub fn fw_google_signin(sub: String, name: String, picture: String) {
    GAME.with(|g| {
        if let Some(game) = g.borrow().clone() {
            game.borrow_mut().sign_in(&sub, &name, &picture);
        }
    });
}

#[wasm_bindgen]
pub fn fw_google_signout() {
    GAME.with(|g| {
        if let Some(game) = g.borrow().clone() {
            game.borrow_mut().sign_out();
        }
    });
}