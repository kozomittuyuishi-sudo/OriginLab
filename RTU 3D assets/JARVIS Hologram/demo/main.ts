import * as THREE from 'three';
import { createJarvisHologram } from '../source/index';

const host = document.getElementById('canvas-host')!;
const scene = new THREE.Scene();
scene.background = new THREE.Color('#090a0e');

const camera = new THREE.PerspectiveCamera(44, window.innerWidth / window.innerHeight, 0.1, 100);
camera.position.set(0, 0.25, 5.2);

const renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: 'high-performance' });
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.1;
host.appendChild(renderer.domElement);

const hologram = createJarvisHologram(scene, {
  colorMode: 'cycle',
  quality: 1,
  addLight: true,
});
hologram.setViewport(window.innerHeight * renderer.getPixelRatio(), camera.fov);

let speedMult = 1;
let opacityVal = 1;
let glowVal = 1;

// Drag-to-orbit interaction
let dragging = false;
let lastX = 0;
let lastY = 0;
let rotX = 0;
let rotY = 0;

renderer.domElement.addEventListener('pointerdown', (e) => {
  dragging = true;
  lastX = e.clientX;
  lastY = e.clientY;
});
window.addEventListener('pointermove', (e) => {
  if (!dragging) return;
  rotY += (e.clientX - lastX) * 0.008;
  rotX = THREE.MathUtils.clamp(rotX + (e.clientY - lastY) * 0.006, -0.8, 0.8);
  lastX = e.clientX;
  lastY = e.clientY;
});
window.addEventListener('pointerup', () => {
  dragging = false;
});

// UI controls
document.getElementById('mode-btns')?.addEventListener('click', (e) => {
  const btn = (e.target as HTMLElement).closest('button[data-mode]') as HTMLButtonElement | null;
  if (!btn) return;
  const mode = btn.dataset.mode as 'cycle' | 'blue' | 'red';
  hologram.setColorMode(mode);
  document.querySelectorAll('#mode-btns button').forEach((b) => b.classList.remove('is-active'));
  btn.classList.add('is-active');
});

document.getElementById('opacity')?.addEventListener('input', (e) => {
  opacityVal = parseFloat((e.target as HTMLInputElement).value);
  hologram.setPresence(opacityVal, glowVal);
});
document.getElementById('glow')?.addEventListener('input', (e) => {
  glowVal = parseFloat((e.target as HTMLInputElement).value);
  hologram.setPresence(opacityVal, glowVal);
});
document.getElementById('scale')?.addEventListener('input', (e) => {
  const s = parseFloat((e.target as HTMLInputElement).value);
  hologram.group.scale.setScalar(s);
});
document.getElementById('speed')?.addEventListener('input', (e) => {
  speedMult = parseFloat((e.target as HTMLInputElement).value);
});

window.addEventListener('resize', () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
  hologram.setViewport(window.innerHeight * renderer.getPixelRatio(), camera.fov);
});

const clock = new THREE.Clock();
let simTime = 0;
function animate() {
  requestAnimationFrame(animate);
  const dt = Math.min(clock.getDelta(), 0.05) * speedMult;
  simTime += dt;
  hologram.group.rotation.y = THREE.MathUtils.lerp(hologram.group.rotation.y, rotY, 0.08);
  hologram.group.rotation.x = THREE.MathUtils.lerp(hologram.group.rotation.x, rotX, 0.08);
  hologram.update(simTime, dt, false);
  renderer.render(scene, camera);
}
animate();
