import { summarize, nearestTier } from './stats.js';

const pad = document.getElementById('pad');
const els = Object.fromEntries(
  ['tier', 'median', 'mean', 'jitter', 'p95', 'count'].map((id) => [id, document.getElementById(id)]),
);
const chart = document.getElementById('chart').getContext('2d');

let stamps = []; // event timestamps (ms), capped to the last 20k samples
const MAX = 20000;

pad.addEventListener('pointermove', (e) => {
  const events = e.getCoalescedEvents ? e.getCoalescedEvents() : [e];
  for (const ev of events) stamps.push(ev.timeStamp);
  if (stamps.length > MAX) stamps = stamps.slice(-MAX);
  render();
});

function intervals() {
  const out = [];
  for (let i = 1; i < stamps.length; i++) out.push(stamps[i] - stamps[i - 1]);
  return out;
}

function render() {
  const iv = intervals();
  const s = summarize(iv);
  if (!s.count) return;
  const tier = nearestTier(s.medianHz);
  els.tier.textContent = tier ? `${tier} Hz` : 'custom';
  els.median.textContent = s.medianHz.toFixed(0);
  els.mean.textContent = s.meanHz.toFixed(0);
  els.jitter.textContent = s.jitterMs.toFixed(3);
  els.p95.textContent = s.p95IntervalMs.toFixed(2);
  els.count.textContent = s.count;
  draw(iv.slice(-360));
}

function draw(iv) {
  const { width: w, height: h } = chart.canvas;
  chart.clearRect(0, 0, w, h);
  if (iv.length < 2) return;
  const max = Math.max(...iv, 4);
  chart.beginPath();
  iv.forEach((v, i) => {
    const x = (i / (iv.length - 1)) * w;
    const y = h - (v / max) * (h - 8) - 4;
    i ? chart.lineTo(x, y) : chart.moveTo(x, y);
  });
  chart.strokeStyle = '#4da3ff';
  chart.lineWidth = 1.5;
  chart.stroke();
}

document.getElementById('reset').onclick = () => {
  stamps = [];
  render();
  els.count.textContent = '0';
};

document.getElementById('export').onclick = () => {
  const rows = ['index,interval_ms', ...intervals().map((v, i) => `${i},${v.toFixed(3)}`)];
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([rows.join('\n')], { type: 'text/csv' }));
  a.download = 'pollscope.csv';
  a.click();
  URL.revokeObjectURL(a.href);
};
