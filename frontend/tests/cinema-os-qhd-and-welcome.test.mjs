import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const srcDir = path.resolve(__dirname, '../src');

test('Cinema OS v2 stylesheet defines 2-column Cinema Sidebar, Theme Switcher tokens, QHD (2560x1440), and compact responsive rules without horizontal overflow', () => {
  const css = fs.readFileSync(path.join(srcDir, 'cinema-os.css'), 'utf8');
  assert.match(css, /overflow-x:\s*hidden\s*!important/, 'Must lock horizontal overflow on html/body');
  assert.match(css, /@media\s*\(min-width:\s*1921px\)/, 'Must include QHD (2560x1440) breakpoint above 1920px');
  assert.match(css, /--page-max:\s*2420px/, 'Must expand max container width for QHD 2560x1440 monitors');
  assert.match(css, /@media\s*\(max-width:\s*920px\)/, 'Must include compact viewport breakpoint');
  assert.match(css, /\.cinema-sidebar\s*\{/, 'Must style 232px frosted Cinema Sidebar');
  assert.match(css, /html\[data-theme="cobalt"\]/, 'Must define Cyber Cobalt theme tokens');
  assert.match(css, /html\[data-theme="crimson"\]/, 'Must define Crimson Eclipse theme tokens');
  assert.match(css, /\.portal-hero\s+\.hero-tabs\s+button\s+\.hero-tab-thumb/, 'Must style 96x64px hero thumbnail switcher cards');
  assert.match(css, /\.poster-score/, 'Must style Signal Gold rating badge on posters');
});

test('Cinema OS v2 main.ts integrates 232px Cinema Sidebar, Theme Switcher, Hero Right Poster, Olá replay trigger, and embedded base64 artwork', () => {
  const mainTs = fs.readFileSync(path.join(srcDir, 'main.ts'), 'utf8');
  const artworkTs = fs.readFileSync(path.join(srcDir, 'cinema-artwork.ts'), 'utf8');
  assert.match(mainTs, /import '\.\/cinema-os\.css'/, 'main.ts must import cinema-os.css');
  assert.match(mainTs, /defaultCinemaHomeCache/, 'main.ts must use defaultCinemaHomeCache for immediate real artwork');
  assert.match(mainTs, /class="cinema-sidebar"/, 'main.ts must render the 232px left Cinema Sidebar');
  assert.match(mainTs, /id="theme-switcher"/, 'main.ts must render the Topbar Theme Switcher button');
  assert.match(mainTs, /class="hero-right-poster"/, 'main.ts must render the floating right character poster in the Hero Stage');
  assert.match(mainTs, /class="cinema-nav-bottom"/, 'main.ts must render the bottom-anchored library navigation group in the sidebar');
  assert.doesNotMatch(mainTs, /cinema-sidebar-footer/, 'main.ts must not render the removed Boas-vindas / Kitsu status footer inside the sidebar');
  assert.match(mainTs, /class="hero-tab-thumb"/, 'main.ts must render scene thumbnails inside hero switcher tabs');
  assert.match(mainTs, /class="poster-score"/, 'main.ts must render Signal Gold rating badges on poster cards');
  assert.match(artworkTs, /data:image\/jpeg;base64,/, 'cinema-artwork.ts must embed real base64 anime key art');
});

test('First-run Olá welcome presentation preserves all 3 steps, SVG calligraphy, and 1080p mosaic media assets', () => {
  const welcomeTs = fs.readFileSync(path.join(srcDir, 'welcome.ts'), 'utf8');
  const welcomeHelloTs = fs.readFileSync(path.join(srcDir, 'welcome-hello.ts'), 'utf8');
  const welcomeReelsTs = fs.readFileSync(path.join(srcDir, 'welcome-reels.ts'), 'utf8');
  const publicDir = path.resolve(__dirname, '../public');

  assert.match(welcomeTs, /QUE BOM TER VOCÊ AQUI/, 'Step 1 greeting eyebrow must be present');
  assert.match(welcomeTs, /Qual é o seu nome\?/, 'Step 2 profile name prompt must be present');
  assert.match(welcomeTs, /O PRÓXIMO CAPÍTULO É SEU/, 'Step 3 finale eyebrow must be present');
  assert.match(welcomeHelloTs, /welcome-hello-vector/, 'Animated Olá vector calligraphy must be present');
  assert.match(welcomeReelsTs, /\/media\/welcome-mosaic\.mp4/, '1080p welcome video mosaic reference must be present');
  assert.ok(fs.existsSync(path.join(publicDir, 'media/welcome-mosaic.mp4')), 'welcome-mosaic.mp4 must exist in public/media');
  assert.ok(fs.existsSync(path.join(publicDir, 'media/welcome-mosaic.jpg')), 'welcome-mosaic.jpg must exist in public/media');
  assert.ok(fs.existsSync(path.join(publicDir, 'fonts/manrope.ttf')), 'Bundled Manrope font must exist in public/fonts');
});
