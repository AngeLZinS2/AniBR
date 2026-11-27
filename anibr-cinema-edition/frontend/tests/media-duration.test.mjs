import {test} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import ts from 'typescript';
const code=ts.transpile(fs.readFileSync(new URL('../src/media-duration.ts',import.meta.url),'utf8'),{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ES2022});
const {compareMovieDuration,movieDurationGuard}=await import(`data:text/javascript;base64,${Buffer.from(code).toString('base64')}`);

test('rejects mislabeled television media while allowing the feature runtime',()=>{
  const feature=155*60;
  assert.equal(compareMovieDuration(feature,1448.031913),'mismatch');
  assert.equal(compareMovieDuration(feature,1432.057938),'mismatch');
  assert.equal(compareMovieDuration(feature,9283.328),'compatible');
});

test('allows credits and edition differences but vetoes gross runtime contradictions',()=>{
  assert.equal(compareMovieDuration(7200,5400),'compatible');
  assert.equal(compareMovieDuration(7200,5399),'mismatch');
  assert.equal(compareMovieDuration(7200,9000),'compatible');
  assert.equal(compareMovieDuration(7200,9001),'mismatch');
  assert.equal(compareMovieDuration(300,180),'compatible');
  assert.equal(compareMovieDuration(300,179),'mismatch');
  assert.equal(compareMovieDuration(300,420),'compatible');
  assert.equal(compareMovieDuration(300,421),'mismatch');
});

test('missing, live and invalid durations remain unknown rather than proving compatibility',()=>{
  for(const invalid of [0,-1,NaN,Infinity,-Infinity]){
    assert.equal(compareMovieDuration(9300,invalid),'unknown');
    assert.equal(compareMovieDuration(invalid,9300),'unknown');
  }
});

test('a feature cannot play before its current source metadata has been checked',()=>{
  const guard=movieDurationGuard(9300);
  assert.equal(guard.required,true);
  assert.equal(guard.canPlay,false);
  assert.equal(guard.observe(9283),'compatible');
  assert.equal(guard.canPlay,false);
  guard.observe(9283,true);
  assert.equal(guard.canPlay,true);
  guard.reset();
  assert.equal(guard.comparison,'unknown');
  assert.equal(guard.canPlay,false);
  guard.observe(1448,true);
  assert.equal(guard.comparison,'mismatch');
  assert.equal(guard.canPlay,false);
});

test('an initially unknown duration waits and rechecks later finite metadata',()=>{
  const guard=movieDurationGuard(9300);
  guard.observe(Infinity,true);
  assert.equal(guard.comparison,'unknown');
  assert.equal(guard.canPlay,false);
  guard.observe(9283);
  assert.equal(guard.canPlay,true);
  guard.observe(1448);
  assert.equal(guard.comparison,'mismatch');
  assert.equal(guard.canPlay,false);
});

test('missing authoritative runtime preserves playback without claiming a match',()=>{
  const guard=movieDurationGuard(0);
  assert.equal(guard.required,false);
  assert.equal(guard.canPlay,true);
  guard.observe(1448,true);
  assert.equal(guard.comparison,'unknown');
  assert.equal(guard.canPlay,true);
});
