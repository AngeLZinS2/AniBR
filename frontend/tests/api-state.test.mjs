import {test} from 'node:test';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {build} from 'esbuild';
const result=await build({absWorkingDir:fileURLToPath(new URL('..',import.meta.url)),entryPoints:['src/api.ts'],bundle:true,platform:'node',format:'esm',write:false});
globalThis.window={};
const {api}=await import(`data:text/javascript;base64,${Buffer.from(result.outputFiles[0].text).toString('base64')}`);
function storage(){const object={getItem:key=>object[key]??null,setItem:(key,value)=>object[key]=String(value),removeItem:key=>delete object[key]};globalThis.localStorage=object;return object}
const anime={id:'anilist:20',title:'Naruto',subtitle:'Naruto',description:'Original.',color:'#8955ff',year:2002,rating:8,episodes:220,tags:['Action'],provider:'addon:https://anime-kitsu.strem.fun|anime'};
const progress={anime_id:anime.id,anime_title:anime.title,provider:anime.provider,season:1,episode:16,episode_title:'Episódio 16',language:'Legendado',quality:'1080p',timestamp:300,duration:1200,completed:false};
test('API persists false preferences, merges quota and normalizes legacy labels',async()=>{storage();await api.saveSettings({quality:'4K',language:'Dublado',history:false,auto_next:false});await api.saveSettings({cache_quota_gb:20});const settings=await api.getSettings();assert.equal(settings.history,false);assert.equal(settings.auto_next,false);assert.equal(settings.cache_quota_gb,20);assert.equal(settings.quality,'2160p');assert.equal(settings.language,'dublado')});
test('disabled automatic history records nothing while explicit edits remain possible',async()=>{storage();await api.saveSettings({history:false});await api.saveProgress(progress);assert.equal((await api.allProgress()).length,0);await api.importProgress([progress]);assert.equal((await api.allProgress())[0].episode,16);await api.removeProgress(anime,1,16);assert.equal((await api.allProgress()).length,0)});
test('browser favorites actually add and remove persisted entries',async()=>{storage();await api.toggleFavorite(anime);assert.equal((await api.favorites()).length,1);assert.equal(anime.favorite,true);await api.toggleFavorite(anime);assert.equal((await api.favorites()).length,0);assert.equal(anime.favorite,false)});
test('browser backup restores original data if a storage write fails midway',async()=>{const data=storage();await api.saveSettings({history:true});await api.putFavorite(anime);const previous=data['anipt-favorites'],original=data.setItem;let failed=false;data.setItem=(key,value)=>{if(key.endsWith(':1:17')&&!failed){failed=true;throw new Error('Simulated quota')}return original(key,value)};await assert.rejects(api.importUserData([],[progress,{...progress,episode:17}]),/Simulated quota/);assert.equal(data['anipt-favorites'],previous);assert.equal((await api.allProgress()).length,0)});


test('stream cache cannot bypass coordinate validation or reuse another local season',async()=>{
  const calls=[],previous=globalThis.window;
  globalThis.window={__TAURI_INTERNALS__:{invoke:async(command,args)=>{
    if(command==='list_addons')return ['https://source.example.test'];
    assert.equal(command,'get_streams');calls.push(args);
    if(args.season!==1||args.episodeNumber!==1)throw new Error('Episode coordinates conflict');
    return {streams:[],sources:[]};
  }}};
  try{
    const current={...anime,id:'anilist:21459',title:'My Hero Academia'};
    const episode={id:'kitsu:11469:1',anime_id:current.id,season:1,number:1,title:'Origin',duration:0,thumbnail:''};
    await api.streamReport(current,episode);await api.streamReport(current,episode);
    assert.equal(calls.length,1);assert.equal(calls[0].episodeId,'kitsu:11469:1');
    assert.equal(calls[0].season,1);assert.equal(calls[0].episodeNumber,1);
    await assert.rejects(api.streamReport(current,{...episode,number:3}),/coordinates conflict/);
    await assert.rejects(api.streamReport(current,{...episode,season:2}),/coordinates conflict/);
    assert.equal(calls.length,3);
  }finally{globalThis.window=previous;}
});


test('AniList movie format reaches catalogue and creates one movie item with its own title',async()=>{
  const previousFetch=globalThis.fetch;api.clearCatalogCache();
  globalThis.fetch=async(_url,options)=>{
    const query=JSON.parse(options.body).query;
    if(query.includes('ReleasedEpisodes'))return {ok:true,json:async()=>({data:{Media:{status:'FINISHED',episodes:1},Page:{airingSchedules:[]}}})};
    assert.match(query,/\bformat\b/);
    return {ok:true,json:async()=>({data:{Media:{id:21519,format:'MOVIE',title:{english:'Your Name.',romaji:'Kimi no Na wa.'},status:'FINISHED',episodes:1}}})};
  };
  try{
    const movie={...anime,id:'anilist:21519',title:'Your Name.',format:undefined};
    assert.equal((await api.metadata(movie)).format,'MOVIE');
    const episodes=await api.episodes(movie);
    assert.equal(episodes.length,1);assert.equal(episodes[0].is_movie,true);assert.equal(episodes[0].title,'Your Name.');
    assert.equal(movie.format,'MOVIE');
  }finally{globalThis.fetch=previousFetch;api.clearCatalogCache()}
});

test('browser movie metadata preserves its canonical bare ID instead of appending an episode',async()=>{
  const previousFetch=globalThis.fetch;api.clearCatalogCache();
  let meta={id:'kitsu:11614',type:'movie',name:'Your Name.',videos:[{id:'kitsu:11614'}]};
  globalThis.fetch=async(url)=>String(url).includes('/meta/')?{ok:true,json:async()=>({meta})}:{ok:true,json:async()=>({data:{Media:{status:'FINISHED',episodes:1},Page:{airingSchedules:[]}}})};
  try{
    const movie={...anime,id:'anilist:21519',title:'Your Name.',format:'MOVIE'};
    const [film]=await api.providerEpisodes(movie);
    assert.equal(film.id,'kitsu:11614');assert.equal(film.is_movie,true);assert.equal(film.title,'Your Name.');
    assert.equal(film.season,1);assert.equal(film.number,1);
    api.clearCatalogCache();meta={...meta,id:undefined};
    await assert.rejects(api.providerEpisodes(movie),/identificador do filme/);
  }finally{globalThis.fetch=previousFetch;api.clearCatalogCache()}
});

test('provider TV metadata keeps its episode identity and does not inherit movie semantics',async()=>{
  const previousFetch=globalThis.fetch;api.clearCatalogCache();
  globalThis.fetch=async(url)=>String(url).includes('/meta/')?{ok:true,json:async()=>({meta:{id:'kitsu:12',type:'anime',videos:[{id:'kitsu:12:1',season:1,episode:1,title:'Enter Naruto'}]}})}:{ok:true,json:async()=>({data:{Media:{status:'FINISHED',episodes:220},Page:{airingSchedules:[]}}})};
  try{const [episode]=await api.providerEpisodes(anime);assert.equal(episode.id,'kitsu:12:1');assert.equal(episode.is_movie,false)}finally{globalThis.fetch=previousFetch;api.clearCatalogCache()}
});


test('desktop movie metadata and old single-entry history preserve provider identity and explicit movie report',async()=>{
  const previous=globalThis.window;api.clearCatalogCache();const calls=[];
  const movie={...anime,id:'anilist:199',title:'Spirited Away',format:undefined};
  const canonical={id:'kitsu:176',anime_id:movie.id,season:1,number:1,title:'Spirited Away',is_movie:true,duration:0,thumbnail:''};
  globalThis.window={__TAURI_INTERNALS__:{invoke:async(command,args)=>{
    if(command==='get_episodes')return [canonical];
    if(command==='query_anilist')return {Media:{status:'FINISHED',episodes:1},Page:{airingSchedules:[]}};
    if(command==='list_addons')return ['https://source.example.test'];
    assert.equal(command,'get_streams');calls.push(args);return {streams:[],sources:[],is_movie:true};
  }}};
  try{
    const [film]=await api.providerEpisodes(movie);assert.equal(film.id,'kitsu:176');assert.equal(film.is_movie,true);
    const report=await api.streamReport(movie,film);assert.equal(report.is_movie,true);assert.equal(calls[0].episodeId,'kitsu:176');
    const oldHistory={...film,id:'kitsu:176:1',is_movie:undefined};
    const restored=await api.streamReport(movie,oldHistory);assert.equal(restored.is_movie,true);
    assert.equal(calls[1].episodeId,'kitsu:176:1');assert.equal(calls[1].season,1);assert.equal(calls[1].episodeNumber,1);
    assert.equal(oldHistory.is_movie,undefined,'API does not guess movie type from a bare/suffixed ID');
  }finally{globalThis.window=previous;api.clearCatalogCache()}
});
