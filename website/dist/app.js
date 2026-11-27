/**
 * AniBR — Core Interactions, Video Showcase, Multi-OS Download Hub,
 * Crossfade Gallery, Katana Scroll Progress, Magnetic Buttons & Accessible Accordions.
 */
(() => {
  'use strict';

  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
  document.documentElement.classList.add('js-ready');

  /* =========================================================================
     1. TOAST FEEDBACK HELPER
     ========================================================================= */
  const toastEl = document.getElementById('toast');
  let toastTimer = 0;

  function showToast(message) {
    if (!toastEl) return;
    toastEl.textContent = message;
    toastEl.classList.add('is-shown');
    clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      toastEl.classList.remove('is-shown');
    }, 2600);
  }

  /* =========================================================================
     2. KATANA SCROLL PROGRESS BAR & HEADER STATE
     ========================================================================= */
  function initScrollChrome() {
    const blade = document.getElementById('katana-blade');
    const header = document.getElementById('topo');
    let ticking = false;

    const update = () => {
      ticking = false;
      const scrollTop = window.scrollY || document.documentElement.scrollTop;
      const maxScroll = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
      const progress = Math.max(0, Math.min(1, scrollTop / maxScroll));

      if (blade) {
        blade.style.transform = `scaleX(${progress.toFixed(4)})`;
      }
      if (header) {
        header.classList.toggle('is-scrolled', scrollTop > 24);
      }
    };

    const onScroll = () => {
      if (!ticking) {
        ticking = true;
        requestAnimationFrame(update);
      }
    };

    window.addEventListener('scroll', onScroll, { passive: true });
    window.addEventListener('resize', onScroll, { passive: true });
    update();
  }

  /* =========================================================================
     3. GLASSMORPHISM NAV ACTIVE INDICATOR & MOBILE DRAWER
     ========================================================================= */
  function initNavigation() {
    const nav = document.getElementById('primary-nav');
    const indicator = document.getElementById('nav-indicator');
    const navLinks = nav ? [...nav.querySelectorAll('a[data-section]')] : [];

    const moveIndicator = (link) => {
      if (!indicator || !nav || !link) return;
      const navRect = nav.getBoundingClientRect();
      const linkRect = link.getBoundingClientRect();
      if (linkRect.width < 1) return;
      indicator.style.width = `${linkRect.width}px`;
      indicator.style.transform = `translate3d(${linkRect.left - navRect.left}px, 0, 0)`;
      indicator.style.opacity = '1';
    };

    const setActiveLink = (sectionId) => {
      let activeLink = null;
      for (const link of navLinks) {
        const isMatch = link.dataset.section === sectionId;
        link.classList.toggle('is-active', isMatch);
        if (isMatch) activeLink = link;
      }
      if (activeLink) {
        moveIndicator(activeLink);
      }
    };

    if (navLinks.length > 0) {
      const sections = navLinks
        .map((link) => document.getElementById(link.dataset.section))
        .filter(Boolean);

      if ('IntersectionObserver' in window && sections.length > 0) {
        const navObserver = new IntersectionObserver(
          (entries) => {
            const visible = entries
              .filter((e) => e.isIntersecting)
              .sort((a, b) => b.intersectionRatio - a.intersectionRatio);
            if (visible.length > 0) {
              setActiveLink(visible[0].target.id);
            }
          },
          { rootMargin: '-25% 0px -55% 0px', threshold: [0.05, 0.25, 0.5] }
        );
        sections.forEach((sec) => navObserver.observe(sec));
      }

      navLinks.forEach((link) => {
        link.addEventListener('click', () => setActiveLink(link.dataset.section));
      });

      window.addEventListener(
        'resize',
        () => {
          const current = nav.querySelector('a.is-active') || navLinks[0];
          if (current) moveIndicator(current);
        },
        { passive: true }
      );

      requestAnimationFrame(() => setActiveLink(navLinks[0].dataset.section));
    }

    // Mobile drawer toggle
    const menuToggle = document.getElementById('menu-toggle');
    const mobileDrawer = document.getElementById('mobile-drawer');
    if (menuToggle && mobileDrawer) {
      const closeDrawer = () => {
        menuToggle.setAttribute('aria-expanded', 'false');
        mobileDrawer.hidden = true;
      };

      menuToggle.addEventListener('click', () => {
        const open = menuToggle.getAttribute('aria-expanded') === 'true';
        menuToggle.setAttribute('aria-expanded', String(!open));
        mobileDrawer.hidden = open;
      });

      mobileDrawer.querySelectorAll('a').forEach((a) => {
        a.addEventListener('click', closeDrawer);
      });

      document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape' && !mobileDrawer.hidden) {
          closeDrawer();
          menuToggle.focus();
        }
      });
    }
  }

  /* =========================================================================
     4. VIDEO SHOWCASE (AUTOPLAY MUTED + PLAYSINLINE + PT-BR VTT + FALLBACK)
     ========================================================================= */
  function initVideoShowcase() {
    const video = document.getElementById('demo-video');
    const playButton = document.getElementById('play-demo');
    const soundButton = document.getElementById('sound-demo');
    const videoStatus = document.getElementById('video-status');
    if (!video || !playButton) return;

    const setStatus = (msg) => {
      if (videoStatus) videoStatus.textContent = msg;
    };

    const syncSoundButton = () => {
      if (!soundButton) return;
      const isSoundOn = !video.muted && video.volume > 0;
      soundButton.setAttribute('aria-pressed', String(isSoundOn));
      soundButton.setAttribute('aria-label', isSoundOn ? 'Silenciar demonstração' : 'Ativar som da demonstração');
      const label = soundButton.querySelector('.sound-label');
      if (label) label.textContent = isSoundOn ? 'Silenciar' : 'Ativar som';
    };

    if (soundButton) {
      soundButton.addEventListener('click', () => {
        const nextMuted = !video.muted;
        video.muted = nextMuted;
        if (!nextMuted && video.volume === 0) {
          video.volume = 1;
        }
        if (!nextMuted && video.paused) {
          video.play().catch(() => {});
        }
        syncSoundButton();
        setStatus(nextMuted ? 'Áudio da demonstração silenciado.' : 'Áudio da demonstração ativado.');
      });
      video.addEventListener('volumechange', syncSoundButton);
      syncSoundButton();
    }

    playButton.addEventListener('click', async () => {
      playButton.hidden = true;
      try {
        await video.play();
      } catch {
        playButton.hidden = false;
        setStatus('Não foi possível iniciar o vídeo. Tente novamente usando os controles do player.');
      }
    });

    video.addEventListener('error', () => {
      playButton.hidden = false;
      setStatus('Não foi possível carregar a demonstração.');
    });

    video.addEventListener('play', () => {
      playButton.hidden = true;
      setStatus('Demonstração em reprodução.');
    });

    video.addEventListener('ended', () => {
      playButton.hidden = false;
      setStatus('Demonstração concluída.');
    });

    if (video.autoplay) {
      video.muted = true;
      syncSoundButton();
      const attemptAutoplay = () => {
        const playPromise = video.play();
        if (playPromise && typeof playPromise.then === 'function') {
          playPromise
            .then(() => {
              playButton.hidden = true;
            })
            .catch(() => {
              playButton.hidden = false;
              setStatus('Toque para assistir à demonstração.');
            });
        }
      };
      attemptAutoplay();
      video.addEventListener(
        'canplay',
        () => {
          if (video.paused && video.muted && video.currentTime === 0) {
            attemptAutoplay();
          }
        },
        { once: true }
      );
    }
  }

  /* =========================================================================
     5. INTERACTIVE CROSSFADE GALLERY (#recursos)
     ========================================================================= */
  function initFeatureGallery() {
    const shots = {
      home: {
        image: 'assets/home.jpg',
        alt: 'Tela inicial do AniBR com destaque da temporada, continuar assistindo e novos episódios',
        label: 'Painel Cinema Inicial',
        badge: 'HOME',
        index: '01 / 04'
      },
      catalog: {
        image: 'assets/catalog.jpg',
        alt: 'Tela real do catálogo AniBR, com filtros e capas de animes',
        label: 'Explore o catálogo',
        badge: 'CATÁLOGO',
        index: '02 / 04'
      },
      details: {
        image: 'assets/details.jpg',
        alt: 'Tela real de detalhes de Jujutsu Kaisen no AniBR, com sinopse, trailer e temporadas',
        label: 'Conheça cada obra',
        badge: 'DETALHES',
        index: '03 / 04'
      },
      onboarding: {
        image: 'assets/onboarding.jpg',
        alt: 'Tela real de entrada no AniBR, com nome opcional e opção de continuar sem se identificar',
        label: 'Entre do seu jeito',
        badge: 'LOCAL',
        index: '04 / 04'
      }
    };

    const tabs = [...document.querySelectorAll('.feature-tab')];
    const imgA = document.getElementById('feature-image-a');
    const imgB = document.getElementById('feature-image-b');
    const labelEl = document.getElementById('preview-label');
    const badgeEl = document.getElementById('preview-badge');
    const indexEl = document.getElementById('preview-index');
    const panelEl = document.getElementById('feature-panel');
    if (tabs.length === 0 || !imgA || !imgB) return;

    let frontIsA = true;
    let currentKey = 'home';

    const selectTab = (tab) => {
      const key = tab.dataset.shot;
      const shot = shots[key];
      if (!shot) return;

      for (const item of tabs) {
        const active = item === tab;
        item.classList.toggle('active', active);
        item.setAttribute('aria-selected', String(active));
        item.tabIndex = active ? 0 : -1;
      }

      if (labelEl) labelEl.textContent = shot.label;
      if (badgeEl) badgeEl.textContent = shot.badge;
      if (indexEl) indexEl.textContent = shot.index;
      if (panelEl) panelEl.setAttribute('aria-labelledby', tab.id);

      if (key === currentKey) return;
      currentKey = key;

      const nextImg = frontIsA ? imgB : imgA;
      const prevImg = frontIsA ? imgA : imgB;

      nextImg.src = shot.image;
      nextImg.alt = shot.alt;
      nextImg.removeAttribute('aria-hidden');
      prevImg.setAttribute('aria-hidden', 'true');

      nextImg.classList.add('is-visible');
      prevImg.classList.remove('is-visible');
      frontIsA = !frontIsA;
    };

    tabs.forEach((tab, index) => {
      tab.addEventListener('click', () => selectTab(tab));
      tab.addEventListener('keydown', (event) => {
        let next = index;
        if (event.key === 'ArrowDown' || event.key === 'ArrowRight') next = (index + 1) % tabs.length;
        else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') next = (index + tabs.length - 1) % tabs.length;
        else if (event.key === 'Home') next = 0;
        else if (event.key === 'End') next = tabs.length - 1;
        else return;

        event.preventDefault();
        selectTab(tabs[next]);
        tabs[next].focus();
      });
    });
  }

  /* =========================================================================
     6. MULTI-OS DOWNLOAD CENTER (#download) + ONE-CLICK COPY COMMANDS
     ========================================================================= */
  function initDownloadCenter() {
    const tabsContainer = document.querySelector('.os-tabs');
    const indicator = document.getElementById('os-tab-indicator');
    const tabs = [...document.querySelectorAll('.os-tab')];
    const panels = [...document.querySelectorAll('.os-panel')];
    if (tabs.length === 0) return;

    const positionIndicator = (tab) => {
      if (!indicator || !tab) return;
      indicator.style.width = `${tab.offsetWidth}px`;
      indicator.style.height = `${tab.offsetHeight}px`;
      indicator.style.transform = `translate3d(${tab.offsetLeft}px, ${tab.offsetTop}px, 0)`;
    };

    const selectOS = (tab) => {
      const targetId = tab.getAttribute('aria-controls');
      for (const item of tabs) {
        const active = item === tab;
        item.classList.toggle('active', active);
        item.setAttribute('aria-selected', String(active));
        item.tabIndex = active ? 0 : -1;
      }

      for (const panel of panels) {
        const active = panel.id === targetId;
        panel.hidden = !active;
        panel.classList.toggle('active', active);
      }

      positionIndicator(tab);
    };

    tabs.forEach((tab, index) => {
      tab.addEventListener('click', () => selectOS(tab));
      tab.addEventListener('keydown', (event) => {
        let next = index;
        if (event.key === 'ArrowRight' || event.key === 'ArrowDown') next = (index + 1) % tabs.length;
        else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') next = (index + tabs.length - 1) % tabs.length;
        else if (event.key === 'Home') next = 0;
        else if (event.key === 'End') next = tabs.length - 1;
        else return;

        event.preventDefault();
        selectOS(tabs[next]);
        tabs[next].focus();
      });
    });

    const syncActiveIndicator = () => {
      const active = tabs.find((t) => t.classList.contains('active')) || tabs[0];
      if (active) positionIndicator(active);
    };

    window.addEventListener('resize', syncActiveIndicator, { passive: true });
    if (tabsContainer && 'ResizeObserver' in window) {
      new ResizeObserver(syncActiveIndicator).observe(tabsContainer);
    }
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(syncActiveIndicator);
    }
    requestAnimationFrame(syncActiveIndicator);

    // One-click copy command buttons with fallback & checkmark animation
    const copyButtons = document.querySelectorAll('.copy-cmd-btn');
    copyButtons.forEach((btn) => {
      let resetTimer = 0;
      btn.addEventListener('click', async () => {
        const text = btn.dataset.copy || '';
        if (!text) return;

        let copied = false;
        if (navigator.clipboard && navigator.clipboard.writeText) {
          try {
            await navigator.clipboard.writeText(text);
            copied = true;
          } catch {
            copied = false;
          }
        }

        if (!copied) {
          try {
            const ta = document.createElement('textarea');
            ta.value = text;
            ta.setAttribute('readonly', '');
            ta.style.position = 'fixed';
            ta.style.opacity = '0';
            document.body.appendChild(ta);
            ta.select();
            copied = document.execCommand('copy');
            document.body.removeChild(ta);
          } catch {
            copied = false;
          }
        }

        const label = btn.querySelector('.copy-label');
        btn.classList.add('is-copied');
        if (label) label.textContent = 'Copiado!';
        showToast(copied ? 'Comando copiado para a área de transferência!' : 'Comando selecionado — pronto para colar!');

        clearTimeout(resetTimer);
        resetTimer = window.setTimeout(() => {
          btn.classList.remove('is-copied');
          if (label) label.textContent = 'Copiar comando';
        }, 2200);
      });
    });
  }

  /* =========================================================================
     7. KEYBOARD-ACCESSIBLE ANIMATED FAQ ACCORDIONS (#faq)
     ========================================================================= */
  function initFaqAccordions() {
    const triggers = [...document.querySelectorAll('.faq-trigger')];
    if (triggers.length === 0) return;

    const toggleItem = (trigger, forceState) => {
      const item = trigger.closest('.faq-item');
      const panelId = trigger.getAttribute('aria-controls');
      const panel = panelId ? document.getElementById(panelId) : null;
      if (!item || !panel) return;

      const currentlyOpen = trigger.getAttribute('aria-expanded') === 'true';
      const nextOpen = typeof forceState === 'boolean' ? forceState : !currentlyOpen;

      trigger.setAttribute('aria-expanded', String(nextOpen));

      if (nextOpen) {
        panel.hidden = false;
        // Force frame so grid-template-rows transitions smoothly from 0fr -> 1fr
        requestAnimationFrame(() => {
          item.classList.add('is-open');
        });
      } else {
        item.classList.remove('is-open');
        if (prefersReducedMotion.matches) {
          panel.hidden = true;
        } else {
          window.setTimeout(() => {
            if (trigger.getAttribute('aria-expanded') === 'false') {
              panel.hidden = true;
            }
          }, 320);
        }
      }
    };

    triggers.forEach((trigger, index) => {
      trigger.addEventListener('click', () => toggleItem(trigger));
      trigger.addEventListener('keydown', (event) => {
        let next = index;
        if (event.key === 'ArrowDown') next = (index + 1) % triggers.length;
        else if (event.key === 'ArrowUp') next = (index + triggers.length - 1) % triggers.length;
        else if (event.key === 'Home') next = 0;
        else if (event.key === 'End') next = triggers.length - 1;
        else return;

        event.preventDefault();
        triggers[next].focus();
      });
    });
  }

  /* =========================================================================
     8. MAGNETIC CTA BUTTONS
     ========================================================================= */
  function initMagneticButtons() {
    const buttons = document.querySelectorAll('.magnetic');
    buttons.forEach((btn) => {
      btn.addEventListener('pointermove', (e) => {
        if (prefersReducedMotion.matches || window.innerWidth < 900) return;
        const rect = btn.getBoundingClientRect();
        const dx = ((e.clientX - rect.left) / rect.width - 0.5) * 8;
        const dy = ((e.clientY - rect.top) / rect.height - 0.5) * 6;
        btn.style.transform = `translate3d(${dx.toFixed(1)}px, ${(dy - 2).toFixed(1)}px, 0)`;
      });

      btn.addEventListener('pointerleave', () => {
        btn.style.transform = '';
      });
    });
  }

  /* =========================================================================
     9. SCROLL-REVEAL CHOREOGRAPHY
     ========================================================================= */
  function initScrollReveal() {
    const nodes = [...document.querySelectorAll('.reveal')];
    if (nodes.length === 0) return;

    if (prefersReducedMotion.matches || !('IntersectionObserver' in window)) {
      nodes.forEach((n) => n.classList.add('is-in'));
      return;
    }

    const revealObserver = new IntersectionObserver(
      (entries, obs) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-in');
            obs.unobserve(entry.target);
          }
        }
      },
      { rootMargin: '0px 0px -30px 0px', threshold: 0.04 }
    );

    nodes.forEach((node) => {
      const rect = node.getBoundingClientRect();
      if (rect.top < window.innerHeight * 0.95) {
        node.classList.add('is-in');
      } else {
        revealObserver.observe(node);
      }
    });
  }

  /* =========================================================================
     BOOTSTRAP
     ========================================================================= */
  function boot() {
    initScrollChrome();
    initNavigation();
    initVideoShowcase();
    initFeatureGallery();
    initDownloadCenter();
    initFaqAccordions();
    initMagneticButtons();
    initScrollReveal();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot, { once: true });
  } else {
    boot();
  }
})();
