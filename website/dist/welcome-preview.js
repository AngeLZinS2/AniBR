/**
 * AniBR — Authentic First-Run Welcome ("Olá") Preview Engine
 * Faithfully reproduces anibr-cinema-edition/frontend/src/welcome.ts,
 * welcome-hello.ts, welcome-reels.ts, and welcome-reel-data.ts strictly for
 * visual demonstration inside #holo-welcome-host (zero onboarding actions or storage writes).
 */
(() => {
  'use strict';

  const STAGE_W = 1280;
  const STAGE_H = 720;
  const SVG_NS = 'http://www.w3.org/2000/svg';
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

  // Verbatim path markup from anibr-cinema-edition/frontend/src/welcome-hello.ts
  const HELLO_MARKUP =
    '<span class="welcome-hello-readable">Olá.</span>' +
    '<svg class="welcome-hello-vector" viewBox="0 0 470 235" aria-hidden="true" focusable="false">' +
    '<defs><linearGradient id="welcome-demo-ink" x1="0" y1="0" x2="1" y2=".7">' +
    '<stop class="hello-ink-white" offset="0" stop-color="#fff9ff"/>' +
    '<stop offset=".52" stop-color="#e8ceff"/>' +
    '<stop class="hello-ink-purple" offset="1" stop-color="#af79ff"/>' +
    '</linearGradient></defs>' +
    '<g fill="none" stroke="url(#welcome-demo-ink)" stroke-width="12" stroke-linecap="round" stroke-linejoin="round">' +
    '<path class="hello-stroke hello-o" pathLength="1" d="M 194 61 C 174 27 124 28 82 68 C 33 114 26 166 59 186 C 101 212 173 172 198 116 C 219 69 209 43 185 41 C 165 39 143 49 125 64"/>' +
    '<path class="hello-stroke hello-l" pathLength="1" d="M 218 172 C 237 137 270 66 277 29 C 280 13 265 19 254 48 C 238 91 211 168 220 185 C 230 207 262 177 284 151"/>' +
    '<path class="hello-stroke hello-a" pathLength="1" d="M 370 126 C 352 104 316 117 295 150 C 278 178 283 197 303 192 C 325 186 346 159 365 125 L 341 173 C 330 196 346 200 365 188 C 384 176 398 155 409 143"/>' +
    '<path class="hello-stroke hello-accent" pathLength="1" d="M 359 83 L 388 60"/>' +
    '</g>' +
    '<circle class="hello-dot" cx="433" cy="184" r="9" fill="#b17bff"/>' +
    '</svg>';

  // Verbatim ribbon geometry from anibr-cinema-edition/frontend/src/welcome-reel-data.ts,
  // normalized to clipPathUnits="objectBoundingBox" so scale()/rotate3d() stay pixel-locked.
  function ribbonPointsNormalized(x, y, width, height, angle, thickness) {
    if (![x, y, width, height, angle, thickness].every(Number.isFinite) || width <= 0 || height <= 0) {
      return '0,0 0,0 0,0 0,0';
    }
    const length = Math.hypot(width, height) * 1.5;
    const radians = (angle * Math.PI) / 180;
    const dx = Math.cos(radians) * length;
    const dy = Math.sin(radians) * length;
    const nx = (-Math.sin(radians) * Math.max(0, thickness)) / 2;
    const ny = (Math.cos(radians) * Math.max(0, thickness)) / 2;
    return [
      [x - dx + nx, y - dy + ny],
      [x + dx + nx, y + dy + ny],
      [x + dx - nx, y + dy - ny],
      [x - dx - nx, y - dy - ny]
    ]
      .map(([px, py]) => `${(px / width).toFixed(5)},${(py / height).toFixed(5)}`)
      .join(' ');
  }

  function buildWelcomeStageMarkup() {
    const stars = Array.from({ length: 12 }, (_, i) => `<i style="--star:${i}"></i>`).join('');
    return `
      <div class="welcome-demo-stage" data-step="hello">
        <div class="welcome-atmosphere" aria-hidden="true">
          <div class="welcome-aura aura-one"></div>
          <div class="welcome-aura aura-two"></div>
          <div class="welcome-orbit"></div>
          <div class="welcome-grid"></div>
          ${stars}
        </div>
        <div class="welcome-demo-header" aria-hidden="true">
          <div class="welcome-brand">
            <img src="assets/anibr-icon.png" alt=""/>
            <strong>AniBR</strong>
          </div>
          <span>UM NOVO COMEÇO</span>
          <span class="welcome-skip-intro">Explorar agora ↗</span>
        </div>
        <div class="welcome-demo-scene">
          <div class="welcome-demo-intro">
            <p class="welcome-eyebrow">QUE BOM TER VOCÊ AQUI</p>
            <div class="welcome-hello-wrap" role="img" aria-label="Olá.">${HELLO_MARKUP}</div>
            <p class="welcome-lead">Uma nova história está prestes a começar.</p>
            <div class="welcome-choice-actions" aria-hidden="true">
              <span class="welcome-continue welcome-explore"><span>Explorar agora <b>→</b></span></span>
              <span class="welcome-begin">Personalizar meu perfil <span>→</span></span>
            </div>
            <p class="welcome-direct-note">Sem conta ou cadastro. Seu nome é opcional.</p>
          </div>
        </div>
        <div class="welcome-demo-footer" aria-hidden="true">
          <span>DESENVOLVIDO POR ANGELO NERI</span>
          <div class="welcome-steps"><i class="active"></i><i></i><i></i></div>
          <span>ANIME É SÓ O COMEÇO.</span>
        </div>
      </div>
    `;
  }

  function restartCssSequence(stage) {
    const targets = [
      stage.querySelector('.welcome-demo-intro'),
      stage.querySelector('.welcome-hello-vector'),
      ...stage.querySelectorAll('.hello-stroke'),
      stage.querySelector('.hello-dot')
    ].filter(Boolean);

    targets.forEach((el) => {
      el.style.animation = 'none';
    });
    // Single synchronous reflow to reset CSS keyframes cleanly
    void stage.offsetWidth;
    targets.forEach((el) => {
      el.style.animation = '';
    });
  }

  function initWelcomePreview() {
    const host = document.getElementById('holo-welcome-host');
    const visorStage = document.getElementById('holo-stage') || host;
    if (!host || !visorStage) return;

    host.innerHTML = buildWelcomeStageMarkup();
    const stage = host.querySelector('.welcome-demo-stage');
    if (!stage) return;

    // Build SVG clipPath + mosaic video/fallback layer matching welcome-reels.ts
    const maskId = 'welcome-demo-mask';
    const svg = document.createElementNS(SVG_NS, 'svg');
    svg.classList.add('welcome-reel-mask');
    svg.setAttribute('aria-hidden', 'true');
    const defs = document.createElementNS(SVG_NS, 'defs');
    const clipPath = document.createElementNS(SVG_NS, 'clipPath');
    clipPath.id = maskId;
    clipPath.setAttribute('clipPathUnits', 'objectBoundingBox');
    defs.appendChild(clipPath);
    svg.appendChild(defs);

    const layer = document.createElement('div');
    layer.className = 'welcome-reels';
    layer.setAttribute('aria-hidden', 'true');
    layer.style.clipPath = `url(#${maskId})`;
    layer.style.webkitClipPath = `url(#${maskId})`;

    const video = document.createElement('video');
    video.className = 'welcome-mosaic';
    video.hidden = true;
    video.muted = true;
    video.defaultMuted = true;
    video.loop = true;
    video.playsInline = true;
    video.preload = 'none';
    video.tabIndex = -1;
    video.setAttribute('playsinline', '');
    video.setAttribute('muted', '');
    video.setAttribute('disablepictureinpicture', '');
    video.setAttribute('disableremoteplayback', '');
    video.setAttribute('aria-hidden', 'true');

    const fallback = document.createElement('img');
    fallback.className = 'welcome-mosaic-fallback';
    fallback.alt = '';
    fallback.hidden = true;

    layer.append(video, fallback);
    stage.prepend(svg, layer);

    const bands = [-28, 67, 5].map((angle) => {
      const polygon = document.createElementNS(SVG_NS, 'polygon');
      polygon.setAttribute('points', '0,0 0,0 0,0 0,0');
      clipPath.appendChild(polygon);
      return { polygon, angle, x: STAGE_W * 0.5, y: STAGE_H * 0.5 };
    });

    let tabActive = true;
    let inView = true;
    let rafId = 0;
    let lastTs = 0;
    let sweepTime = 0;
    let presence = 0;
    let started = false;
    let playing = false;
    let failed = false;
    let targetX = STAGE_W * 0.5;
    let targetY = STAGE_H * 0.5;
    let lastPointerAt = -Infinity;

    const updateScale = () => {
      const w = host.clientWidth;
      if (w > 10) {
        stage.style.setProperty('--welcome-scale', (w / STAGE_W).toFixed(6));
      }
    };
    updateScale();

    if ('ResizeObserver' in window) {
      new ResizeObserver(updateScale).observe(host);
    }
    window.addEventListener('resize', updateScale, { passive: true });

    const startMedia = () => {
      if (started) return;
      started = true;
      video.hidden = false;
      video.poster = 'assets/welcome-mosaic.jpg';
      video.src = 'assets/welcome-mosaic.mp4';
      fallback.src = 'assets/welcome-mosaic.jpg';
    };

    const playMedia = () => {
      if (playing || failed || !started || document.hidden || !tabActive || !inView || prefersReducedMotion.matches) {
        return;
      }
      playing = true;
      const p = video.play();
      if (p && typeof p.catch === 'function') {
        p.catch(() => {
          playing = false;
          // Autoplay safety fallback: still show welcome-mosaic.jpg inside moving ribbons
          if (!video.currentTime && video.readyState < 2) {
            fallback.hidden = false;
          }
        });
      }
    };

    const pauseMedia = () => {
      video.pause();
      playing = false;
    };

    video.addEventListener('playing', () => {
      fallback.hidden = true;
    });

    video.addEventListener('error', () => {
      failed = true;
      pauseMedia();
      video.hidden = true;
      fallback.hidden = false;
    });

    const stopLoop = () => {
      if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
      lastTs = 0;
      pauseMedia();
    };

    const draw = (now) => {
      rafId = 0;
      if (!tabActive || !inView || document.hidden || prefersReducedMotion.matches) {
        stopLoop();
        return;
      }

      const dt = Math.min((now - (lastTs || now)) / 1000, 0.05);
      lastTs = now;
      sweepTime += dt;

      // Gentle autonomous drift matching desktop pointer trail + pointer override when hovered
      if (now - lastPointerAt > 1600) {
        targetX = STAGE_W * 0.5 + Math.sin(sweepTime * 0.68) * (STAGE_W * 0.25);
        targetY = STAGE_H * 0.5 + Math.cos(sweepTime * 0.49) * (STAGE_H * 0.22);
      }

      presence += (1 - presence) * (1 - Math.exp(-5.5 * dt));
      layer.style.opacity = presence.toFixed(3);

      const base = Math.max(72, Math.min(170, Math.min(STAGE_W, STAGE_H) * 0.15));
      const offsets = [
        [0, 0],
        [STAGE_W * 0.17, -STAGE_H * 0.17],
        [-STAGE_W * 0.18, STAGE_H * 0.2]
      ];
      const widths = [1, 0.72, 0.65];

      bands.forEach((band, index) => {
        const blend = 1 - Math.exp(-(9 - index * 2) * dt);
        band.x += (targetX + offsets[index][0] - band.x) * blend;
        band.y += (targetY + offsets[index][1] - band.y) * blend;
        band.polygon.setAttribute(
          'points',
          ribbonPointsNormalized(band.x, band.y, STAGE_W, STAGE_H, band.angle, base * widths[index] * presence)
        );
      });

      if (presence > 0.03) {
        startMedia();
        playMedia();
      }

      rafId = requestAnimationFrame(draw);
    };

    const kickLoop = () => {
      if (!rafId && tabActive && inView && !document.hidden && !prefersReducedMotion.matches) {
        lastTs = 0;
        rafId = requestAnimationFrame(draw);
      }
    };

    const syncState = (replaySeq = false) => {
      updateScale();
      const reduced = prefersReducedMotion.matches;
      const shouldShow = tabActive && !reduced;
      const shouldPlay = shouldShow && inView && !document.hidden;

      host.classList.toggle('is-active', shouldShow);
      host.setAttribute('data-playing', String(shouldPlay));

      if (!shouldPlay) {
        stopLoop();
        if (!shouldShow) {
          presence = 0;
          layer.style.opacity = '0';
        }
        return;
      }

      if (replaySeq) {
        presence = 0.08;
        sweepTime = 0;
        lastPointerAt = -Infinity;
        restartCssSequence(stage);
        if (started && !failed && Number.isFinite(video.duration) && video.duration > 1) {
          try {
            video.currentTime = 0;
          } catch {
            // Ignore seek before metadata ready
          }
        }
      }

      startMedia();
      playMedia();
      kickLoop();
    };

    // Map pointer position smoothly inside the virtual 1280x720 desktop stage
    const screenEl = host.parentElement;
    if (screenEl) {
      const onPointer = (e) => {
        if (!tabActive || !inView || prefersReducedMotion.matches) return;
        const rect = screenEl.getBoundingClientRect();
        if (rect.width < 1 || rect.height < 1) return;
        const rx = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const ry = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
        targetX = rx * STAGE_W;
        targetY = ry * STAGE_H;
        lastPointerAt = performance.now();
      };
      screenEl.addEventListener('pointermove', onPointer, { passive: true });
      screenEl.addEventListener('pointerdown', onPointer, { passive: true });
    }

    if ('IntersectionObserver' in window) {
      const io = new IntersectionObserver(
        (entries) => {
          inView = entries.some((entry) => entry.isIntersecting);
          syncState(false);
        },
        { threshold: 0.08 }
      );
      io.observe(visorStage);
    }

    document.addEventListener('visibilitychange', () => syncState(false));
    if (prefersReducedMotion.addEventListener) {
      prefersReducedMotion.addEventListener('change', () => syncState(false));
    }

    window.__anibrWelcomePreview = {
      activate(replay = false) {
        tabActive = true;
        syncState(Boolean(replay));
      },
      deactivate() {
        tabActive = false;
        syncState(false);
      },
      replay() {
        tabActive = true;
        syncState(true);
      },
      isReduced() {
        return prefersReducedMotion.matches;
      }
    };

    syncState(false);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initWelcomePreview, { once: true });
  } else {
    initWelcomePreview();
  }
})();
