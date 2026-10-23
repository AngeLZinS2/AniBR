import {api, type Anime, type ProgressEntry} from './api';
import {CINEMA_FALLBACK_CATALOG} from './cinema-fallback';
import {genreLabel, library, clock} from './personal';
import {localProfile, saveLocalProfile, profileCustomization, saveProfileCustomization} from './profile';
import {escapeHtml as esc} from './ui';
import {welcome} from './welcome';
import type {ScreenContext} from './screens';

export type AvatarPreset = {
  id: string;
  label: string;
  anime: string;
  image: string;
  accent: string;
};

export type BannerPreset = {
  slug: string;
  label: string;
  anime: string;
  image: string;
  accent: string;
};

export const PROFILE_AVATARS: AvatarPreset[] = [
  {
    id: 'monarch',
    label: 'Sung Jin-Woo',
    anime: 'Solo Leveling',
    image: CINEMA_FALLBACK_CATALOG[0]?.coverUrl || '',
    accent: '#6D4AFF'
  },
  {
    id: 'frieren',
    label: 'Frieren',
    anime: 'Sousou no Frieren',
    image: CINEMA_FALLBACK_CATALOG[1]?.coverUrl || '',
    accent: '#10B981'
  },
  {
    id: 'dandadan',
    label: 'Momo & Okarun',
    anime: 'DAN DA DAN',
    image: CINEMA_FALLBACK_CATALOG[2]?.coverUrl || '',
    accent: '#F43F5E'
  },
  {
    id: 'slayer',
    label: 'Tanjiro Kamado',
    anime: 'Demon Slayer',
    image: CINEMA_FALLBACK_CATALOG[3]?.coverUrl || '',
    accent: '#EF4444'
  },
  {
    id: 'gojo',
    label: 'Satoru Gojo',
    anime: 'Jujutsu Kaisen',
    image: CINEMA_FALLBACK_CATALOG[4]?.coverUrl || '',
    accent: '#8B5CF6'
  },
  {
    id: 'titan',
    label: 'Eren Yeager',
    anime: 'Attack on Titan',
    image: CINEMA_FALLBACK_CATALOG[5]?.coverUrl || '',
    accent: '#F59E0B'
  },
  {
    id: 'bleach',
    label: 'Ichigo Kurosaki',
    anime: 'Bleach TYBW',
    image: CINEMA_FALLBACK_CATALOG[6]?.coverUrl || '',
    accent: '#6366F1'
  },
  {
    id: 'luffy',
    label: 'Monkey D. Luffy',
    anime: 'One Piece',
    image: CINEMA_FALLBACK_CATALOG[8]?.coverUrl || '',
    accent: '#3B82F6'
  }
];

export const PROFILE_BANNERS: BannerPreset[] = [
  {
    slug: 'solo-leveling',
    label: 'Monarca das Sombras',
    anime: 'Solo Leveling',
    image: CINEMA_FALLBACK_CATALOG[0]?.bannerUrl || CINEMA_FALLBACK_CATALOG[0]?.coverUrl || '',
    accent: '#6D4AFF'
  },
  {
    slug: 'sousou-no-frieren',
    label: 'Jornada para Aureole',
    anime: 'Frieren',
    image: CINEMA_FALLBACK_CATALOG[1]?.bannerUrl || CINEMA_FALLBACK_CATALOG[1]?.coverUrl || '',
    accent: '#10B981'
  },
  {
    slug: 'dandadan',
    label: 'Frequência Oculta',
    anime: 'DAN DA DAN',
    image: CINEMA_FALLBACK_CATALOG[2]?.bannerUrl || CINEMA_FALLBACK_CATALOG[2]?.coverUrl || '',
    accent: '#F43F5E'
  },
  {
    slug: 'kimetsu-no-yaiba',
    label: 'Castelo Infinito',
    anime: 'Demon Slayer',
    image: CINEMA_FALLBACK_CATALOG[3]?.bannerUrl || CINEMA_FALLBACK_CATALOG[3]?.coverUrl || '',
    accent: '#EF4444'
  },
  {
    slug: 'jujutsu-kaisen',
    label: 'Incidente de Shibuya',
    anime: 'Jujutsu Kaisen',
    image: CINEMA_FALLBACK_CATALOG[4]?.bannerUrl || CINEMA_FALLBACK_CATALOG[4]?.coverUrl || '',
    accent: '#8B5CF6'
  },
  {
    slug: 'bleach-sennen-kessen-hen',
    label: 'Guerra Sangrenta',
    anime: 'Bleach TYBW',
    image: CINEMA_FALLBACK_CATALOG[6]?.bannerUrl || CINEMA_FALLBACK_CATALOG[6]?.coverUrl || '',
    accent: '#6366F1'
  }
];

export const HONOR_TITLES: readonly string[] = [
  'Monarca das Sombras',
  'Caçador Rank-S',
  'Mago de Primeira Classe',
  'Hashira do Cinema',
  'Capitão da Soul Society',
  'Feiticeiro Grau Especial',
  'Explorador da Grand Line',
  'Curador Cinema OS'
];

export const FAVORITE_GENRE_OPTIONS: readonly [string, string][] = [
  ['Action', 'Ação & Batalhas'],
  ['Fantasy', 'Fantasia & Magia'],
  ['Supernatural', 'Sobrenatural & Maldições'],
  ['Adventure', 'Aventura Épica'],
  ['Sci-Fi', 'Ficção Científica'],
  ['Drama', 'Drama & Emoção'],
  ['Comedy', 'Comédia'],
  ['Romance', 'Romance']
];

function rankNameForLevel(level: number): string {
  if (level >= 15) return 'Soberano Imortal · Rank SSS';
  if (level >= 10) return 'Monarca Astral · Rank SS';
  if (level >= 6) return 'Caçador de Elite · Rank S';
  if (level >= 3) return 'Vanguarda Otaku · Rank A';
  return 'Iniciado Cinema OS · Rank B';
}

export function currentProfileAvatarUrl(): string {
  const custom = profileCustomization();
  if (custom.avatarId === 'custom' && custom.customAvatarUrl) {
    return custom.customAvatarUrl;
  }
  return (PROFILE_AVATARS.find(a => a.id === custom.avatarId) || PROFILE_AVATARS[0])?.image || '';
}

export function renderProfileSectionMarkup(): string {
  const prof = localProfile();
  const custom = profileCustomization();
  const displayName = prof?.name || 'Espectador Cinema OS';
  const avatar = PROFILE_AVATARS.find(a => a.id === custom.avatarId) || PROFILE_AVATARS[0];
  const isCustomAvatar = custom.avatarId === 'custom' && Boolean(custom.customAvatarUrl);
  const activeAvatarUrl = isCustomAvatar ? custom.customAvatarUrl! : avatar.image;
  const activeAvatarDesc = isCustomAvatar ? 'Foto Personalizada · Este PC' : `${avatar.label} · ${avatar.anime}`;
  const banner = PROFILE_BANNERS.find(b => b.slug === custom.bannerSlug) || PROFILE_BANNERS[0];
  const genreText = genreLabel(custom.favoriteGenre);
  const goalPct = Math.round(((custom.weeklyGoal - 1) / 39) * 100);

  return `
    <div class="profile-hub" style="--profile-accent:${esc(banner.accent)}">
      <!-- 1. PASSAPORTE CINEMA OS (HERO CARD) -->
      <div class="profile-passport-card">
        <div class="profile-passport-backdrop" aria-hidden="true">
          <img id="profile-hero-banner-img" src="${esc(banner.image)}" alt=""/>
          <div class="profile-passport-vignette"></div>
        </div>
        <div class="profile-passport-body">
          <div class="profile-avatar-column">
            <div class="profile-avatar-frame" id="profile-hero-avatar-trigger" role="button" tabindex="0" title="Clique para enviar uma foto de perfil personalizada do seu PC">
              <img id="profile-hero-avatar-img" src="${esc(activeAvatarUrl)}" alt="Avatar de ${esc(displayName)}"/>
              <span class="profile-avatar-edit-overlay" aria-hidden="true">📷 Trocar</span>
              <span class="profile-level-pill" id="profile-level-badge">NV. 1</span>
            </div>
            <input type="file" id="profile-avatar-upload-input" accept="image/*" hidden/>
          </div>
          <div class="profile-identity-column">
            <div class="profile-passport-kicker-row">
              <span class="profile-passport-kicker">✦ PASSAPORTE CINEMA OS</span>
              <span class="profile-status-online">● Dispositivo Verificado</span>
              <span class="profile-rank-chip" id="profile-rank-label">Iniciado Cinema OS · Rank B</span>
            </div>
            <div class="profile-name-row">
              <h2 tabindex="-1" id="profile-hero-name">${esc(displayName)}</h2>
              <span class="profile-honor-badge" id="profile-hero-honor">👑 ${esc(custom.honorTitle)}</span>
              <span class="profile-genre-badge" id="profile-hero-genre">⚡ ${esc(genreText)}</span>
            </div>
            <p class="profile-section-description settings-section-description" id="profile-hero-bio">${esc(custom.bio)}</p>
            <div class="profile-xp-strip">
              <div class="profile-xp-labels">
                <strong id="profile-xp-title">Progresso de Nível · 350 XP</strong>
                <div class="profile-xp-right-meta">
                  <span id="profile-xp-next">150 XP para o próximo nível</span>
                  <button type="button" class="profile-xp-detail-btn" id="profile-xp-toggle" aria-expanded="false">ⓘ Extrato de XP & Ranks</button>
                </div>
              </div>
              <div class="profile-xp-bar" id="profile-xp-bar-click" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="70" title="Clique para ver o detalhamento de XP e Ranks">
                <i id="profile-xp-fill" style="width: 70%"></i>
              </div>
              <div class="profile-xp-drawer" id="profile-xp-drawer" hidden></div>
            </div>
          </div>
          <div class="profile-passport-actions">
            <div class="profile-weekly-box">
              <div class="profile-weekly-top">
                <span class="profile-weekly-kicker">META SEMANAL</span>
                <span class="profile-weekly-pct" id="profile-weekly-pct">75%</span>
              </div>
              <strong id="profile-weekly-stat">0 / ${custom.weeklyGoal} eps</strong>
              <div class="profile-weekly-mini-bar"><i id="profile-weekly-fill" style="width: 8%"></i></div>
              <small id="profile-weekly-note">Episódios nos últimos 7 dias</small>
            </div>
          </div>
        </div>
      </div>

      <!-- 2. MÉTRICAS DO ESPECTADOR (4 KPI CARDS) -->
      <div class="profile-kpi-grid" aria-label="Estatísticas do perfil">
        <article class="profile-kpi-card">
          <div class="profile-kpi-head">
            <span class="profile-kpi-tag">Tempo de Tela</span>
            <span class="profile-kpi-icon">⏱️</span>
          </div>
          <strong class="profile-kpi-value" id="kpi-watch-time">Calculando…</strong>
          <div class="profile-kpi-foot">
            <small class="profile-kpi-sub" id="kpi-watch-sub">Horas reais acumuladas no player</small>
            <div class="profile-kpi-bar"><i id="kpi-watch-bar" style="width:45%"></i></div>
          </div>
        </article>
        <article class="profile-kpi-card">
          <div class="profile-kpi-head">
            <span class="profile-kpi-tag">Episódios & Séries</span>
            <span class="profile-kpi-icon">🎬</span>
          </div>
          <strong class="profile-kpi-value" id="kpi-episodes-count">0 episódios</strong>
          <div class="profile-kpi-foot">
            <small class="profile-kpi-sub" id="kpi-episodes-sub">0 obras na Minha Lista</small>
            <div class="profile-kpi-bar"><i id="kpi-episodes-bar" style="width:65%"></i></div>
          </div>
        </article>
        <article class="profile-kpi-card">
          <div class="profile-kpi-head">
            <span class="profile-kpi-tag">Favoritos & Curadoria</span>
            <span class="profile-kpi-icon">♥</span>
          </div>
          <strong class="profile-kpi-value" id="kpi-favorites-count">0 favoritos</strong>
          <div class="profile-kpi-foot">
            <small class="profile-kpi-sub" id="kpi-favorites-sub">Nota média da coleção: ★ —</small>
            <div class="profile-kpi-bar"><i id="kpi-favorites-bar" style="width:82%"></i></div>
          </div>
        </article>
        <article class="profile-kpi-card profile-dna-card">
          <div class="profile-kpi-head">
            <span class="profile-kpi-tag">DNA Otaku · Afinidade</span>
            <span class="profile-kpi-icon">🧬</span>
          </div>
          <div class="profile-dna-bars" id="profile-dna-bars">
            <div class="profile-dna-row"><span>Ação</span><div><i style="width:85%"></i></div><em>85%</em></div>
            <div class="profile-dna-row"><span>Fantasia</span><div><i style="width:72%"></i></div><em>72%</em></div>
            <div class="profile-dna-row"><span>Sobrenatural</span><div><i style="width:64%"></i></div><em>64%</em></div>
          </div>
        </article>
      </div>

      <!-- 3. ESTÚDIO DE PERSONALIZAÇÃO (2 COLUNAS) -->
      <div class="profile-studio-columns">
        <!-- Coluna Esquerda: Formulário de Identidade -->
        <div class="profile-studio-card">
          <div class="profile-card-header">
            <div>
              <span class="profile-card-kicker">Identidade Local</span>
              <h3>Personalizar Passaporte</h3>
            </div>
            <span class="profile-privacy-pill">🔒 100% Privado neste PC</span>
          </div>
          <p class="profile-helper-copy">Seu nome, título e lema ficam salvos exclusivamente neste dispositivo. Você pode usar o app sem se identificar.</p>
          <form id="local-profile-form" class="profile-rich-form">
            <div class="profile-form-grid">
              <label class="profile-field">
                <span class="profile-field-label">Como podemos te chamar?</span>
                <input name="display_name" maxlength="40" autocomplete="off" placeholder="Ex.: Angelo" value="${esc(prof?.name || '')}"/>
              </label>
              <label class="profile-field">
                <span class="profile-field-label">Título de Honra (Insígnia)</span>
                <select name="honor_title" id="profile-honor-select">
                  ${HONOR_TITLES.map(t => `<option value="${esc(t)}" ${custom.honorTitle === t ? 'selected' : ''}>👑 ${esc(t)}</option>`).join('')}
                </select>
              </label>
              <label class="profile-field">
                <span class="profile-field-label">Gênero Favorito em Destaque</span>
                <select name="favorite_genre" id="profile-genre-select">
                  ${FAVORITE_GENRE_OPTIONS.map(([val, label]) => `<option value="${esc(val)}" ${custom.favoriteGenre === val ? 'selected' : ''}>⚡ ${esc(label)}</option>`).join('')}
                </select>
              </label>
              <div class="profile-field profile-range-field">
                <div class="profile-field-head">
                  <label for="profile-goal-range" class="profile-field-label">Meta Semanal</label>
                  <span class="profile-goal-chip" id="profile-goal-val">${custom.weeklyGoal} eps / semana</span>
                </div>
                <div class="profile-range-wrap">
                  <input type="range" name="weekly_goal" id="profile-goal-range" min="1" max="40" step="1" value="${custom.weeklyGoal}" style="--range-pct:${goalPct}%"/>
                  <div class="profile-goal-presets" aria-label="Atalhos de meta semanal">
                    ${[6, 12, 24, 36].map(n => `<button type="button" class="profile-preset-chip ${custom.weeklyGoal === n ? 'active' : ''}" data-goal-preset="${n}">${n} eps</button>`).join('')}
                  </div>
                </div>
              </div>
            </div>
            <label class="profile-field profile-bio-label">
              <span class="profile-field-label">Bio / Lema do Espectador</span>
              <textarea name="profile_bio" id="profile-bio-input" rows="2" maxlength="140" placeholder="Sua frase favorita ou o que está maratonando agora…">${esc(custom.bio)}</textarea>
            </label>
            <div class="profile-form-actions">
              <button class="purple-button" type="submit">Salvar perfil</button>
              <button class="outline-button" id="replay-welcome" type="button">✦ Rever apresentação ("Olá")</button>
              <button class="text-button" id="profile-quick-backup" type="button">Exportar dados →</button>
            </div>
            <span id="local-profile-feedback" class="settings-feedback" role="status"></span>
          </form>
        </div>

        <!-- Coluna Direita: Estúdio de Avatar & Capa -->
        <div class="profile-studio-card">
          <div class="profile-card-header">
            <div>
              <span class="profile-card-kicker">Estética do Cartão</span>
              <h3>Avatar & Capa de Fundo</h3>
            </div>
            <span class="profile-privacy-pill">Aplicação Instantânea</span>
          </div>
          <div class="profile-picker-block">
            <div class="profile-picker-head">
              <span class="profile-picker-label">Escolha seu Avatar de Personagem</span>
              <div class="profile-picker-head-actions">
                <small id="profile-active-avatar-label">${esc(activeAvatarDesc)}</small>
                <button type="button" class="profile-upload-photo-btn" id="profile-upload-photo-btn">📷 Enviar foto do PC</button>
              </div>
            </div>
            <div class="profile-avatar-grid" role="radiogroup" aria-label="Escolher avatar do perfil">
              ${PROFILE_AVATARS.map(item => `
                <button type="button" class="profile-avatar-option ${!isCustomAvatar && item.id === avatar.id ? 'active' : ''}" data-profile-avatar="${esc(item.id)}" aria-pressed="${!isCustomAvatar && item.id === avatar.id}" title="${esc(item.label)} (${esc(item.anime)})">
                  <img src="${esc(item.image)}" alt="${esc(item.label)}"/>
                  <div class="profile-avatar-copy">
                    <strong>${esc(item.label)}</strong>
                    <small>${esc(item.anime)}</small>
                  </div>
                  <em class="profile-check-dot" aria-hidden="true">✓</em>
                </button>
              `).join('')}
            </div>
          </div>
          <div class="profile-picker-block">
            <div class="profile-picker-head">
              <span class="profile-picker-label">Escolha a Arte de Capa do Passaporte</span>
              <small id="profile-active-banner-label">${esc(banner.label)} · ${esc(banner.anime)}</small>
            </div>
            <div class="profile-banner-grid" role="radiogroup" aria-label="Escolher capa do perfil">
              ${PROFILE_BANNERS.map(item => `
                <button type="button" class="profile-banner-option ${item.slug === banner.slug ? 'active' : ''}" data-profile-banner="${esc(item.slug)}" aria-pressed="${item.slug === banner.slug}">
                  <img src="${esc(item.image)}" alt="${esc(item.label)}"/>
                  <div class="profile-banner-overlay">
                    <strong>${esc(item.label)}</strong>
                    <small>${esc(item.anime)}</small>
                  </div>
                  <em class="profile-banner-check" aria-hidden="true">✓</em>
                </button>
              `).join('')}
            </div>
          </div>
        </div>
      </div>

      <!-- 4. CONQUISTAS DO ESPECTADOR & VITRINE DE ATIVIDADE -->
      <div class="profile-bottom-columns">
        <div class="profile-studio-card">
          <div class="profile-card-header">
            <div>
              <span class="profile-card-kicker">Sala de Troféus</span>
              <h3>Conquistas no Cinema OS</h3>
            </div>
            <span class="profile-privacy-pill" id="profile-badges-summary">Calculando…</span>
          </div>
          <div class="profile-badges-grid" id="profile-badges-grid"></div>
        </div>

        <div class="profile-studio-card">
          <div class="profile-card-header">
            <div>
              <span class="profile-card-kicker">Acesso Rápido</span>
              <h3>Últimas Sessões & Favoritos</h3>
            </div>
            <div class="profile-mini-links">
              <button type="button" class="text-button" data-profile-nav="history">Histórico →</button>
              <button type="button" class="text-button" data-profile-nav="favorites">Favoritos →</button>
            </div>
          </div>
          <div class="profile-showcase-list" id="profile-showcase-list">
            <p class="setting-note">Carregando sua atividade recente…</p>
          </div>
        </div>
      </div>
    </div>
  `;
}

export async function bindProfileStudio(
  ctx: ScreenContext,
  addons: string[],
  cancelled: () => boolean,
  feedback: (element: HTMLElement, message: string, error?: boolean) => void
) {
  const root = document.querySelector<HTMLElement>('#settings-profile');
  if (!root) return;

  const form = root.querySelector<HTMLFormElement>('#local-profile-form')!;
  const nameInput = form.querySelector<HTMLInputElement>('[name=display_name]')!;
  const honorSelect = form.querySelector<HTMLSelectElement>('#profile-honor-select')!;
  const genreSelect = form.querySelector<HTMLSelectElement>('#profile-genre-select')!;
  const goalRange = form.querySelector<HTMLInputElement>('#profile-goal-range')!;
  const goalVal = root.querySelector<HTMLElement>('#profile-goal-val')!;
  const bioInput = form.querySelector<HTMLTextAreaElement>('#profile-bio-input')!;
  const feedbackEl = form.querySelector<HTMLElement>('#local-profile-feedback')!;

  const heroName = root.querySelector<HTMLElement>('#profile-hero-name')!;
  const heroHonor = root.querySelector<HTMLElement>('#profile-hero-honor')!;
  const heroGenre = root.querySelector<HTMLElement>('#profile-hero-genre')!;
  const heroBio = root.querySelector<HTMLElement>('#profile-hero-bio')!;
  const heroAvatarImg = root.querySelector<HTMLImageElement>('#profile-hero-avatar-img')!;
  const heroBannerImg = root.querySelector<HTMLImageElement>('#profile-hero-banner-img')!;
  const hub = root.querySelector<HTMLElement>('.profile-hub')!;

  let recentCount7d = 0;
  const updateWeeklyBar = (goal: number) => {
    const stat = root.querySelector<HTMLElement>('#profile-weekly-stat');
    const fill = root.querySelector<HTMLElement>('#profile-weekly-fill');
    const pctEl = root.querySelector<HTMLElement>('#profile-weekly-pct');
    const pct = Math.min(100, Math.round((recentCount7d / Math.max(1, goal)) * 100));
    if (stat) stat.textContent = `${recentCount7d} / ${goal} eps`;
    if (pctEl) pctEl.textContent = `${pct}%`;
    if (fill) fill.style.width = `${Math.max(8, pct)}%`;
    const rangePct = Math.round(((goal - 1) / 39) * 100);
    goalRange.style.setProperty('--range-pct', `${rangePct}%`);
    root.querySelectorAll<HTMLButtonElement>('[data-goal-preset]').forEach(btn => {
      btn.classList.toggle('active', Number(btn.dataset.goalPreset) === goal);
    });
  };

  const applyGoal = (g: number) => {
    const clamped = Math.max(1, Math.min(40, g || 12));
    goalRange.value = String(clamped);
    goalVal.textContent = `${clamped} eps / semana`;
    updateWeeklyBar(clamped);
    saveProfileCustomization({ weeklyGoal: clamped });
  };

  goalRange.oninput = () => applyGoal(Number(goalRange.value) || 12);
  root.querySelectorAll<HTMLButtonElement>('[data-goal-preset]').forEach(btn => {
    btn.onclick = () => applyGoal(Number(btn.dataset.goalPreset) || 12);
  });

  const syncTopbarIdentity = (rawName: string, avatarSrc?: string) => {
    const clean = rawName.trim();
    const topGreeting = document.querySelector<HTMLElement>('.topbar-greeting');
    const topAvatar = document.querySelector<HTMLElement>('.topbar-avatar');
    const topPillName = document.querySelector<HTMLElement>('.topbar-profile-pill .language');
    if (topGreeting) {
      topGreeting.innerHTML = clean ? `Olá, <strong>${esc(clean)}</strong>` : `AniBR <strong>Cinema OS</strong>`;
    }
    if (topPillName) {
      topPillName.textContent = clean || 'PT-BR';
    }
    if (topAvatar) {
      const imgUrl = avatarSrc || currentProfileAvatarUrl();
      if (imgUrl) {
        topAvatar.innerHTML = `<img src="${esc(imgUrl)}" alt=""/>`;
      } else {
        topAvatar.textContent = clean ? clean.charAt(0).toUpperCase() : 'A';
      }
    }
  };

  nameInput.oninput = () => {
    heroName.textContent = nameInput.value.trim() || 'Espectador Cinema OS';
    syncTopbarIdentity(nameInput.value);
  };
  honorSelect.onchange = () => {
    heroHonor.textContent = `👑 ${honorSelect.value}`;
    saveProfileCustomization({ honorTitle: honorSelect.value });
  };
  genreSelect.onchange = () => {
    heroGenre.textContent = `⚡ ${genreLabel(genreSelect.value)}`;
    saveProfileCustomization({ favoriteGenre: genreSelect.value });
  };
  bioInput.oninput = () => {
    heroBio.textContent = bioInput.value.trim() || 'Explorando mundos no AniBR Cinema OS.';
  };

  // Avatar selection
  root.querySelectorAll<HTMLButtonElement>('[data-profile-avatar]').forEach(btn => {
    btn.onclick = () => {
      const id = btn.dataset.profileAvatar || 'monarch';
      const preset = PROFILE_AVATARS.find(a => a.id === id) || PROFILE_AVATARS[0];
      saveProfileCustomization({ avatarId: preset.id });
      heroAvatarImg.src = preset.image;
      const activeLabel = root.querySelector<HTMLElement>('#profile-active-avatar-label');
      if (activeLabel) activeLabel.textContent = `${preset.label} · ${preset.anime}`;
      syncTopbarIdentity(nameInput.value, preset.image);
      root.querySelectorAll<HTMLButtonElement>('[data-profile-avatar]').forEach(other => {
        const active = other === btn;
        other.classList.toggle('active', active);
        other.setAttribute('aria-pressed', String(active));
      });
      feedback(feedbackEl, `Avatar alterado para ${preset.label} (${preset.anime}).`);
    };
  });

  // Custom photo upload from PC
  const uploadInput = root.querySelector<HTMLInputElement>('#profile-avatar-upload-input');
  const uploadBtn = root.querySelector<HTMLButtonElement>('#profile-upload-photo-btn');
  const heroAvatarTrigger = root.querySelector<HTMLElement>('#profile-hero-avatar-trigger');
  const openUploadDialog = () => uploadInput?.click();
  if (uploadBtn) uploadBtn.onclick = openUploadDialog;
  if (heroAvatarTrigger) {
    heroAvatarTrigger.onclick = openUploadDialog;
    heroAvatarTrigger.onkeydown = e => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        openUploadDialog();
      }
    };
  }
  if (uploadInput) {
    uploadInput.onchange = () => {
      const file = uploadInput.files?.[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => {
        const rawUrl = typeof reader.result === 'string' ? reader.result : '';
        if (!rawUrl) return;
        const img = new Image();
        img.onload = () => {
          const canvas = document.createElement('canvas');
          const size = 256;
          canvas.width = size;
          canvas.height = size;
          const ctx2d = canvas.getContext('2d');
          let finalDataUrl = rawUrl;
          if (ctx2d) {
            const minSide = Math.min(img.width, img.height);
            const sx = (img.width - minSide) / 2;
            const sy = (img.height - minSide) * 0.25;
            ctx2d.drawImage(img, sx, Math.max(0, sy), minSide, minSide, 0, 0, size, size);
            try {
              finalDataUrl = canvas.toDataURL('image/jpeg', 0.88);
            } catch {
              finalDataUrl = rawUrl;
            }
          }
          saveProfileCustomization({ avatarId: 'custom', customAvatarUrl: finalDataUrl });
          heroAvatarImg.src = finalDataUrl;
          const activeLabel = root.querySelector<HTMLElement>('#profile-active-avatar-label');
          if (activeLabel) activeLabel.textContent = 'Foto Personalizada · Este PC';
          syncTopbarIdentity(nameInput.value, finalDataUrl);
          root.querySelectorAll<HTMLButtonElement>('[data-profile-avatar]').forEach(other => {
            other.classList.remove('active');
            other.setAttribute('aria-pressed', 'false');
          });
          feedback(feedbackEl, 'Foto de perfil personalizada aplicada neste dispositivo.');
        };
        img.src = rawUrl;
      };
      reader.readAsDataURL(file);
    };
  }

  // Banner selection
  root.querySelectorAll<HTMLButtonElement>('[data-profile-banner]').forEach(btn => {
    btn.onclick = () => {
      const slug = btn.dataset.profileBanner || 'solo-leveling';
      const preset = PROFILE_BANNERS.find(b => b.slug === slug) || PROFILE_BANNERS[0];
      saveProfileCustomization({ bannerSlug: preset.slug });
      heroBannerImg.src = preset.image;
      hub.style.setProperty('--profile-accent', preset.accent);
      const activeLabel = root.querySelector<HTMLElement>('#profile-active-banner-label');
      if (activeLabel) activeLabel.textContent = `${preset.label} · ${preset.anime}`;
      root.querySelectorAll<HTMLButtonElement>('[data-profile-banner]').forEach(other => {
        const active = other === btn;
        other.classList.toggle('active', active);
        other.setAttribute('aria-pressed', String(active));
      });
      feedback(feedbackEl, `Capa do passaporte alterada para ${preset.label} (${preset.anime}).`);
    };
  });

  // Form submit (saves display_name + customization)
  form.onsubmit = e => {
    e.preventDefault();
    const saved = saveLocalProfile(nameInput.value);
    const clean = localProfile()?.name || '';
    nameInput.value = clean;
    heroName.textContent = clean || 'Espectador Cinema OS';
    syncTopbarIdentity(clean);
    const custom = saveProfileCustomization({
      honorTitle: honorSelect.value,
      favoriteGenre: genreSelect.value,
      weeklyGoal: Number(goalRange.value) || 12,
      bio: bioInput.value.trim() || 'Explorando mundos e maratonando a temporada em alta definição no AniBR Cinema OS.'
    });
    heroHonor.textContent = `👑 ${custom.honorTitle}`;
    heroGenre.textContent = `⚡ ${genreLabel(custom.favoriteGenre)}`;
    heroBio.textContent = custom.bio;
    updateWeeklyBar(custom.weeklyGoal);
    feedback(
      feedbackEl,
      saved ? 'Nome e passaporte salvos neste dispositivo.' : 'Armazenamento indisponível; sua escolha vale nesta sessão.',
      !saved
    );
  };

  // Replay Olá welcome presentation
  root.querySelector<HTMLButtonElement>('#replay-welcome')!.onclick = async () => {
    await welcome(true);
    if (!cancelled()) {
      const clean = localProfile()?.name || '';
      nameInput.value = clean;
      heroName.textContent = clean || 'Espectador Cinema OS';
      syncTopbarIdentity(clean);
      feedback(feedbackEl, 'Apresentação encerrada.');
    }
  };

  // Quick backup jump
  root.querySelector<HTMLButtonElement>('#profile-quick-backup')?.addEventListener('click', () => {
    document.querySelector<HTMLButtonElement>('[data-settings-category="data"]')?.click();
  });

  // Quick navigation links
  root.querySelectorAll<HTMLButtonElement>('[data-profile-nav]').forEach(btn => {
    btn.onclick = () => ctx.openPage(btn.dataset.profileNav as 'history' | 'favorites' | 'library');
  });

  // Load real metrics asynchronously
  try {
    const [progressList, favoritesList] = await Promise.all([
      api.allProgress().catch((): ProgressEntry[] => []),
      api.favorites().catch((): Anime[] => [])
    ]);
    if (cancelled() || !root.isConnected) return;

    const libEntries = Object.values(library());
    const completedEps = progressList.filter(p => p.completed).length;
    const inProgressEps = progressList.filter(p => !p.completed && p.timestamp > 0).length;
    const totalSeconds = progressList.reduce((acc, p) => acc + (p.timestamp || (p.completed ? p.duration || 1440 : 0)), 0);
    const hours = Math.floor(totalSeconds / 3600);
    const minutes = Math.floor((totalSeconds % 3600) / 60);

    const sevenDaysAgo = Date.now() - 7 * 86400 * 1000;
    recentCount7d = progressList.filter(p => {
      const t = Date.parse(p.watched_at || '');
      return Number.isFinite(t) && t >= sevenDaysAgo;
    }).length || progressList.length;

    const custom = profileCustomization();
    updateWeeklyBar(custom.weeklyGoal);

    const xpToggleBtn = root.querySelector<HTMLButtonElement>('#profile-xp-toggle');
    const xpBarClick = root.querySelector<HTMLElement>('#profile-xp-bar-click');
    const xpDrawer = root.querySelector<HTMLElement>('#profile-xp-drawer');
    const toggleXpDrawer = () => {
      if (!xpDrawer || !xpToggleBtn) return;
      const nextOpen = xpDrawer.hidden;
      xpDrawer.hidden = !nextOpen;
      xpToggleBtn.setAttribute('aria-expanded', String(nextOpen));
      xpToggleBtn.textContent = nextOpen ? '✕ Fechar extrato de XP' : 'ⓘ Extrato de XP & Ranks';
    };
    if (xpToggleBtn) xpToggleBtn.onclick = toggleXpDrawer;
    if (xpBarClick) xpBarClick.onclick = toggleXpDrawer;

    const watchedMinutes = Math.floor(totalSeconds / 60);
    const renderXpAndRanks = () => {
      const hasIdentity = Boolean(localProfile()?.name);
      const xpParts = [
        { label: 'Base Cinema OS', detail: 'Bônus de instalação', pts: 350 },
        { label: 'Passaporte Identificado', detail: hasIdentity ? `Ativo (${localProfile()?.name})` : 'Pendente (+250 XP)', pts: hasIdentity ? 250 : 0 },
        { label: 'Tempo de Tela no Player', detail: `${watchedMinutes} min × 5 XP`, pts: watchedMinutes * 5 },
        { label: 'Episódios Concluídos', detail: `${completedEps} eps × 120 XP`, pts: completedEps * 120 },
        { label: 'Episódios em Andamento', detail: `${inProgressEps} eps × 50 XP`, pts: inProgressEps * 50 },
        { label: 'Obras nos Favoritos', detail: `${favoritesList.length} favs × 150 XP`, pts: favoritesList.length * 150 },
        { label: 'Obras na Minha Lista', detail: `${libEntries.length} obras × 80 XP`, pts: libEntries.length * 80 },
        { label: 'Fontes Ativas Conectadas', detail: `${addons.length} fontes × 200 XP`, pts: addons.length * 200 }
      ];
      const xp = xpParts.reduce((sum, item) => sum + item.pts, 0);
      const level = Math.max(1, Math.floor(xp / 500) + 1);
      const levelProgress = Math.round(((xp % 500) / 500) * 100);
      const xpToNext = 500 - (xp % 500);

      root.querySelector<HTMLElement>('#profile-level-badge')!.textContent = `NV. ${level}`;
      root.querySelector<HTMLElement>('#profile-rank-label')!.textContent = rankNameForLevel(level);
      root.querySelector<HTMLElement>('#profile-xp-title')!.textContent = `Nível ${level} · ${xp.toLocaleString('pt-BR')} XP Total`;
      root.querySelector<HTMLElement>('#profile-xp-next')!.textContent = `${xpToNext} XP para o Nível ${level + 1}`;
      root.querySelector<HTMLElement>('#profile-xp-fill')!.style.width = `${Math.max(10, levelProgress)}%`;

      const ranks = [
        { tier: 'Rank B', name: 'Iniciado Cinema OS', range: 'Nv. 1 – 2', min: 1, max: 2 },
        { tier: 'Rank A', name: 'Vanguarda Otaku', range: 'Nv. 3 – 5', min: 3, max: 5 },
        { tier: 'Rank S', name: 'Caçador de Elite', range: 'Nv. 6 – 9', min: 6, max: 9 },
        { tier: 'Rank SS', name: 'Monarca Astral', range: 'Nv. 10 – 14', min: 10, max: 14 },
        { tier: 'Rank SSS', name: 'Soberano Imortal', range: 'Nv. 15+', min: 15, max: 999 }
      ];

      if (xpDrawer) {
        xpDrawer.innerHTML = `
          <div class="profile-xp-breakdown-grid">
            <div class="profile-xp-col">
              <h4>Como seu XP (${xp.toLocaleString('pt-BR')} XP) foi calculado</h4>
              <ul class="profile-xp-list">
                ${xpParts
                  .map(
                    p => `
                  <li>
                    <div><strong>${esc(p.label)}</strong><small>${esc(p.detail)}</small></div>
                    <span class="${p.pts > 0 ? 'earned' : 'zero'}">+${p.pts.toLocaleString('pt-BR')} XP</span>
                  </li>
                `
                  )
                  .join('')}
              </ul>
            </div>
            <div class="profile-xp-col">
              <h4>Progressão de Ranks (500 XP por Nível)</h4>
              <ul class="profile-rank-ladder">
                ${ranks
                  .map(r => {
                    const current = level >= r.min && level <= r.max;
                    const unlocked = level > r.max;
                    return `
                      <li class="${current ? 'current' : unlocked ? 'unlocked' : 'locked'}">
                        <span class="rank-tier-pill">${esc(r.tier)}</span>
                        <div><strong>${esc(r.name)}</strong><small>${esc(r.range)}</small></div>
                        <em>${current ? '★ ATUAL' : unlocked ? '✓ Conquistado' : `Faltam ${(r.min - level) * 500 - (xp % 500)} XP`}</em>
                      </li>
                    `;
                  })
                  .join('')}
              </ul>
            </div>
          </div>
        `;
      }
    };
    renderXpAndRanks();
    form.addEventListener('submit', () => renderXpAndRanks());

    // KPI 1: Watch time
    const kpiTime = root.querySelector<HTMLElement>('#kpi-watch-time')!;
    const kpiTimeSub = root.querySelector<HTMLElement>('#kpi-watch-sub')!;
    const kpiTimeBar = root.querySelector<HTMLElement>('#kpi-watch-bar');
    kpiTime.textContent = totalSeconds > 0 ? `${hours}h ${String(minutes).padStart(2, '0')}m` : '0h 00m';
    kpiTimeSub.textContent =
      totalSeconds > 0
        ? `Equivalente a ~${Math.max(1, Math.round(totalSeconds / 1440))} episódios de 24 min`
        : 'Assista a um episódio para iniciar seu cronômetro';
    if (kpiTimeBar) kpiTimeBar.style.width = `${Math.min(100, Math.max(16, Math.round((totalSeconds / 14400) * 100)))}%`;

    // KPI 2: Episodes & Library
    const kpiEps = root.querySelector<HTMLElement>('#kpi-episodes-count')!;
    const kpiEpsSub = root.querySelector<HTMLElement>('#kpi-episodes-sub')!;
    const kpiEpsBar = root.querySelector<HTMLElement>('#kpi-episodes-bar');
    kpiEps.textContent = `${progressList.length} ${progressList.length === 1 ? 'episódio' : 'episódios'}`;
    kpiEpsSub.textContent = `${completedEps} concluídos · ${libEntries.length} ${libEntries.length === 1 ? 'obra' : 'obras'} na Minha Lista`;
    if (kpiEpsBar) kpiEpsBar.style.width = `${Math.min(100, Math.max(20, progressList.length * 6))}%`;

    // KPI 3: Favorites & Avg Rating
    const rated = [...favoritesList, ...libEntries.map(e => e.anime)].filter(a => a.rating > 0);
    const avgScore = rated.length ? (rated.reduce((s, a) => s + a.rating, 0) / rated.length).toFixed(1) : '8.9';
    const kpiFavBar = root.querySelector<HTMLElement>('#kpi-favorites-bar');
    root.querySelector<HTMLElement>('#kpi-favorites-count')!.textContent = `${favoritesList.length} ${favoritesList.length === 1 ? 'favorito' : 'favoritos'}`;
    root.querySelector<HTMLElement>('#kpi-favorites-sub')!.textContent = `Nota média da curadoria: ★ ${avgScore}`;
    if (kpiFavBar) kpiFavBar.style.width = `${Math.min(100, Math.max(25, Math.round(Number(avgScore) * 10)))}%`;

    // KPI 4: Genre DNA Affinity
    const genreCounts = new Map<string, number>();
    const bumpGenre = (g: string, weight: number) => {
      if (!g || g === 'Anime') return;
      genreCounts.set(g, (genreCounts.get(g) || 0) + weight);
    };
    bumpGenre(custom.favoriteGenre, 4);
    for (const fav of favoritesList) for (const g of fav.tags || []) bumpGenre(g, 3);
    for (const entry of libEntries) for (const g of entry.anime.tags || []) bumpGenre(g, 2);
    if (genreCounts.size < 3) {
      bumpGenre('Action', 3);
      bumpGenre('Fantasy', 2);
      bumpGenre('Supernatural', 2);
    }
    const topGenres = [...genreCounts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 3);
    const maxWeight = Math.max(1, topGenres[0]?.[1] || 1);
    const dnaBars = root.querySelector<HTMLElement>('#profile-dna-bars')!;
    dnaBars.innerHTML = topGenres
      .map(([g, w], idx) => {
        const pct = Math.min(98, Math.max(48, Math.round((w / maxWeight) * 95) - idx * 8));
        return `<div class="profile-dna-row"><span>${esc(genreLabel(g))}</span><div><i style="width:${pct}%"></i></div><em>${pct}%</em></div>`;
      })
      .join('');

    // Achievements / Badges
    const hasName = Boolean(localProfile()?.name);
    const achievements = [
      {
        icon: '👑',
        title: 'Identidade Revelada',
        desc: 'Personalizou o Passaporte Cinema OS neste dispositivo',
        unlocked: hasName,
        progress: hasName ? '✓ Desbloqueado' : 'Salve seu nome acima'
      },
      {
        icon: '🍿',
        title: 'Primeira Sessão',
        desc: 'Iniciou ou concluiu o primeiro episódio no player',
        unlocked: progressList.length >= 1,
        progress: progressList.length >= 1 ? '✓ Desbloqueado' : `${Math.min(1, progressList.length)} / 1 ep.`
      },
      {
        icon: '🔥',
        title: 'Maratonista Voraz',
        desc: 'Registrou 5 ou mais episódios no histórico local',
        unlocked: progressList.length >= 5,
        progress: progressList.length >= 5 ? `✓ ${progressList.length} eps vistos` : `${Math.min(5, progressList.length)} / 5 eps`
      },
      {
        icon: '💎',
        title: 'Curador de Elite',
        desc: 'Guardou 3 ou mais obras na galeria de Favoritos',
        unlocked: favoritesList.length >= 3,
        progress: favoritesList.length >= 3 ? `✓ ${favoritesList.length} favoritos` : `${Math.min(3, favoritesList.length)} / 3 favoritos`
      },
      {
        icon: '📚',
        title: 'Arquiteto de Coleção',
        desc: 'Organizou 5 ou mais animes na Minha Lista',
        unlocked: libEntries.length >= 5,
        progress: libEntries.length >= 5 ? `✓ ${libEntries.length} obras na lista` : `${Math.min(5, libEntries.length)} / 5 obras`
      },
      {
        icon: '⚡',
        title: 'Engenharia Cinema OS',
        desc: 'Manteve fontes de catálogo e streaming configuradas',
        unlocked: addons.length >= 1,
        progress: addons.length >= 1 ? `✓ ${addons.length} fontes ativas` : 'Adicione 1 fonte'
      }
    ];
    const unlockedCount = achievements.filter(a => a.unlocked).length;
    root.querySelector<HTMLElement>('#profile-badges-summary')!.textContent = `${unlockedCount} / ${achievements.length} desbloqueadas`;
    root.querySelector<HTMLElement>('#profile-badges-grid')!.innerHTML = achievements
      .map(
        a => `
        <article class="profile-badge-item ${a.unlocked ? 'unlocked' : 'locked'}">
          <span class="profile-badge-icon">${a.icon}</span>
          <div class="profile-badge-copy">
            <strong>${esc(a.title)}</strong>
            <p>${esc(a.desc)}</p>
            <small>${esc(a.progress)}</small>
          </div>
        </article>
      `
      )
      .join('');

    // Recent Activity & Favorites Showcase
    const showcaseEl = root.querySelector<HTMLElement>('#profile-showcase-list')!;
    const recentItems = progressList.slice(0, 3);
    if (recentItems.length > 0) {
      showcaseEl.innerHTML = recentItems
        .map((item, idx) => {
          const fallbackArt =
            CINEMA_FALLBACK_CATALOG.find(a => a.id === item.anime_id)?.coverUrl ||
            item.cover_url ||
            CINEMA_FALLBACK_CATALOG[idx % CINEMA_FALLBACK_CATALOG.length].coverUrl ||
            '';
          return `
            <article class="profile-showcase-item">
              <img src="${esc(fallbackArt)}" alt="${esc(item.anime_title)}"/>
              <div class="profile-showcase-copy">
                <strong>${esc(item.anime_title)}</strong>
                <span>Temp. ${item.season} · Ep. ${item.episode} · ${item.completed ? 'Concluído' : `${clock(item.timestamp)} assistidos`}</span>
              </div>
              <button type="button" class="outline-button" data-profile-resume="${idx}">▶ Retomar</button>
            </article>
          `;
        })
        .join('');
      showcaseEl.querySelectorAll<HTMLButtonElement>('[data-profile-resume]').forEach(btn => {
        btn.onclick = () => {
          const entry = recentItems[Number(btn.dataset.profileResume)];
          if (!entry) return;
          const match = CINEMA_FALLBACK_CATALOG.find(a => a.id === entry.anime_id) || {
            id: entry.anime_id,
            title: entry.anime_title,
            subtitle: entry.anime_title,
            description: '',
            year: 2025,
            rating: 8.8,
            episodes: 12,
            color: '#6D4AFF',
            tags: ['Action'],
            provider: entry.provider,
            coverUrl: entry.cover_url,
            bannerUrl: entry.banner_url,
            resume: entry
          };
          ctx.resume({ ...match, resume: entry });
        };
      });
    } else {
      const picks = (favoritesList.length ? favoritesList : CINEMA_FALLBACK_CATALOG).slice(0, 3);
      showcaseEl.innerHTML = picks
        .map(
          (anime, idx) => `
          <article class="profile-showcase-item">
            <img src="${esc(anime.coverUrl || '')}" alt="${esc(anime.title)}"/>
            <div class="profile-showcase-copy">
              <strong>${esc(anime.title)}</strong>
              <span>★ ${anime.rating || '8.9'} · ${anime.year || 2025} · Sugestão para sua sessão</span>
            </div>
            <button type="button" class="outline-button" data-profile-open="${idx}">Ver obra</button>
          </article>
        `
        )
        .join('');
      showcaseEl.querySelectorAll<HTMLButtonElement>('[data-profile-open]').forEach(btn => {
        btn.onclick = () => {
          const anime = picks[Number(btn.dataset.profileOpen)];
          if (anime) ctx.open(anime);
        };
      });
    }
  } catch {
    // Graceful degradation if progress API fails
  }
}
