/** Reject stale channel messages after a session closes or another request responds. */
export function streamProgressReceiver<T extends {request_id:string;completed:number;finished:boolean}>(
  requestId:string, onProgress?:(progress:T)=>void,
){
  let active=true,completed=-1;
  return {
    receive(progress:T){
      if(!active||progress.request_id!==requestId||progress.completed<completed)return;
      completed=progress.completed;
      if(progress.finished)active=false;
      onProgress?.(progress);
    },
    close(){active=false},
  };
}
