// Runs the REAL mesh pipeline code from YouLyPlus' dynamicBkg.js against a recording fake GL.
const fs = require('fs'), vm = require('vm');
const FILE = process.env.YOULYPLUS_DYNAMICBKG_JS || 'dynamicBkg.js'; // path to YouLyPlus/src/modules/lyrics/dynamicBkg.js
const acorn = require('acorn');
const text = fs.readFileSync(FILE, 'utf8');
const ast = acorn.parse(text, { ecmaVersion: 2022, locations: true });
const pick = (lo, hi) => ast.body.filter(n => n.loc.start.line >= lo && n.loc.end.line <= hi).map(n => text.slice(n.start, n.end)).join('\n');
const nm = (n) => n.id ? n.id.name : (n.declarations ? n.declarations[0].id.name : null);
const byName = (names) => ast.body.filter(n => names.includes(nm(n))).map(n => text.slice(n.start, n.end)).join('\n');
const code = [
  'const TWO_PI = Math.PI * 2; const DEG_TO_RAD = Math.PI / 180; const GLSL_RGB_HSL_HELPERS = "";',
  byName(['_spectrumLevels','_spectrumSmoothed','_spectrumPower','_updateSpectrumPower','POST_PROCESS_REGEX','_parsePostProcess','MESH_PRESET_INDEX']), pick(1650, 99999),
  'function _getActivePipeline(){ return _meshPipeline; }',
  'var __api = { pipeline: _meshPipeline, parse: (s)=>{const o={}; _parsePostProcess(s,o); return o;}, state: ()=>({t:_meshTime,pp:_meshPinchProgress,br:_meshBlurRadius,sat:_meshSaturation,spec:Array.from(_spectrumPower)}), makePinch:_makePinchMesh };',
].join('\n');
const calls = [];
const snap = (x) => (x && typeof x === 'object' && x.length !== undefined) ? Array.from(x) : x;
const rec = (name) => (...a) => { calls.push([name, a.map(snap)]); };
const gl = new Proxy({}, { get: (t, k) => (typeof k === 'string' && /^[A-Z_0-9]+$/.test(k) ? k : rec(k)) });
const named = (p) => new Proxy({}, { get: (t, k) => (k === 'models' ? ['m0','m1','m2'] : (typeof k === 'string' ? p + '.' + k : k)) });
const ctx = {
  Math, Float32Array, Float64Array, Int32Array, Uint16Array, Array, console, window: {}, document: {}, Uint8Array,
  gl, canvasDimensions: { width: 413, height: 236 }, blurDimensions: { width: 103, height: 59 },
  currentArtworkTexture: {}, previousArtworkTexture: {}, artworkTransitionProgress: 1.0,
  _postParams: {}, _viewportWidth: 1180, webglCanvas: { clientWidth: 1180 },
  LYPLUS_audioState: { energy: [0, 0, 0, 0] }, renderFramebuffer: {}, blurFramebuffer: {}, renderTexture: {}, blurTextureA: {},
  _appliedPostUniformsDirty: true, _appliedClearR: 0, _appliedClearG: 0, _appliedClearB: 0, meshVAO: {}, meshVertexBuffer: {}, meshIndexBuffer: {},
};
let extra = '';
let ctxFinal = null;
for (let i = 0; i < 60; i++) {
  const c = Object.assign({}, ctx);
  vm.createContext(c);
  try { vm.runInContext(extra + code, c); ctxFinal = c; break; }
  catch (e) {
    const m = /(\w+) is not defined/.exec(e.message);
    if (!m || i === 59) throw e;
    extra += 'var ' + m[1] + ' = [];\n';
  }
}
if (extra) console.error('auto-stubbed:', extra.replace(/var | = \[\];\n/g, ' ').trim());
Object.assign(ctxFinal, { __named: named });
vm.runInContext("_meshUniforms = { rotate: __named('rotate'), blur: __named('blur'), pinch: __named('pinch') };", ctxFinal);
module.exports = { ctx: ctxFinal, calls, api: ctxFinal.__api };
