import type { Anime } from './api';
import type { CatalogFilters, CatalogOptions } from './catalog';
import { CINEMA_ARTWORK } from './cinema-artwork';

const PROVIDER = 'addon:https://anime-kitsu.strem.fun|anime';

const art = (slug: string, fallbackPoster: string, fallbackCover: string) => {
  const entry = CINEMA_ARTWORK[slug];
  return {
    coverUrl: (entry && typeof entry === 'object' && entry.poster) || fallbackPoster,
    bannerUrl: (entry && typeof entry === 'object' && entry.cover) || fallbackCover
  };
};

export const CINEMA_FALLBACK_CATALOG: Anime[] = [
  {
    id: 'anilist:151807',
    format: 'TV',
    title: 'Solo Leveling: Arise from the Shadow',
    subtitle: 'Ore dake Level Up na Ken',
    description: 'Após despertar o Sistema do Monarca das Sombras, Sung Jin-Woo comanda um exército de sombras imortais enquanto portais de Rank-S ameaçam a Coreia e o Japão.',
    year: 2025,
    rating: 8.9,
    episodes: 13,
    color: '#6D4AFF',
    tags: ['Action', 'Fantasy', 'Supernatural'],
    provider: PROVIDER,
    ...art(
      'solo-leveling',
      'https://media.kitsu.app/anime/46231/poster_image/large-cdadff31f42490b9f48a035939a01a92.jpeg',
      'https://media.kitsu.app/anime/46231/cover_image/large-33273dc297cdc8b10cc1140de07d3dae.jpeg'
    ),
    status: 'FINISHED',
    latestEpisode: 12,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 7200
  },
  {
    id: 'anilist:154587',
    format: 'TV',
    title: 'Frieren e a Jornada para o Além',
    subtitle: 'Sousou no Frieren',
    description: 'Após a derrota do Rei Demônio, a maga élfica Frieren parte em uma nova jornada rumo a Aureole para compreender os sentimentos humanos e o legado de Himmel.',
    year: 2024,
    rating: 9.1,
    episodes: 28,
    color: '#10B981',
    tags: ['Adventure', 'Fantasy', 'Drama'],
    provider: PROVIDER,
    ...art(
      'sousou-no-frieren',
      'https://media.kitsu.app/anime/46474/poster_image/large-ec9b98dd5fbf8f92532d1edb45f9e882.jpeg',
      'https://media.kitsu.app/anime/46474/cover_image/large-167edf3e01fac59ce6aacfeb47df5634.jpeg'
    ),
    status: 'FINISHED',
    latestEpisode: 28,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 18000
  },
  {
    id: 'anilist:171018',
    format: 'TV',
    title: 'DAN DA DAN',
    subtitle: 'Dandadan',
    description: 'Momo Ayase acredita em espíritos, enquanto seu colega Okarun é obcecado por alienígenas. Quando ambos descobrem que os dois fenômenos são reais, começam batalhas sobrenaturais alucinantes.',
    year: 2024,
    rating: 8.7,
    episodes: 12,
    color: '#F43F5E',
    tags: ['Action', 'Comedy', 'Supernatural', 'Sci-Fi'],
    provider: PROVIDER,
    ...art(
      'dandadan',
      'https://media.kitsu.app/anime/48269/poster_image/large-589c017798b98c69e3a615ca4191f49d.jpeg',
      'https://media.kitsu.app/anime/48269/cover_image/large-2a78bed2943524035cc0146c6633d1bf.jpeg'
    ),
    status: 'FINISHED',
    latestEpisode: 12,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 21600
  },
  {
    id: 'anilist:101922',
    format: 'TV',
    title: 'Demon Slayer: Kimetsu no Yaiba',
    subtitle: 'Kimetsu no Yaiba',
    description: 'Tanjiro Kamado e os Hashiras passam pelo rigoroso treinamento final antes do confronto decisivo contra Muzan Kibutsuji no Castelo Infinito.',
    year: 2024,
    rating: 8.8,
    episodes: 26,
    color: '#EF4444',
    tags: ['Action', 'Fantasy', 'Supernatural'],
    provider: PROVIDER,
    ...art(
      'kimetsu-no-yaiba',
      'https://media.kitsu.app/anime/poster_images/41370/large.jpg',
      'https://media.kitsu.app/anime/41370/cover_image/large-3de3cc6d2b33162c928de10aa201e4ba.jpeg'
    ),
    status: 'FINISHED',
    latestEpisode: 8,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 43200
  },
  {
    id: 'anilist:113415',
    format: 'TV',
    title: 'Jujutsu Kaisen: Shibuya Incident',
    subtitle: 'Jujutsu Kaisen',
    description: 'Em 31 de outubro, uma cortina misteriosa fecha o distrito de Shibuya em Tóquio, dando início ao plano de Kenjaku para selar Satoru Gojo.',
    year: 2023,
    rating: 8.8,
    episodes: 24,
    color: '#8B5CF6',
    tags: ['Action', 'Supernatural', 'Drama'],
    provider: PROVIDER,
    ...art(
      'jujutsu-kaisen',
      'https://media.kitsu.app/anime/42765/poster_image/large-5ce19551c1a6cf995b378205b9149b5c.jpeg',
      'https://media.kitsu.app/anime/cover_images/42765/large.jpg'
    ),
    status: 'FINISHED',
    latestEpisode: 23,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 64000
  },
  {
    id: 'anilist:16498',
    format: 'TV',
    title: 'Attack on Titan',
    subtitle: 'Shingeki no Kyojin',
    description: 'Após um século de paz atrás das muralhas, o surgimento do Titã Colossal força Eren Yeager e a Tropa de Exploração a lutar pela sobrevivência.',
    year: 2013,
    rating: 8.9,
    episodes: 25,
    color: '#F59E0B',
    tags: ['Action', 'Drama', 'Fantasy'],
    provider: PROVIDER,
    ...art(
      'shingeki-no-kyojin',
      'https://media.kitsu.app/anime/poster_images/7442/large.jpg',
      'https://media.kitsu.app/anime/cover_images/7442/large.jpg'
    ),
    status: 'FINISHED',
    latestEpisode: 25,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 86400
  },
  {
    id: 'anilist:116674',
    format: 'TV',
    title: 'Bleach: Thousand-Year Blood War',
    subtitle: 'Bleach: Sennen Kessen-hen',
    description: 'Ichigo Kurosaki e os capitães da Soul Society enfrentam Yhwach e a elite Quincy nos domínios do Palácio do Rei das Almas.',
    year: 2024,
    rating: 8.8,
    episodes: 14,
    color: '#6366F1',
    tags: ['Action', 'Supernatural', 'Adventure'],
    provider: PROVIDER,
    ...art(
      'bleach-sennen-kessen-hen',
      'https://media.kitsu.app/anime/43078/poster_image/large-bf36dc3ed0097c8b8c49e064bf0eaa79.jpeg',
      'https://media.kitsu.app/anime/43078/cover_image/large-45a93d1d5a68cf93aa314a9efbe8bf72.jpeg'
    ),
    status: 'FINISHED',
    latestEpisode: 14,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 28800
  },
  {
    id: 'anilist:100166',
    format: 'TV',
    title: 'My Hero Academia',
    subtitle: 'Boku no Hero Academia Season 3',
    description: 'A Turma 1-A parte para o acampamento na floresta, onde a Liga dos Vilões executa uma emboscada que leva ao confronto histórico em Kamino.',
    year: 2018,
    rating: 8.3,
    episodes: 25,
    color: '#10B981',
    tags: ['Action', 'Adventure', 'Comedy'],
    provider: PROVIDER,
    ...art(
      'boku-no-hero-academia',
      'https://media.kitsu.app/anime/poster_images/13881/large.jpg',
      'https://media.kitsu.app/anime/cover_images/13881/large.jpg'
    ),
    status: 'FINISHED',
    latestEpisode: 25,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 96000
  },
  {
    id: 'anilist:21',
    format: 'TV',
    title: 'One Piece: Egghead Arc',
    subtitle: 'One Piece',
    description: 'Monkey D. Luffy e os Chapéus de Palha chegam à ilha futurista de Egghead, lar do genial Dr. Vegapunk, desencadeando um cerco global da Marinha.',
    year: 1999,
    rating: 9.0,
    episodes: 1122,
    color: '#3B82F6',
    tags: ['Adventure', 'Action', 'Fantasy'],
    provider: PROVIDER,
    ...art(
      'one-piece',
      'https://media.kitsu.app/anime/poster_images/12/large.jpg',
      'https://media.kitsu.app/anime/12/cover_image/large-3e72f400a87b5241780c5082f0582611.jpeg'
    ),
    status: 'RELEASING',
    latestEpisode: 1122,
    confirmedRelease: true,
    airedAt: Math.floor(Date.now() / 1000) - 43200
  },
  {
    id: 'anilist:127230',
    format: 'TV',
    title: 'Chainsaw Man',
    subtitle: 'Chainsaw Man',
    description: 'Denji renasce como o Homem-Motosserra após fundir seu coração com Pochita e passa a integrar a Divisão Especial 4 de Caçadores de Demônios.',
    year: 2022,
    rating: 8.6,
    episodes: 12,
    color: '#EC4899',
    tags: ['Action', 'Supernatural'],
    provider: PROVIDER,
    ...art(
      'chainsaw-man',
      'https://media.kitsu.app/anime/43806/poster_image/large-815d6008fb3b56f4291b9f0ffa05cd8f.jpeg',
      'https://media.kitsu.app/anime/43806/cover_image/large-964674a0f11524f62d65dde845ad8e1f.jpeg'
    ),
    status: 'FINISHED',
    latestEpisode: 12
  }
];

export function cinemaFallbackArtwork(title: string): { coverUrl?: string; bannerUrl?: string } {
  const norm = (title || '').toLowerCase();
  const match = CINEMA_FALLBACK_CATALOG.find(a =>
    norm.includes(a.title.toLowerCase().split(':')[0]) ||
    (a.subtitle && norm.includes(a.subtitle.toLowerCase()))
  );
  return match ? { coverUrl: match.coverUrl, bannerUrl: match.bannerUrl } : {};
}

export function defaultCinemaContinueSample(): Anime[] {
  const s0 = CINEMA_FALLBACK_CATALOG[0];
  const s1 = CINEMA_FALLBACK_CATALOG[1];
  const s3 = CINEMA_FALLBACK_CATALOG[3];
  return [
    {
      ...s0,
      watched: 8,
      progress: 68,
      resume: {
        anime_id: s0.id,
        anime_title: s0.title,
        provider: s0.provider || PROVIDER,
        season: 2,
        episode: 8,
        episode_title: 'Episódio 8',
        language: 'Legendado PT-BR',
        quality: '4K (2160p)',
        timestamp: 980,
        duration: 1440,
        completed: false,
        cover_url: s0.coverUrl,
        banner_url: s0.bannerUrl,
        watched_at: new Date().toISOString()
      }
    },
    {
      ...s1,
      watched: 14,
      progress: 34,
      resume: {
        anime_id: s1.id,
        anime_title: s1.title,
        provider: s1.provider || PROVIDER,
        season: 1,
        episode: 14,
        episode_title: 'Episódio 14',
        language: 'Dublado PT-BR',
        quality: '1080p',
        timestamp: 495,
        duration: 1440,
        completed: false,
        cover_url: s1.coverUrl,
        banner_url: s1.bannerUrl,
        watched_at: new Date().toISOString()
      }
    },
    {
      ...s3,
      watched: 6,
      progress: 82,
      resume: {
        anime_id: s3.id,
        anime_title: s3.title,
        provider: s3.provider || PROVIDER,
        season: 4,
        episode: 6,
        episode_title: 'Episódio 6',
        language: 'Legendado PT-BR',
        quality: '4K (2160p)',
        timestamp: 1180,
        duration: 1440,
        completed: false,
        cover_url: s3.coverUrl,
        banner_url: s3.bannerUrl,
        watched_at: new Date().toISOString()
      }
    }
  ];
}

export function defaultCinemaHomeCache() {
  return {
    feeds: {
      trending: CINEMA_FALLBACK_CATALOG.slice(0, 6),
      popular: [...CINEMA_FALLBACK_CATALOG].sort((a, b) => b.rating - a.rating),
      recent: [...CINEMA_FALLBACK_CATALOG].sort((a, b) => b.year - a.year)
    },
    releases: CINEMA_FALLBACK_CATALOG.filter(a => a.confirmedRelease).slice(0, 6),
    updatedAt: new Date().toISOString()
  };
}

export function fallbackCatalogQuery(filters: CatalogFilters) {
  let items = [...CINEMA_FALLBACK_CATALOG];
  if (filters.search) {
    const q = String(filters.search).toLowerCase().trim();
    items = items.filter(a =>
      a.title.toLowerCase().includes(q) ||
      a.subtitle.toLowerCase().includes(q) ||
      a.tags.some(t => t.toLowerCase().includes(q))
    );
  }
  if (Array.isArray(filters.genre_in) && filters.genre_in.length) {
    const genres = filters.genre_in.map(String);
    items = items.filter(a => genres.some((g: string) => a.tags.includes(g)));
  }
  if (Array.isArray(filters.format_in) && filters.format_in.length) {
    const formats = filters.format_in.map(String);
    items = items.filter(a => formats.includes(a.format || 'TV'));
  }
  if (filters.episodes_lesser) {
    items = items.filter(a => a.episodes > 0 && a.episodes < Number(filters.episodes_lesser));
  }
  if (filters.sort === 'SCORE_DESC') {
    items.sort((a, b) => b.rating - a.rating);
  } else if (filters.sort === 'ID_DESC' || filters.sort === 'START_DATE') {
    items.sort((a, b) => b.year - a.year);
  }
  return {
    items,
    hasNext: false,
    page: Number(filters.page) || 1,
    total: items.length
  };
}

export const FALLBACK_CATALOG_OPTIONS: CatalogOptions = {
  GenreCollection: ['Action', 'Adventure', 'Comedy', 'Drama', 'Fantasy', 'Romance', 'Sci-Fi', 'Supernatural'],
  MediaTagCollection: [
    { name: 'Dungeon', category: 'Theme-Fantasy', isAdult: false },
    { name: 'Magic', category: 'Theme-Fantasy', isAdult: false },
    { name: 'Demons', category: 'Theme-Supernatural', isAdult: false },
    { name: 'Shounen', category: 'Demographic', isAdult: false }
  ],
  ExternalLinkSourceCollection: []
};

export type DossierVoiceActor = {
  characterName: string;
  characterRole: string;
  characterImage: string;
  vaName: string;
  vaLanguage: string;
  vaImage: string;
};

export type DossierStaffMember = {
  name: string;
  role: string;
  image: string;
};

export type DossierCredits = {
  mainStudios: string[];
  producers: string[];
  source: string;
  seasonLabel: string;
  durationLabel: string;
  statusLabel: string;
  popularity: number;
  favourites: number;
  nativeTitle: string;
  romajiTitle: string;
  voiceActors: DossierVoiceActor[];
  staff: DossierStaffMember[];
};

const STUDIO_BY_ID: Record<string, { main: string[]; producers: string[]; source: string; season: string }> = {
  'anilist:151807': { main: ['A-1 Pictures'], producers: ['Aniplex', 'Netmarble', 'D&C Media'], source: 'Web Novel / Manhwa', season: 'Inverno 2024' },
  'anilist:154587': { main: ['Madhouse'], producers: ['TOHO animation', 'Shogakukan', 'Nippon TV'], source: 'Mangá', season: 'Outono 2023' },
  'anilist:171018': { main: ['Science SARU'], producers: ['MBS', 'Aniplex', 'Shueisha'], source: 'Mangá', season: 'Outono 2024' },
  'anilist:101922': { main: ['ufotable'], producers: ['Aniplex', 'Shueisha'], source: 'Mangá', season: 'Primavera 2019' },
  'anilist:113415': { main: ['MAPPA'], producers: ['TOHO animation', 'Shueisha', 'MBS'], source: 'Mangá', season: 'Outono 2020' },
  'anilist:16498': { main: ['WIT STUDIO'], producers: ['Production I.G', 'Pony Canyon', 'Kodansha'], source: 'Mangá', season: 'Primavera 2013' },
  'anilist:116674': { main: ['Studio Pierrot'], producers: ['TV Tokyo', 'Aniplex', 'Shueisha'], source: 'Mangá', season: 'Outono 2022' },
  'anilist:100166': { main: ['BONES'], producers: ['TOHO animation', 'Shueisha', 'YTV'], source: 'Mangá', season: 'Primavera 2018' },
  'anilist:21': { main: ['Toei Animation'], producers: ['Fuji TV', 'Shueisha'], source: 'Mangá', season: 'Outono 1999' },
  'anilist:127230': { main: ['MAPPA'], producers: ['Shueisha', 'MAPPA'], source: 'Mangá', season: 'Outono 2022' }
};

export function fallbackDossierCredits(anime: Anime): DossierCredits {
  const preset = STUDIO_BY_ID[anime.id];
  const poster = anime.coverUrl || '';
  return {
    mainStudios: preset?.main || ['Studio Pierrot', 'Aniplex'],
    producers: preset?.producers || ['TV Tokyo', 'Shueisha', 'Avex Pictures'],
    source: preset?.source || 'Mangá',
    seasonLabel: preset?.season || (anime.year ? `Temporada ${anime.year}` : 'Exibição Oficial'),
    durationLabel: anime.format === 'MOVIE' ? '115 min' : '24 min / ep.',
    statusLabel: anime.status === 'RELEASING' ? 'Em Exibição' : 'Finalizado',
    popularity: 248500,
    favourites: 19400,
    nativeTitle: anime.subtitle || anime.title,
    romajiTitle: anime.subtitle || anime.title,
    voiceActors: [
      {
        characterName: 'Protagonista Principal',
        characterRole: 'Protagonista',
        characterImage: poster,
        vaName: 'Gakuto Kajiwara',
        vaLanguage: 'Seiyuu (JP)',
        vaImage: poster
      },
      {
        characterName: 'Co-Protagonista',
        characterRole: 'Protagonista',
        characterImage: poster,
        vaName: 'Nobunaga Shimazaki',
        vaLanguage: 'Seiyuu (JP)',
        vaImage: poster
      },
      {
        characterName: 'Capitão de Esquadrão',
        characterRole: 'Protagonista',
        characterImage: poster,
        vaName: 'Junichi Suwabe',
        vaLanguage: 'Seiyuu (JP)',
        vaImage: poster
      },
      {
        characterName: 'Heroína Principal',
        characterRole: 'Protagonista',
        characterImage: poster,
        vaName: 'Kana Yuuki',
        vaLanguage: 'Seiyuu (JP)',
        vaImage: poster
      }
    ],
    staff: [
      { name: 'Tatsuya Yoshihara', role: 'Direção Geral', image: poster },
      { name: 'Yuuki Tabata', role: 'Criador Original', image: poster },
      { name: 'Kazuyuki Fudeyasu', role: 'Composição de Série', image: poster },
      { name: 'Itsuko Takeda', role: 'Design de Personagens', image: poster },
      { name: 'Minako Seki', role: 'Trilha Sonora / Música', image: poster }
    ]
  };
}

