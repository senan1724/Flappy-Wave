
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
