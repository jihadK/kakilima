// Membuat doc/bpmn/bpmn-viewer.html dari semua file .md di folder ini.
// Jalankan ulang setiap kali diagram diubah:  node doc/bpmn/build-viewer.mjs
import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

const dir = path.dirname(fileURLToPath(import.meta.url));
const order = (f) => (f === 'README.md' ? '0' : f === 'STATUS_FLOW.md' ? '1' : f.startsWith('SP-') ? '3' + f : '2' + f);
const files = fs.readdirSync(dir).filter((f) => f.endsWith('.md')).sort((a, b) => order(a).localeCompare(order(b)));

const docs = files.map((f) => {
  const md = fs.readFileSync(path.join(dir, f), 'utf8');
  const title = (md.match(/^#\s+(.+)$/m) || [, f])[1].replace(/^KAKI LIMA — /, '');
  return { id: f.replace(/\.md$/, ''), file: f, title, md };
});

const html = `<!doctype html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>KAKI LIMA BPMN</title>
<style>
:root{--bg:#f7f7f5;--panel:#fff;--text:#1d1d1b;--muted:#6b6b66;--line:#e2e2dc;--accent:#c2410c;}
@media (prefers-color-scheme: dark){:root{--bg:#161615;--panel:#1f1f1d;--text:#ececea;--muted:#a3a39d;--line:#34342f;--accent:#fb923c;}}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--text);font:15px/1.55 system-ui,-apple-system,"Segoe UI",sans-serif;display:flex;min-height:100vh}
nav{width:260px;flex:none;border-right:1px solid var(--line);padding:20px 12px;position:sticky;top:0;height:100vh;overflow:auto;background:var(--panel)}
nav h1{font-size:16px;margin:0 8px 14px}
nav a{display:block;padding:7px 8px;border-radius:6px;color:var(--text);text-decoration:none;font-size:14px}
nav a:hover,nav a.on{background:var(--bg);color:var(--accent)}
main{flex:1;min-width:0;padding:28px 32px 80px}
section{display:none;max-width:1400px}
section.on{display:block}
h1,h2,h3{line-height:1.25}
table{border-collapse:collapse;margin:12px 0;font-size:14px;display:block;overflow-x:auto}
th,td{border:1px solid var(--line);padding:6px 10px;text-align:left;vertical-align:top}
th{background:var(--panel)}
code{background:var(--panel);border:1px solid var(--line);border-radius:4px;padding:0 4px;font-size:13px}
a{color:var(--accent)}
.diagram{background:#fff;border:1px solid var(--line);border-radius:10px;padding:16px;overflow:auto;margin:16px 0}
.diagram svg{max-width:none!important;height:auto}
.zoom{display:flex;gap:6px;margin:8px 0 -8px}
.zoom button{border:1px solid var(--line);background:var(--panel);color:var(--text);border-radius:6px;padding:4px 10px;cursor:pointer}
@media (max-width:760px){body{display:block}nav{position:static;width:auto;height:auto;border-right:0;border-bottom:1px solid var(--line)}main{padding:16px}}
</style>
</head>
<body>
<nav><h1>KAKI LIMA · BPMN</h1>${docs.map((d) => `<a href="#${d.id}" data-id="${d.id}">${d.title.replace(/</g, '&lt;')}</a>`).join('')}</nav>
<main>${docs.map((d) => `<section id="s-${d.id}"></section>`).join('')}</main>
<script src="https://cdn.jsdelivr.net/npm/marked@12.0.2/marked.min.js"></script>
<script src="https://cdn.jsdelivr.net/npm/mermaid@11.4.1/dist/mermaid.min.js"></script>
<script>
const DOCS = ${JSON.stringify(docs).replace(/</g, '\\u003c')};
mermaid.initialize({ startOnLoad:false, theme:'default', flowchart:{ useMaxWidth:false, htmlLabels:true }, securityLevel:'loose' });
const done = new Set();
async function show(id){
  const d = DOCS.find(x=>x.id===id) || DOCS[0];
  document.querySelectorAll('section').forEach(s=>s.classList.remove('on'));
  document.querySelectorAll('nav a').forEach(a=>a.classList.toggle('on', a.dataset.id===d.id));
  const sec = document.getElementById('s-'+d.id); sec.classList.add('on');
  if(done.has(d.id)) return; done.add(d.id);
  // tautan antar file .md diarahkan ke bagian di halaman ini
  sec.innerHTML = marked.parse(d.md.replace(/\\]\\(([^)#]+)\\.md(#[^)]*)?\\)/g, '](#$1)'));
  const blocks = sec.querySelectorAll('code.language-mermaid');
  for (const [i, code] of [...blocks].entries()){
    const wrap = document.createElement('div');
    const bar = document.createElement('div'); bar.className='zoom';
    bar.innerHTML = '<button data-z="0.8">−</button><button data-z="1">100%</button><button data-z="1.25">+</button>';
    const box = document.createElement('div'); box.className='diagram';
    wrap.append(bar, box); code.parentElement.replaceWith(wrap);
    try { const { svg } = await mermaid.render('m-'+d.id.replace(/\\W/g,'')+'-'+i, code.textContent); box.innerHTML = svg; }
    catch(e){ box.innerHTML = '<pre style="color:#b91c1c">Diagram error: '+String(e.message||e)+'</pre>'; }
    let z = 1; const svgEl = () => box.querySelector('svg');
    const base = svgEl() ? svgEl().getBoundingClientRect().width : 0;
    bar.addEventListener('click', ev => { const b = ev.target.dataset.z; if(!b||!svgEl()) return;
      z = b==='1' ? 1 : z*parseFloat(b); svgEl().style.width = (base*z)+'px'; });
  }
}
window.addEventListener('hashchange', ()=>show(location.hash.slice(1)));
show(location.hash.slice(1) || DOCS[0].id);
</script>
</body>
</html>
`;

fs.writeFileSync(path.join(dir, 'bpmn-viewer.html'), html, 'utf8');
console.log('Ditulis: ' + path.join(dir, 'bpmn-viewer.html') + ' (' + docs.length + ' dokumen)');
