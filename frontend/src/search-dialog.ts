import './search-dialog.css';
import {api,type Anime} from './api';
import {formats} from './catalog';
import {rankSearchResults} from './search-results';
import {imageFallback} from './images';
import {genreLabel} from './personal';
import {rememberSearch,searchSuggestions} from './experience';
import {activateDialog,escapeHtml as esc} from './ui';

let activeSearch:{focus:()=>void;close:()=>void}|undefined;
let dialogSequence=0;
const searchIcon='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><circle cx="10.7" cy="10.7" r="6.7"/><path d="m16 16 4.3 4.3"/></svg>';

/** Search owns its query; opening it never changes the current catalog filters. */
export function openSearchDialog(onSelect:(anime:Anime)=>void,initialQuery=''){
  if(activeSearch){activeSearch.focus();return activeSearch.close}
  const identity=`anime-search-${++dialogSequence}`;
  const overlay=document.createElement('div');overlay.className='search-dialog-backdrop';
  overlay.innerHTML=`<section class="search-dialog-panel"><div class="search-dialog-top"><label class="search-dialog-field" for="${identity}">${searchIcon}<input id="${identity}" type="search" role="combobox" aria-label="Buscar anime" aria-autocomplete="list" aria-expanded="false" aria-controls="${identity}-results" placeholder="Qual história você procura?" autocomplete="off" spellcheck="false" maxlength="160" enterkeyhint="search"/></label><button class="search-dialog-close" type="button" aria-label="Fechar busca"><span aria-hidden="true">×</span></button></div><div class="search-dialog-caption"><span>BUSCAR NO ANIBR</span><small class="search-dialog-count"></small></div><div class="search-dialog-content"><div class="search-dialog-state"></div><div id="${identity}-results" class="search-dialog-results" role="listbox" aria-label="Resultados da busca" hidden></div></div><p class="search-dialog-live" role="status" aria-live="polite" aria-atomic="true"></p><div class="search-dialog-hints" aria-hidden="true"><span><kbd>↑</kbd><kbd>↓</kbd> navegar</span><span><kbd>Enter</kbd> ver detalhes</span><span><kbd>Esc</kbd> fechar</span></div></section>`;
  const input=overlay.querySelector<HTMLInputElement>('input')!;
  const results=overlay.querySelector<HTMLElement>('.search-dialog-results')!;
  const state=overlay.querySelector<HTMLElement>('.search-dialog-state')!;
  const count=overlay.querySelector<HTMLElement>('.search-dialog-count')!;
  const live=overlay.querySelector<HTMLElement>('.search-dialog-live')!;
  const content=overlay.querySelector<HTMLElement>('.search-dialog-content')!;
  let closed=false,generation=0,timer:number|undefined,items:Anime[]=[],active=-1;
  let release=()=>{};
  const originalOverflow=document.body.style.overflow;
  const close=()=>{
    if(closed)return;closed=true;generation++;window.clearTimeout(timer);
    document.body.style.overflow=originalOverflow;release();overlay.remove();activeSearch=undefined;
  };
  const choose=(index:number)=>{const anime=items[index];if(!anime||closed)return;rememberSearch(input.value);close();onSelect(anime)};
  const setActive=(index:number)=>{
    active=index;
    results.querySelectorAll<HTMLElement>('[role="option"]').forEach((row,i)=>row.setAttribute('aria-selected',String(i===index)));
    if(index<0){input.removeAttribute('aria-activedescendant');return}
    const option=results.children[index] as HTMLElement;
    input.setAttribute('aria-activedescendant',option.id);
    option.scrollIntoView({block:'nearest'});
  };
  const showState=(title:string,description:string,loading=false,retry=false)=>{
    items=[];active=-1;input.removeAttribute('aria-activedescendant');input.setAttribute('aria-expanded','false');
    content.setAttribute('aria-busy',String(loading));count.textContent='';results.hidden=true;results.replaceChildren();state.hidden=false;
    state.innerHTML=`<span class="search-dialog-state-icon ${loading?'is-loading':''}" aria-hidden="true">${loading?'':searchIcon}</span><b>${esc(title)}</b><p>${esc(description)}</p>${retry?'<button class="search-dialog-retry" type="button">Tentar novamente</button>':''}`;
    live.textContent=title;
    state.querySelector('button')?.addEventListener('click',()=>queue(true));
  };
  const search=async(query:string,request:number)=>{
    try{
      const response=await api.catalog({page:1,search:query,sort:'SEARCH_MATCH',isAdult:false});
      if(closed||request!==generation)return;
      items=rankSearchResults(response.items,query);rememberSearch(query);content.setAttribute('aria-busy','false');
      if(!items.length){showState('Nenhum anime encontrado',`Não encontramos resultados para “${query}”. Tente outro nome.`);return}
      state.hidden=true;results.hidden=false;input.setAttribute('aria-expanded','true');count.textContent=`${items.length} ${items.length===1?'resultado':'resultados'}`;
      results.innerHTML=items.map((anime,index)=>{
        const format=formats.find(([value])=>value===anime.format)?.[1]||'Anime';
        const year=anime.year?String(anime.year):'Ano não informado';
        const initials=anime.title.split(/\s+/).filter(Boolean).slice(0,2).map(word=>word[0]).join('');
        return `<div class="search-dialog-result" id="${identity}-option-${index}" role="option" aria-selected="false" data-result="${index}"><div class="search-dialog-cover"><span aria-hidden="true">${esc(initials)}</span><img alt="" loading="lazy" decoding="async"/></div><div class="search-dialog-result-copy"><strong>${esc(anime.title)}</strong><small>${esc(year)}<i aria-hidden="true">·</i>${esc(format)}</small><div class="search-dialog-genres">${anime.tags.slice(0,3).map(tag=>`<span>${esc(genreLabel(tag))}</span>`).join('')}</div></div><span class="search-dialog-open" aria-hidden="true">↗</span></div>`;
      }).join('');
      results.querySelectorAll<HTMLElement>('[data-result]').forEach((row,index)=>{
        row.addEventListener('click',()=>choose(index));
        row.addEventListener('pointermove',event=>{if(event.pointerType==='mouse'&&active!==index)setActive(index)});
        imageFallback(row.querySelector<HTMLImageElement>('img')!,[items[index].coverUrl,items[index].bannerUrl]);
      });
      live.textContent=`${items.length} ${items.length===1?'resultado encontrado':'resultados encontrados'} para ${query}. Use as setas para navegar.`;
    }catch{
      if(closed||request!==generation)return;
      showState('Não foi possível buscar agora','Confira sua conexão e tente novamente.',false,true);
    }
  };
  function queue(immediate=false){
    window.clearTimeout(timer);const request=++generation,query=input.value.trim();
    if(!query){
      showState('Encontre sua próxima história','Busque pelo nome de um anime, filme ou uma temporada.');
      const recent=searchSuggestions('').slice(0,5);
      if(recent.length){
        state.insertAdjacentHTML('beforeend',`<div class="search-dialog-recent"><small>Buscas recentes neste dispositivo</small><div>${recent.map((term,index)=>`<button type="button" data-recent="${index}">${esc(term)}</button>`).join('')}</div></div>`);
        state.querySelectorAll<HTMLButtonElement>('[data-recent]').forEach(button=>button.onclick=()=>{input.value=recent[Number(button.dataset.recent)];queue(true);input.focus()});
      }
      return;
    }
    if(query.length<2){showState('Continue digitando','Digite pelo menos 2 caracteres para buscar.');return}
    showState('Buscando animes…','Só um instante para encontrar suas histórias.',true);
    timer=window.setTimeout(()=>{timer=undefined;void search(query,request)},immediate?0:300);
  }
  input.value=initialQuery.slice(0,160);
  input.addEventListener('input',event=>{if(!(event as InputEvent).isComposing)queue()});
  input.addEventListener('compositionstart',()=>{generation++;window.clearTimeout(timer)});
  input.addEventListener('compositionend',()=>queue());
  input.addEventListener('keydown',event=>{
    if(event.isComposing)return;
    if(event.key==='ArrowDown'||event.key==='ArrowUp'){
      event.preventDefault();if(!items.length)return;
      setActive(event.key==='ArrowDown'?(active+1)%items.length:active<=0?items.length-1:active-1);
    }else if(event.key==='Enter'){
      event.preventDefault();if(items.length)choose(active<0?0:active);else queue(true);
    }
  });
  overlay.querySelector('.search-dialog-close')!.addEventListener('click',close);
  overlay.addEventListener('click',event=>{if(event.target===overlay)close()});
  document.body.appendChild(overlay);document.body.style.overflow='hidden';
  release=activateDialog(overlay,'Buscar anime',close);
  activeSearch={focus:()=>input.focus(),close};queue();
  return close;
}