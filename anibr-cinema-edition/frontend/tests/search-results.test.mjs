import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import ts from 'typescript';
const source=await readFile(new URL('../src/search-results.ts',import.meta.url),'utf8');
const js=ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
const {rankSearchResults}=await import(`data:text/javascript;base64,${Buffer.from(js).toString('base64')}`);

test('Your Name movie is promoted above an unrelated provider-first advertisement',()=>{
  const ad={id:'ad',title:'Suntory Minami-Alps no Tennensui',subtitle:'Kimi no Na wa. collaboration'};
  const movie={id:'movie',title:'Your Name.',subtitle:'Kimi no Na wa.'};
  const related={id:'related',title:'Your Name: Special program'};
  assert.deepEqual(rankSearchResults([ad,related,movie],'Your Name'),[movie,related,ad]);
});

test('Demon Slayer title prefixes outrank incidental provider matches while preserving season order',()=>{
  const advertisement={id:'ad',title:'Onigiri'};
  const first={id:'first',title:'Demon Slayer: Kimetsu no Yaiba'};
  const second={id:'second',title:'Demon Slayer: Mugen Train Arc'};
  const incidental={id:'incidental',title:'The World of Demon Slayer'};
  assert.deepEqual(rankSearchResults([advertisement,incidental,first,second],'Demon Slayer'),[first,second,incidental,advertisement]);
});

test('a declared subtitle alias can be the exact match without inventing translations',()=>{
  const inferred={id:'inferred',title:'Kimi no Na wa.'};
  const prefix={id:'prefix',title:'Your Name: Special'};
  const alias={id:'alias',title:'Kimi no Na wa.',subtitle:'Your Name.'};
  assert.deepEqual(rankSearchResults([inferred,prefix,alias],'your name'),[alias,prefix,inferred]);
});

test('accent, compatibility and punctuation normalization retain non-Latin titles',()=>{
  const portuguese={id:'pt',title:'BÓKU—no Hero: Académia!'};
  const japanese={id:'jp',title:'君の名は。'};
  const unrelated={id:'other',title:'Anime'};
  assert.deepEqual(rankSearchResults([unrelated,portuguese],'boku no hero academia'),[portuguese,unrelated]);
  assert.deepEqual(rankSearchResults([unrelated,japanese],'君の名は'),[japanese,unrelated]);
  const fullWidth={id:'wide',title:'ＮＡＲＵＴＯ'};
  assert.deepEqual(rankSearchResults([unrelated,fullWidth],'Naruto'),[fullWidth,unrelated]);
});

test('equal ranks preserve provider order, every result and original object references without mutations',()=>{
  const first=Object.freeze({id:'first',title:'Naruto Shippuden'});
  const unrelated=Object.freeze({id:'other',title:'One Piece'});
  const second=Object.freeze({id:'second',title:'Naruto the Movie'});
  const input=Object.freeze([first,unrelated,second]);
  const result=rankSearchResults(input,'Naruto');
  assert.deepEqual(result,[first,second,unrelated]);assert.equal(result[0],first);assert.equal(result[1],second);
  assert.deepEqual(input,[first,unrelated,second]);assert.equal(result.length,input.length);
  assert.deepEqual(rankSearchResults(input,'not present'),input);
});

test('empty or punctuation-only queries leave provider order intact',()=>{
  const input=[{title:'Other'},{title:'Your Name.'}];
  for(const query of ['','   ','...'])assert.deepEqual(rankSearchResults(input,query),input);
});