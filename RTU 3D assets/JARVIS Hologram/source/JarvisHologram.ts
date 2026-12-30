import * as THREE from 'three';

/**
 * Chamber 02 — Identity: "Identity Core"
 * An original volumetric holographic intelligence built entirely from procedural
 * geometry + custom GLSL. Composed of independently animated layers:
 *   - swirling bright core (differential rotation, pulsation, glow sprites)
 *   - three nested particle shells with surface flow + noise-driven density
 *   - morphing filament lattice with travelling energy pulses
 *   - radial spokes carrying outward data pulses
 *   - two translucent cellular shells with fresnel rim + flickering data panels
 *   - tilted orbital arcs (dashed, packet-carrying) at different speeds
 *   - instanced data fragments (arcs + bars) that spawn, flicker and dissolve
 * Colour follows the approved continuous Blue -> Saturated Red -> Blue cycle.
 */

const NOISE_GLSL = /* glsl */ `
vec3 mod289(vec3 x){return x-floor(x*(1.0/289.0))*289.0;}
vec4 mod289(vec4 x){return x-floor(x*(1.0/289.0))*289.0;}
vec4 permute(vec4 x){return mod289(((x*34.0)+1.0)*x);}
vec4 taylorInvSqrt(vec4 r){return 1.79284291400159-0.85373472095314*r;}
float snoise(vec3 v){
  const vec2 C=vec2(1.0/6.0,1.0/3.0);
  const vec4 D=vec4(0.0,0.5,1.0,2.0);
  vec3 i=floor(v+dot(v,C.yyy));
  vec3 x0=v-i+dot(i,C.xxx);
  vec3 g=step(x0.yzx,x0.xyz);
  vec3 l=1.0-g;
  vec3 i1=min(g.xyz,l.zxy);
  vec3 i2=max(g.xyz,l.zxy);
  vec3 x1=x0-i1+C.xxx;
  vec3 x2=x0-i2+C.yyy;
  vec3 x3=x0-D.yyy;
  i=mod289(i);
  vec4 p=permute(permute(permute(i.z+vec4(0.0,i1.z,i2.z,1.0))+i.y+vec4(0.0,i1.y,i2.y,1.0))+i.x+vec4(0.0,i1.x,i2.x,1.0));
  float n_=0.142857142857;
  vec3 ns=n_*D.wyz-D.xzx;
  vec4 j=p-49.0*floor(p*ns.z*ns.z);
  vec4 x_=floor(j*ns.z);
  vec4 y_=floor(j-7.0*x_);
  vec4 x=x_*ns.x+ns.yyyy;
  vec4 y=y_*ns.x+ns.yyyy;
  vec4 h=1.0-abs(x)-abs(y);
  vec4 b0=vec4(x.xy,y.xy);
  vec4 b1=vec4(x.zw,y.zw);
  vec4 s0=floor(b0)*2.0+1.0;
  vec4 s1=floor(b1)*2.0+1.0;
  vec4 sh=-step(h,vec4(0.0));
  vec4 a0=b0.xzyw+s0.xzyw*sh.xxyy;
  vec4 a1=b1.xzyw+s1.xzyw*sh.zzww;
  vec3 p0=vec3(a0.xy,h.x);
  vec3 p1=vec3(a0.zw,h.y);
  vec3 p2=vec3(a1.xy,h.z);
  vec3 p3=vec3(a1.zw,h.w);
  vec4 norm=taylorInvSqrt(vec4(dot(p0,p0),dot(p1,p1),dot(p2,p2),dot(p3,p3)));
  p0*=norm.x;p1*=norm.y;p2*=norm.z;p3*=norm.w;
  vec4 m=max(0.6-vec4(dot(x0,x0),dot(x1,x1),dot(x2,x2),dot(x3,x3)),0.0);
  m=m*m;
  return 42.0*dot(m*m,vec4(dot(p0,x0),dot(p1,x1),dot(p2,x2),dot(p3,x3)));
}
vec3 rotAxis(vec3 p, vec3 axis, float a){
  float c=cos(a), s=sin(a);
  return p*c + cross(axis,p)*s + axis*dot(axis,p)*(1.0-c);
}
float hash11(float n){ return fract(sin(n)*43758.5453123); }
float hash21(vec2 p){ return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453123); }
`;

const POINT_FRAG = /* glsl */ `
uniform vec3 uColor; uniform vec3 uHot; uniform float uOpacity; uniform float uMaster;
varying float vAlpha; varying float vHeat;
void main(){
  vec2 c = gl_PointCoord - 0.5;
  float d = dot(c,c) * 4.0;
  if (d > 1.0) discard;
  float a = exp(-d * 3.5);
  vec3 col = mix(uColor, uHot, clamp(vHeat, 0.0, 1.0));
  gl_FragColor = vec4(col, a * vAlpha * uOpacity * uMaster);
}
`;

// ---------- particle shells ----------
const SHELL_VERT = /* glsl */ `
${NOISE_GLSL}
attribute vec3 aDir; attribute float aSeed; attribute float aSize;
uniform float uTime, uRadius, uFlow, uNoiseAmp, uPointScale, uWorldScale, uPulse;
uniform vec3 uFlowAxis;
varying float vAlpha; varying float vHeat;
void main(){
  vec3 d = aDir;
  // banded surface currents: particles stream at different speeds per latitude band
  float lat = dot(d, uFlowAxis);
  float band = sin(lat * 7.0 + aSeed * 0.6);
  d = rotAxis(d, uFlowAxis, uTime * uFlow * (0.35 + 0.65 * band));
  // secondary meander
  d = normalize(d + 0.08 * vec3(
    snoise(d * 1.7 + vec3(uTime * 0.11, 0.0, 0.0)),
    snoise(d * 1.7 + vec3(0.0, uTime * 0.13, 4.0)),
    snoise(d * 1.7 + vec3(9.0, 0.0, uTime * 0.09))));
  float n = snoise(d * 2.1 + vec3(0.0, uTime * 0.17, 0.0));
  float n2 = snoise(d * 4.3 - vec3(uTime * 0.21));
  vec3 p = d * uRadius * (1.0 + uNoiseAmp * n + 0.012 * uPulse);
  vec4 mv = modelViewMatrix * vec4(p, 1.0);
  float dens = smoothstep(-0.35, 0.55, n2 + 0.35 * sin(uTime * 0.8 + aSeed * 12.0));
  vHeat = smoothstep(0.55, 0.95, n2) * 0.75;
  vec3 nv = normalize(normalMatrix * d);
  float facing = nv.z * 0.5 + 0.5;
  vAlpha = dens * mix(0.28, 1.0, facing);
  gl_PointSize = aSize * uWorldScale * (1.0 + vHeat * 1.4) * uPointScale / -mv.z;
  gl_Position = projectionMatrix * mv;
}
`;

// ---------- core swirl ----------
const CORE_VERT = /* glsl */ `
${NOISE_GLSL}
attribute float aSeed; attribute float aSize;
uniform float uTime, uPointScale, uWorldScale, uPulse;
varying float vAlpha; varying float vHeat;
void main(){
  vec3 p = position;
  float r = length(p);
  vec3 axis = normalize(vec3(0.2, 1.0, 0.15 * sign(aSeed - 0.5)));
  // differential rotation: inner material spins faster
  p = rotAxis(p, axis, uTime * (0.25 + 0.06 / (0.05 + r)) * (aSeed > 0.3 ? 1.0 : -0.7));
  p += 0.03 * vec3(snoise(p * 6.0 + uTime * 0.6), snoise(p * 6.0 + 7.0 + uTime * 0.5), snoise(p * 6.0 - 3.0 - uTime * 0.4));
  p *= 1.0 + 0.09 * uPulse;
  vec4 mv = modelViewMatrix * vec4(p, 1.0);
  vHeat = 1.0 - smoothstep(0.0, 0.26, r);
  vAlpha = 0.55 + 0.45 * sin(uTime * 3.0 + aSeed * 40.0);
  gl_PointSize = aSize * uWorldScale * uPointScale / -mv.z;
  gl_Position = projectionMatrix * mv;
}
`;

// ---------- orbital arcs ----------
const ORBIT_VERT = /* glsl */ `
attribute float aT; attribute float aSize;
uniform float uTime, uPointScale, uWorldScale, uDash, uSpeed, uSeed;
varying float vAlpha; varying float vHeat;
void main(){
  vec4 mv = modelViewMatrix * vec4(position, 1.0);
  float dash = step(0.38, fract(aT * uDash - uTime * uSpeed));
  float packetPos = fract(uTime * uSpeed * 0.21 + uSeed);
  float dp = abs(aT - packetPos); dp = min(dp, 1.0 - dp);
  float packet = exp(-pow(dp * 170.0, 2.0));
  float ends = smoothstep(0.0, 0.04, aT) * smoothstep(1.0, 0.96, aT);
  vHeat = packet;
  vAlpha = (0.32 * dash + 1.2 * packet) * ends;
  gl_PointSize = aSize * uWorldScale * (1.0 + packet * 1.2) * uPointScale / -mv.z;
  gl_Position = projectionMatrix * mv;
}
`;

// ---------- filaments (lattice + spokes) ----------
const LINE_VERT = /* glsl */ `
${NOISE_GLSL}
attribute float aT; attribute float aSeed;
uniform float uTime, uWarp, uPulse;
varying float vT; varying float vSeed; varying float vRegion; varying float vFacing;
void main(){
  vec3 p = position;
  float r = length(p);
  vec3 dir = r > 0.0001 ? p / r : vec3(0.0, 1.0, 0.0);
  // evolving geometry: shared node positions morph identically -> network stays connected
  p += dir * uWarp * snoise(p * 1.6 + vec3(uTime * 0.23, -uTime * 0.19, uTime * 0.15));
  p *= 1.0 + 0.015 * uPulse;
  vec4 mv = modelViewMatrix * vec4(p, 1.0);
  vT = aT; vSeed = aSeed;
  vRegion = smoothstep(0.0, 0.75, snoise(p * 1.25 + vec3(0.0, uTime * 0.2, uTime * 0.1)));
  vFacing = normalize(normalMatrix * dir).z * 0.5 + 0.5;
  gl_Position = projectionMatrix * mv;
}
`;

const LINE_FRAG = /* glsl */ `
uniform vec3 uColor; uniform vec3 uHot; uniform float uTime, uBase, uPulseRate, uOpacity, uMaster;
varying float vT; varying float vSeed; varying float vRegion; varying float vFacing;
void main(){
  float epoch = floor(uTime * 0.35 + vSeed * 5.0);
  float isLive = step(0.55, fract(sin(epoch * 12.9898 + vSeed * 78.233) * 43758.5453));
  float head = fract(uTime * uPulseRate * (0.5 + vSeed) + vSeed * 7.0);
  float d = vT - head;
  float pulse = exp(-pow(d * 9.0, 2.0)) * isLive;
  float tail = smoothstep(-0.35, 0.0, d) * step(d, 0.0) * isLive * 0.35;
  float a = uBase * (0.25 + 1.25 * vRegion) * mix(0.35, 1.0, vFacing) + (pulse + tail) * 0.75;
  vec3 col = mix(uColor, uHot, pulse * 0.45);
  gl_FragColor = vec4(col, a * uOpacity * uMaster);
}
`;

// ---------- translucent cellular shells ----------
const SURF_VERT = /* glsl */ `
varying vec3 vObjN; varying vec3 vViewN; varying vec3 vViewPos;
void main(){
  vObjN = normal;
  vViewN = normalMatrix * normal;
  vec4 mv = modelViewMatrix * vec4(position, 1.0);
  vViewPos = mv.xyz;
  gl_Position = projectionMatrix * mv;
}
`;

const SURF_FRAG = /* glsl */ `
${NOISE_GLSL}
uniform vec3 uColor; uniform vec3 uHot;
uniform float uTime, uCells, uOpacity, uSeed, uMaster;
varying vec3 vObjN; varying vec3 vViewN; varying vec3 vViewPos;
void main(){
  vec3 n = normalize(vObjN);
  float fres = pow(1.0 - abs(dot(normalize(vViewN), normalize(-vViewPos))), 2.6);
  vec2 uv = vec2(atan(n.z, n.x) / 6.2831853 + 0.5, acos(clamp(n.y, -1.0, 1.0)) / 3.14159265);
  vec2 g = uv * vec2(uCells * 2.0, uCells);
  vec2 cell = floor(g); vec2 f = fract(g);
  float h = hash21(cell + uSeed);
  float flick = step(0.93, hash21(cell + floor(uTime * (0.4 + h) + h * 20.0) + uSeed));
  float edgeDist = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
  float edge = 1.0 - smoothstep(0.0, 0.05, edgeDist);
  float inner = smoothstep(0.08, 0.14, edgeDist);
  float region = smoothstep(0.05, 0.7, snoise(n * 1.8 + vec3(uTime * 0.12, uSeed, -uTime * 0.07)));
  float polar = smoothstep(0.04, 0.16, uv.y) * smoothstep(0.96, 0.84, uv.y);
  float scan = exp(-pow((n.y - sin(uTime * 0.45 + uSeed) * 0.9) * 9.0, 2.0));
  float a = fres * 0.16
          + edge * 0.06 * region * polar
          + flick * inner * polar * (0.025 + 0.12 * region)
          + scan * 0.05 * (0.3 + edge);
  vec3 col = mix(uColor, uHot, flick * 0.35 + fres * 0.15);
  gl_FragColor = vec4(col, a * uOpacity * uMaster);
}
`;

// ---------- instanced data fragments ----------
const FRAG_VERT = /* glsl */ `
attribute float aSeed;
uniform float uTime;
varying float vA; varying float vHeat;
void main(){
  float ph = fract(uTime * (0.05 + 0.11 * aSeed) + aSeed * 9.0);
  float life = smoothstep(0.0, 0.12, ph) * smoothstep(1.0, 0.72, ph);
  float flicker = 0.55 + 0.45 * step(0.4, fract(sin(floor(uTime * 14.0 + aSeed * 50.0)) * 43758.5453));
  vec3 p = position * vec3(0.35 + 0.65 * life, 1.0, 1.0);
  vec4 wp = instanceMatrix * vec4(p, 1.0);
  vec4 mv = modelViewMatrix * wp;
  vA = life * flicker;
  vHeat = step(0.95, aSeed) * life;
  gl_Position = projectionMatrix * mv;
}
`;

const FRAG_FRAG = /* glsl */ `
uniform vec3 uColor; uniform vec3 uHot; uniform float uOpacity; uniform float uMaster;
varying float vA; varying float vHeat;
void main(){
  gl_FragColor = vec4(mix(uColor, uHot, vHeat), vA * 0.42 * uOpacity * uMaster);
}
`;

// ---------- helpers ----------
function mulberry32(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function randomDir(rand: () => number, out = new THREE.Vector3()) {
  const u = rand() * 2 - 1;
  const th = rand() * Math.PI * 2;
  const s = Math.sqrt(1 - u * u);
  return out.set(s * Math.cos(th), u, s * Math.sin(th));
}

function makeGlowTexture() {
  const size = 256;
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = size;
  const ctx = canvas.getContext('2d')!;
  const g = ctx.createRadialGradient(size / 2, size / 2, 0, size / 2, size / 2, size / 2);
  g.addColorStop(0, 'rgba(255,255,255,1)');
  g.addColorStop(0.12, 'rgba(255,255,255,0.75)');
  g.addColorStop(0.35, 'rgba(255,255,255,0.22)');
  g.addColorStop(0.7, 'rgba(255,255,255,0.05)');
  g.addColorStop(1, 'rgba(255,255,255,0)');
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, size, size);
  const tex = new THREE.CanvasTexture(canvas);
  tex.colorSpace = THREE.SRGBColorSpace;
  return tex;
}

export interface IdentityCoreOptions {
  position?: THREE.Vector3;
  scale?: number;
  /** 'cycle' = approved Blue -> Red -> Blue loop; others lock the hue (prototype inspection). */
  colorMode?: 'cycle' | 'blue' | 'red';
  /** Density multiplier for lower-end devices (0.4 – 1). */
  quality?: number;
  addLight?: boolean;
}

export function buildIdentityCore(scene: THREE.Scene, opts: IdentityCoreOptions = {}) {
  const quality = THREE.MathUtils.clamp(opts.quality ?? 1, 0.3, 1.5);
  const rand = mulberry32(42);

  const root = new THREE.Group();
  root.name = 'IdentityCore';
  root.position.copy(opts.position ?? new THREE.Vector3());
  root.scale.setScalar(opts.scale ?? 1);
  scene.add(root);

  const coolBlue = new THREE.Color('#38BDF8');
  const crimsonRed = new THREE.Color('#E11D48');
  const hotBlue = new THREE.Color('#E0F7FF');
  const hotRed = new THREE.Color('#FFE1E6');

  // Shared uniforms (same object references across every material)
  const shared = {
    uTime: { value: 0 },
    uColor: { value: coolBlue.clone() },
    uHot: { value: hotBlue.clone() },
    uPointScale: { value: 800 },
    uWorldScale: { value: root.scale.x },
    uPulse: { value: 0 },
    /** Global presence (0 = invisible, 1 = full exhibit) used for chamber staging. */
    uMaster: { value: 1 },
  };

  const disposables: { dispose: () => void }[] = [];
  const additive = {
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
  } as const;

  const track = <T extends { dispose: () => void }>(o: T) => {
    disposables.push(o);
    return o;
  };

  // Rotating layer container with independent axis + speed
  type Layer = { obj: THREE.Object3D; axis: THREE.Vector3; speed: number; wobble: number; phase: number };
  const layers: Layer[] = [];
  const addLayer = (obj: THREE.Object3D, axis: THREE.Vector3, speed: number, wobble = 0) => {
    const holder = new THREE.Group();
    holder.add(obj);
    root.add(holder);
    layers.push({ obj: holder, axis: axis.normalize(), speed, wobble, phase: rand() * Math.PI * 2 });
    return holder;
  };

  // ---------------- 1. Core ----------------
  {
    const count = Math.floor(2600 * quality);
    const pos = new Float32Array(count * 3);
    const seed = new Float32Array(count);
    const size = new Float32Array(count);
    const v = new THREE.Vector3();
    for (let i = 0; i < count; i++) {
      randomDir(rand, v);
      const r = Math.pow(rand(), 2.2) * 0.3;
      // flatten into a slightly oblate swirl
      pos[i * 3] = v.x * r;
      pos[i * 3 + 1] = v.y * r * 0.75;
      pos[i * 3 + 2] = v.z * r;
      seed[i] = rand();
      size[i] = 0.006 + rand() * 0.014;
    }
    const geo = track(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(pos, 3));
    geo.setAttribute('aSeed', new THREE.BufferAttribute(seed, 1));
    geo.setAttribute('aSize', new THREE.BufferAttribute(size, 1));
    const mat = track(
      new THREE.ShaderMaterial({
        vertexShader: CORE_VERT,
        fragmentShader: POINT_FRAG,
        uniforms: { ...shared, uOpacity: { value: 0.9 } },
        ...additive,
      })
    );
    addLayer(new THREE.Points(geo, mat), new THREE.Vector3(0.1, 1, 0), 0.05);
  }

  // Glow sprites (controlled bloom stand-in that works inside any renderer pipeline)
  const glowTex = track(makeGlowTexture());
  const makeSprite = (scale: number, opacity: number) => {
    const m = track(
      new THREE.SpriteMaterial({
        map: glowTex,
        color: coolBlue.clone(),
        transparent: true,
        opacity,
        depthWrite: false,
        blending: THREE.AdditiveBlending,
        toneMapped: false,
      })
    );
    const s = new THREE.Sprite(m);
    s.scale.setScalar(scale);
    root.add(s);
    return s;
  };
  const coreHot = makeSprite(0.42, 0.95);
  const coreGlow = makeSprite(1.1, 0.55);
  const halo = makeSprite(3.4, 0.13);
  /** Extra multiplier on glow sprites + light (lets background chambers keep structure but drop glare). */
  let glowLevel = 1;
  (coreHot.material as THREE.SpriteMaterial).color.set('#ffffff');

  // ---------------- 2. Particle shells ----------------
  const shellDefs = [
    { r: 0.58, n: 3200, flow: 0.22, amp: 0.045, size: 0.011, axis: new THREE.Vector3(0.3, 1, 0.1), spin: 0.09 },
    { r: 0.82, n: 5200, flow: -0.15, amp: 0.035, size: 0.0105, axis: new THREE.Vector3(-0.4, 1, 0.3), spin: -0.06 },
    { r: 1.02, n: 7200, flow: 0.1, amp: 0.022, size: 0.0095, axis: new THREE.Vector3(0.1, 1, -0.5), spin: 0.035 },
  ];
  const shellMats: THREE.ShaderMaterial[] = [];
  shellDefs.forEach((def, si) => {
    const count = Math.floor(def.n * quality);
    const dir = new Float32Array(count * 3);
    const seed = new Float32Array(count);
    const size = new Float32Array(count);
    const v = new THREE.Vector3();
    for (let i = 0; i < count; i++) {
      randomDir(rand, v);
      dir.set([v.x, v.y, v.z], i * 3);
      seed[i] = rand() * 10;
      size[i] = def.size * (0.55 + rand() * rand() * 1.6);
    }
    const geo = track(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(dir, 3)); // for bounds
    geo.setAttribute('aDir', new THREE.BufferAttribute(dir, 3));
    geo.setAttribute('aSeed', new THREE.BufferAttribute(seed, 1));
    geo.setAttribute('aSize', new THREE.BufferAttribute(size, 1));
    geo.boundingSphere = new THREE.Sphere(new THREE.Vector3(), def.r * 1.2);
    const mat = track(
      new THREE.ShaderMaterial({
        vertexShader: SHELL_VERT,
        fragmentShader: POINT_FRAG,
        uniforms: {
          ...shared,
          uRadius: { value: def.r },
          uFlow: { value: def.flow },
          uNoiseAmp: { value: def.amp },
          uFlowAxis: { value: def.axis.clone().normalize() },
          uOpacity: { value: 0.85 - si * 0.12 },
        },
        ...additive,
      })
    );
    shellMats.push(mat);
    const pts = new THREE.Points(geo, mat);
    pts.frustumCulled = false;
    addLayer(pts, new THREE.Vector3(rand() - 0.5, 1, rand() - 0.5), def.spin, 0.12);
  });

  // ---------------- 3. Filament lattice + radial spokes ----------------
  const buildLines = (
    segments: number[],
    tAttr: number[],
    seedAttr: number[],
    base: number,
    pulseRate: number,
    warp: number,
    opacity: number
  ) => {
    const geo = track(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.Float32BufferAttribute(segments, 3));
    geo.setAttribute('aT', new THREE.Float32BufferAttribute(tAttr, 1));
    geo.setAttribute('aSeed', new THREE.Float32BufferAttribute(seedAttr, 1));
    const mat = track(
      new THREE.ShaderMaterial({
        vertexShader: LINE_VERT,
        fragmentShader: LINE_FRAG,
        uniforms: {
          ...shared,
          uBase: { value: base },
          uPulseRate: { value: pulseRate },
          uWarp: { value: warp },
          uOpacity: { value: opacity },
        },
        ...additive,
      })
    );
    const lines = new THREE.LineSegments(geo, mat);
    lines.frustumCulled = false;
    return lines;
  };

  {
    // Nodes on four loose strata
    const strata = [0.36, 0.55, 0.76, 0.96];
    const nodes: THREE.Vector3[] = [];
    const nodeLayer: number[] = [];
    strata.forEach((r, li) => {
      const n = Math.floor((90 + li * 70) * quality);
      for (let i = 0; i < n; i++) {
        const p = randomDir(rand).multiplyScalar(r * (0.94 + rand() * 0.12));
        nodes.push(p);
        nodeLayer.push(li);
      }
    });
    const segs: number[] = [];
    const ts: number[] = [];
    const seeds: number[] = [];
    const seen = new Set<string>();
    const pushSeg = (a: THREE.Vector3, b: THREE.Vector3) => {
      const s = rand();
      segs.push(a.x, a.y, a.z, b.x, b.y, b.z);
      ts.push(0, 1);
      seeds.push(s, s);
    };
    for (let i = 0; i < nodes.length; i++) {
      // nearest neighbours on same stratum + one link inward
      const same: { j: number; d: number }[] = [];
      let inward = -1;
      let inwardD = Infinity;
      for (let j = 0; j < nodes.length; j++) {
        if (i === j) continue;
        const d = nodes[i].distanceToSquared(nodes[j]);
        if (nodeLayer[j] === nodeLayer[i]) same.push({ j, d });
        else if (nodeLayer[j] === nodeLayer[i] - 1 && d < inwardD) {
          inwardD = d;
          inward = j;
        }
      }
      same.sort((a, b) => a.d - b.d);
      const k = 2 + Math.floor(rand() * 2);
      for (let m = 0; m < k && m < same.length; m++) {
        const j = same[m].j;
        const key = i < j ? `${i}-${j}` : `${j}-${i}`;
        if (seen.has(key)) continue;
        seen.add(key);
        pushSeg(nodes[i], nodes[j]);
      }
      if (inward >= 0 && rand() < 0.55) pushSeg(nodes[inward], nodes[i]);
    }
    const lattice = buildLines(segs, ts, seeds, 0.075, 0.55, 0.07, 1.0);
    addLayer(lattice, new THREE.Vector3(0.2, 1, -0.2), -0.045, 0.08);

    // Radial spokes: core -> outer shell, pulses travel outward
    const sSegs: number[] = [];
    const sTs: number[] = [];
    const sSeeds: number[] = [];
    const spokes = Math.floor(110 * quality);
    const v = new THREE.Vector3();
    for (let i = 0; i < spokes; i++) {
      randomDir(rand, v);
      const r0 = 0.12 + rand() * 0.1;
      const r1 = 0.75 + rand() * 0.32;
      const steps = 6;
      const s = rand();
      // slightly curved spoke (bent around a random axis) made of sub-segments
      const bendAxis = randomDir(rand).cross(v).normalize();
      const bend = (rand() - 0.5) * 0.6;
      let prev: THREE.Vector3 | null = null;
      for (let k = 0; k <= steps; k++) {
        const t = k / steps;
        const p = v.clone().applyAxisAngle(bendAxis, bend * t).multiplyScalar(r0 + (r1 - r0) * t);
        if (prev) {
          sSegs.push(prev.x, prev.y, prev.z, p.x, p.y, p.z);
          sTs.push((k - 1) / steps, t);
          sSeeds.push(s, s);
        }
        prev = p;
      }
    }
    const spokesObj = buildLines(sSegs, sTs, sSeeds, 0.05, 0.45, 0.03, 1.0);
    addLayer(spokesObj, new THREE.Vector3(0, 1, 0.3), 0.07, 0);
  }

  // ---------------- 4. Translucent cellular shells ----------------
  const surfaceDefs = [
    { r: 0.7, cells: 30, opacity: 0.5, axis: new THREE.Vector3(0.2, 1, 0), spin: -0.08 },
    { r: 1.06, cells: 46, opacity: 0.65, axis: new THREE.Vector3(-0.3, 1, 0.2), spin: 0.04 },
  ];
  surfaceDefs.forEach((def, i) => {
    const geo = track(new THREE.SphereGeometry(def.r, 96, 64));
    const mat = track(
      new THREE.ShaderMaterial({
        vertexShader: SURF_VERT,
        fragmentShader: SURF_FRAG,
        uniforms: {
          ...shared,
          uCells: { value: def.cells },
          uOpacity: { value: def.opacity },
          uSeed: { value: i * 17.3 },
        },
        side: THREE.DoubleSide,
        ...additive,
      })
    );
    addLayer(new THREE.Mesh(geo, mat), def.axis, def.spin, 0.1);
  });

  // ---------------- 4b. 3D Mechanical Gimbal Rings ----------------
  const gimbalMat = track(
    new THREE.MeshStandardMaterial({
      color: '#92949B',
      emissive: coolBlue.clone(),
      emissiveIntensity: 0.35,
      metalness: 0.9,
      roughness: 0.22,
      transparent: true,
      opacity: 0.72,
    })
  );
  const gimbalDefs = [
    { r: 1.18, tube: 0.011, rot: [Math.PI / 3, 0.25, 0] as const, axis: new THREE.Vector3(0.2, 1, 0.1), spin: 0.16 },
    { r: 1.31, tube: 0.009, rot: [-Math.PI / 4, 0.5, 0.3] as const, axis: new THREE.Vector3(-0.3, 0.8, 0.4), spin: -0.13 },
    { r: 1.44, tube: 0.008, rot: [Math.PI / 2.3, -0.35, 0.2] as const, axis: new THREE.Vector3(0.1, -0.9, 0.3), spin: 0.1 },
  ];
  gimbalDefs.forEach((g) => {
    const ring = new THREE.Mesh(track(new THREE.TorusGeometry(g.r, g.tube, 14, 128)), gimbalMat);
    ring.rotation.set(g.rot[0], g.rot[1], g.rot[2]);
    addLayer(ring, g.axis, g.spin, 0.05);
  });

  // ---------------- 5. Orbital arcs ----------------
  {
    const ringCount = 9;
    for (let i = 0; i < ringCount; i++) {
      const radius = 1.1 + rand() * 0.32;
      const coverage = i < 3 ? 1 : 0.25 + rand() * 0.55;
      const count = Math.floor(1100 * coverage * quality);
      const pos = new Float32Array(count * 3);
      const tAttr = new Float32Array(count);
      const sizes = new Float32Array(count);
      const start = rand() * Math.PI * 2;
      const wobble = rand() * 0.015;
      for (let k = 0; k < count; k++) {
        const t = k / (count - 1);
        const a = start + t * coverage * Math.PI * 2;
        const rr = radius + Math.sin(a * 9) * wobble;
        pos[k * 3] = Math.cos(a) * rr;
        pos[k * 3 + 1] = (rand() - 0.5) * 0.004;
        pos[k * 3 + 2] = Math.sin(a) * rr;
        tAttr[k] = t;
        sizes[k] = 0.008 + rand() * 0.004;
      }
      const geo = track(new THREE.BufferGeometry());
      geo.setAttribute('position', new THREE.BufferAttribute(pos, 3));
      geo.setAttribute('aT', new THREE.BufferAttribute(tAttr, 1));
      geo.setAttribute('aSize', new THREE.BufferAttribute(sizes, 1));
      const mat = track(
        new THREE.ShaderMaterial({
          vertexShader: ORBIT_VERT,
          fragmentShader: POINT_FRAG,
          uniforms: {
            ...shared,
            uDash: { value: 20 + Math.floor(rand() * 90) },
            uSpeed: { value: (0.2 + rand() * 0.6) * (rand() < 0.5 ? -1 : 1) },
            uSeed: { value: rand() },
            uOpacity: { value: 0.75 },
          },
          ...additive,
        })
      );
      const ring = new THREE.Points(geo, mat);
      // tilt each orbit plane independently
      const tilt = new THREE.Group();
      tilt.add(ring);
      tilt.rotation.set((rand() - 0.5) * Math.PI, rand() * Math.PI, (rand() - 0.5) * Math.PI);
      const holder = new THREE.Group();
      holder.add(tilt);
      root.add(holder);
      // orbit motion: spin ring around its own normal + slow precession of the tilt
      layers.push({
        obj: ring,
        axis: new THREE.Vector3(0, 1, 0),
        speed: (0.12 + rand() * 0.45) * (rand() < 0.5 ? -1 : 1),
        wobble: 0,
        phase: 0,
      });
      layers.push({
        obj: holder,
        axis: randomDir(rand),
        speed: 0.02 + rand() * 0.05,
        wobble: 0,
        phase: 0,
      });
    }
  }

  // ---------------- 6. Data fragments ----------------
  {
    const fragMat = track(
      new THREE.ShaderMaterial({
        vertexShader: FRAG_VERT,
        fragmentShader: FRAG_FRAG,
        uniforms: { ...shared, uOpacity: { value: 1 } },
        side: THREE.DoubleSide,
        ...additive,
      })
    );
    const arcGeo = track(new THREE.RingGeometry(0.92, 1.0, 12, 1, 0, 0.9));
    const barGeo = track(new THREE.PlaneGeometry(1, 0.1));
    const build = (geo: THREE.BufferGeometry, count: number, rMin: number, rMax: number, sMin: number, sMax: number) => {
      const mesh = new THREE.InstancedMesh(geo, fragMat, count);
      const seeds = new Float32Array(count);
      const m = new THREE.Matrix4();
      const q = new THREE.Quaternion();
      const look = new THREE.Matrix4();
      const v = new THREE.Vector3();
      const up = new THREE.Vector3(0, 1, 0);
      for (let i = 0; i < count; i++) {
        randomDir(rand, v);
        const r = rMin + rand() * (rMax - rMin);
        const p = v.clone().multiplyScalar(r);
        look.lookAt(p, new THREE.Vector3(), up);
        q.setFromRotationMatrix(look);
        q.multiply(new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 0, 1), rand() * Math.PI * 2));
        const s = sMin + rand() * (sMax - sMin);
        m.compose(p, q, new THREE.Vector3(s, s, s));
        mesh.setMatrixAt(i, m);
        seeds[i] = rand();
      }
      geo.setAttribute('aSeed', new THREE.InstancedBufferAttribute(seeds, 1));
      mesh.frustumCulled = false;
      return mesh;
    };
    const arcs = build(arcGeo, Math.floor(160 * quality), 0.62, 1.12, 0.05, 0.16);
    const bars = build(barGeo, Math.floor(240 * quality), 0.66, 1.2, 0.03, 0.11);
    addLayer(arcs, new THREE.Vector3(0.4, 1, 0.1), -0.05, 0.05);
    addLayer(bars, new THREE.Vector3(-0.2, 1, 0.4), 0.065, 0.05);
  }

  // Projected light into environment
  let light: THREE.PointLight | null = null;
  if (opts.addLight !== false) {
    light = new THREE.PointLight(coolBlue.clone(), 10, 14, 1.5);
    root.add(light);
  }

  let t = 0;
  const tmpQ = new THREE.Quaternion();
  const baseQ = new Map<THREE.Object3D, THREE.Quaternion>();
  layers.forEach((l) => baseQ.set(l.obj, l.obj.quaternion.clone()));
  const angles = new Map<THREE.Object3D, number>();
  let colorMode = opts.colorMode ?? 'cycle';

  return {
    group: root,
    setColorMode(mode: 'cycle' | 'blue' | 'red') {
      colorMode = mode;
    },
    /** Chamber staging: overall opacity (0–1) and glow/light level (0–1). */
    setPresence(opacity: number, glow = opacity) {
      shared.uMaster.value = THREE.MathUtils.clamp(opacity, 0, 1);
      glowLevel = THREE.MathUtils.clamp(glow, 0, 1);
      root.visible = shared.uMaster.value > 0.003;
    },
    /** Pass drawing-buffer height (CSS px * pixelRatio) and vertical FOV in degrees. */
    setViewport(heightPx: number, fovDeg: number) {
      shared.uPointScale.value = heightPx / (2 * Math.tan(THREE.MathUtils.degToRad(fovDeg) / 2));
    },
    update(elapsed: number, dt: number, reducedMotion: boolean) {
      const speed = reducedMotion ? 0.12 : 1;
      t += dt * speed;
      shared.uTime.value = t;
      shared.uWorldScale.value = root.scale.x;

      // Mandatory continuous Blue -> Red -> Blue sequence (10-second smooth cycle)
      let cycle = (Math.sin(elapsed * 0.628 - Math.PI / 2) + 1) * 0.5;
      if (colorMode === 'blue') cycle = 0;
      if (colorMode === 'red') cycle = 1;
      shared.uColor.value.copy(coolBlue).lerp(crimsonRed, cycle);
      shared.uHot.value.copy(hotBlue).lerp(hotRed, cycle);

      // Heartbeat-like core pulsation (double beat + slow breathing)
      const beat = Math.pow(Math.max(0, Math.sin(t * 1.9)), 8) + 0.6 * Math.pow(Math.max(0, Math.sin(t * 1.9 - 0.55)), 10);
      const breathe = 0.5 + 0.5 * Math.sin(t * 0.6);
      shared.uPulse.value = beat * 0.8 + breathe * 0.2;

      coreHot.scale.setScalar(0.38 + beat * 0.08);
      coreGlow.scale.setScalar(1.0 + beat * 0.18 + breathe * 0.08);
      halo.scale.setScalar(3.2 + breathe * 0.4);
      (coreGlow.material as THREE.SpriteMaterial).color.copy(shared.uColor.value);
      (halo.material as THREE.SpriteMaterial).color.copy(shared.uColor.value);
      (coreHot.material as THREE.SpriteMaterial).color.copy(shared.uHot.value);
      const m = shared.uMaster.value;
      (coreHot.material as THREE.SpriteMaterial).opacity = 0.95 * m * glowLevel;
      (coreGlow.material as THREE.SpriteMaterial).opacity = (0.45 + beat * 0.25) * m * glowLevel;
      (halo.material as THREE.SpriteMaterial).opacity = 0.13 * m * glowLevel;

      if (light) {
        light.color.copy(shared.uColor.value);
        light.intensity = (9 + cycle * 4 + beat * 4) * m * glowLevel * glowLevel;
      }
      gimbalMat.emissive.copy(shared.uColor.value);
      gimbalMat.opacity = 0.72 * m;

      // Independent layer rotation (each its own axis, speed and precession)
      for (const l of layers) {
        const a = (angles.get(l.obj) ?? 0) + dt * speed * l.speed;
        angles.set(l.obj, a);
        tmpQ.setFromAxisAngle(l.axis, a);
        const b = baseQ.get(l.obj)!;
        l.obj.quaternion.copy(b).multiply(tmpQ);
        if (l.wobble) {
          l.obj.rotation.x += Math.sin(t * 0.31 + l.phase) * l.wobble * 0.002;
        }
      }
    },
    dispose() {
      disposables.forEach((d) => d.dispose());
      if (light) light.dispose();
      scene.remove(root);
    },
  };
}
