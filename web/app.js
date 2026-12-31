const $ = id => document.getElementById(id);
const TEMPLATE = 'print("Hello FlexFoz")\n';
let errLine = 0;
let lastError = '';
let ff, files = {}, current = 'main.flx';

async function load() {
  $('run').disabled = true;
  const bytes = await (await fetch('flexfoz.wasm')).arrayBuffer();
  ff = (await WebAssembly.instantiate(bytes)).instance.exports;
  try {
    const v = new TextDecoder().decode(new Uint8Array(ff.memory.buffer, ff.ff_version(), ff.ff_version_len()));
    $('ver').textContent = 'engine ' + v;
  } catch { $('ver').textContent = 'engine (old)'; }
  $('run').disabled = false;
}

try { files = JSON.parse(localStorage.getItem('flx.project')) || {}; } catch {}
if (!Object.keys(files).length) files[current] = TEMPLATE;
if (!(current in files)) current = Object.keys(files)[0];
const store = () => {
  try { localStorage.setItem('flx.project', JSON.stringify(files)); }
  catch { $('out').textContent = 'Simpanan penuh. Eksport fail anda.'; }
};

const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
const RULE = /(#.*)|("(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*')|\b(if|else|while|fn|return|number|text|bool|true|false|print|page|style|for|in|and|or|not|list|push|import|const|break|continue|write)\b|\b(\d+(?:\.\d+)?)\b/g;
function paint() {
  const src = $('code').value;
  let html = '', last = 0;
  for (const m of src.matchAll(RULE)) {
    const cls = m[1] ? 'c' : m[2] ? 's' : m[3] ? 'k' : 'n';
    html += esc(src.slice(last, m.index)) + `<span class="${cls}">${esc(m[0])}</span>`;
    last = m.index + m[0].length;
  }
  $('hl').innerHTML = html + esc(src.slice(last)) + '\n\n';
  $('gutter').innerHTML = src.split('\n').map((_, i) => i + 1 === errLine ? '<b class="e">' + (i + 1) + '</b>' : i + 1).join('\n') + '\n\n';
  sync();
}
function sync() {
  $('hl').scrollTop = $('gutter').scrollTop = $('code').scrollTop;
  $('hl').scrollLeft = $('code').scrollLeft;
}
function show(name) {
  current = name;
  $('files').replaceChildren(...Object.keys(files).sort().map(n => new Option(n, n, false, n === current)));
  $('code').value = files[current];
  paint();
}
function changed() { files[current] = $('code').value; errLine = 0; store(); paint(); }
function hints() {
  const c = $('code'), m = /[A-Za-z_]{2,}$/.exec(c.value.slice(0, c.selectionStart)), box = $('hints');
  box.replaceChildren();
  const found = m ? VOCAB.filter(w => w.startsWith(m[0]) && w !== m[0]).slice(0, 6) : [];
  box.hidden = !found.length;
  for (const w of found) {
    const b = document.createElement('button');
    b.textContent = w;
    b.onmousedown = e => e.preventDefault();
    b.onclick = () => { c.setRangeText(w.slice(m[0].length), c.selectionStart, c.selectionStart, 'end'); changed(); hints(); };
    box.append(b);
  }
}
function insert(text) {
  const c = $('code');
  c.setRangeText(text, c.selectionStart, c.selectionEnd, 'end');
  c.focus(); changed();
}
function view(web) { $('web').hidden = !web; $('out').hidden = web; }
function goto(line) {
  const lines = $('code').value.split('\n');
  const start = lines.slice(0, line - 1).join('\n').length + (line > 1 ? 1 : 0);
  $('code').focus();
  $('code').setSelectionRange(start, start + (lines[line - 1] || '').length);
}

$('code').oninput = () => { changed(); hints(); };
$('code').onclick = hints;
$('code').onscroll = sync;
$('code').onkeydown = e => { if (e.key === 'Tab') { e.preventDefault(); insert('    '); } };
$('files').onchange = () => show($('files').value);
for (const k of ['{', '}', '(', ')', ';', '"', '=', '+', '<', '>', ':', '_']) {
  const b = document.createElement('button');
  b.textContent = k; b.onclick = () => insert(k); $('keys').append(b);
}
$('new').onclick = () => {
  const name = (prompt('Nama fail') || '').trim().replace(/\.flx$/, '') + '.flx';
  if (!/^[\w-]{1,40}\.flx$/.test(name) || name in files) return;
  files[name] = TEMPLATE; store(); show(name);
};
$('del').onclick = () => {
  if (!confirm('Padam ' + current + '?')) return;
  delete files[current];
  if (!Object.keys(files).length) files['main.flx'] = TEMPLATE;
  store(); show(Object.keys(files)[0]);
};
$('open').onchange = async e => {
  const f = e.target.files[0];
  if (!f) return;
  if (f.size > 1e6 || !f.name.endsWith('.flx')) { $('out').textContent = 'Hanya fail .flx bawah 1 MB.'; return; }
  files[f.name] = await f.text(); store(); show(f.name); e.target.value = '';
};
$('save').onclick = () => {
  if (window.Android) return window.Android.save(current, files[current]);
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([files[current]], { type: 'text/plain' }));
  a.download = current; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000);
};
class ProjectError extends Error {}
function bundle() {
  const segs = [], seen = new Set();
  let out = '';
  const visit = (name, entry, depth) => {
    if (depth > 10) throw new ProjectError('imports are nested too deeply');
    if (seen.has(name)) return;
    seen.add(name);
    const lines = files[name].split('\n');
    let body = '';
    lines.forEach((line, k) => {
      const at = name + ': line ' + (k + 1), m = /^import\s+"([^"]*)"\s*$/.exec(line);
      if (line.startsWith('import ') && !m) throw new ProjectError(at + ': expected import "file.flx"');
      if (m) {
        if (!Object.prototype.hasOwnProperty.call(files, m[1])) throw new ProjectError(at + ': no such file ' + m[1]);
        visit(m[1], false, depth + 1);
        body += '\n';
        return;
      }
      if (!entry && line && !/^[ #]/.test(line) && !line.startsWith('fn ') && line.trimEnd() !== 'style') {
        throw new ProjectError(at + ': imported files may only define functions and styles');
      }
      body += line + '\n';
    });
    segs.push({ name, start: out.split('\n').length - 1, len: lines.length });
    out += body;
  };
  visit(current, true, 0);
  return { src: out, segs };
}
$('run').onclick = () => {
  let text, segs = [];
  try {
    const b = bundle();
    segs = b.segs;
    const src = new TextEncoder().encode(b.src);
    if (src.length > 1e6) throw new ProjectError('project exceeds 1 MB');
    const ptr = ff.ff_input(src.length);
    new Uint8Array(ff.memory.buffer, ptr, src.length).set(src);
    const out = ff.ff_run();
    text = new TextDecoder().decode(new Uint8Array(ff.memory.buffer, out, ff.ff_len()));
  } catch (e) {
    if (e instanceof ProjectError) text = 'Error, ' + e.message;
    else { text = 'Engine error: ' + e; load(); }
  }
  let jump = null;
  text = text.replace(/^Error, line (\d+): /m, (all, n) => {
    const s = segs.find(x => Number(n) > x.start && Number(n) <= x.start + x.len);
    if (!s) return all;
    if (s.name === current) jump = Number(n) - s.start;
    return 'Error, ' + s.name + ': line ' + (Number(n) - s.start) + ': ';
  });
  if (/^Error/.test(text)) lastError = text;
  $('out').textContent = text;
  const html = /^\s*<(!doctype|html|body|div|h1|table|ul)/i.test(text);
  $('web').srcdoc = html ? text : '<pre style="font:14px monospace;white-space:pre-wrap;margin:8px">' + esc(text) + '</pre>';
  if (/^Error/.test(text)) view(false);
  errLine = jump || 0;
  paint();
  if (jump) goto(jump);
};
$('wrap').onclick = () => {
  const on = !$('edit').classList.contains('wrap');
  $('edit').classList.toggle('wrap', on);
  $('code').wrap = on ? 'soft' : 'off';
  $('gutter').hidden = on;
};
const SNIPPETS = { fn: 'fn name(a: number): number\n    return a\n', if: 'if condition\n    \n', for: 'for i in 1..5\n    \n', page: 'page "Title"\n    h1 "Hello"\n', style: 'style\n    card: padding 16, round 12\n' };
for (const [k, v] of Object.entries(SNIPPETS)) {
  const b = document.createElement('button');
  b.textContent = k; b.onclick = () => insert(v); $('keys').append(b);
}
$('tabOut').onclick = () => view(false);
$('tabWeb').onclick = () => view(true);

show(current);
load().catch(e => { $('out').textContent = 'Gagal memuatkan enjin: ' + e; });
if (!window.Android && 'serviceWorker' in navigator) navigator.serviceWorker.register('sw.js');

function copy(text) {
  const t = document.createElement('textarea');
  t.value = text; t.style.position = 'fixed'; t.style.opacity = '0';
  document.body.append(t); t.select();
  let ok = false;
  try { ok = document.execCommand('copy'); } catch {}
  t.remove();
  if (!ok && navigator.clipboard) navigator.clipboard.writeText(text).then(() => {}, () => {});
  view(false);
  $('out').textContent = ok ? 'Copied. Paste it into your AI chat.' : 'Could not copy automatically.';
}
$('aiCopy').onclick = () => copy(AI_PROMPT);
$('aiFix').onclick = () => copy('Fix this FlexFoz program. Follow the FlexFoz guide. Return the whole corrected file in one code block.\n\nError:\n' + (lastError || '(none)') + '\n\nCode:\n```\n' + $('code').value + '\n```');
