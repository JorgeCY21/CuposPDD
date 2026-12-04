'use strict';
const $ = id => document.getElementById(id);
const icon = name => `<svg aria-hidden="true"><use href="#i-${name}"/></svg>`;
const escapeHtml = text => String(text).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const code = id => `CP-${String(id).padStart(4, '0')}`;
const initials = name => name.split(/\s+/).slice(0,2).map(s => s[0]).join('').toUpperCase();
let data = {talleres:[], reservas:[], eventos:[]};
let availability = 'todos', cancelling = null, busy = false, toastTimer;
const workshop = id => data.talleres.find(t => t.id === Number(id));
const date = value => new Date(`${value}T12:00:00`).toLocaleDateString('es-PE',{day:'numeric',month:'short'});
const art = [
  '<circle cx="76" cy="60" r="50" stroke="#aabd91"/><path d="M42 104h68m-58-4V82l23-15-15-23 15-17m0 40 26 16v17" stroke="#637f4d" stroke-width="5"/><circle cx="75" cy="67" r="8" fill="#d8e5c6" stroke="#637f4d" stroke-width="3"/><circle cx="60" cy="44" r="6" fill="#d8e5c6" stroke="#637f4d" stroke-width="3"/><path d="m75 27 16-2 8 9m-24-7 4 15 10 3" stroke="#637f4d" stroke-width="3"/><path d="m107 40 5 5m-1-20 6 2m-83 32 5-3"/>',
  '<rect x="31" y="24" width="78" height="68" rx="5" fill="#d0bfde" stroke="#9b82b1" transform="rotate(-12 70 60)"/><rect x="42" y="31" width="78" height="68" rx="5" fill="#f6f0fa" stroke="#9b82b1" transform="rotate(9 80 65)"/><path d="m46 50 72 11M64 39l-2 8m7-7-2 8m7-7-2 8" stroke="#a990bb"/><rect x="58" y="59" width="20" height="22" rx="3" fill="#d5c8e1" transform="rotate(9 70 70)"/><path d="m87 65 20 3m-21 5 17 3m-18 5 11 2" stroke="#ae98bf"/><path d="m110 90 10 21 3-10 10-4-23-7Z" fill="#877097" stroke="#877097"/>',
  '<circle cx="75" cy="57" r="35" fill="#f4d3b5" stroke="#c49160"/><path d="M56 75c-3-6-9-9-9-20a28 28 0 0 1 56 0c0 11-6 14-9 20l-4 13H60l-4-13Z" fill="#fae8cf" stroke="#bd8959" stroke-width="2"/><path d="M61 94h28m-25 7h22m-17 6h12M75 77V57m-11-5 11 6 11-6M75 10V3m35 17 6-6m6 39h8M32 20l-6-6m-7 39h8" stroke="#bd8959" stroke-width="2"/>'
];

function setConnection(ok) {
  $('connection').classList.toggle('offline', !ok);
  $('connection').innerHTML = `<i></i>${ok ? 'Guardado local' : 'Sin conexión'}`;
}
function toast(text, error = false) {
  clearTimeout(toastTimer); $('toast-text').textContent = text;
  $('toast').classList.toggle('error', error); $('toast').hidden = false;
  toastTimer = setTimeout(() => {$('toast').hidden = true;}, 8000);
}
function route() {
  const selected = ['talleres','reservas','actividad'].includes(location.hash.slice(1)) ? location.hash.slice(1) : 'talleres';
  document.querySelectorAll('.view').forEach(v => {v.hidden = v.id !== `view-${selected}`;});
  document.querySelectorAll('.nav-link').forEach(a => {a.classList.toggle('active', a.dataset.view === selected); if (a.dataset.view === selected) a.setAttribute('aria-current','page'); else a.removeAttribute('aria-current');});
  $('breadcrumb').textContent = {talleres:'Talleres',reservas:'Reservas',actividad:'Actividad'}[selected];
}
function table(rows) {
  if (!rows.length) return '<div class="empty-state"><strong>Todavía no hay resultados.</strong>Prueba otra búsqueda o registra una nueva reserva.</div>';
  return `<table><thead><tr><th>Responsable</th><th>Código</th><th>Taller</th><th>Cupos</th><th>Estado</th><th><span class="sr-only">Acción</span></th></tr></thead><tbody>${rows.map(r => `<tr><td><div class="person"><span class="person-avatar">${escapeHtml(initials(r.nombre))}</span>${escapeHtml(r.nombre)}</div></td><td class="code">${code(r.id)}</td><td>${escapeHtml(workshop(r.taller)?.titulo || 'Taller')}</td><td>${r.cantidad} ${r.cantidad === 1 ? 'cupo' : 'cupos'}</td><td><span class="status${r.activa ? '' : ' cancelled'}">${r.activa ? 'Activa' : 'Cancelada'}</span></td><td>${r.activa ? `<button class="row-action" data-cancel="${r.id}" aria-label="Cancelar reserva ${code(r.id)}">Cancelar</button>` : '—'}</td></tr>`).join('')}</tbody></table>`;
}
function renderReservations() {
  const q = $('search').value.trim().toLocaleLowerCase('es');
  const filterT = $('filter-workshop').value, filterS = $('filter-status').value;
  const rows = data.reservas.filter(r => (!q || r.nombre.toLocaleLowerCase('es').includes(q) || code(r.id).toLowerCase().includes(q)) && (filterT === 'todos' || r.taller === Number(filterT)) && (filterS === 'todos' || r.activa === (filterS === 'activa')));
  $('reservations-table').innerHTML = table(rows);
  $('filtered-count').textContent = `${rows.length} de ${data.reservas.length} reservas · La cancelación libera todos los cupos del registro.`;
}
function render() {
  const active = data.reservas.filter(r => r.activa).length;
  $('nav-workshops').textContent = data.talleres.length;
  $('nav-reservations').textContent = active;
  $('metric-workshops').textContent = data.talleres.length;
  $('metric-occupied').textContent = data.talleres.reduce((s,t) => s+t.ocupados,0);
  $('metric-available').textContent = data.talleres.reduce((s,t) => s+t.disponibles,0);
  const shown = data.talleres.filter(t => availability === 'todos' || t.disponibles > 0);
  $('workshop-count').textContent = shown.length;
  $('workshops').innerHTML = shown.length ? shown.map(t => `<article class="workshop${t.disponibles === 0 ? ' full' : ''}"><div class="workshop-art ${t.id === 2 ? 'design' : t.id === 3 ? 'idea' : ''}"><span class="category">${escapeHtml(t.categoria)}</span><svg viewBox="0 0 150 130" aria-hidden="true">${art[(t.id-1)%3]}</svg><span class="art-number">0${t.id}</span></div><div class="workshop-body"><h3>${escapeHtml(t.titulo)}</h3><div class="workshop-meta">${icon('calendar')}${date(t.fecha)} · ${t.hora} h</div><div class="workshop-meta">${icon('pin')}${escapeHtml(t.sala)}</div><div class="progress-row"><span>${t.ocupados} de ${t.capacidad} reservados</span><span class="capacity-status ${t.disponibles === 0 ? 'full' : t.disponibles <= 5 ? 'low' : ''}">${t.disponibles === 0 ? 'Completo' : `${t.disponibles} disponibles`}</span></div><progress max="${t.capacidad}" value="${t.ocupados}" aria-label="${t.ocupados} de ${t.capacidad} cupos ocupados"></progress><button class="card-button" data-reserve="${t.id}" ${t.disponibles === 0 ? 'disabled' : ''}>${t.disponibles === 0 ? 'Sin cupos disponibles' : `Reservar mi lugar ${icon('arrow')}`}</button></div></article>`).join('') : '<div class="empty-state"><strong>Todos los lugares están reservados.</strong>Podrás reservar cuando se libere un cupo.</div>';
  $('recent-table').innerHTML = table(data.reservas.slice(0,4));
  $('reservation-total').textContent = data.reservas.length;
  $('reservation-active').textContent = `${active} activas`;
  $('reservation-cancelled').textContent = `${data.reservas.length-active} canceladas`;
  const old = $('filter-workshop').value;
  $('filter-workshop').innerHTML = '<option value="todos">Todos los talleres</option>' + data.talleres.map(t => `<option value="${t.id}">${escapeHtml(t.titulo)}</option>`).join('');
  $('filter-workshop').value = old || 'todos';
  renderReservations();
  $('activity-list').innerHTML = data.eventos.length ? data.eventos.map(e => `<div class="activity-item"><div class="activity-icon${e.aceptada ? '' : ' rejected'}">${icon(e.aceptada ? 'check' : 'close')}</div><div><div class="activity-description">${escapeHtml(e.descripcion)}</div><div class="activity-time">${new Date(e.fecha*1000).toLocaleString('es-PE',{day:'numeric',month:'short',hour:'2-digit',minute:'2-digit',second:'2-digit'})}</div></div><span class="activity-tag">${e.aceptada ? 'CONFIRMADA' : 'RECHAZADA'}</span></div>`).join('') : '<div class="empty-state"><strong>La historia empieza contigo.</strong>Las nuevas reservas y cancelaciones aparecerán aquí.</div>';
}
async function load(quiet = false) {
  try {const r = await fetch('/api/datos'); if (!r.ok) throw Error('No se pudo consultar el servidor.'); data = await r.json(); render(); setConnection(true); $('load-error').hidden = true;}
  catch (e) {setConnection(false); if (!quiet) $('load-error').hidden = false;}
}
function preview() {
  const t = workshop($('reserve-workshop').value), n = Number($('reserve-quantity').value);
  if (!t) return;
  $('workshop-detail').textContent = `${date(t.fecha)} · ${t.hora} h · ${t.sala}`;
  const valid = Number.isInteger(n) && n >= 1 && n <= 5 && n <= t.disponibles;
  $('booking-preview').classList.toggle('warning', !valid);
  $('booking-preview').textContent = t.disponibles === 0 ? 'Este taller está completo. Selecciona otro.' : valid ? `${t.disponibles} disponibles ahora · Quedarán ${t.disponibles-n} después de reservar.` : `Hay ${t.disponibles} cupos disponibles. Máximo 5 por reserva.`;
  $('confirm-reserve').disabled = busy || t.disponibles === 0;
}
function openReservation(id) {
  $('reserve-form').reset(); $('reserve-error').hidden = true;
  $('reserve-workshop').innerHTML = data.talleres.map(t => `<option value="${t.id}">${escapeHtml(t.titulo)}${t.disponibles === 0 ? ' · Completo' : ''}</option>`).join('');
  $('reserve-workshop').value = id || data.talleres.find(t => t.disponibles>0)?.id || data.talleres[0]?.id;
  preview(); $('reserve-dialog').showModal();
}
function openCancellation(id) {
  const r = data.reservas.find(r => r.id === Number(id)); if (!r || !r.activa) return;
  cancelling = r.id; $('cancel-detail').textContent = `${code(r.id)} · ${r.nombre} · ${r.cantidad} cupo(s) para ${workshop(r.taller).titulo}.`;
  $('cancel-error').hidden = true; $('cancel-dialog').showModal();
}
async function send(path, params) {
  const r = await fetch(`${path}?${new URLSearchParams(params)}`, {method:'POST'});
  const body = await r.json(); if (!r.ok) throw Error(body.error || 'No se pudo completar la operación.');
  data = body.datos; render(); setConnection(true); return body;
}
$('reserve-form').addEventListener('submit', async e => {
  e.preventDefault(); if (busy) return; busy = true; $('confirm-reserve').disabled = true;
  $('confirm-reserve').textContent = 'Guardando…'; $('reserve-error').hidden = true;
  try {const r = await send('/api/reservas',{taller:$('reserve-workshop').value,nombre:$('reserve-name').value,cantidad:$('reserve-quantity').value}); if (r.aceptada) {$('reserve-dialog').close(); toast(r.mensaje);} else {$('reserve-error').textContent = r.mensaje; $('reserve-error').hidden = false;}}
  catch(e) {$('reserve-error').textContent = e.message; $('reserve-error').hidden = false;}
  finally {busy = false; $('confirm-reserve').innerHTML = `Confirmar reserva ${icon('arrow')}`; preview();}
});
$('confirm-cancel').addEventListener('click', async () => {
  if (busy) return; busy = true; $('confirm-cancel').disabled = true;
  try {const r = await send('/api/cancelar',{id:cancelling}); $('cancel-dialog').close(); toast(r.mensaje,!r.aceptada);}
  catch(e) {$('cancel-error').textContent = e.message; $('cancel-error').hidden = false;}
  finally {busy = false; $('confirm-cancel').disabled = false;}
});
document.addEventListener('click', e => {
  const reserve = e.target.closest('[data-reserve]'), cancel = e.target.closest('[data-cancel]'), close = e.target.closest('[data-close]'), filter = e.target.closest('[data-availability]');
  if (reserve) openReservation(Number(reserve.dataset.reserve));
  if (cancel) openCancellation(Number(cancel.dataset.cancel));
  if (close && !busy) $(close.dataset.close).close();
  if (filter) {availability = filter.dataset.availability; document.querySelectorAll('[data-availability]').forEach(b => b.classList.toggle('active',b === filter)); render();}
});
$('new-reservation').addEventListener('click', () => openReservation());
$('quantity-minus').addEventListener('click', () => {$('reserve-quantity').value = Math.max(1,Number($('reserve-quantity').value)-1); preview();});
$('quantity-plus').addEventListener('click', () => {$('reserve-quantity').value = Math.min(5,Number($('reserve-quantity').value)+1); preview();});
$('reserve-workshop').addEventListener('change', preview); $('reserve-quantity').addEventListener('input', preview);
$('search').addEventListener('input', renderReservations); $('filter-workshop').addEventListener('change', renderReservations); $('filter-status').addEventListener('change', renderReservations);
$('retry').addEventListener('click', () => load()); $('toast-close').addEventListener('click', () => {$('toast').hidden = true;});
window.addEventListener('hashchange', route);
window.addEventListener('focus', () => {if (!busy && !$('reserve-dialog').open && !$('cancel-dialog').open) load(true);});
route(); load();
