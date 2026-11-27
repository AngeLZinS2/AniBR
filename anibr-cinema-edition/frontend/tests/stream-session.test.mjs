import {test} from 'node:test';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {build} from 'esbuild';
const built=await build({entryPoints:[fileURLToPath(new URL('../src/stream-session.ts',import.meta.url))],bundle:true,write:false,format:'esm',platform:'node'});
const {streamProgressReceiver}=await import('data:text/javascript;base64,'+Buffer.from(built.outputFiles[0].text).toString('base64'));
const progress=(request_id,completed,finished=false)=>({request_id,completed,finished,streams:[completed]});
test('progress is isolated by playback request and stays ordered',()=>{
  const received=[],receiver=streamProgressReceiver('current',event=>received.push(event.completed));
  receiver.receive(progress('other',1));
  receiver.receive(progress('current',1));
  receiver.receive(progress('current',0));
  receiver.receive(progress('current',2,true));
  receiver.receive(progress('current',3));
  assert.deepEqual(received,[1,2]);
});
test('closing a session prevents a delayed reply from reopening its player',()=>{
  const received=[],receiver=streamProgressReceiver('cancelled',event=>received.push(event));
  receiver.receive(progress('cancelled',0));
  receiver.close();
  receiver.receive(progress('cancelled',1));
  assert.equal(received.length,1);
});
