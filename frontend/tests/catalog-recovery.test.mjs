import {test} from 'node:test';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {build} from 'esbuild';
async function load(path){const built=await build({entryPoints:[fileURLToPath(new URL(path,import.meta.url))],bundle:true,write:false,format:'esm',platform:'node'});return import('data:text/javascript;base64,'+Buffer.from(built.outputFiles[0].text).toString('base64'))}
const {isAniListUnavailable,releasedCanonicalEpisodes}=await load('../src/catalog-recovery.ts');
const {api}=await load('../src/api.ts');
const now=Date.parse('2026-10-21T12:00:00Z');
const anime={id:'anilist:101922',title:'Demon Slayer',subtitle:'Kimetsu no Yaiba',description:'',format:'TV',color:'#8955ff',year:2019,rating:8,episodes:26,tags:[],provider:'addon:https://anime-kitsu.strem.fun|anime'};
const episode={id:'kitsu:41370:1',anime_id:anime.id,season:1,number:1,title:'Cruelty',duration:0,thumbnail:'',air_date:'2019-04-06T14:30:00Z'};

test('service failures permit recovery while validation and ordinary HTTP errors remain errors',()=>{
  for(const error of ['AniList indisponível (HTTP 403).','AniList indisponível (HTTP 429).','AniList HTTP 503','AniList temporariamente indisponível.','error sending request for url','TypeError: Failed to fetch',new DOMException('Request aborted','TimeoutError')])assert.equal(isAniListUnavailable(error),true,String(error));
  for(const error of ['AniList HTTP 400','AniList HTTP 401','AniList HTTP 404','AniList: Cannot query field invalid','A fonte retornou outra temporada','ANIBR_REQUEST_CANCELLED'])assert.equal(isAniListUnavailable(error),false,String(error));
});

test('recovery exposes only dated canonical videos belonging to the requested work and coordinates',()=>{
  const candidates=[episode,
    {...episode,id:'kitsu:41370:2',number:2,air_date:'2099-01-01T00:00:00Z'},
    {...episode,id:'kitsu:41370:3',number:3,air_date:undefined},
    {...episode,id:'kitsu:41370:4',number:4,air_date:'2025-02-30T00:00:00Z'},
    {...episode,id:'catalog:anilist:101922:5',number:5},
    {...episode,id:'tt9335498:1:6',number:6},
    {...episode,id:'kitsu:41370:9',number:7},
    {...episode,anime_id:'anilist:9999'},
    {...episode,season:2},
    {...episode,number:NaN},
    {...episode,id:'kitsu:41370:0',number:0},
  ];
  assert.deepEqual(releasedCanonicalEpisodes(candidates,anime.id,1,now),[episode]);
  assert.deepEqual(releasedCanonicalEpisodes(candidates,'kitsu:41370',1,now),[]);
});

test('movie identity remains explicit and unknown or future release dates never become available',()=>{
  const film={...episode,id:'kitsu:49001',anime_id:'anilist:178788',is_movie:true,air_date:'2025-07-18T00:00:00Z'};
  assert.deepEqual(releasedCanonicalEpisodes([film],film.anime_id,1,now),[film]);
  for(const invalid of [{...film,is_movie:false},{...film,season:2},{...film,number:2},{...film,air_date:'2027-01-01'},{...film,air_date:'2025'},{...film,air_date:'2026-10-21'}])assert.deepEqual(releasedCanonicalEpisodes([invalid],film.anime_id,1,now),[]);
  assert.equal(releasedCanonicalEpisodes([{...film,air_date:'2026-10-20'}],film.anime_id,1,now).length,1);
});

async function desktop(run,handler){
  const previous=globalThis.window;api.clearCatalogCache();globalThis.window={__TAURI_INTERNALS__:{invoke:handler}};
  try{await run()}finally{globalThis.window=previous;api.clearCatalogCache()}
}

test('desktop details recover confirmed Kitsu episodes when AniList is unavailable instead of fabricating the planned total',async()=>{
  const calls=[];
  await desktop(async()=>{
    const recovered=await api.episodes({...anime});
    assert.deepEqual(recovered,[episode]);assert.equal(calls.length,1);assert.equal(calls[0].requestId,null);
  },async(command,args)=>{
    if(command==='query_anilist')throw 'AniList indisponível (HTTP 403). Serviço temporariamente desativado.';
    assert.equal(command,'get_episodes');calls.push(args);
    return [episode,{...episode,id:'kitsu:41370:26',number:26,air_date:'2099-01-01T00:00:00Z'}];
  });
});

test('desktop provider recovery preserves cancellation request identity and authoritative movie format',async()=>{
  const movie={...anime,id:'anilist:178788',title:'Infinity Castle',format:undefined};
  const film={...episode,id:'kitsu:49001',anime_id:movie.id,is_movie:true,air_date:'2025-07-18T00:00:00Z'};
  await desktop(async()=>{
    assert.deepEqual(await api.providerEpisodes(movie,1,'active-request'),[film]);
  },async(command,args)=>{
    if(command==='query_anilist')throw new Error('AniList temporariamente indisponível.');
    assert.equal(command,'get_episodes');assert.equal(args.requestId,'active-request');return [film];
  });
});

test('metadata ownership failures are not hidden by AniList recovery and invalid queries do not trigger it',async()=>{
  await desktop(async()=>{
    await assert.rejects(api.episodes({...anime}),/outra temporada/);
    await assert.rejects(api.providerEpisodes({...anime},1,'cancelled-request'),/outra temporada/);
  },async(command)=>{if(command==='query_anilist')throw new Error('AniList indisponível (HTTP 503).');throw new Error('A fonte retornou outra temporada')});
  let providerCalls=0;
  await desktop(async()=>{await assert.rejects(api.episodes({...anime}),/Cannot query field/);assert.equal(providerCalls,0)},async(command)=>{if(command==='query_anilist')throw new Error('AniList: Cannot query field invalid');providerCalls++;return [episode]});
});

test('browser outage remains an error because it has no verified desktop metadata path',async()=>{
  const previousWindow=globalThis.window,previousFetch=globalThis.fetch;api.clearCatalogCache();globalThis.window={};
  globalThis.fetch=async()=>({ok:false,status:403});
  try{await assert.rejects(api.episodes({...anime}),/AniList indisponível/);await assert.rejects(api.providerEpisodes({...anime}),/AniList indisponível/)}finally{globalThis.window=previousWindow;globalThis.fetch=previousFetch;api.clearCatalogCache()}
});
