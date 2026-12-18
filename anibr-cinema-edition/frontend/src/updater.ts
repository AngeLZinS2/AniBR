export interface ReleaseAssetInfo {
  name: string;
  download_url: string;
  size: number;
  content_type: string;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  tag_name: string;
  update_available: boolean;
  release_name: string;
  release_notes: string;
  published_at: string;
  release_url: string;
  platform: string;
  install_mode: string;
  recommended_asset: ReleaseAssetInfo | null;
  checksum_url: string | null;
  assets: ReleaseAssetInfo[];
}

export interface UpdateDownloadProgress {
  stage: 'downloading' | 'verifying' | 'launching' | 'done' | string;
  downloaded: number;
  total: number;
  percent: number;
  message: string;
}

export interface UpdateInstallResult {
  downloaded_path: string;
  sha256_verified: boolean;
  launched: boolean;
  requires_restart: boolean;
  message: string;
}

const DISMISSED_KEY = 'anibr-dismissed-update';
const CACHE_TTL_MS = 15 * 60 * 1000;
const LATEST_RELEASE_API = 'https://api.github.com/repos/AngeLZinS2/AniBR/releases/latest';
const ALLOWED_PREFIX = 'https://github.com/AngeLZinS2/AniBR/releases/download/';

let cachedEntry: { at: number; result: UpdateCheckResult } | null = null;
let inflightCheck: Promise<UpdateCheckResult> | null = null;

type ParsedSemver = { major: number; minor: number; patch: number; pre: string | null };

function parseSemver(raw: string): ParsedSemver | null {
  const cleaned = raw.trim().replace(/^[vV]/, '').split('+')[0];
  if (!cleaned) return null;
  const dash = cleaned.indexOf('-');
  const core = dash >= 0 ? cleaned.slice(0, dash) : cleaned;
  const pre = dash >= 0 ? cleaned.slice(dash + 1).trim() || null : null;
  const parts = core.split('.');
  if (parts.length > 3) return null;
  const nums = [parts[0], parts[1] ?? '0', parts[2] ?? '0'].map((part) => {
    if (!/^\d+$/.test(part)) return Number.NaN;
    return Number(part);
  });
  if (nums.some((n) => !Number.isSafeInteger(n) || n < 0)) return null;
  return { major: nums[0], minor: nums[1], patch: nums[2], pre };
}

function comparePrerelease(a: string, b: string): number {
  const aParts = a.split('.');
  const bParts = b.split('.');
  const len = Math.max(aParts.length, bParts.length);
  for (let i = 0; i < len; i++) {
    const ap = aParts[i];
    const bp = bParts[i];
    if (ap === undefined) return -1;
    if (bp === undefined) return 1;
    const aNum = /^\d+$/.test(ap) ? Number(ap) : null;
    const bNum = /^\d+$/.test(bp) ? Number(bp) : null;
    if (aNum !== null && bNum !== null) {
      if (aNum !== bNum) return aNum > bNum ? 1 : -1;
      continue;
    }
    if (aNum !== null && bNum === null) return -1;
    if (aNum === null && bNum !== null) return 1;
    if (ap !== bp) return ap > bp ? 1 : -1;
  }
  return 0;
}

/** Compares two version strings (`v0.3.14` vs `0.3.13`), returning `1`, `0`, or `-1`. */
export function compareVersions(a: string, b: string): number {
  const pa = parseSemver(a);
  const pb = parseSemver(b);
  if (!pa || !pb) return 0;
  for (const key of ['major', 'minor', 'patch'] as const) {
    if (pa[key] !== pb[key]) return pa[key] > pb[key] ? 1 : -1;
  }
  if (pa.pre === null && pb.pre !== null) return 1;
  if (pa.pre !== null && pb.pre === null) return -1;
  if (pa.pre !== null && pb.pre !== null) return comparePrerelease(pa.pre, pb.pre);
  return 0;
}

/** Returns true when `latest` is strictly newer than `current`. */
export function isNewerVersion(latest: string, current: string): boolean {
  return compareVersions(latest, current) > 0;
}

/** Formats byte sizes cleanly (`12,4 MB`, `850 KB`, `0 B`). */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
  if (bytes < 1024) return `${Math.round(bytes)} B`;
  const units = ['KB', 'MB', 'GB'];
  let value = bytes / 1024;
  let index = 0;
  while (value >= 1024 && index < units.length - 1) {
    value /= 1024;
    index++;
  }
  return `${value.toFixed(value >= 100 ? 0 : 1).replace('.', ',')} ${units[index]}`;
}

/** Extracts concise highlight lines from release markdown notes. */
export function summarizeReleaseNotes(markdown: string, maxLines = 8): string[] {
  if (!markdown?.trim()) return [];
  const lines: string[] = [];
  for (const raw of markdown.split(/\r?\n/)) {
    const trimmed = raw.trim();
    if (!trimmed || /^---+$/.test(trimmed) || /^\|?[\s:-]+\|[\s|:-]*$/.test(trimmed)) continue;
    const cleaned = trimmed
      .replace(/^#{1,6}\s+/, '')
      .replace(/^[-*•]\s+/, '')
      .replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
      .replace(/`([^`]+)`/g, '$1')
      .replace(/\*\*([^*]+)\*\*/g, '$1')
      .replace(/^\|(.*)\|$/, '$1')
      .replace(/\s*\|\s*/g, ' · ')
      .trim();
    if (!cleaned) continue;
    lines.push(cleaned);
    if (lines.length >= maxLines) break;
  }
  return lines;
}

export function dismissedUpdateTag(): string | null {
  try {
    return typeof localStorage !== 'undefined' ? localStorage.getItem(DISMISSED_KEY) : null;
  } catch {
    return null;
  }
}

export function dismissUpdateTag(tag: string): void {
  try {
    if (typeof localStorage !== 'undefined') localStorage.setItem(DISMISSED_KEY, tag);
  } catch {}
}

/** Returns true when a startup notification banner should be displayed. */
export function shouldNotifyUpdate(
  info: UpdateCheckResult | null,
  dismissedTag: string | null = dismissedUpdateTag(),
): boolean {
  if (!info || !info.update_available || !info.tag_name) return false;
  return dismissedTag !== info.tag_name;
}

export function cachedUpdateResult(): UpdateCheckResult | null {
  return cachedEntry?.result ?? null;
}

function webPlatformAsset(assets: ReleaseAssetInfo[]): ReleaseAssetInfo | null {
  const ua = typeof navigator !== 'undefined' ? navigator.userAgent.toLowerCase() : '';
  if (ua.includes('win')) {
    return (
      assets.find((a) => a.name.toLowerCase().endsWith('-setup.exe')) ||
      assets.find((a) => a.name.toLowerCase().endsWith('.msi')) ||
      assets.find((a) => a.name.toLowerCase().endsWith('.exe')) ||
      null
    );
  }
  if (ua.includes('mac')) {
    return assets.find((a) => a.name.toLowerCase().endsWith('.dmg')) || null;
  }
  if (ua.includes('linux')) {
    return (
      assets.find((a) => a.name.toLowerCase().endsWith('.appimage')) ||
      assets.find((a) => a.name.toLowerCase().endsWith('.deb')) ||
      null
    );
  }
  return null;
}

async function fetchWebPreviewRelease(): Promise<UpdateCheckResult> {
  const currentVersion =
    typeof __APP_VERSION__ !== 'undefined' ? String(__APP_VERSION__) : '0.3.14';
  const response = await fetch(LATEST_RELEASE_API, {
    headers: { Accept: 'application/vnd.github+json' },
    signal: AbortSignal.timeout(15000),
  });
  if (!response.ok) {
    throw new Error(`GitHub Releases respondeu com HTTP ${response.status}.`);
  }
  const release = (await response.json()) as {
    tag_name: string;
    name?: string;
    body?: string;
    html_url: string;
    published_at?: string;
    assets?: Array<{
      name: string;
      browser_download_url: string;
      size: number;
      content_type?: string;
    }>;
  };
  const allAssets = release.assets ?? [];
  const checksumUrl =
    allAssets
      .find(
        (a) =>
          a.name.toLowerCase() === 'sha256sums.txt' &&
          a.browser_download_url.startsWith(ALLOWED_PREFIX),
      )
      ?.browser_download_url ?? null;
  const assets: ReleaseAssetInfo[] = allAssets
    .filter(
      (a) =>
        a.name.toLowerCase() !== 'sha256sums.txt' &&
        a.browser_download_url.startsWith(ALLOWED_PREFIX),
    )
    .map((a) => ({
      name: a.name,
      download_url: a.browser_download_url,
      size: a.size,
      content_type: a.content_type || 'application/octet-stream',
    }));
  const latestVersion = release.tag_name.trim().replace(/^[vV]/, '');
  const recommended = webPlatformAsset(assets);
  return {
    current_version: currentVersion,
    latest_version: latestVersion,
    tag_name: release.tag_name,
    update_available: isNewerVersion(latestVersion, currentVersion),
    release_name: release.name?.trim() || release.tag_name,
    release_notes: release.body?.trim() || '',
    published_at: release.published_at || '',
    release_url: release.html_url,
    platform: 'web-preview',
    install_mode: recommended ? 'manual' : 'manual',
    recommended_asset: recommended,
    checksum_url: checksumUrl,
    assets,
  };
}

/** Checks GitHub Releases (`AngeLZinS2/AniBR`) for a newer AniBR version. */
export async function checkForUpdates(force = false): Promise<UpdateCheckResult> {
  if (!force && cachedEntry && Date.now() - cachedEntry.at < CACHE_TTL_MS) {
    return cachedEntry.result;
  }
  if (!force && inflightCheck) return inflightCheck;

  const isDesktop = typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;
  const task = (async () => {
    const result = isDesktop
      ? await (await import('@tauri-apps/api/core')).invoke<UpdateCheckResult>('check_for_updates')
      : await fetchWebPreviewRelease();
    cachedEntry = { at: Date.now(), result };
    return result;
  })().finally(() => {
    inflightCheck = null;
  });

  inflightCheck = task;
  return task;
}

/** Downloads, SHA-256 verifies, and launches the recommended GitHub Release installer. */
export async function downloadAndInstallUpdate(
  info: UpdateCheckResult,
  onProgress: (progress: UpdateDownloadProgress) => void,
): Promise<UpdateInstallResult> {
  const isDesktop = typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;
  const asset = info.recommended_asset;
  if (!isDesktop) {
    const targetUrl = asset?.download_url || info.release_url;
    window.open(targetUrl, '_blank', 'noopener,noreferrer');
    return {
      downloaded_path: '',
      sha256_verified: false,
      launched: false,
      requires_restart: false,
      message: 'Download aberto no navegador. Execute no app desktop para instalação direta.',
    };
  }
  if (!asset) {
    throw new Error('Nenhum instalador compatível com esta plataforma foi encontrado nesta release.');
  }
  const { Channel, invoke } = await import('@tauri-apps/api/core');
  const channel = new Channel<UpdateDownloadProgress>();
  channel.onmessage = (progress) => onProgress(progress);
  return invoke<UpdateInstallResult>('download_and_install_update', {
    assetName: asset.name,
    downloadUrl: asset.download_url,
    tagName: info.tag_name,
    checksumUrl: info.checksum_url,
    onProgress: channel,
  });
}
