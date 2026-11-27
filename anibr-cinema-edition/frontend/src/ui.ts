import {fullscreenElement} from './platform';
export const escapeHtml=(value:unknown)=>String(value??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]!));

/** Announce a completed action without moving keyboard focus. */
export function announce(message:string,priority:'polite'|'assertive'='polite'):void {
  const id=`anibr-announcement-${priority}`;
  let region=document.getElementById(id);
  if(!region){
    region=document.createElement('div');region.id=id;region.setAttribute('role',priority==='assertive'?'alert':'status');region.setAttribute('aria-live',priority);region.setAttribute('aria-atomic','true');
    Object.assign(region.style,{position:'fixed',width:'1px',height:'1px',overflow:'hidden',clipPath:'inset(50%)',whiteSpace:'nowrap'});document.body.appendChild(region);
  }
  region.textContent='';
  requestAnimationFrame(()=>{if(region?.isConnected)region.textContent=message});
}

export function activateDialog(element:HTMLElement,name:string,onClose:()=>void){
  const origin=document.activeElement instanceof HTMLElement?document.activeElement:null;
  element.setAttribute('role','dialog');element.setAttribute('aria-modal','true');element.setAttribute('aria-label',name);element.tabIndex=-1;
  const siblings=Array.from(document.body.children).filter((child):child is HTMLElement=>child instanceof HTMLElement&&child!==element&&!child.contains(element));
  const old=siblings.map(s=>s.inert);siblings.forEach(s=>s.inert=true);
  const focusable=()=>Array.from(element.querySelectorAll<HTMLElement>('button,input:not([type="hidden"]),select,textarea,a[href],area[href],summary,video[controls],audio[controls],[contenteditable]:not([contenteditable="false"]),[tabindex]')).filter(el=>el.tabIndex>=0&&!el.matches(':disabled')&&!el.closest('[hidden],[inert]')&&el.getClientRects().length>0);
  const focusFirst=()=>{(focusable()[0]||element).focus({preventScroll:true})};
  const keys=(event:KeyboardEvent)=>{
    if(event.defaultPrevented||event.isComposing)return;
    if(event.key==='Tab'){
      const list=focusable(),index=list.indexOf(document.activeElement as HTMLElement);
      if(!list.length){event.preventDefault();element.focus({preventScroll:true})}
      else if(event.shiftKey&&index<=0){event.preventDefault();list.at(-1)!.focus()}
      else if(!event.shiftKey&&(index===list.length-1||index<0)){event.preventDefault();list[0].focus()}
    }else if(event.key==='Escape'&&!fullscreenElement()){event.preventDefault();event.stopPropagation();onClose()}
  };
  // Keep programmatic focus inside the active dialog as well as Tab navigation.
  const keepFocus=(event:FocusEvent)=>{if(!restored&&!element.inert&&event.target instanceof Node&&!element.contains(event.target))focusFirst()};
  let restored=false;
  element.addEventListener('keydown',keys);document.addEventListener('focusin',keepFocus);
  const initialFocus=requestAnimationFrame(()=>{if(!restored&&element.isConnected&&!element.inert)focusFirst()});
  return ()=>{
    if(restored)return;restored=true;cancelAnimationFrame(initialFocus);element.removeEventListener('keydown',keys);document.removeEventListener('focusin',keepFocus);
    siblings.forEach((s,i)=>s.inert=old[i]);
    if(origin?.isConnected&&origin!==document.body&&!origin.closest('[inert],[hidden]')&&!origin.matches(':disabled'))origin.focus({preventScroll:true});
    else requestAnimationFrame(()=>{const target=Array.from(document.querySelectorAll<HTMLElement>('main h1,main,[data-page="home"]')).find(target=>!element.contains(target)&&!target.closest('[inert],[hidden]'));if(target){if(target.tabIndex<0)target.tabIndex=-1;target.focus({preventScroll:true})}});
  };
}
export function downloadJson(name:string,value:unknown){const url=URL.createObjectURL(new Blob([JSON.stringify(value,null,2)],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),1000)}
