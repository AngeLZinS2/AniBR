export type PlatformNavigator = {
  platform?: string;
  userAgent?: string;
  userAgentData?: { platform?: string };
};

/** Detects macOS / Apple desktop environments for shortcut labels and UX. */
export function isMacPlatform(
  nav: PlatformNavigator | undefined = typeof navigator !== 'undefined'
    ? (navigator as PlatformNavigator)
    : undefined
): boolean {
  if (!nav) return false;
  const hint = nav.userAgentData?.platform || nav.platform || nav.userAgent || '';
  return /mac|darwin/i.test(hint);
}

export function shortcutModifierLabel(isMac = isMacPlatform()): '⌘' | 'Ctrl' {
  return isMac ? '⌘' : 'Ctrl';
}

export function searchShortcutHint(isMac = isMacPlatform()): string {
  return isMac ? '⌘K' : 'Ctrl+K';
}

export function searchShortcutKbd(isMac = isMacPlatform()): string {
  return isMac ? '⌘ K' : 'Ctrl K';
}

export function isPrimaryShortcut(event: {
  ctrlKey: boolean;
  metaKey: boolean;
  altKey?: boolean;
}): boolean {
  return (event.ctrlKey || event.metaKey) && !event.altKey;
}

type WebkitDocument = Document & {
  webkitFullscreenElement?: Element | null;
  webkitExitFullscreen?: () => Promise<void> | void;
};

type WebkitElement = HTMLElement & {
  webkitRequestFullscreen?: () => Promise<void> | void;
};

export function fullscreenElement(
  doc: Document | undefined = typeof document !== 'undefined' ? document : undefined
): Element | null {
  if (!doc) return null;
  const wk = doc as WebkitDocument;
  return doc.fullscreenElement ?? wk.webkitFullscreenElement ?? null;
}

export async function requestFullscreen(element: HTMLElement): Promise<void> {
  if (typeof element.requestFullscreen === 'function') {
    await element.requestFullscreen();
    return;
  }
  const wk = element as WebkitElement;
  if (typeof wk.webkitRequestFullscreen === 'function') {
    await wk.webkitRequestFullscreen();
    return;
  }
  throw new Error('Fullscreen API indisponível');
}

export async function exitFullscreen(
  doc: Document | undefined = typeof document !== 'undefined' ? document : undefined
): Promise<void> {
  if (!doc) return;
  if (typeof doc.exitFullscreen === 'function') {
    await doc.exitFullscreen();
    return;
  }
  const wk = doc as WebkitDocument;
  if (typeof wk.webkitExitFullscreen === 'function') {
    await wk.webkitExitFullscreen();
  }
}

export function onFullscreenChange(target: Document, handler: EventListener): () => void {
  target.addEventListener('fullscreenchange', handler);
  target.addEventListener('webkitfullscreenchange', handler);
  return () => {
    target.removeEventListener('fullscreenchange', handler);
    target.removeEventListener('webkitfullscreenchange', handler);
  };
}
