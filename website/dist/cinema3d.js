/**
 * AniBR — Self-Contained 3D Japanese Anime Stage & Holographic Spring Engine
 * Zero external dependencies. GPU-smooth high-DPI 3D perspective projection,
 * IntersectionObserver offscreen pause, and prefers-reduced-motion support.
 */
(() => {
  'use strict';

  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

  /* =========================================================================
     1. HERO 3D JAPANESE ANIME STAGE (Torii Gate, Cyber-Grid, Sakura & Embers)
     ========================================================================= */
  class AnimeCinemaStage3D {
    constructor(canvas) {
      this.canvas = canvas;
      this.ctx = canvas.getContext('2d', { alpha: true });
      if (!this.ctx) return;

      this.width = 0;
      this.height = 0;
      this.dpr = 1;
      this.running = false;
      this.inView = true;
      this.rafId = 0;
      this.time = 0;
      this.lastTs = 0;

      // Smooth spring camera state
      this.mouseX = 0;
      this.mouseY = 0;
      this.camX = 0;
      this.camY = 0;
      this.scrollNorm = 0;
      this.camScroll = 0;

      // Scene entities
      this.petals = [];
      this.embers = [];
      this.skyline = [];
      this.stars = [];
      this.portalSlot = document.getElementById('hero-portal-slot');
      this.slot = null;

      this.initSceneData();
      this.resize();
      this.bindEvents();

      // Always render at least one crisp frame immediately (also covers reduced motion)
      this.renderFrame(0);

      if (!prefersReducedMotion.matches) {
        this.start();
      }
    }

    initSceneData() {
      const compact = window.innerWidth < 768;
      const petalCount = compact ? 24 : 46;
      const emberCount = compact ? 28 : 54;
      const starCount = compact ? 36 : 75;

      // Distant stars in upper obsidian sky
      this.stars = Array.from({ length: starCount }, () => ({
        x: (Math.random() - 0.5) * 2.2,
        y: -0.08 - Math.random() * 0.92,
        r: 0.6 + Math.random() * 1.4,
        phase: Math.random() * Math.PI * 2,
        hue: Math.random() > 0.72 ? '#00e5ff' : Math.random() > 0.45 ? '#ffd6e5' : '#d6c9ff'
      }));

      // Neo-Tokyo cyber skyline silhouette along the horizon
      this.skyline = [];
      for (let i = -14; i <= 14; i++) {
        if (Math.abs(i) <= 2) continue; // Keep center clear for Torii Gate & Eclipse
        const h = 0.06 + Math.random() * 0.16 + (Math.abs(i) > 7 ? 0.05 : 0);
        const w = 0.036 + Math.random() * 0.042;
        const x = i * 0.072 + (Math.random() - 0.5) * 0.015;
        const accent = Math.random() > 0.55 ? '#ff2a5f' : Math.random() > 0.4 ? '#00e5ff' : '#6d4aff';
        const windows = Array.from({ length: Math.floor(3 + Math.random() * 6) }, () => ({
          rx: 0.16 + Math.random() * 0.68,
          ry: 0.12 + Math.random() * 0.72,
          on: Math.random() > 0.35
        }));
        this.skyline.push({ x, w, h, accent, windows });
      }

      // 3D Sakura Petals (桜) drifting in Z-depth
      this.petals = Array.from({ length: petalCount }, () => this.createPetal(true));

      // Luminous spirit embers rising through the shrine gate
      this.embers = Array.from({ length: emberCount }, () => this.createEmber(true));
    }

    createPetal(randomZ) {
      return {
        x: (Math.random() - 0.5) * 18,
        y: -4.5 + Math.random() * 8.5,
        z: randomZ ? 1.8 + Math.random() * 18 : 16 + Math.random() * 6,
        vx: -0.32 - Math.random() * 0.52,
        vy: 0.18 + Math.random() * 0.34,
        vz: -0.85 - Math.random() * 1.15,
        rot: Math.random() * Math.PI * 2,
        rotSpeed: (Math.random() - 0.5) * 2.2,
        tumble: Math.random() * Math.PI * 2,
        tumbleSpeed: 1.4 + Math.random() * 2.1,
        size: 0.14 + Math.random() * 0.16,
        tone: Math.random() > 0.35 ? 'pink' : 'crimson'
      };
    }

    createEmber(randomY) {
      const palette = ['#ff2a5f', '#6d4aff', '#00e5ff', '#f59e0b'];
      return {
        x: (Math.random() - 0.5) * 14,
        y: randomY ? -2.8 + Math.random() * 6.5 : 3.2 + Math.random() * 1.5,
        z: 2.2 + Math.random() * 16,
        vx: (Math.random() - 0.5) * 0.25,
        vy: -0.35 - Math.random() * 0.55,
        phase: Math.random() * Math.PI * 2,
        size: 0.035 + Math.random() * 0.055,
        color: palette[Math.floor(Math.random() * palette.length)]
      };
    }

    measureSlot() {
      if (!this.portalSlot) {
        this.slot = null;
        return;
      }
      const cRect = this.canvas.getBoundingClientRect();
      const sRect = this.portalSlot.getBoundingClientRect();
      if (sRect.width > 10 && sRect.height > 10 && cRect.width > 10 && cRect.height > 10) {
        this.slot = {
          cx: sRect.left - cRect.left + sRect.width * 0.5,
          top: sRect.top - cRect.top,
          bottom: sRect.bottom - cRect.top,
          width: sRect.width,
          height: sRect.height
        };
      } else {
        this.slot = null;
      }
    }

    resize() {
      const rect = this.canvas.getBoundingClientRect();
      this.width = Math.max(1, Math.round(rect.width || window.innerWidth));
      this.height = Math.max(1, Math.round(rect.height || 760));
      this.dpr = Math.min(window.devicePixelRatio || 1, 2);

      this.canvas.width = Math.round(this.width * this.dpr);
      this.canvas.height = Math.round(this.height * this.dpr);
      this.ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);

      this.measureSlot();

      if (!this.running) {
        this.renderFrame(0);
      }
    }

    bindEvents() {
      const onPointerMove = (e) => {
        const nx = (e.clientX / Math.max(1, window.innerWidth)) * 2 - 1;
        const ny = (e.clientY / Math.max(1, window.innerHeight)) * 2 - 1;
        this.mouseX = Math.max(-1, Math.min(1, nx));
        this.mouseY = Math.max(-1, Math.min(1, ny));
      };

      const onScroll = () => {
        const maxScroll = Math.max(400, this.height);
        this.scrollNorm = Math.max(0, Math.min(1.4, window.scrollY / maxScroll));
      };

      window.addEventListener('pointermove', onPointerMove, { passive: true });
      window.addEventListener('scroll', onScroll, { passive: true });
      window.addEventListener('resize', () => this.resize(), { passive: true });

      if ('ResizeObserver' in window) {
        const ro = new ResizeObserver(() => {
          this.measureSlot();
          if (!this.running) {
            this.renderFrame(0);
          }
        });
        ro.observe(this.canvas);
        if (this.portalSlot) {
          ro.observe(this.portalSlot);
        }
      }

      if (document.fonts && document.fonts.ready) {
        document.fonts.ready.then(() => {
          this.measureSlot();
          if (!this.running) {
            this.renderFrame(0);
          }
        });
      }

      if ('IntersectionObserver' in window) {
        const observer = new IntersectionObserver(
          (entries) => {
            const visible = entries.some((entry) => entry.isIntersecting);
            this.inView = visible;
            if (visible && !prefersReducedMotion.matches) {
              this.start();
            } else {
              this.stop();
            }
          },
          { threshold: 0.02 }
        );
        observer.observe(this.canvas);
      }

      document.addEventListener('visibilitychange', () => {
        if (document.hidden) {
          this.stop();
        } else if (this.inView && !prefersReducedMotion.matches) {
          this.start();
        }
      });

      const onMotionChange = () => {
        if (prefersReducedMotion.matches) {
          this.stop();
          this.renderFrame(0);
        } else if (this.inView) {
          this.start();
        }
      };
      if (prefersReducedMotion.addEventListener) {
        prefersReducedMotion.addEventListener('change', onMotionChange);
      }
    }

    start() {
      if (this.running) return;
      this.running = true;
      this.lastTs = performance.now();
      const tick = (ts) => {
        if (!this.running) return;
        const dt = Math.min(0.05, Math.max(0.001, (ts - this.lastTs) / 1000));
        this.lastTs = ts;
        this.time += dt;
        this.renderFrame(dt);
        this.rafId = requestAnimationFrame(tick);
      };
      this.rafId = requestAnimationFrame(tick);
    }

    stop() {
      this.running = false;
      if (this.rafId) {
        cancelAnimationFrame(this.rafId);
        this.rafId = 0;
      }
    }

    // True 3D perspective camera projection
    project(x, y, z, fov, cx, cy, lockDepth = false) {
      const depth = lockDepth ? z : z - this.camScroll * 0.45;
      if (depth <= 0.35) return null;
      const scale = fov / depth;
      return {
        x: cx + (x - this.camX) * scale,
        y: cy + (y - this.camY) * scale,
        scale,
        depth
      };
    }

    renderFrame(dt) {
      const ctx = this.ctx;
      const w = this.width;
      const h = this.height;
      if (w < 2 || h < 2) return;

      if (prefersReducedMotion.matches) {
        this.camX = 0;
        this.camY = 0;
        this.camScroll = 0;
      } else {
        // Smooth spring damping on camera
        const lerp = dt > 0 ? Math.min(1, dt * 5.2) : 1;
        this.camX += (this.mouseX * 0.65 - this.camX) * lerp;
        this.camY += (this.mouseY * 0.3 - this.camY) * lerp;
        this.camScroll += (this.scrollNorm - this.camScroll) * lerp;
      }

      if (!this.slot && this.portalSlot) {
        this.measureSlot();
      }

      let horizonY;
      let centerX;
      let fov;

      if (this.slot) {
        const scale = Math.min((this.slot.width * 0.88) / 6.7, (this.slot.height * 0.84) / 5.75);
        fov = Math.max(120, scale * 8.4);
        const maxShiftX = Math.min(14, this.slot.width * 0.025);
        const maxShiftY = Math.min(10, this.slot.height * 0.025);
        const scrollShiftY = Math.min(18, this.camScroll * 16);
        centerX = this.slot.cx - this.camX * maxShiftX;
        horizonY = this.slot.top + this.slot.height * 0.55 - this.camY * maxShiftY - scrollShiftY;
      } else {
        horizonY = h * 0.62 - this.camY * 22 - this.camScroll * 38;
        centerX = (w >= 960 ? w * 0.56 : w * 0.5) - this.camX * 26;
        fov = Math.min(w, h) * 0.88;
      }

      ctx.clearRect(0, 0, w, h);

      this.drawSkyAndEclipse(ctx, w, h, centerX, horizonY, fov);
      this.drawStars(ctx, w, h, centerX, horizonY);
      this.drawSkyline(ctx, w, h, centerX, horizonY);
      this.drawCyberGrid(ctx, w, h, centerX, horizonY, fov);
      this.drawToriiGate3D(ctx, centerX, horizonY, fov);
      this.updateAndDrawEmbers(ctx, dt, centerX, horizonY, fov);
      this.updateAndDrawPetals(ctx, dt, centerX, horizonY, fov);
    }

    drawSkyAndEclipse(ctx, w, h, cx, hy, fov) {
      // Deep obsidian-to-indigo sky gradient
      const sky = ctx.createLinearGradient(0, 0, 0, h);
      sky.addColorStop(0, '#05050b');
      sky.addColorStop(0.45, '#0b0918');
      sky.addColorStop(0.68, '#170c26');
      sky.addColorStop(1, '#06060d');
      ctx.fillStyle = sky;
      ctx.fillRect(0, 0, w, h);

      // Luminous Crimson & Violet Anime Horizon Bloom
      const auraRadius = Math.max(w, h) * 0.56;
      const bloom = ctx.createRadialGradient(cx, hy - 18, 12, cx, hy - 18, auraRadius);
      bloom.addColorStop(0, 'rgba(255, 42, 95, 0.34)');
      bloom.addColorStop(0.28, 'rgba(109, 74, 255, 0.24)');
      bloom.addColorStop(0.6, 'rgba(0, 229, 255, 0.06)');
      bloom.addColorStop(1, 'rgba(6, 6, 13, 0)');
      ctx.fillStyle = bloom;
      ctx.fillRect(0, 0, w, h);

      // Stylized Neo-Tokyo Crimson Eclipse Sun behind Torii Gate
      const sunR = this.slot
        ? Math.min(this.slot.width * 0.24, this.slot.height * 0.23, fov * 0.21)
        : Math.min(w, h) * 0.145;
      const sunY = hy - sunR * 0.62;
      ctx.save();
      const sunGrad = ctx.createLinearGradient(cx, sunY - sunR, cx, sunY + sunR);
      sunGrad.addColorStop(0, 'rgba(255, 195, 113, 0.92)');
      sunGrad.addColorStop(0.45, 'rgba(255, 42, 95, 0.85)');
      sunGrad.addColorStop(1, 'rgba(109, 74, 255, 0.25)');
      ctx.beginPath();
      ctx.arc(cx, sunY, sunR, 0, Math.PI * 2);
      ctx.fillStyle = sunGrad;
      ctx.shadowColor = 'rgba(255, 42, 95, 0.65)';
      ctx.shadowBlur = 42;
      ctx.fill();

      // Anime retro-future horizontal slices cutting the lower eclipse
      ctx.shadowBlur = 0;
      ctx.fillStyle = 'rgba(11, 9, 24, 0.72)';
      for (let i = 0; i < 5; i++) {
        const sliceY = sunY + sunR * (0.2 + i * 0.16);
        const sliceH = 2.2 + i * 1.4;
        ctx.fillRect(cx - sunR - 4, sliceY, sunR * 2 + 8, sliceH);
      }
      ctx.restore();
    }

    drawStars(ctx, w, h, cx, hy) {
      ctx.save();
      for (const s of this.stars) {
        const sx = cx + s.x * w * 0.55;
        const sy = hy + s.y * hy * 0.95;
        if (sx < -5 || sx > w + 5 || sy < -5 || sy > hy - 6) continue;
        const twinkle = 0.35 + 0.65 * (0.5 + 0.5 * Math.sin(this.time * 1.9 + s.phase));
        ctx.globalAlpha = twinkle * 0.75;
        ctx.fillStyle = s.hue;
        ctx.beginPath();
        ctx.arc(sx, sy, s.r, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }

    drawSkyline(ctx, w, h, cx, hy) {
      ctx.save();
      const span = Math.max(w, 960);
      for (const b of this.skyline) {
        const bx = cx + b.x * span;
        const bw = b.w * span;
        const bh = b.h * h;
        const by = hy - bh;
        if (bx + bw < -20 || bx > w + 20) continue;

        ctx.fillStyle = 'rgba(11, 10, 22, 0.88)';
        ctx.fillRect(bx, by, bw, bh + 2);

        // Subtle neon roof edge
        ctx.fillStyle = b.accent;
        ctx.globalAlpha = 0.42;
        ctx.fillRect(bx, by, bw, 1.5);

        // Tiny cyber windows
        ctx.globalAlpha = 0.24;
        for (const win of b.windows) {
          if (!win.on) continue;
          ctx.fillRect(bx + win.rx * bw, by + win.ry * bh, 2.5, 4);
        }
        ctx.globalAlpha = 1;
      }
      ctx.restore();
    }

    drawCyberGrid(ctx, w, h, cx, hy, fov) {
      ctx.save();
      // Floor base gradient
      const floorGrad = ctx.createLinearGradient(0, hy, 0, h);
      floorGrad.addColorStop(0, 'rgba(20, 12, 38, 0.94)');
      floorGrad.addColorStop(0.45, 'rgba(9, 8, 20, 0.97)');
      floorGrad.addColorStop(1, '#06060d');
      ctx.fillStyle = floorGrad;
      ctx.fillRect(0, hy, w, h - hy + 4);

      const floorY = 2.45;
      const zMin = 1.4;
      const zMax = 28;
      const scrollZ = (this.time * 1.85) % 1.4;

      // Clip cleanly below horizon
      ctx.beginPath();
      ctx.rect(0, hy, w, h - hy + 2);
      ctx.clip();

      // Longitudinal perspective rays
      ctx.lineWidth = 1;
      for (let gx = -18; gx <= 18; gx += 1.5) {
        const near = this.project(gx, floorY, zMin, fov, cx, hy);
        const far = this.project(gx, floorY, zMax, fov, cx, hy);
        if (!near || !far) continue;

        const isCenterPath = Math.abs(gx) <= 2.2;
        const grad = ctx.createLinearGradient(far.x, far.y, near.x, near.y);
        if (isCenterPath) {
          grad.addColorStop(0, 'rgba(255, 42, 95, 0.08)');
          grad.addColorStop(0.5, 'rgba(255, 42, 95, 0.42)');
          grad.addColorStop(1, 'rgba(0, 229, 255, 0.28)');
        } else {
          grad.addColorStop(0, 'rgba(109, 74, 255, 0.03)');
          grad.addColorStop(0.5, 'rgba(109, 74, 255, 0.22)');
          grad.addColorStop(1, 'rgba(255, 42, 95, 0.18)');
        }
        ctx.strokeStyle = grad;
        ctx.beginPath();
        ctx.moveTo(far.x, far.y);
        ctx.lineTo(near.x, near.y);
        ctx.stroke();
      }

      // Horizontal depth rings gliding forward
      for (let i = 0; i < 20; i++) {
        const z = zMax - ((i * 1.4 + scrollZ) % (zMax - zMin));
        if (z <= zMin) continue;
        const pL = this.project(-20, floorY, z, fov, cx, hy);
        const pR = this.project(20, floorY, z, fov, cx, hy);
        if (!pL || !pR) continue;

        const alpha = Math.max(0.03, Math.min(0.45, (1 - (z - zMin) / (zMax - zMin)) * 0.5));
        const pulse = Math.sin(this.time * 2.4 - z * 0.45) > 0.72;
        ctx.strokeStyle = pulse
          ? `rgba(0, 229, 255, ${alpha * 1.15})`
          : `rgba(137, 85, 255, ${alpha})`;
        ctx.beginPath();
        ctx.moveTo(0, pL.y);
        ctx.lineTo(w, pR.y);
        ctx.stroke();
      }

      // Glowing neon horizon seam
      const seam = ctx.createLinearGradient(0, hy, w, hy);
      seam.addColorStop(0, 'rgba(109, 74, 255, 0)');
      seam.addColorStop(0.28, 'rgba(109, 74, 255, 0.55)');
      seam.addColorStop(0.55, 'rgba(255, 42, 95, 0.85)');
      seam.addColorStop(0.8, 'rgba(0, 229, 255, 0.45)');
      seam.addColorStop(1, 'rgba(0, 229, 255, 0)');
      ctx.strokeStyle = seam;
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.moveTo(0, hy + 0.5);
      ctx.lineTo(w, hy + 0.5);
      ctx.stroke();

      ctx.restore();
    }

    drawToriiGate3D(ctx, cx, hy, fov) {
      const z = 8.4;
      const floorY = 2.45;
      const pBaseL = this.project(-2.35, floorY, z, fov, cx, hy, true);
      const pBaseR = this.project(2.35, floorY, z, fov, cx, hy, true);
      const pTopL = this.project(-2.1, -2.55, z, fov, cx, hy, true);
      const pTopR = this.project(2.1, -2.55, z, fov, cx, hy, true);
      if (!pBaseL || !pBaseR || !pTopL || !pTopR) return;

      const s = pBaseL.scale;
      const pillarW = Math.max(6, 0.34 * s);
      const nukiY = pTopL.y + (pBaseL.y - pTopL.y) * 0.22;
      const kasagiY = pTopL.y;
      const spanW = pTopR.x - pTopL.x;
      const midX = (pTopL.x + pTopR.x) * 0.5;

      const drawGateGeometry = (isReflection) => {
        ctx.save();
        if (isReflection) {
          ctx.translate(0, pBaseL.y * 2);
          ctx.scale(1, -0.42);
          ctx.globalAlpha = 0.22;
        }

        const fillGrad = ctx.createLinearGradient(midX, kasagiY - 30, midX, pBaseL.y);
        fillGrad.addColorStop(0, '#1e0b1f');
        fillGrad.addColorStop(0.55, '#13091a');
        fillGrad.addColorStop(1, '#090612');

        const rimColor = isReflection ? 'rgba(255, 42, 95, 0.55)' : 'rgba(255, 42, 95, 0.92)';
        ctx.fillStyle = fillGrad;
        ctx.strokeStyle = rimColor;
        ctx.lineWidth = Math.max(1.2, 0.032 * s);
        ctx.shadowColor = isReflection ? 'rgba(109, 74, 255, 0.35)' : 'rgba(255, 42, 95, 0.72)';
        ctx.shadowBlur = isReflection ? 12 : 24;

        // Left & right tapered hashira pillars
        const drawPillar = (bx, tx) => {
          ctx.beginPath();
          ctx.moveTo(tx - pillarW * 0.44, kasagiY);
          ctx.lineTo(tx + pillarW * 0.44, kasagiY);
          ctx.lineTo(bx + pillarW * 0.56, pBaseL.y);
          ctx.lineTo(bx - pillarW * 0.56, pBaseL.y);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();

          // Kamebara stone pedestal base
          ctx.fillStyle = '#0c0816';
          ctx.fillRect(bx - pillarW * 0.76, pBaseL.y - pillarW * 0.95, pillarW * 1.52, pillarW * 0.95);
          ctx.fillStyle = fillGrad;
        };

        drawPillar(pBaseL.x, pTopL.x);
        drawPillar(pBaseR.x, pTopR.x);

        // Nuki lower horizontal crossbeam extending past pillars
        const nukiH = pillarW * 0.68;
        const nukiOverhang = spanW * 0.16;
        ctx.beginPath();
        ctx.roundRect(pTopL.x - nukiOverhang, nukiY, spanW + nukiOverhang * 2, nukiH, 3);
        ctx.fill();
        ctx.stroke();

        // Central gakuzuka tablet
        const tabW = pillarW * 0.95;
        const tabH = nukiY - kasagiY;
        ctx.beginPath();
        ctx.rect(midX - tabW * 0.5, kasagiY + pillarW * 0.25, tabW, tabH);
        ctx.fill();
        ctx.stroke();

        // Kasagi curved Japanese top lintel with upturned eaves
        const kasagiOverhang = spanW * 0.25;
        const eaveLift = pillarW * 0.95;
        const lintelH = pillarW * 0.9;
        const leftX = pTopL.x - kasagiOverhang;
        const rightX = pTopR.x + kasagiOverhang;

        ctx.beginPath();
        ctx.moveTo(leftX - pillarW * 0.25, kasagiY - eaveLift);
        ctx.quadraticCurveTo(midX, kasagiY + lintelH * 0.35, rightX + pillarW * 0.25, kasagiY - eaveLift);
        ctx.lineTo(rightX - pillarW * 0.1, kasagiY + lintelH * 0.7);
        ctx.quadraticCurveTo(midX, kasagiY + lintelH * 1.15, leftX + pillarW * 0.1, kasagiY + lintelH * 0.7);
        ctx.closePath();
        ctx.fill();
        ctx.stroke();

        // Electric Violet secondary inner neon highlight
        if (!isReflection) {
          ctx.shadowColor = 'rgba(109, 74, 255, 0.8)';
          ctx.shadowBlur = 16;
          ctx.strokeStyle = 'rgba(155, 114, 255, 0.75)';
          ctx.lineWidth = 1.2;
          ctx.beginPath();
          ctx.moveTo(pTopL.x - nukiOverhang * 0.85, nukiY + nukiH * 0.5);
          ctx.lineTo(pTopR.x + nukiOverhang * 0.85, nukiY + nukiH * 0.5);
          ctx.stroke();
        }

        ctx.restore();
      };

      // Draw wet floor reflection first, then solid 3D gate
      drawGateGeometry(true);
      drawGateGeometry(false);
    }

    updateAndDrawEmbers(ctx, dt, cx, hy, fov) {
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      for (const e of this.embers) {
        if (dt > 0) {
          e.y += e.vy * dt;
          e.x += (e.vx + Math.sin(this.time * 1.4 + e.phase) * 0.18) * dt;
          if (e.y < -4.2) {
            Object.assign(e, this.createEmber(false));
          }
        }
        const p = this.project(e.x, e.y, e.z, fov, cx, hy);
        if (!p) continue;
        const r = Math.max(1.1, e.size * p.scale);
        const alpha = Math.max(0.08, Math.min(0.85, (1 - p.depth / 20) * (0.65 + 0.35 * Math.sin(this.time * 3 + e.phase))));
        ctx.globalAlpha = alpha;
        ctx.fillStyle = e.color;
        ctx.beginPath();
        ctx.arc(p.x, p.y, r, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }

    updateAndDrawPetals(ctx, dt, cx, hy, fov) {
      ctx.save();
      // Sort back-to-front by Z for clean 3D depth layering
      this.petals.sort((a, b) => b.z - a.z);

      for (const pt of this.petals) {
        if (dt > 0) {
          pt.x += (pt.vx + Math.sin(this.time * 1.1 + pt.tumble) * 0.28) * dt;
          pt.y += pt.vy * dt;
          pt.z += pt.vz * dt;
          pt.rot += pt.rotSpeed * dt;
          pt.tumble += pt.tumbleSpeed * dt;

          if (pt.z < 1.2 || pt.y > 4.6 || pt.x < -12) {
            Object.assign(pt, this.createPetal(false));
            pt.x = -3 + Math.random() * 14;
            pt.y = -4.5 + Math.random() * 4.5;
          }
        }

        const p = this.project(pt.x, pt.y, pt.z, fov, cx, hy);
        if (!p) continue;
        const size = Math.max(2.6, Math.min(18, pt.size * p.scale));
        const depthFade = Math.max(0.15, Math.min(0.92, 1 - (p.depth - 1.2) / 21));
        const squash = 0.35 + 0.65 * Math.abs(Math.cos(pt.tumble));

        ctx.save();
        ctx.translate(p.x, p.y);
        ctx.rotate(pt.rot);
        ctx.scale(1, squash);
        ctx.globalAlpha = depthFade;

        const grad = ctx.createLinearGradient(-size, -size * 0.5, size, size * 0.5);
        if (pt.tone === 'pink') {
          grad.addColorStop(0, '#ffd1e3');
          grad.addColorStop(0.6, '#ff6fa3');
          grad.addColorStop(1, '#ff2a5f');
        } else {
          grad.addColorStop(0, '#ff8fb8');
          grad.addColorStop(0.55, '#ff2a5f');
          grad.addColorStop(1, '#8c1d52');
        }

        ctx.fillStyle = grad;
        ctx.beginPath();
        ctx.moveTo(0, -size * 0.55);
        ctx.bezierCurveTo(size * 0.85, -size * 0.75, size * 1.05, size * 0.45, 0, size * 0.75);
        ctx.bezierCurveTo(-size * 1.05, size * 0.45, -size * 0.85, -size * 0.75, 0, -size * 0.55);
        ctx.closePath();
        ctx.fill();
        ctx.restore();
      }
      ctx.restore();
    }
  }

  /* =========================================================================
     2. INTERACTIVE 3D HOLOGRAPHIC ANIBR DISPLAY (Spring Physics + Sheen)
     ========================================================================= */
  function initHolographicDisplay() {
    const stage = document.getElementById('holo-stage');
    const card = document.getElementById('holo-card');
    if (!stage || !card) return;

    const badges = [...card.querySelectorAll('.hud-badge')];
    let targetRx = 0;
    let targetRy = 0;
    let curRx = 0;
    let curRy = 0;
    let targetMx = 50;
    let targetMy = 35;
    let curMx = 50;
    let curMy = 35;
    let active = false;
    let rafId = 0;

    const animate = () => {
      curRx += (targetRx - curRx) * 0.12;
      curRy += (targetRy - curRy) * 0.12;
      curMx += (targetMx - curMx) * 0.14;
      curMy += (targetMy - curMy) * 0.14;

      card.style.setProperty('--rx', `${curRx.toFixed(2)}deg`);
      card.style.setProperty('--ry', `${curRy.toFixed(2)}deg`);
      card.style.setProperty('--mx', `${curMx.toFixed(1)}%`);
      card.style.setProperty('--my', `${curMy.toFixed(1)}%`);

      for (const badge of badges) {
        const depth = Number(badge.dataset.depth || 1);
        const bx = (curRy * 0.9 * depth).toFixed(2);
        const by = (-curRx * 0.9 * depth).toFixed(2);
        badge.style.setProperty('--bx', `${bx}px`);
        badge.style.setProperty('--by', `${by}px`);
      }

      const settled =
        !active &&
        Math.abs(targetRx - curRx) < 0.04 &&
        Math.abs(targetRy - curRy) < 0.04;

      if (!settled) {
        rafId = requestAnimationFrame(animate);
      } else {
        rafId = 0;
      }
    };

    const kick = () => {
      if (!rafId && !prefersReducedMotion.matches) {
        rafId = requestAnimationFrame(animate);
      }
    };

    stage.addEventListener('pointerenter', () => {
      if (prefersReducedMotion.matches || window.innerWidth < 900) return;
      active = true;
      kick();
    });

    stage.addEventListener('pointermove', (e) => {
      if (prefersReducedMotion.matches || window.innerWidth < 900) return;
      const rect = card.getBoundingClientRect();
      if (rect.width < 1 || rect.height < 1) return;
      const px = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
      const py = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
      targetRy = (px - 0.5) * 14;
      targetRx = (0.5 - py) * 11;
      targetMx = px * 100;
      targetMy = py * 100;
      active = true;
      kick();
    });

    stage.addEventListener('pointerleave', () => {
      active = false;
      targetRx = 0;
      targetRy = 0;
      targetMx = 50;
      targetMy = 35;
      kick();
    });

    // Screen switcher pills inside the 3D display
    const pills = [...stage.querySelectorAll('.holo-pill')];
    const imgA = document.getElementById('holo-img-a');
    const imgB = document.getElementById('holo-img-b');
    const titleEl = document.getElementById('holo-screen-title');
    let frontIsA = true;

    const resetTransform = () => {
      active = false;
      targetRx = 0;
      targetRy = 0;
      curRx = 0;
      curRy = 0;
      targetMx = 50;
      targetMy = 35;
      curMx = 50;
      curMy = 35;
      if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
      card.style.setProperty('--rx', '0deg');
      card.style.setProperty('--ry', '0deg');
      card.style.setProperty('--mx', '50%');
      card.style.setProperty('--my', '35%');
      for (const badge of badges) {
        badge.style.setProperty('--bx', '0px');
        badge.style.setProperty('--by', '0px');
      }
    };

    if (prefersReducedMotion.addEventListener) {
      prefersReducedMotion.addEventListener('change', () => {
        if (prefersReducedMotion.matches) {
          resetTransform();
        }
      });
    }

    pills.forEach((pill) => {
      pill.addEventListener('click', () => {
        const isWelcome = pill.dataset.holoMode === 'welcome';
        if (pill.classList.contains('active')) {
          if (isWelcome && window.__anibrWelcomePreview) {
            window.__anibrWelcomePreview.replay();
          }
          return;
        }
        pills.forEach((p) => {
          const isMatch = p === pill;
          p.classList.toggle('active', isMatch);
          p.setAttribute('aria-pressed', String(isMatch));
        });

        const src = pill.dataset.holoSrc;
        const alt = pill.dataset.holoAlt || '';
        const title = pill.dataset.holoTitle || 'AniBR';

        if (titleEl) titleEl.textContent = title;
        if (imgA && imgB && src) {
          const nextImg = frontIsA ? imgB : imgA;
          const prevImg = frontIsA ? imgA : imgB;

          nextImg.src = src;
          nextImg.alt = alt;
          nextImg.removeAttribute('aria-hidden');
          prevImg.setAttribute('aria-hidden', 'true');

          nextImg.classList.add('is-visible');
          prevImg.classList.remove('is-visible');
          frontIsA = !frontIsA;
        }

        if (window.__anibrWelcomePreview) {
          if (isWelcome) {
            window.__anibrWelcomePreview.activate(true);
          } else {
            window.__anibrWelcomePreview.deactivate();
          }
        }
      });
    });

    const initialActive = pills.find((p) => p.classList.contains('active'));
    if (window.__anibrWelcomePreview) {
      if (initialActive && initialActive.dataset.holoMode === 'welcome') {
        window.__anibrWelcomePreview.activate(false);
      } else {
        window.__anibrWelcomePreview.deactivate();
      }
    }
  }

  /* =========================================================================
     3. BENTO 3D TILT CARDS WITH SPECULAR SHEEN (--mx, --my)
     ========================================================================= */
  function initTiltCards() {
    const cards = document.querySelectorAll('.tilt-card');
    cards.forEach((card) => {
      card.addEventListener('pointermove', (e) => {
        if (prefersReducedMotion.matches || window.innerWidth < 768) return;
        const rect = card.getBoundingClientRect();
        const px = (e.clientX - rect.left) / rect.width;
        const py = (e.clientY - rect.top) / rect.height;
        const rx = (0.5 - py) * 7;
        const ry = (px - 0.5) * 8;
        card.style.setProperty('--mx', `${(px * 100).toFixed(1)}%`);
        card.style.setProperty('--my', `${(py * 100).toFixed(1)}%`);
        card.style.transform = `perspective(900px) rotateX(${rx.toFixed(2)}deg) rotateY(${ry.toFixed(2)}deg) translateY(-4px)`;
      });

      card.addEventListener('pointerleave', () => {
        card.style.transform = '';
      });
    });
  }

  /* =========================================================================
     BOOTSTRAP
     ========================================================================= */
  function boot() {
    const canvas = document.getElementById('hero-3d-canvas');
    if (canvas) {
      new AnimeCinemaStage3D(canvas);
    }
    initHolographicDisplay();
    initTiltCards();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot, { once: true });
  } else {
    boot();
  }
})();
