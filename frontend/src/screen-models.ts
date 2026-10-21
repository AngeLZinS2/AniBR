import type {Anime, ProgressEntry} from './api';
import type {ListEntry} from './personal';

const identity=(id:string,provider?:string)=>`${provider||'multi'}:${id}`;
export function latestProgressByAnime(entries:ProgressEntry[]):Map<string,ProgressEntry>{
  const latest=new Map<string,ProgressEntry>();
  for(const entry of entries){const key=identity(entry.anime_id,entry.provider),previous=latest.get(key);if(!previous||(entry.watched_at||'')>(previous.watched_at||''))latest.set(key,entry);}
  return latest;
}
export function progressDetails(progress:ProgressEntry){
  const duration=Math.max(0,progress.duration||0),timestamp=Math.max(0,progress.timestamp||0);
  const percent=progress.completed?100:duration?Math.min(100,Math.round(timestamp/duration*100)):undefined;
  return {percent,canResume:!progress.completed&&timestamp>0,timestamp,duration};
}
export function recommendationReason(candidate:Anime,entries:ListEntry[]){
  const seeds=entries.filter(entry=>entry.status==='watching'||entry.status==='completed');
  const matches=seeds.map(entry=>({entry,tags:[...new Set(candidate.tags.filter(tag=>entry.anime.tags.includes(tag)))]})).filter(match=>match.tags.length).sort((a,b)=>b.tags.length-a.tags.length);
  return matches[0]?{title:matches[0].entry.anime.title,tags:matches[0].tags.slice(0,2)}:null;
}
export function sourceManifestAddress(input:string):string{
  const value=input.trim().replace(/^stremio:\/\//i,'https://');
  let url:URL;try{url=new URL(value)}catch{throw new Error('Cole o endereço completo fornecido pela fonte, começando com https://.');}
  if(!['https:','http:'].includes(url.protocol))throw new Error('Use um endereço https://, http:// ou stremio:// fornecido pela fonte.');
  return value;
}
