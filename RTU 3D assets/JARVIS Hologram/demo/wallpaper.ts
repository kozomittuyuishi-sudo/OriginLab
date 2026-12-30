import * as THREE from 'three';
import { createJarvisHologram } from '../source/index';

const W = 3840;
const H = 2160;
const LOOP_DURATION = 20; // seamless 20s loop
const FPS = 60;

// Exact reactor core geometry measured from chestplate-bg.jpg (860x538 -> 3840x2160)
const CX = 1915.09;
const CY = 1066.72;
const SOCKET_R = 654;

const compCanvas = document.getElementById('comp-canvas') as HTMLCanvasElement;
const ctx = compCanvas.getContext('2d')!;
ctx.imageSmoothingEnabled = true;
ctx.imageSmoothingQuality = 'high';

// Pre-rendered stationary 4K chestplate housing with ONLY the central core disk prepared
const bgCanvas = document.createElement('canvas');
bgCanvas.width = W;
bgCanvas.height = H;
const bg = bgCanvas.getContext('2d')!;

let bgReady = false;
const bgImg = new Image();
bgImg.src = '/chestplate-4k.png';
bgImg.onload = () => {
  // Draw stationary 4K upscaled chestplate 1:1 (exact composition preserved)
  bg.drawImage(bgImg, 0, 0, W, H);

  // Replace ONLY the central circular reactor disk (inside metallic bezel)
  const coreGrad = bg.createRadialGradient(CX, CY, 10, CX, CY, SOCKET_R);
  coreGrad.addColorStop(0, '#02060d');
  coreGrad.addColorStop(0.7, '#040a16');
  coreGrad.addColorStop(0.92, '#071426');
  coreGrad.addColorStop(0.985, '#0b223a');
  coreGrad.addColorStop(1, 'rgba(11, 34, 58, 0)');

  bg.save();
  bg.beginPath();
  bg.arc(CX, CY, SOCKET_R, 0, Math.PI * 2);
  bg.fillStyle = coreGrad;
  bg.fill();

  // Inner metallic bezel lip shadow to anchor the core inside the housing
  bg.beginPath();
  bg.arc(CX, CY, SOCKET_R - 4, 0, Math.PI * 2);
  bg.lineWidth = 14;
  bg.strokeStyle = 'rgba(0, 0, 0, 0.78)';
  bg.stroke();
  bg.restore();

  bgReady = true;
};

// Offscreen 4K WebGL Renderer for the 3D JARVIS Hologram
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
renderer.toneMappingExposure = 1.18;

const hologram = createJarvisHologram(scene, {
  colorMode: 'cycle',
  quality: 1,
  addLight: true,
});
hologram.setViewport(H, camera.fov);
// Sub-pixel alignment to exact original reactor center (1915.09, 1066.72) and inner core diameter
hologram.group.position.set(-0.01065, 0.0288, 0);
hologram.group.scale.setScalar(0.84);

function drawCoreHudOverlay(phase: number) {
  const breathe = 0.5 + 0.5 * Math.sin(phase * 2);

  // Clip strictly inside the original reactor core boundary so housing never distorts
  ctx.save();
  ctx.beginPath();
  ctx.arc(CX, CY, SOCKET_R - 6, 0, Math.PI * 2);
  ctx.clip();

  // 1. Subtle cyan rim reflection & breathing illumination around inner core edge
  const innerRim = ctx.createRadialGradient(CX, CY, SOCKET_R * 0.68, CX, CY, SOCKET_R);
  innerRim.addColorStop(0, 'rgba(0, 210, 255, 0)');
  innerRim.addColorStop(0.84, `rgba(0, 215, 255, ${0.12 + breathe * 0.09})`);
  innerRim.addColorStop(1, `rgba(120, 240, 255, ${0.22 + breathe * 0.12})`);
  ctx.globalCompositeOperation = 'screen';
  ctx.fillStyle = innerRim;
  ctx.fillRect(CX - SOCKET_R, CY - SOCKET_R, SOCKET_R * 2, SOCKET_R * 2);

  // 2. Fine circular circuit arcs with red and cyan energy pulses
  ctx.translate(CX, CY);
  ctx.lineWidth = 2.5;
  ctx.strokeStyle = 'rgba(0, 220, 255, 0.36)';
  ctx.beginPath();
  ctx.arc(0, 0, SOCKET_R - 36, 0, Math.PI * 2);
  ctx.stroke();

  // Travelling cyan & red pulses along inner track
  for (let i = 0; i < 2; i++) {
    const a = phase + i * Math.PI;
    ctx.beginPath();
    ctx.arc(0, 0, SOCKET_R - 36, a, a + 0.45);
    ctx.strokeStyle = i === 0 ? 'rgba(0, 240, 255, 0.9)' : 'rgba(239, 68, 68, 0.85)';
    ctx.lineWidth = 4;
    ctx.stroke();
  }

  // Inner red accent arcs matching JARVIS reference
  ctx.beginPath();
  ctx.arc(0, 0, 145, -phase * 2, -phase * 2 + 1.3);
  ctx.strokeStyle = 'rgba(239, 68, 68, 0.72)';
  ctx.lineWidth = 3;
  ctx.stroke();
  ctx.beginPath();
  ctx.arc(0, 0, 145, -phase * 2 + Math.PI, -phase * 2 + Math.PI + 1.3);
  ctx.stroke();

  // 3. Restrained holographic scanlines inside the core
  ctx.fillStyle = 'rgba(150, 225, 255, 0.025)';
  const scanOff = ((phase / (Math.PI * 2)) * 20) % 10;
  for (let y = -SOCKET_R + scanOff; y < SOCKET_R; y += 10) {
    ctx.fillRect(-SOCKET_R, y, SOCKET_R * 2, 1.5);
  }

  // 4. Clearly visible centered [ J A R V I S ] bracketed holographic title
  ctx.globalCompositeOperation = 'source-over';
  const bw = 162;
  const bh = 34;
  ctx.fillStyle = 'rgba(4, 10, 20, 0.88)';
  ctx.fillRect(-bw, -bh, bw * 2, bh * 2);

  ctx.strokeStyle = `rgba(180, 235, 255, ${0.72 + breathe * 0.25})`;
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  // Left bracket
  ctx.moveTo(-bw + 16, -bh);
  ctx.lineTo(-bw, -bh);
  ctx.lineTo(-bw, bh);
  ctx.lineTo(-bw + 16, bh);
  // Right bracket
  ctx.moveTo(bw - 16, -bh);
  ctx.lineTo(bw, -bh);
  ctx.lineTo(bw, bh);
  ctx.lineTo(bw - 16, bh);
  ctx.stroke();

  ctx.font = '600 38px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillStyle = `rgba(242, 250, 255, ${0.94 + breathe * 0.06})`;
  ctx.shadowColor = 'rgba(0, 215, 255, 0.9)';
  ctx.shadowBlur = 14;
  ctx.fillText('J A R V I S', 0, 1);

  ctx.restore();
}

const clock = new THREE.Clock();
function renderFrame() {
  requestAnimationFrame(renderFrame);
  const dt = Math.min(clock.getDelta(), 0.05);
  const elapsed = clock.elapsedTime;
  const loopT = elapsed % LOOP_DURATION;
  const phase = (loopT / LOOP_DURATION) * Math.PI * 2;

  hologram.update(elapsed, dt, false);
  renderer.render(scene, camera);

  // Draw completely stationary 4K housing + clipped centered 3D JARVIS hologram + core HUD
  ctx.clearRect(0, 0, W, H);
  if (bgReady) {
    ctx.drawImage(bgCanvas, 0, 0);
  }
  ctx.save();
  ctx.beginPath();
  ctx.arc(CX, CY, SOCKET_R - 4, 0, Math.PI * 2);
  ctx.clip();
  ctx.drawImage(glCanvas, 0, 0);
  ctx.restore();

  drawCoreHudOverlay(phase);
}
renderFrame();

// 20-second 4K 60fps Live Wallpaper Recorder
const recBtn = document.getElementById('rec-btn') as HTMLButtonElement;
const recStatus = document.getElementById('rec-status')!;

recBtn.addEventListener('click', () => {
  recBtn.disabled = true;
  const stream = compCanvas.captureStream(FPS);
  const mime = MediaRecorder.isTypeSupported('video/webm;codecs=vp9')
    ? 'video/webm;codecs=vp9'
    : 'video/webm';
  const recorder = new MediaRecorder(stream, { mimeType: mime, videoBitsPerSecond: 30_000_000 });
  const chunks: BlobPart[] = [];
  recorder.ondataavailable = (e) => {
    if (e.data.size > 0) chunks.push(e.data);
  };
  recorder.onstop = () => {
    const blob = new Blob(chunks, { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'jarvis-reactor-exact-4k-60fps-20s.webm';
    a.click();
    URL.revokeObjectURL(url);
    recBtn.disabled = false;
    recStatus.textContent = 'Saved jarvis-reactor-exact-4k-60fps-20s.webm';
  };

  recorder.start();
  let left = LOOP_DURATION;
  recStatus.textContent = `Recording 4K 60fps… ${left}s`;
  const iv = setInterval(() => {
    left -= 1;
    if (left > 0) {
      recStatus.textContent = `Recording 4K 60fps… ${left}s`;
    } else {
      clearInterval(iv);
      recorder.stop();
      recStatus.textContent = 'Encoding…';
    }
  }, 1000);
});
