// Writes the pages of the website in every language: English at the top, the others in a folder
// each (de/, es/, …). The English pages are the source; translations.json has the other texts.
// Links inside a text are a bare <a> there and keep their target from the English page.
// A text without a translation, or a translation without its text, stops the build.
//   node site/translate.mjs target/site
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const HOME = 'https://miwshera.github.io/rusty-mfd/';
const LANGUAGES = { en: 'English', de: 'Deutsch', es: 'Español', fr: 'Français', pl: 'Polski' };

const out = process.argv[2];
const read = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const texts = new Map(JSON.parse(read('translations.json')).map((t) => [t.en, t]));
const used = new Set();
const problems = new Set();

function translate(english, lang) {
  const tags = english.match(/<a [^>]*>/g) ?? [];
  const key = english.replace(/<a [^>]*>/g, '<a>').replace(/\s+/g, ' ').trim();
  used.add(key);
  if (lang === 'en') return english;
  const text = texts.get(key)?.[lang];
  if (!text) {
    problems.add(`${lang}: no translation of "${key}"`);
    return english;
  }
  if (text.split('<a>').length - 1 !== tags.length) problems.add(`${lang}: other number of links in "${key}"`);
  // French puts a space before : ; ? ! and inside « », and the line must not break there.
  const kept = lang === 'fr' ? text.replace(/ (?=[:;?!»])/g, '\u00a0').replace(/« /g, '«\u00a0') : text;
  return kept.replace(/<a>/g, () => tags.shift());
}

// Browsers keep files for a while. A new address for every change, so a new page never meets an old
// script.
const versioned = (name) => `${name}?v=${createHash('sha256').update(read(name)).digest('hex').slice(0, 8)}`;

const urlOf = (lang) => (lang === 'en' ? HOME : `${HOME}${lang}/`);

function alternates() {
  const link = (hreflang, lang) => `<link rel="alternate" hreflang="${hreflang}" href="${urlOf(lang)}" />`;
  return [...Object.keys(LANGUAGES).map((l) => link(l, l)), link('x-default', 'en')].join('\n');
}

// The browser would find the typefaces only once it lays out the text.
function fonts(lang) {
  const sets = lang === 'pl' ? ['latin', 'latin-ext'] : ['latin'];
  const files = sets.flatMap((s) => [`barlow-${s}-400`, `barlow-${s}-600`, `barlow-condensed-${s}-700`]);
  return files.map((f) => `<link rel="preload" href="fonts/${f}-normal.woff2" as="font" type="font/woff2" crossorigin />`).join('\n');
}

function menu(lang) {
  const up = lang === 'en' ? './' : '../';
  const items = Object.entries(LANGUAGES).map(([id, name]) => {
    const current = id === lang ? ' aria-current="page"' : '';
    return `<a href="${up}${id === 'en' ? '' : `${id}/`}" lang="${id}" hreflang="${id}"${current}>${name}</a>`;
  });
  return `<details class="languages"><summary>${LANGUAGES[lang]}</summary><div>${items.join('')}</div></details>`;
}

function page(name, lang) {
  let html = read(name)
    .replace(/(<(title|h1|h2|h3|p|figcaption|button|option|span)\b[^>]*>)([\s\S]*?)(<\/\2>)/g, (_, open, tag, text, close) => open + translate(text, lang) + close)
    // Links that stand alone: the menu, the buttons and the way back.
    .replace(/^( *<a [^>]*>)([^<]*)(<\/a>)$/gm, (_, open, text, close) => open + translate(text, lang) + close)
    .replace(/(<meta (?:name="description"|property="og:(?:title|description|image:alt)") content=")([^"]*)"/g, (_, open, text) => `${open}${translate(text, lang)}"`)
    .replace(/( (?:alt|aria-label|title)=")([^"]+)"/g, (_, open, text) => `${open}${translate(text, lang)}"`)
    .replace('<html lang="en">', `<html lang="${lang}">`)
    .replace(/(rel="canonical" href|property="og:url" content)="[^"]*"/g, `$1="${urlOf(lang)}"`)
    .replace('<!-- alternates -->', alternates)
    .replace('<!-- fonts -->', () => fonts(lang))
    .replace('<!-- languages -->', () => menu(lang));
  html = html.replace('src="demo.js"', `src="${versioned('demo.js')}"`);
  // The other languages are one folder down and share pictures, scripts and the demo.
  if (lang !== 'en') html = html.replace(/((?:href|src|srcset)="|, )(?=(?:demo|fonts|images|licenses)\/|demo\.js)/g, '$1../');
  // The style sheet goes into the page: one request less before anything shows.
  const style = read('style.css').replace(/url\(fonts\//g, lang === 'en' ? '$&' : 'url(../fonts/');
  html = html.replace('<link rel="stylesheet" href="style.css" />', () => `<style>\n${style}</style>`);
  return html;
}

for (const lang of Object.keys(LANGUAGES)) {
  const folder = lang === 'en' ? out : join(out, lang);
  mkdirSync(folder, { recursive: true });
  for (const name of ['index.html', 'try.html']) writeFileSync(join(folder, name), page(name, lang));
}
for (const key of texts.keys()) if (!used.has(key)) problems.add(`not on the pages: "${key}"`);
if (problems.size) {
  console.error([...problems].join('\n'));
  process.exit(1);
}
