// Builds the app's web files into app/dist from the web app (../index.html), so the installed app works offline:
// the Google Fonts link is swapped for the same fonts bundled from @fontsource.
import {readFileSync, writeFileSync, mkdirSync, copyFileSync, rmSync, existsSync} from 'node:fs';
import {dirname, join} from 'node:path';
import {fileURLToPath} from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const app = join(here, '..'), web = join(app, '..'), dist = join(app, 'dist');

rmSync(dist, {recursive: true, force: true});
mkdirSync(join(dist, 'fonts'), {recursive: true});

// the faces and weights the page uses
const FACES = [
  ['Bricolage Grotesque', 'bricolage-grotesque', [500, 800]],
  ['IBM Plex Mono', 'ibm-plex-mono', [400, 500]],
  ['Instrument Sans', 'instrument-sans', [400, 500, 600]],
  // the Loud look: stand-ins for Impact and Arial Black where those aren't on the device (Android)
  ['Anton', 'anton', [400]],
  ['Archivo Black', 'archivo-black', [400]],
];
let css = '';
for (const [family, pkg, weights] of FACES) {
  for (const w of weights) {
    for (const subset of ['latin', 'latin-ext']) {
      const file = `${pkg}-${subset}-${w}-normal.woff2`;
      const src = join(app, 'node_modules', '@fontsource', pkg, 'files', file);
      if (!existsSync(src)) { if (subset === 'latin') throw new Error(`Missing font file ${src}: run npm install`); continue; }
      copyFileSync(src, join(dist, 'fonts', file));
      css += `@font-face{font-family:'${family}';font-style:normal;font-weight:${w};font-display:swap;src:url(${file}) format('woff2')}\n`;
    }
  }
}
writeFileSync(join(dist, 'fonts', 'fonts.css'), css);

let html = readFileSync(join(web, 'index.html'), 'utf8');
const before = html;
html = html.replace(/<link rel="preconnect"[^>]*>\s*/g, '')
           .replace(/<link rel="stylesheet" href="https:\/\/fonts\.googleapis\.com[^>]*>/, '<link rel="stylesheet" href="fonts/fonts.css">');
if (html === before || html.includes('fonts.googleapis.com')) throw new Error('Could not swap the Google Fonts link in index.html');
// tell the page it's running as the installed app
html = html.replace('<head>', '<head>\n<meta name="riff-trader-shell" content="app">');
writeFileSync(join(dist, 'index.html'), html);
console.log(`Built ${dist}: index.html and ${css.split('\n').length - 1} font faces`);
