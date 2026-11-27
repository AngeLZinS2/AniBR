import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const srcDir = path.resolve(__dirname, '../src');

const compiled = await build({
  entryPoints: [
    path.join(srcDir, 'platform.ts'),
    path.join(srcDir, 'native-video-frames.ts'),
  ],
  bundle: true,
  write: false,
  outdir: 'ignored',
  format: 'esm',
  platform: 'node',
});

const loaded = await Promise.all(
  compiled.outputFiles.map(file =>
    import('data:text/javascript;base64,' + Buffer.from(file.text).toString('base64'))
  )
);
const platform = loaded.find(m => typeof m.isMacPlatform === 'function');
const frames = loaded.find(m => typeof m.installVideoFrameFallback === 'function');

test('detects macOS vs Windows and Linux for keyboard shortcut labels', () => {
  assert.equal(platform.isMacPlatform({ platform: 'MacIntel' }), true);
  assert.equal(platform.isMacPlatform({ userAgentData: { platform: 'macOS' } }), true);
  assert.equal(platform.isMacPlatform({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5)' }), true);
  assert.equal(platform.isMacPlatform({ platform: 'Win32' }), false);
  assert.equal(platform.isMacPlatform({ platform: 'Linux x86_64' }), false);

  assert.equal(platform.shortcutModifierLabel(true), '⌘');
  assert.equal(platform.shortcutModifierLabel(false), 'Ctrl');
  assert.equal(platform.searchShortcutHint(true), '⌘K');
  assert.equal(platform.searchShortcutHint(false), 'Ctrl+K');
  assert.equal(platform.searchShortcutKbd(true), '⌘ K');
  assert.equal(platform.searchShortcutKbd(false), 'Ctrl K');

  assert.equal(platform.isPrimaryShortcut({ ctrlKey: true, metaKey: false, altKey: false }), true);
  assert.equal(platform.isPrimaryShortcut({ ctrlKey: false, metaKey: true, altKey: false }), true);
  assert.equal(platform.isPrimaryShortcut({ ctrlKey: true, metaKey: false, altKey: true }), false);
  assert.equal(platform.isPrimaryShortcut({ ctrlKey: false, metaKey: false, altKey: false }), false);
});

test('fullscreen helpers support both standard and WebKit-prefixed APIs', async () => {
  let entered = false;
  let exited = false;
  const fakeEl = {
    webkitRequestFullscreen: () => {
      entered = true;
    },
  };
  const fakeDoc = {
    fullscreenElement: null,
    webkitFullscreenElement: fakeEl,
    webkitExitFullscreen: () => {
      exited = true;
    },
  };
  assert.equal(platform.fullscreenElement(fakeDoc), fakeEl);
  await platform.requestFullscreen(fakeEl);
  assert.equal(entered, true);
  await platform.exitFullscreen(fakeDoc);
  assert.equal(exited, true);
});

test('video frame fallback installs only when requestVideoFrameCallback is missing', () => {
  const nativeProto = { requestVideoFrameCallback() { return 1; } };
  assert.equal(frames.installVideoFrameFallback(nativeProto), false);

  const legacyProto = {};
  assert.equal(frames.installVideoFrameFallback(legacyProto), true);
  assert.equal(typeof legacyProto.requestVideoFrameCallback, 'function');
  assert.equal(typeof legacyProto.cancelVideoFrameCallback, 'function');
});

test('CSS font stacks include macOS and Linux fallbacks alongside Segoe UI', () => {
  for (const file of ['app.css', 'cinema-os.css', 'search-dialog.css', 'style.css', 'welcome.css']) {
    const css = fs.readFileSync(path.join(srcDir, file), 'utf8');
    assert.doesNotMatch(
      css,
      /font-family\s*:\s*['"]Segoe UI['"]\s*,\s*sans-serif/i,
      `${file} must not rely on Windows-only Segoe UI without macOS/Linux system font fallbacks`
    );
    assert.match(
      css,
      /-apple-system.*Roboto/s,
      `${file} must include macOS (-apple-system) and Linux (Roboto / Noto Sans / Ubuntu) system fonts`
    );
  }
});

test('user-facing app branding uses AniBR without Cinema OS', () => {
  const tauriConf = fs.readFileSync(path.resolve(__dirname, '../../src-tauri/tauri.conf.json'), 'utf8');
  assert.doesNotMatch(tauriConf, /cinema\s*os/i, 'tauri.conf.json must not contain Cinema OS');
  assert.match(tauriConf, /"title"\s*:\s*"AniBR"/, 'window title must be AniBR');

  for (const file of ['main.ts', 'profile.ts', 'profile-studio.ts', 'screens.ts', 'welcome.ts']) {
    const content = fs.readFileSync(path.join(srcDir, file), 'utf8');
    assert.doesNotMatch(content, /cinema\s*os/i, `${file} must not contain user-facing Cinema OS branding`);
  }
});
