export type MovieDurationComparison='unknown'|'compatible'|'mismatch';

const positiveFinite=(duration:number)=>Number.isFinite(duration)&&duration>0;

/** A compatible runtime only rules out a contradiction; it does not identify a title. */
export function compareMovieDuration(expected:number,actual:number):MovieDurationComparison{
  if(!positiveFinite(expected)||!positiveFinite(actual))return 'unknown';
  return Math.abs(actual-expected)>Math.max(120,expected*.25)?'mismatch':'compatible';
}

/** A movie with a known runtime waits for finite media metadata before playback. */
export function movieDurationGuard(expected:number){
  const required=positiveFinite(expected);
  let metadataSeen=false,comparison:MovieDurationComparison='unknown';
  return {
    get required(){return required},
    get canPlay(){return !required||(metadataSeen&&comparison==='compatible')},
    get comparison(){return comparison},
    reset(){metadataSeen=false;comparison='unknown'},
    observe(actual:number,loadedMetadata=false){
      metadataSeen=metadataSeen||loadedMetadata;
      comparison=compareMovieDuration(expected,actual);
      return comparison;
    }
  };
}
