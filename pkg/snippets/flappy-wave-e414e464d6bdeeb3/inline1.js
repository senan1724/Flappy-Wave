
const LB_URL = "https://flappy-wave-lb.senan-novruzov.workers.dev";
export function lb_submit(diff, score){
  try {
    const s = JSON.parse(localStorage.getItem('fw_session') || 'null');
    if (!s || !s.token) return;
    fetch(LB_URL + '/submit', { method:'POST', headers:{'Content-Type':'application/json'},
      body: JSON.stringify({ token: s.token, diff: String(diff), score }) }).catch(()=>{});
  } catch(e){}
}
export function lb_render(diff, mode){
  const list = document.getElementById('lb-list');
  if (!list) return;
  list.innerHTML = '<div class="lb-empty">LOADING…</div>';
  let me = '';
  try { me = (JSON.parse(localStorage.getItem('fw_session')||'null')||{}).name || ''; } catch(e){}
  fetch(LB_URL + '/top?diff=' + diff + '&mode=' + mode)
    .then(r => r.json())
    .then(rows => {
      if (!rows.length) { list.innerHTML = '<div class="lb-empty">NO SCORES YET</div>'; return; }
      list.innerHTML = '';
      rows.forEach((r, i) => {
        const row = document.createElement('div');
        row.className = 'lb-row' + (r.name === me ? ' you' : '');
        const rank = document.createElement('span'); rank.className='lb-rank'; rank.textContent = '#' + (i+1);
        const nm = document.createElement('span'); nm.className='lb-name'; nm.textContent = r.name;
        const sc = document.createElement('span'); sc.className='lb-score'; sc.textContent = r.total;
        row.append(rank, nm, sc); list.append(row);
      });
    })
    .catch(() => { list.innerHTML = '<div class="lb-empty">OFFLINE</div>'; });
}
