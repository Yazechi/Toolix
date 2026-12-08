import fs from 'node:fs';
import path from 'node:path';

const root = process.cwd();
const dist = path.join(root, 'dist');
fs.mkdirSync(dist, { recursive: true });

let html = fs.readFileSync(path.join(root, 'index.html'), 'utf8');

// Extract the main inline <script> into an external dist/app.js so Tauri's
// HTML parser (html5ever) never rewrites or corrupts embedded JS/HTML strings.
const marker = '\n<script>\nconst $ = id => document.getElementById(id);';
const altMarker = '\r\n<script>\r\nconst $ = id => document.getElementById(id);';
let startIdx = html.indexOf(marker);
let isCRLF = false;
if (startIdx === -1) {
  startIdx = html.indexOf(altMarker);
  isCRLF = true;
}

if (startIdx !== -1) {
  const openTagEnd = html.indexOf('<script>', startIdx) + '<script>'.length;
  const closeTagIdx = html.lastIndexOf('</script>');
  if (closeTagIdx > openTagEnd) {
    const jsContent = html.slice(openTagEnd, closeTagIdx).trim();
    fs.writeFileSync(path.join(dist, 'app.js'), jsContent + '\n', 'utf8');
    html =
      html.slice(0, startIdx) +
      (isCRLF ? '\r\n' : '\n') +
      '<script src="app.js" defer></script>' +
      html.slice(closeTagIdx + '</script>'.length);
    console.log(`Extracted dist/app.js (${jsContent.length} bytes)`);
  }
} else {
  console.warn('Warning: main <script> marker not found; bundling index.html as-is.');
}

fs.writeFileSync(path.join(dist, 'index.html'), html, 'utf8');

for (const file of ['manifest.json']) {
  const src = path.join(root, file);
  if (fs.existsSync(src)) {
    fs.copyFileSync(src, path.join(dist, file));
  }
}

console.log('Prepared dist/ for Tauri v2 desktop bundle.');
