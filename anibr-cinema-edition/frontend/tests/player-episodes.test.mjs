import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import ts from 'typescript';

const source=await readFile(new URL('../src/player-episodes.ts',import.meta.url),'utf8');
const js=ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
const {formatEpisodeDuration,formatEpisodeAirDate,formatAnimeYear,resolveDrawerDuration}=await import(`data:text/javascript;base64,${Buffer.from(js).toString('base64')}`);

test('formatEpisodeDuration converts seconds above 180 and preserves minute inputs cleanly',()=>{
  assert.equal(formatEpisodeDuration(1440),'24 min');
  assert.equal(formatEpisodeDuration(1320),'22 min');
  assert.equal(formatEpisodeDuration(24),'24 min');
  assert.equal(formatEpisodeDuration(0),'');
  assert.equal(formatEpisodeDuration(undefined),'');
  assert.equal(formatEpisodeDuration(Number.NaN),'');
});

test('formatEpisodeAirDate formats ISO dates without UTC day shift and rejects invalid dates',()=>{
  const formatted=formatEpisodeAirDate('2026-10-09');
  assert.match(formatted,/9/);
  assert.match(formatted,/2026/);
  const timestampFormatted=formatEpisodeAirDate('2026-11-06T00:00:00Z');
  assert.match(timestampFormatted,/6/);
  assert.match(timestampFormatted,/2026/);
  assert.equal(formatEpisodeAirDate('2026-02-30'),'');
  assert.equal(formatEpisodeAirDate(''),'');
});

test('formatAnimeYear handles ongoing hyphen and finished/unknown years',()=>{
  assert.equal(formatAnimeYear(2026,'RELEASING'),'2026-');
  assert.equal(formatAnimeYear(2025,'FINISHED'),'2025');
  assert.equal(formatAnimeYear(0,'RELEASING'),'');
});

test('resolveDrawerDuration falls back from current episode to sibling list or video duration',()=>{
  assert.equal(resolveDrawerDuration(1320,[{duration:1440}],1500),'22 min');
  assert.equal(resolveDrawerDuration(0,[{duration:0},{duration:1440}],1500),'24 min');
  assert.equal(resolveDrawerDuration(0,[{duration:0}],1500),'25 min');
  assert.equal(resolveDrawerDuration(0,[],0),'');
});

test('player-controls and player.css define the right-side episode drawer and tray handle',async()=>{
  const controls=await readFile(new URL('../src/player-controls.ts',import.meta.url),'utf8');
  const css=await readFile(new URL('../src/player.css',import.meta.url),'utf8');
  const mainTs=await readFile(new URL('../src/main.ts',import.meta.url),'utf8');
  assert.match(controls,/cinema-episode-drawer/);
  assert.match(controls,/cinema-episode-tray/);
  assert.match(controls,/episode-drawer-open/);
  assert.match(controls,/overlay\.dataset\.mediaType==='movie'\)\s*footer\.remove\(\)/);
  assert.match(css,/\.cinema-episode-drawer\.cinema-popover/);
  assert.match(css,/\.cinema-episode-tray/);
  assert.match(css,/\.controls-asleep\s+\.cinema-episode-tray/);
  assert.match(css,/\.episode-drawer-open\s+\.cinema-episode-tray/);
  assert.match(mainTs,/episode-drawer-list/);
  assert.match(mainTs,/episode-drawer-item/);
});
