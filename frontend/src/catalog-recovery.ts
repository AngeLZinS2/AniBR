/** Only service/network failures authorize the independent desktop metadata path. */
export function isAniListUnavailable(error:unknown):boolean {
  const message=error instanceof Error?`${error.name}: ${error.message}`:String(error??'');
  const status=/\bHTTP\s*[:(]?\s*(\d{3})\b/i.exec(message);
  if(status){const code=Number(status[1]);return code===403||code===429||code>=500}
  return /AniList.{0,40}(?:temporariamente\s+)?indispon[ií]vel|AniList API has been temporarily disabled|failed to fetch|fetch failed|network(?:error| request failed)|error sending request|connection (?:reset|refused)|timed?\s*out|timeout|aborterror|erro de rede|falha de rede|tempo (?:de espera )?esgotado/i.test(message);
}

type CanonicalEpisode={id:string;anime_id:string;season:number;number:number;is_movie?:boolean;air_date?:string};
function releaseTime(value:string|undefined):number|undefined {
  // Unknown/planned dates do not confirm release. Date-only values become
  // usable after that entire UTC day; timestamps must carry their time zone.
  if(!value||!/^\d{4}-\d{2}-\d{2}(?:T(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d{1,9})?(?:Z|[+-](?:[01]\d|2[0-3]):[0-5]\d))?$/.test(value))return;
  const day=value.slice(0,10),calendar=Date.parse(`${day}T00:00:00Z`);
  if(!Number.isFinite(calendar)||new Date(calendar).toISOString().slice(0,10)!==day)return;
  const time=value.length===10?calendar+86400000-1:Date.parse(value);
  return Number.isFinite(time)?time:undefined;
}
/** The backend verifies the AniList/Kitsu link. This path additionally requires
 * canonical video ownership/coordinates and an explicit release in the past. */
export function releasedCanonicalEpisodes<T extends CanonicalEpisode>(episodes:T[],animeId:string,season:number,now=Date.now()):T[] {
  if(!/^anilist:[1-9]\d*$/.test(animeId)||!Number.isSafeInteger(season)||season<1||!Number.isFinite(now))return [];
  return episodes.filter(episode=>{
    if(episode.anime_id!==animeId||episode.season!==season||!Number.isFinite(episode.number)||episode.number<=0)return false;
    const id=/^kitsu:[1-9]\d*(?::((?:0|[1-9]\d*)(?:\.\d+)?))?$/.exec(episode.id);
    if(!id)return false;
    if(episode.is_movie){if(season!==1||episode.number!==1||(id[1]!==undefined&&Number(id[1])!==1))return false}
    else if(id[1]===undefined||Number(id[1])!==episode.number)return false;
    const released=releaseTime(episode.air_date);
    return released!==undefined&&released<=now;
  });
}
