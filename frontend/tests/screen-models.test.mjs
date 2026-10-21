import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import ts from 'typescript';
const source=await readFile(new URL('../src/screen-models.ts',import.meta.url),'utf8');
const js=ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
const models=await import(`data:text/javascript;base64,${Buffer.from(js).toString('base64')}`);
const anime={id:'anilist:10',provider:'source-a',title:'Uma história',tags:['Fantasy','Adventure']};
const progress=(overrides={})=>({anime_id:anime.id,provider:anime.provider,episode:2,season:1,timestamp:30,duration:100,completed:false,watched_at:'2026-10-16T12:00:00Z',...overrides});

test('library resume uses newest progress within the same provider identity',()=>{
  const newest=progress({episode:3,watched_at:'2026-10-16T13:00:00Z'}),other=progress({provider:'source-b',episode:99,watched_at:'2026-10-16T15:00:00Z'});
  const result=models.latestProgressByAnime([newest,other,progress()]);
  assert.equal(result.get('source-a:anilist:10').episode,3);
  assert.equal(result.get('source-b:anilist:10').episode,99);
  assert.equal(result.size,2);
});
test('completed and unknown duration progress does not invent a resume percentage',()=>{
  assert.deepEqual(models.progressDetails(progress({duration:0})),{percent:undefined,canResume:true,timestamp:30,duration:0});
  assert.equal(models.progressDetails(progress({completed:true})).canResume,false);
  assert.equal(models.progressDetails(progress({completed:true})).percent,100);
  assert.equal(models.progressDetails(progress({timestamp:999})).percent,100);
});
test('recommendation explanation excludes planned titles and chooses actual shared genres',()=>{
  const entry=(title,tags,status)=>({anime:{...anime,title,tags},status,notify:false,updatedAt:''});
  assert.deepEqual(models.recommendationReason({...anime,tags:['Fantasy','Fantasy','Adventure']},[entry('Planejada',['Fantasy','Adventure'],'planned'),entry('Vista',['Fantasy'],'completed'),entry('Em andamento',['Adventure','Fantasy'],'watching')]),{title:'Em andamento',tags:['Fantasy','Adventure']});
  assert.equal(models.recommendationReason(anime,[entry('Planejada',['Fantasy'],'planned')]),null);
});
test('guided source install preserves private configuration and converts stremio links',()=>{
  assert.equal(models.sourceManifestAddress(' stremio://service.example/private-key/manifest.json?token=secret '),'https://service.example/private-key/manifest.json?token=secret');
  assert.equal(models.sourceManifestAddress('http://localhost:7000/manifest.json'),'http://localhost:7000/manifest.json');
  assert.equal(models.sourceManifestAddress('https://service.example/private-base'),'https://service.example/private-base');
});
test('source validation rejects malformed links and non-network schemes without echoing secrets',()=>{
  for(const value of ['','not-a-url?token=secret','javascript:alert(1)','file:///secret/manifest.json'])assert.throws(()=>models.sourceManifestAddress(value),error=>!error.message.includes('secret')&&!error.message.includes('alert(1)'));
});
