import * as THREE from 'three';
import { createJarvisHologram } from '../source/index';

const W = 1920;
const H = 1080;

const compCanvas = document.getElementById('comp-canvas') as HTMLCanvasElement;
const ctx = compCanvas.getContext('2d')!;

// Offscreen 2D Chestplate / Arc-Reactor Housing Background
const bgCanvas = document.createElement('canvas');
bgCanvas.width = W;
bgCanvas.height = H;
const bg = bgCanvas.getContext('2d')!;

function drawChestplateBackground() {
  const cx = W / 2;
  const cy = H / 2;

  // Deep obsidian-navy base
  const baseGrad = bg.createRadialGradient(cx, cy, 40, cx, cy, 980);
  baseGrad.addColorStop(0, '#121824');
  baseGrad.addColorStop(0.42, '#0b0d14');
  baseGrad.addColorStop(1, '#050608');
  bg.fillStyle = baseGrad;
  bg.fillRect(0, 0, W, H);

  // Subtle brushed armor plate lines (symmetric chestplate silhouette)
  bg.strokeStyle = 'rgba(146, 148, 155, 0.11)';
  bg.lineWidth = 2;
  const plates = [
    [cx - 520, 0, cx - 220, cy - 110, cx - 220, cy + 110, cx - 440, H],
    [cx + 520, 0, cx + 220, cy - 110, cx + 220, cy + 110, cx + 440, H],
    [cx - 900, cy - 260, cx - 250, cy - 40],
    [cx + 900, cy - 260, cx + 250, cy - 40],
    [cx - 860, cy + 280, cx - 240, cy + 60],
    [cx + 860, cy + 280, cx + 240, cy + 60],
  ];
  plates.forEach((pts) => {
    bg.beginPath();
    bg.moveTo(pts[0], pts[1]);
    for (let i = 2; i < pts.length; i += 2) {
      bg.lineTo(pts[i], pts[i + 1]);
    }
    bg.stroke();
  });

  // Arc-reactor machined titanium housing rings centered at (cx, cy)
  const housingRadii = [255, 232, 204, 184];
  housingRadii.forEach((r, idx) => {
    bg.beginPath();
    bg.arc(cx, cy, r, 0, Math.PI * 2);
    bg.strokeStyle =
      idx % 2 === 0 ? 'rgba(146, 148, 155, 0.24)' : 'rgba(82, 21, 34, 0.35)';
    bg.lineWidth = idx === 0 ? 4 : 2;
    bg.stroke();
  });

  // 10 radial reactor-socket clamps
  for (let i = 0; i < 10; i++) {
    const a = (i / 10) * Math.PI * 2;
    bg.save();
    bg.translate(cx, cy);
    bg.rotate(a);
    bg.fillStyle = 'rgba(23, 25, 31, 0.92)';
    bg.strokeStyle = 'rgba(146, 148, 155, 0.28)';
    bg.lineWidth = 1.5;
    bg.fillRect(186, -12, 46, 24);
    bg.strokeRect(186, -12, 46, 24);
    bg.restore();
  }
}
drawChestplateBackground();

// Offscreen WebGL Renderer for the 3D JARVIS Hologram Asset
const glCanvas = document.createElement('canvas');
glCanvas.width = W;
glCanvas.height = H;
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(44, W / H, 0.1, 100);
camera.position.set(0, 0, 5.8);

const renderer = new THREE.WebGLRenderer({
  canvas: glCanvas,
  antialias: true,
  alpha: true,
  powerPreference: 'high-performance',
});
renderer.setSize(W, H, false);
renderer.setPixelRatio(1);
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.15;

const hologram = createJarvisHologram(scene, {
  colorMode: 'cycle',
  quality: 1,
  addLight: true,
});
hologram.setViewport(H, camera.fov);
hologram.group.scale.setScalar(0.88); // sized to sit exactly inside the arc-reactor socket

const clock = new THREE.Clock();
function renderFrame() {
  requestAnimationFrame(renderFrame);
  const dt = Math.min(clock.getDelta(), 0.05);
  const elapsed = clock.elapsedTime;
  hologram.update(elapsed, dt, false);
  renderer.render(scene, camera);

  // Composite 2D chestplate background + 3D JARVIS hologram asset
  ctx.clearRect(0, 0, W, H);
  ctx.drawImage(bgCanvas, 0, 0);
  ctx.drawImage(glCanvas, 0, 0);
}
renderFrame();

// 15-second Live Wallpaper Recorder
const recBtn = document.getElementById('rec-btn') as HTMLButtonElement;
const recStatus = document.getElementById('rec-status')!;

recBtn.addEventListener('click', () => {
  recBtn.disabled = true;
  const stream = compCanvas.captureStream(30);
  const mime = MediaRecorder.isTypeSupported('video/webm;codecs=vp9')
    ? 'video/webm;codecs=vp9'
    : 'video/webm';
  const recorder = new MediaRecorder(stream, { mimeType: mime, videoBitsPerSecond: 10_000_000 });
  const chunks: BlobPart[] = [];
  recorder.ondataavailable = (e) => {
    if (e.data.size > 0) chunks.push(e.data);
  };
  recorder.onstop = () => {
    const blob = new Blob(chunks, { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'jarvis-arc-reactor-wallpaper-15s.webm';
    a.click();
    URL.revokeObjectURL(url);
    recBtn.disabled = false;
    recStatus.textContent = 'Saved jarvis-arc-reactor-wallpaper-15s.webm';
  };

  recorder.start();
  let left = 15;
  recStatus.textContent = `Recording… ${left}s`;
  const iv = setInterval(() => {
    left -= 1;
    if (left > 0) {
      recStatus.textContent = `Recording… ${left}s`;
    } else {
      clearInterval(iv);
      recorder.stop();
      recStatus.textContent = 'Encoding…';
    }
  }, 1000);
});
