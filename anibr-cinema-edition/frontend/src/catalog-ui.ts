import {catalogFilterSignature,catalogInputValue,filtersFromForm,removeCatalogFilter,type CatalogFilters} from './catalog';

type ApplyCatalogFilters=(filters:CatalogFilters)=>void;

/** Bind staged controls and committed result chips. Call the returned function when disposing a view. */
export function bindCatalogFilters(form:HTMLFormElement,appliedFilters:CatalogFilters,onApply:ApplyCatalogFilters,onReset:()=>void):()=>void {
  const events=new AbortController(),signal=events.signal;
  const status=form.querySelector<HTMLElement>('.catalog-filter-status')!;
  const submit=form.querySelector<HTMLButtonElement>('button[type="submit"]')!;
  const baseline=catalogFilterSignature(appliedFilters);
  const updatePending=()=>{
    const pending=catalogFilterSignature(filtersFromForm(form))!==baseline;
    form.dataset.filtersPending=String(pending);
    const message=pending?'Alterações pendentes. Aplique os filtros para atualizar os resultados.':'Os resultados correspondem aos filtros aplicados.';
    if(status.textContent!==message)status.textContent=message;
    submit.textContent=pending?'Aplicar alterações':'Aplicar filtros';submit.disabled=!pending;
  };
  const closeSelection=(details:HTMLDetailsElement)=>{details.open=false;details.querySelector('summary')?.focus({preventScroll:true})};
  form.querySelectorAll<HTMLElement>('.filter-field').forEach(field=>{
    const select=field.querySelector<HTMLSelectElement>('select')!,details=field.querySelector<HTMLDetailsElement>('details')!;
    const sync=()=>{
      field.querySelectorAll<HTMLInputElement>('[data-value]').forEach(box=>{const option=Array.from(select.options).find(option=>option.value===box.dataset.value);if(option)option.selected=box.checked});
      const selected=Array.from(select.selectedOptions);
      field.querySelector('.multi-caption')!.textContent=selected.length?`${selected.length} selecionado(s)`:'Qualquer';
      field.querySelector('.filter-chips')!.replaceChildren(...selected.map(option=>{
        const chip=document.createElement('button');chip.type='button';chip.className='filter-selection-chip';chip.textContent=`${option.text} ×`;chip.setAttribute('aria-label',`Retirar ${option.text} da seleção`);
        chip.dataset.removeSelection=option.value;
        return chip;
      }));
      field.querySelector<HTMLButtonElement>('.multi-clear')!.disabled=selected.length===0;
      updatePending();
    };
    field.querySelectorAll<HTMLInputElement>('[data-value]').forEach(box=>box.addEventListener('change',sync,{signal}));
    field.querySelector('.filter-chips')!.addEventListener('click',event=>{const chip=(event.target as HTMLElement).closest<HTMLButtonElement>('[data-remove-selection]');if(!chip)return;const box=Array.from(field.querySelectorAll<HTMLInputElement>('[data-value]')).find(box=>box.dataset.value===chip.dataset.removeSelection);if(box)box.checked=false;sync();details.querySelector('summary')?.focus({preventScroll:true})},{signal});
    const search=field.querySelector<HTMLInputElement>('.multi-search')!;
    const filterOptions=()=>{
      const globalTerm=field.closest('.tag-filters')?form.querySelector<HTMLInputElement>('.tag-search')?.value.trim().toLocaleLowerCase('pt-BR')||'':'';
      const term=search.value.trim().toLocaleLowerCase('pt-BR');let matches=0;
      field.querySelectorAll<HTMLElement>('[data-option-label]').forEach(row=>{const text=row.dataset.optionLabel||'';row.hidden=!text.includes(term)||!text.includes(globalTerm);if(!row.hidden)matches++});
      const empty=field.querySelector<HTMLElement>('.multi-no-options');if(empty)empty.hidden=matches>0;
    };
    search.addEventListener('input',filterOptions,{signal});
    form.querySelector<HTMLInputElement>('.tag-search')?.addEventListener('input',filterOptions,{signal});
    field.querySelector<HTMLButtonElement>('.multi-clear')!.addEventListener('click',()=>{field.querySelectorAll<HTMLInputElement>('[data-value]').forEach(box=>box.checked=false);sync()},{signal});
    field.querySelector<HTMLButtonElement>('.multi-done')!.addEventListener('click',()=>closeSelection(details),{signal});
    details.addEventListener('toggle',()=>{if(details.open)form.querySelectorAll<HTMLDetailsElement>('.multi-filter').forEach(other=>{if(other!==details)other.open=false})},{signal});
    details.addEventListener('keydown',event=>{if(event.key==='Escape'&&details.open){event.preventDefault();event.stopPropagation();closeSelection(details)}},{signal});
    sync();
  });
  form.addEventListener('input',updatePending,{signal});
  form.addEventListener('change',updatePending,{signal});
  form.addEventListener('submit',event=>{event.preventDefault();if(!form.reportValidity())return;form.querySelectorAll<HTMLDetailsElement>('.multi-filter').forEach(details=>details.open=false);onApply(filtersFromForm(form))},{signal});
  form.addEventListener('reset',event=>{event.preventDefault();onReset()},{signal});
  const view=form.closest('main')||form.parentElement;
  view?.querySelectorAll<HTMLButtonElement>('[data-catalog-reset]').forEach(button=>button.addEventListener('click',onReset,{signal}));
  const chips=form.querySelector<HTMLElement>('.applied-filter-list')!;
  for(const [name,raw] of Object.entries(appliedFilters)){
    if(name==='page'||(name==='sort'&&raw==='POPULARITY_DESC')||(name==='isAdult'&&raw===false)||raw==='')continue;
    const fieldName=name==='startDate_greater'?'yearMin':name==='startDate_lesser'?'yearMax':name;
    const control=form.elements.namedItem(fieldName);
    if(!(control instanceof HTMLInputElement||control instanceof HTMLSelectElement))continue;
    const label=control.closest<HTMLElement>('[data-filter-label]')?.dataset.filterLabel||control.getAttribute('aria-label')||fieldName;
    for(const value of Array.isArray(raw)?raw:[raw]){
      const text=control instanceof HTMLSelectElement?Array.from(control.options).find(option=>option.value===String(value))?.text||String(value):control.type==='number'?catalogInputValue(appliedFilters,fieldName):String(value);
      const chip=document.createElement('button');chip.type='button';chip.className='applied-filter-chip';chip.textContent=`${label}: ${text} ×`;chip.title=`Remover ${label}: ${text} e atualizar resultados`;chip.setAttribute('aria-label',chip.title);
      chip.addEventListener('click',()=>{
        onApply(removeCatalogFilter(appliedFilters,name,value));
      },{signal});chips.appendChild(chip);
    }
  }
  const empty=form.querySelector<HTMLElement>('.applied-filters-empty');if(empty){empty.hidden=chips.childElementCount>0;if(appliedFilters.isAdult!==false)empty.textContent='Todos os animes. Ajuste os filtros para refinar os resultados.'}
  updatePending();
  return ()=>events.abort();
}
