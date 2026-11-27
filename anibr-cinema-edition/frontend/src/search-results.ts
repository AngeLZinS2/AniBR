type SearchTitle={title:string;subtitle?:string};
const normalizedTitle=(value:string)=>value.normalize('NFKD').replace(/\p{M}/gu,'').toLowerCase().replace(/[^\p{L}\p{N}]+/gu,' ').trim();

/** Improve provider relevance using only the catalog's declared names. */
export function rankSearchResults<T extends SearchTitle>(items:readonly T[],query:string):T[]{
  const term=normalizedTitle(query);
  if(!term)return [...items];
  const score=(item:T)=>Math.min(...[item.title,item.subtitle||''].map(normalizedTitle).filter(Boolean).map(title=>title===term?0:title.startsWith(term)?1:title.includes(term)?2:3),3);
  return items.map((item,index)=>({item,index,rank:score(item)})).sort((a,b)=>a.rank-b.rank||a.index-b.index).map(result=>result.item);
}