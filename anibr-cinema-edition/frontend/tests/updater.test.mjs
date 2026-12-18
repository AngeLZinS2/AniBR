import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import ts from 'typescript';

const source=await readFile(new URL('../src/updater.ts',import.meta.url),'utf8');
const js=ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
const {compareVersions,isNewerVersion,formatBytes,summarizeReleaseNotes,shouldNotifyUpdate}=await import(`data:text/javascript;base64,${Buffer.from(js).toString('base64')}`);

test('compareVersions and isNewerVersion evaluate release tags accurately',()=>{
  assert.equal(isNewerVersion('v0.3.14','0.3.13'),true);
  assert.equal(isNewerVersion('0.4.0','0.3.99'),true);
  assert.equal(isNewerVersion('1.0.0','0.9.99'),true);
  assert.equal(isNewerVersion('v0.3.13','0.3.13'),false);
  assert.equal(isNewerVersion('v0.3.12','0.3.13'),false);
  assert.equal(compareVersions('0.3.14','0.3.14-beta.1'),1);
  assert.equal(compareVersions('0.3.14-rc.2','0.3.14-rc.1'),1);
});

test('formatBytes formats KB, MB, and GB cleanly in PT-BR style',()=>{
  assert.equal(formatBytes(0),'0 B');
  assert.equal(formatBytes(512),'512 B');
  assert.equal(formatBytes(1024*500),'500 KB');
  assert.equal(formatBytes(1024*1024*24.5),'24,5 MB');
});

test('summarizeReleaseNotes extracts clean bullet points without markdown clutter',()=>{
  const notes=summarizeReleaseNotes(`## Novidades\n- **Novo player** com bandeja lateral\n- Correção de \`HLS\`\n---\n- Melhoria no cache`,6);
  assert.deepEqual(notes,['Novidades','Novo player com bandeja lateral','Correção de HLS','Melhoria no cache']);
});

test('shouldNotifyUpdate respects update_available and dismissed release tag',()=>{
  const info={
    current_version:'0.3.13',
    latest_version:'0.3.14',
    tag_name:'v0.3.14',
    update_available:true,
    release_name:'AniBR v0.3.14',
    release_notes:'',
    published_at:'',
    release_url:'https://github.com/AngeLZinS2/AniBR/releases/tag/v0.3.14',
    platform:'windows/x86_64',
    install_mode:'installer',
    recommended_asset:null,
    checksum_url:null,
    assets:[]
  };
  assert.equal(shouldNotifyUpdate(info,null),true);
  assert.equal(shouldNotifyUpdate(info,'v0.3.14'),false);
  assert.equal(shouldNotifyUpdate({...info,update_available:false},null),false);
});

test('updater integration wires GitHub Releases commands, SHA-256 verification, and settings UI',async()=>{
  const screens=await readFile(new URL('../src/screens.ts',import.meta.url),'utf8');
  const libRs=await readFile(new URL('../../src-tauri/src/lib.rs',import.meta.url),'utf8');
  const updaterRs=await readFile(new URL('../../src-tauri/src/updater.rs',import.meta.url),'utf8');
  assert.match(screens,/settings-updates/);
  assert.match(screens,/update-install-btn/);
  assert.match(libRs,/updater::check_for_updates/);
  assert.match(libRs,/updater::download_and_install_update/);
  assert.match(updaterRs,/SHA256SUMS\.txt/);
  assert.match(updaterRs,/AngeLZinS2\/AniBR\/releases\/download\//);
});
