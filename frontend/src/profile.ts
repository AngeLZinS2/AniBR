export type LocalProfile={version:1;completed:true;name:string};
export type ProfileCustomization={
  avatarId:string;
  customAvatarUrl?:string;
  bannerSlug:string;
  honorTitle:string;
  bio:string;
  weeklyGoal:number;
  favoriteGenre:string;
};

const key='anibr-local-profile';
const customKey='anibr-profile-customization';
let session:LocalProfile|null=null;
let customSession:ProfileCustomization|null=null;

export function cleanName(value:string){return value.normalize('NFC').replace(/[\u0000-\u001f\u007f-\u009f]/g,'').trim().replace(/\s+/g,' ').slice(0,40)}
export function localProfile():LocalProfile|null{
  if(session)return session;
  try{const value=JSON.parse(localStorage.getItem(key)||'null');return value?.version===1&&value.completed===true&&typeof value.name==='string'?{version:1,completed:true,name:cleanName(value.name)}:null}catch{return null}
}
export function saveLocalProfile(name:string):boolean{
  session={version:1,completed:true,name:cleanName(name)};
  try{localStorage.setItem(key,JSON.stringify(session));return true}catch{return false}
}

export const DEFAULT_PROFILE_CUSTOMIZATION:ProfileCustomization={
  avatarId:'monarch',
  customAvatarUrl:'',
  bannerSlug:'solo-leveling',
  honorTitle:'Monarca das Sombras',
  bio:'Explorando mundos e maratonando a temporada em alta definição no AniBR Cinema OS.',
  weeklyGoal:12,
  favoriteGenre:'Action'
};

export function profileCustomization():ProfileCustomization{
  if(customSession)return customSession;
  try{
    const raw=JSON.parse(localStorage.getItem(customKey)||'null');
    if(!raw||typeof raw!=='object')return {...DEFAULT_PROFILE_CUSTOMIZATION};
    return {
      avatarId:typeof raw.avatarId==='string'&&raw.avatarId?raw.avatarId:DEFAULT_PROFILE_CUSTOMIZATION.avatarId,
      customAvatarUrl:typeof raw.customAvatarUrl==='string'?raw.customAvatarUrl:'',
      bannerSlug:typeof raw.bannerSlug==='string'&&raw.bannerSlug?raw.bannerSlug:DEFAULT_PROFILE_CUSTOMIZATION.bannerSlug,
      honorTitle:typeof raw.honorTitle==='string'&&raw.honorTitle?cleanName(raw.honorTitle):DEFAULT_PROFILE_CUSTOMIZATION.honorTitle,
      bio:typeof raw.bio==='string'?raw.bio.slice(0,140):DEFAULT_PROFILE_CUSTOMIZATION.bio,
      weeklyGoal:Number.isFinite(Number(raw.weeklyGoal))?Math.max(1,Math.min(100,Number(raw.weeklyGoal))):DEFAULT_PROFILE_CUSTOMIZATION.weeklyGoal,
      favoriteGenre:typeof raw.favoriteGenre==='string'&&raw.favoriteGenre?raw.favoriteGenre:DEFAULT_PROFILE_CUSTOMIZATION.favoriteGenre
    };
  }catch{
    return {...DEFAULT_PROFILE_CUSTOMIZATION};
  }
}

export function saveProfileCustomization(patch:Partial<ProfileCustomization>):ProfileCustomization{
  const next={...profileCustomization(),...patch};
  customSession=next;
  try{localStorage.setItem(customKey,JSON.stringify(next))}catch{}
  return next;
}
