# JARVIS Hologram — OriginLab RTU 3D Asset

## 1. Asset Name and Description
**JARVIS Hologram (`Identity Core`)** — A volumetric, multi-layered 3D holographic intelligence sphere built with procedural Three.js geometry and custom GLSL shaders. It features a swirling bright core with heartbeat pulsation, three nested particle shells with noise-driven surface flow, a morphing filament lattice, radial data-pulse spokes, translucent cellular Fresnel shells, tilted orbital arcs, and instanced data fragments.

## 2. Original Source Location
- Repository: `Portfolio-web` (`d:\Projects\Portfolio website`)
- Original file: `src/world/chambers/IdentityCore.ts`

## 3. Implementation Type
**Procedural** — 100% procedural Three.js `BufferGeometry`, `ShaderMaterial`, `InstancedMesh`, `Sprite`, and inline GLSL shaders. No external 3D model files (`.glb`/`.gltf`) or external texture images are used.

## 4. Technology and Dependencies
- `three` (`^0.165.0`)
- TypeScript / ES Modules
- Browser WebGL2 / WebGL1

## 5. How to Run the Standalone Demo
```bash
cd "D:\Projects\OriginLab\RTU 3D assets\JARVIS Hologram\demo"
npm install
npm run dev
```
Then open the printed `localhost` URL in a WebGL-capable browser.

## 6. How to Import and Reuse the Asset
```ts
import * as THREE from 'three';
import { createJarvisHologram } from './source';

const hologram = createJarvisHologram(scene, {
  colorMode: 'cycle', // 'cycle' | 'blue' | 'red'
  quality: 1,         // 0.35..1 particle/geometry density multiplier
  addLight: true,     // attaches an animated PointLight
});

// On resize:
hologram.setViewport(window.innerHeight * renderer.getPixelRatio(), camera.fov);

// Per frame:
hologram.update(elapsedSeconds, deltaSeconds, reducedMotion);

// Cleanup:
hologram.dispose();
```

## 7. Available Configuration Properties
- **Hologram colour**: `options.colorMode` (`'cycle' | 'blue' | 'red'`) and `hologram.setColorMode(mode)`
- **Glow intensity & Opacity**: `hologram.setPresence(opacity, glow)` (`0..1+`)
- **Scale & Rotation**: `hologram.group.scale.setScalar(s)` and `hologram.group.rotation.set(x, y, z)`
- **Animation speed**: Controlled via the `elapsed` and `dt` arguments passed to `hologram.update(elapsed, dt, reducedMotion)`
- **Quality / Density**: `options.quality` (`0.35` to `1.0`)

## 8. External Asset Licensing
No external third-party textures, models, or shaders are used. All procedural geometry and GLSL code are original to `Portfolio-web` and licensed under the MIT License (see `LICENSE`).

## 9. Known Limitations
- Requires a WebGL-capable browser.
- `hologram.setViewport(heightPx, fovDeg)` must be called on initialization and resize so `gl_PointSize` scales accurately.

## Source vs. Reusable Copy
- `Portfolio-web/src/world/chambers/IdentityCore.ts` remains **completely untouched**.
- `OriginLab/RTU 3D assets/JARVIS Hologram/source/JarvisHologram.ts` is a direct copy, paired with `source/index.ts` and the standalone `demo/` harness.
