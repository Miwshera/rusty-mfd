// The demo in its device frame. It loads only when somebody starts it.

// The pages in other languages are one folder down.
const ROOT = new URL('.', document.currentScript.src).href;
const DEVICES = {
  phone: { w: 390, h: 844, image: 'images/phone.webp', turned: 'phone-side' },
  'phone-side': { w: 844, h: 390, image: 'images/phone-landscape.webp', turned: 'phone' },
  tablet: { w: 1180, h: 820, image: 'images/tablet.webp', turned: 'tablet-upright' },
  'tablet-upright': { w: 820, h: 1180, image: 'images/tablet-upright.webp', turned: 'tablet' },
  monitor: { w: 1920, h: 1080, image: 'images/monitor.webp' },
  bar: { w: 2560, h: 720, image: 'images/touch-bar.webp' },
  strip: { w: 1920, h: 480, image: 'images/strip.webp' },
};

const $ = (id) => document.getElementById(id);
const frame = $('device');
const picks = document.querySelectorAll('[data-device]');
const jumps = document.querySelectorAll('[data-at]');
let device = 'phone';
let shown = device;
let at = 'flight';
let running = false;

function draw() {
  const d = DEVICES[device];
  frame.style.setProperty('--w', d.w);
  frame.style.setProperty('--h', d.h);
  frame.classList.toggle('flat', !d.turned);
  // Upright devices stand beside the text, wide ones get the full width above it.
  $('stage').classList.toggle('upright', d.h > d.w);
  for (const b of picks) b.setAttribute('aria-pressed', String(b.dataset.device === device || b.dataset.device === d.turned));
  $('turn').disabled = !d.turned;
  frame.querySelector('iframe')?.remove();
  // The page itself brings the first picture, in the size that suits the screen.
  if (device !== shown) {
    $('poster').removeAttribute('srcset');
    $('poster').src = ROOT + d.image;
    shown = device;
  }
  $('start').hidden = running;
  if (!running) return;
  const page = document.createElement('iframe');
  page.src = `${ROOT}demo/index.html?lang=${document.documentElement.lang}&device=${device}&at=${at}`;
  page.title = 'RustyMFD demo';
  page.allow = 'fullscreen';
  frame.append(page);
}

for (const b of picks)
  b.onclick = () => {
    device = b.dataset.device;
    draw();
  };
$('turn').onclick = () => {
  device = DEVICES[device].turned;
  draw();
};
function mark(situation) {
  at = situation;
  for (const b of jumps) b.setAttribute('aria-pressed', String(b.dataset.at === at));
}
// The demo plays on by itself and tells where it is.
addEventListener('message', (e) => {
  const page = frame.querySelector('iframe');
  if (e.origin === location.origin && page && e.source === page.contentWindow && e.data?.situation) mark(e.data.situation);
});
for (const b of jumps)
  b.onclick = () => {
    mark(b.dataset.at);
    if (running) frame.querySelector('iframe').contentWindow.postMessage({ at }, location.origin);
    else start();
  };
function start() {
  // On a phone or tablet the device itself is the better frame.
  if (matchMedia('(pointer: coarse)').matches) {
    location.href = `try.html?at=${at}`;
    return;
  }
  running = true;
  draw();
}
$('start').onclick = start;
mark(at);
draw();
