import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import ts from 'typescript';
const source=await readFile(new URL('../src/catalog.ts',import.meta.url),'utf8');
const js=ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
const {catalogInputValue,catalogFilterSignature,filtersFromForm,removeCatalogFilter}=await import(`data:text/javascript;base64,${Buffer.from(js).toString('base64')}`);

test('reapplying numeric filters preserves inclusive episode, duration and year values',()=>{
  globalThis.HTMLSelectElement=class HTMLSelectElement{};
  let filters={episodes_greater:4,episodes_lesser:25,duration_greater:19,duration_lesser:31,startDate_greater:20000000,startDate_lesser:20210000};
  const original={...filters};
  for(let cycle=0;cycle<4;cycle++){
    const fields=['episodes_greater','episodes_lesser','duration_greater','duration_lesser','yearMin','yearMax'].map(name=>({name,value:catalogInputValue(filters,name),type:'number'}));
    assert.deepEqual(fields.map(field=>field.value),['5','24','20','30','2000','2020']);
    const {page,...next}=filtersFromForm({querySelectorAll:()=>fields});filters=next;
    assert.deepEqual(filters,original);
  }
});
test('removing the search chip resets relevance without dropping other filters',()=>{
  const before={page:4,search:'Naruto',sort:'SEARCH_MATCH',genre_in:['Action'],isAdult:false};
  assert.deepEqual(removeCatalogFilter(before,'search','Naruto'),{page:1,sort:'POPULARITY_DESC',genre_in:['Action'],isAdult:false});
  assert.equal(before.search,'Naruto');assert.equal(before.page,4);
});
test('removing a multi-value chip preserves other values and numeric service IDs',()=>{
  assert.deepEqual(removeCatalogFilter({page:3,licensedById_in:[7,13],genre_in:['Action','Drama']},'licensedById_in',7),{page:1,licensedById_in:[13],genre_in:['Action','Drama']});
  assert.deepEqual(removeCatalogFilter({genre_in:['Action']},'genre_in','Action'),{page:1});
});
test('unchanged filters remain clean across pagination and option order',()=>{
  assert.equal(catalogFilterSignature({page:1,genre_in:['Action','Drama'],isAdult:false}),catalogFilterSignature({isAdult:false,genre_in:['Drama','Action'],page:9}));
  assert.notEqual(catalogFilterSignature({genre_in:['Action']}),catalogFilterSignature({genre_in:['Drama']}));
});
