// node gen.js <landscape|portrait> > out.json  -- real JS mesh code -> per-frame GPU uniforms
const kind = process.argv[2] || 'landscape';
const h = require('./mesh_golden_harness.js'); const { ctx, calls, api } = h;
const css = 'brightness(1.1) saturate(130%) blur-scale(1.5) pinch-strength(0.6) hue-rotate(20deg) mesh-warp-timescale(1.4) black-scrim(0.4) white-scrim(0.08) contrast(1.05) opacity(0.95)';
const parsed = api.parse(css);
ctx._postParams = Object.assign({}, parsed);
const dims = kind === 'landscape'
  ? { c: { width: 413, height: 236 }, b: { width: 103, height: 59 } }
  : { c: { width: 236, height: 413 }, b: { width: 59, height: 103 } };
ctx.canvasDimensions = dims.c; ctx.blurDimensions = dims.b;
let seed = 12345; const rnd = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const N = 700, frames = [];
const get = (name) => { const c = calls.filter(x => x[0] === name); return c; };
for (let i = 0; i < N; i++) {
  const r = rnd();
  const dt = i === 0 ? 1 / 30 : (r < 0.05 ? 0.2 : r < 0.1 ? 0.0 : r < 0.3 ? 0.016 : 1 / 30 + (rnd() - 0.5) * 0.01);
  const lightweight = (i >= 300 && i < 360);
  let energy = [0, 1, 2, 3].map(() => (rnd() < 0.12 ? rnd() : rnd() * 0.15));
  if (i % 97 === 5) energy = [1, 1, 1, 1];
  if (i % 131 === 7) energy[2] = null; // NaN in JS
  const jsEnergy = energy.map(v => v === null ? NaN : v);
  const newArtwork = (i === 0 || i === 150 || i === 151 || i === 480);
  if (newArtwork) ctx.artworkTransitionProgress = 0.0;
  const elapsedSec = Math.min(dt, 0.1);
  if (ctx.artworkTransitionProgress < 1.0) ctx.artworkTransitionProgress = Math.min(1.0, ctx.artworkTransitionProgress + elapsedSec / 1.0);
  ctx.LYPLUS_audioState.energy = jsEnergy;
  calls.length = 0;
  ctx.__api.pipeline.renderFrame(0, lightweight, dt === 0 ? 0 : elapsedSec);
  const u = {};
  for (const [fn, a] of calls) {
    if (fn === 'uniformMatrix4fv') u[a[0]] = a[2];
    else if (/^uniform\d[fi]$/.test(fn) && typeof a[0] === 'string') u[a[0]] = a.slice(1).length === 1 ? a[1] : a.slice(1);
  }
  frames.push({ dt, lightweight, energy, newArtwork, u });
}
console.log(JSON.stringify({ kind, css, parsed, canvas: dims.c, frames }));
