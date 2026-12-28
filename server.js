const http=require('http'),fs=require('fs'),path=require('path'),WebSocket=require('ws');
const PORT=Number(process.env.PORT||3000),ROOT=__dirname;
const MAX_HP=250,GATHER_RANGE=7.2;
const mime={'.html':'text/html; charset=utf-8','.js':'text/javascript; charset=utf-8','.mjs':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.json':'application/json; charset=utf-8','.wav':'audio/wav','.glb':'model/gltf-binary','.jpg':'image/jpeg'};
const server=http.createServer((req,res)=>{
 const requestPath=(req.url||'/').split('?')[0];
 // Serve Three.js examples modules locally so GLTFLoader works without another browser CDN.
 if(requestPath.startsWith('/vendor/three/examples/jsm/')){
  const vendorRoot=path.resolve(ROOT,'node_modules','three');
  const relative=requestPath.slice('/vendor/three/'.length);
  const addonFile=path.resolve(vendorRoot,relative);
  if(!addonFile.startsWith(vendorRoot+path.sep)){res.writeHead(403);return res.end('Forbidden');}
  if(!fs.existsSync(addonFile)||!fs.statSync(addonFile).isFile()){res.writeHead(404);return res.end('Three.js addon not found');}
  res.writeHead(200,{'Content-Type':'text/javascript; charset=utf-8','Cache-Control':'public, max-age=86400'});
  return fs.createReadStream(addonFile).pipe(res);
 }
 // Fixed allow-list proxy for CC0 environment assets. Files are cached in memory after first request.
 const externalAssetSources={
  '/models/pine-tree.glb':'https://mint.gg/free-3d-models/download/pine-tree.glb',
  '/models/oak-tree.glb':'https://mint.gg/free-3d-models/download/oak-tree.glb',
  '/models/mossy-boulder.glb':'https://mint.gg/free-3d-models/download/mossy-boulder.glb',
  '/textures/forest-ground-diff-4k.jpg':'https://dl.polyhaven.org/file/ph-assets/Textures/jpg/4k/forrest_ground_01/forrest_ground_01_diff_4k.jpg',
  '/textures/forest-ground-normal-4k.jpg':'https://dl.polyhaven.org/file/ph-assets/Textures/jpg/4k/forrest_ground_01/forrest_ground_01_nor_gl_4k.jpg',
  '/textures/forest-ground-rough-4k.jpg':'https://dl.polyhaven.org/file/ph-assets/Textures/jpg/4k/forrest_ground_01/forrest_ground_01_rough_4k.jpg'
 };
 if(externalAssetSources[requestPath]){
  const key=requestPath,remoteUrl=externalAssetSources[key];
  if(!server.__kromkaExternalAssetCache)server.__kromkaExternalAssetCache=new Map();
  const cache=server.__kromkaExternalAssetCache;
  (async()=>{
   try{
    let bytes=cache.get(key);
    if(!bytes){
     const upstream=await fetch(remoteUrl,{redirect:'follow',signal:AbortSignal.timeout(30000),headers:{'User-Agent':'Kromka-Game-Asset-Proxy/1.0'}});
     if(!upstream.ok)throw new Error('upstream status '+upstream.status);
     bytes=Buffer.from(await upstream.arrayBuffer());
     if(bytes.length<16||bytes.length>20*1024*1024)throw new Error('unexpected asset size '+bytes.length);
     if(key.endsWith('.glb')&&bytes.subarray(0,4).toString('ascii')!=='glTF')throw new Error('response is not a GLB file');
     if(key.endsWith('.jpg')&&!(bytes[0]===0xff&&bytes[1]===0xd8))throw new Error('response is not a JPEG file');
     cache.set(key,bytes);
    }
    const type=key.endsWith('.glb')?'model/gltf-binary':'image/jpeg';
    res.writeHead(200,{'Content-Type':type,'Content-Length':bytes.length,'Cache-Control':'public, max-age=604800','Access-Control-Allow-Origin':'*'});
    res.end(bytes);
   }catch(error){
    console.error('[Kromka assets] failed to fetch '+key+':',error.message);
    if(!res.headersSent){res.writeHead(502,{'Content-Type':'text/plain; charset=utf-8','Cache-Control':'no-store'});res.end('Asset temporarily unavailable: '+key);}
   }
  })();
  return;
 }
 // Serve Three.js from the locally installed npm dependency. This avoids a
 // browser-side dependency on jsDelivr/unpkg being reachable by each player.
 if(requestPath==='/vendor/three.module.js'){
  const vendorFile=path.join(ROOT,'node_modules','three','build','three.module.js');
  if(!fs.existsSync(vendorFile)){res.writeHead(503,{'Content-Type':'text/plain; charset=utf-8','Cache-Control':'no-store'});return res.end('Three.js is not installed. Run npm install and redeploy.');}
  res.writeHead(200,{'Content-Type':'text/javascript; charset=utf-8','Cache-Control':'public, max-age=86400'});
  return fs.createReadStream(vendorFile).pipe(res);
 }
 const pathname=decodeURIComponent((req.url||'/').split('?')[0]),file=pathname==='/'?'index.html':pathname.replace(/^\/+/,'');
 const full=path.resolve(ROOT,file);
 if(!full.startsWith(ROOT+path.sep)&&full!==path.join(ROOT,'index.html')){res.writeHead(403);return res.end('Forbidden');}
 if(!fs.existsSync(full)||!fs.statSync(full).isFile()){res.writeHead(404);return res.end('Not found');}
 res.writeHead(200,{'Content-Type':mime[path.extname(full)]||'application/octet-stream','Cache-Control':'no-store'});fs.createReadStream(full).pipe(res);
});
const wss=new WebSocket.Server({server});
const world={players:new Map(),nodes:[],trees:[],boulders:[],shelters:[],pieces:[],animals:[],drops:[],seed:1042,weather:{clock:0,day:0,fogActive:false,fogStrength:0},nextFogId:1};
const buildCosts={foundation:{wood:4,stone:2},floor:{wood:2},wall:{wood:3},door:{wood:4,fiber:2},window:{wood:3,stone:1},roof:{wood:4,fiber:1},stairs:{wood:3},fence:{wood:2},campfire:{wood:3,stone:2},chair:{wood:3},armchair:{wood:5,fiber:2},sofa:{wood:7,fiber:3},bed:{wood:6,fiber:3}};
function rng(n){const x=Math.sin(n*127.1+world.seed*311.7)*43758.5453;return x-Math.floor(x);}
function reset(){
 world.nodes=[];world.trees=[];world.boulders=[];world.shelters=[];world.pieces=[];world.drops=[];
 for(let i=0;i<180;i++){const a=i*2.399963229728653+.37,r=13+((i*37)%6100)/100,x=Math.cos(a)*r,y=Math.sin(a)*r;if(Math.hypot(x,y)>84||Math.hypot(x,y)<9)continue;world.trees.push({id:'tree-'+i,x,y,hp:3,active:true});}
 for(let i=0;i<160;i++){const a=rng(i+1)*Math.PI*2,r=6+rng(i+100)*76,x=Math.cos(a)*r,y=Math.sin(a)*r;if(Math.hypot(x,y)>84)continue;if(Math.hypot(x-15,y-18)<12)continue;world.nodes.push({id:'r'+i,x,y,type:['wood','stone','fiber','berries'][i%4],active:true});}
 // Large mineable boulders are authoritative shared resources, separate from small scenery rocks.
 for(let i=0;i<24;i++){const a=rng(i+1700)*Math.PI*2,r=17+rng(i+1800)*60,x=Math.cos(a)*r,y=Math.sin(a)*r;if(Math.hypot(x,y)>78||Math.hypot(x-15,y-18)<13||Math.hypot(x+53,y+40)<9)continue;world.boulders.push({id:'boulder-'+i,x,y,hp:5,maxHp:5,active:true,respawnAt:0});}
 world.animals=[];
 for(let i=0;i<1;i++){const a=rng(500+i)*Math.PI*2,r=17+rng(600+i)*10;world.animals.push({id:'a'+i,kind:'stalker',x:Math.cos(a)*r,y:Math.sin(a)*r,hp:65,maxHp:65,dead:false,attackCooldown:0,alerted:false,screamCooldown:0,screamSeq:0});}
 for(let i=0;i<4;i++){const a=rng(700+i)*Math.PI*2,r=9+rng(800+i)*17;world.animals.push({id:'a'+(i+5),kind:'deer',x:Math.cos(a)*r,y:Math.sin(a)*r,hp:30,maxHp:30,dead:false,attackCooldown:0});}
 // Cave inhabitants are server-authoritative and therefore shared by every player.
 world.animals.push(
  {id:'cave-west-hunter',kind:'cave_stalker',name:'Пещерный охотник',cave:true,caveZone:'west',x:-53.1,y:-40.2,floorY:-7.05,hp:190,maxHp:190,dead:false,angle:0,attackCooldown:1.2,screamCooldown:0,screamSeq:0,speed:2.25,attack:13,alertRange:15},
  {id:'cave-north-hunter',kind:'cave_stalker',name:'Слепой охотник',cave:true,caveZone:'north',x:-47.2,y:-30.1,floorY:-6.48,hp:175,maxHp:175,dead:false,angle:0,attackCooldown:1.0,screamCooldown:0,screamSeq:0,speed:2.6,attack:12,alertRange:16},
  {id:'cave-east-brute',kind:'cave_brute',name:'Каменный пожиратель',cave:true,caveZone:'east',x:-27.2,y:-50.2,floorY:-7.02,hp:360,maxHp:360,dead:false,angle:0,attackCooldown:1.5,screamCooldown:0,screamSeq:0,speed:1.45,attack:19,alertRange:17},
  {id:'cave-deep-brute',kind:'cave_brute',name:'Страж глубин',cave:true,caveZone:'deep',x:-42.1,y:-59.1,floorY:-7.72,hp:520,maxHp:520,dead:false,angle:0,attackCooldown:2.0,screamCooldown:0,screamSeq:0,speed:1.55,attack:22,alertRange:20},
  {id:'cave-boss-ancient',kind:'cave_boss',name:'Древний страж',cave:true,caveZone:'abyss',x:-34.1,y:-73.1,floorY:-9.25,hp:1500,maxHp:1500,dead:false,angle:0,attackCooldown:2.4,screamCooldown:0,screamSeq:0,speed:1.55,attack:28,alertRange:24,boss:true}
 );
}
reset();
function send(ws,o){if(ws&&ws.readyState===WebSocket.OPEN)ws.send(JSON.stringify(o));}
function isSocketOpen(p){return !!(p&&p.ws&&p.ws.readyState===WebSocket.OPEN);}
function connectedPlayers(){return [...world.players.values()].filter(isSocketOpen);}
function connectedCount(){return connectedPlayers().length;}
function pruneDisconnected(now=Date.now()){let changed=false;for(const [id,p] of world.players){if(!isSocketOpen(p)&&p.disconnectedAt&&now-p.disconnectedAt>30000){world.players.delete(id);changed=true;}}return changed;}
const towerSpawnSites=[{x:-50,z:4},{x:14,z:-40},{x:54,z:16}];
function terrainHeightAt(x,z){
 const r=Math.hypot(x,z),base=Math.max(-.12,Math.min(3.0,(1-r/82)*3.2));
 const hill=(cx,cz,amp,spread)=>amp*Math.exp(-((x-cx)**2+(z-cz)**2)/(2*spread*spread));
 const plateau=(cx,cz,rise,radius,edge)=>{const d=Math.hypot(x-cx,z-cz),q=Math.max(0,Math.min(1,(radius+edge-d)/(2*edge)));return rise*q*q*(3-2*q);};
 const escarpment=plateau(-48,5,5.2,10.5,1.65)+plateau(41,31,4.3,8.5,1.35)+plateau(4,53,3.2,7.5,1.25);
 const brokenRidge=1.15*Math.sin(x*.39+z*.23)*Math.exp(-((x+6)**2+(z-40)**2)/420);
 return base+Math.sin(x*.18)*.25+Math.cos(z*.16)*.21+hill(35,-34,3.8,12)+hill(-45,28,2.6,9)+hill(43,32,3.2,11)+hill(5,-52,2.2,8)+escarpment+brokenRidge;
}
function isTowerSpawnBlocked(x,z){
 for(const t of towerSpawnSites){const dx=Math.abs(x-t.x),dz=z-t.z;
  if(dx<3.15&&dz>.2&&dz<30.8)return true;
  if(dx<2.85&&Math.abs(dz)<3.05)return true;
 }
 return false;
}
function isNearTowerStructure(x,z){return towerSpawnSites.some(t=>{const dx=Math.abs(x-t.x),dz=z-t.z;return dx<4.2&&dz>-.5&&dz<32;});}
function chooseSpawn(x,z,floorY){
 const others=connectedPlayers();
 if(others.length){x=others[0].x;z=others[0].y;}
 const anchorGround=terrainHeightAt(x,z);
 const preserveUpperFloor=others.length>0&&!isNearTowerStructure(x,z)&&Number.isFinite(others[0].floorY)&&others[0].floorY>anchorGround+1.15;
 const candidates=[];
 if(!others.length)candidates.push({x,z});
 // Search outward in rings. This deliberately skips the volume under every tower
 // staircase and its deck, even when the host or a saved location is there.
 for(const r of [2.6,3.6,4.8,6.2,8.0,10.5,13.5,17])for(let i=0;i<24;i++){
  const a=i*Math.PI*2/24;candidates.push({x:x+Math.cos(a)*r,z:z+Math.sin(a)*r});
 }
 candidates.push({x:0,z:8},{x:4,z:8},{x:-4,z:8},{x:0,z:13},{x:0,z:3});
 for(const q of candidates){
  const sx=q.x,sz=q.z;
  if(!Number.isFinite(sx)||!Number.isFinite(sz)||Math.hypot(sx,sz)>74||isTowerSpawnBlocked(sx,sz)||blockedByBuild(sx,sz))continue;
  if(others.some(v=>Math.hypot(v.x-sx,v.y-sz)<2.05))continue;
  const floor=preserveUpperFloor&&Math.hypot(sx-x,sz-z)<8?others[0].floorY:terrainHeightAt(sx,sz);
  return{x:sx,z:sz,floorY:floor};
 }
 return{x:0,z:8,floorY:terrainHeightAt(0,8)};
}
function inv(p){return {...p.inventory};}
function gearData(p){return {armor:!!p.gear.armor,pack:!!p.gear.pack,helmet:!!p.gear.helmet,axe:!!p.hasAxe,pickaxe:!!p.hasPickaxe,knife:!!p.hasKnife,spear:!!p.hasSpear,torch:!!p.hasTorch,torchEquipped:!!p.torchEquipped,equipped:{...p.gear.equipped}};}
function weatherData(){return {...world.weather};}
function playerData(p){return {id:p.id,name:p.name,x:p.x,y:p.y,floorY:Number.isFinite(p.floorY)?p.floorY:0,angle:p.angle,resting:!!p.resting,pose:['lie','sit'].includes(p.pose)?p.pose:'stand',jumpHeight:p.jumpHeight||0,moving:!!p.moving,running:!!p.running,handItem:['torch','spear','axe','knife','pickaxe'].includes(p.handItem)?p.handItem:'none',hp:p.hp,maxHp:MAX_HP,dead:!!p.dead,gear:gearData(p),hunger:p.hunger??100,emote:p.emote||'',voiceActive:!!p.voiceActive,voiceLevel:Number(p.voiceLevel)||0};}
function state(){return{type:'state',weather:weatherData(),trees:world.trees.map(t=>({id:t.id,active:t.active})),players:connectedPlayers().map(playerData),nodes:world.nodes.map(n=>({id:n.id,active:n.active})),boulders:world.boulders.map(b=>({id:b.id,x:b.x,y:b.y,hp:b.hp,maxHp:b.maxHp,active:b.active})),shelters:world.shelters,pieces:world.pieces,animals:world.animals,drops:world.drops};}
function broadcast(){const s=state();for(const p of connectedPlayers())send(p.ws,s);}
function err(ws,message){send(ws,{type:'error',message});}
function inventory(p){send(p.ws,{type:'inventory',inventory:inv(p),gear:gearData(p)});}
function near(p,x,y,r){return Number.isFinite(x)&&Number.isFinite(y)&&Math.hypot(x-p.x,y-p.y)<=r;}
const towerSafeZones=[{x:-50,z:4,r:6.7,kind:'watchtower'},{x:14,z:-40,r:6.7,kind:'watchtower'},{x:54,z:16,r:6.7,kind:'watchtower'}];
function safeZones(){
 const zones=[{x:15,z:18,r:8.2,kind:'house'},...towerSafeZones];
 for(const s of world.shelters)zones.push({x:s.x,z:s.y,r:8.0,kind:'shelter'});
 for(const piece of world.pieces){
  if(['wall','door','window','roof','stairs','foundation','floor','fence'].includes(piece.kind))
   zones.push({x:piece.x,z:piece.y,r:1.55,kind:'buildPiece'});
 }
 return zones;
}
function isProtected(x,z){
 return safeZones().some(q=>Math.hypot(x-q.x,z-q.z)<q.r);
}
function keepMonsterOutside(x,z,fromX,fromZ){
 for(const zone of safeZones()){
  const dx=x-zone.x,dz=z-zone.z,d=Math.hypot(dx,dz);
  if(d<zone.r){
   let vx=dx,vz=dz;
   if(d<0.001){vx=fromX-zone.x;vz=fromZ-zone.z;}
   const len=Math.hypot(vx,vz)||1;
   x=zone.x+vx/len*(zone.r+0.2);
   z=zone.z+vz/len*(zone.r+0.2);
  }
 }
 const r=Math.hypot(x,z);
 if(r>72){x*=72/r;z*=72/r;}
 return {x,z};
}
function smooth01(a,b,v){const q=Math.max(0,Math.min(1,(v-a)/(b-a)));return q*q*(3-2*q);}
function spawnFogMonster(){
 const players=connectedPlayers().filter(p=>!p.dead&&!isProtected(p.x,p.y));
 if(!players.length)return false;
 for(let attempt=0;attempt<50;attempt++){
  const target=players[Math.floor(Math.random()*players.length)];
  const angle=Math.random()*Math.PI*2,distance=25+Math.random()*11;
  let x=Math.max(-67,Math.min(67,target.x+Math.cos(angle)*distance));
  let y=Math.max(-67,Math.min(67,target.y+Math.sin(angle)*distance));
  if(Math.hypot(x,y)>72||Math.hypot(x,y)<9||isProtected(x,y))continue;
  if(world.animals.some(a=>!a.dead&&a.kind==='fog'&&Math.hypot(a.x-x,a.y-y)<9))continue;
  world.animals.push({id:'fog-'+world.nextFogId++,kind:'fog',name:'Туманник',x,y,hp:72,maxHp:72,dead:false,angle:0,attackCooldown:1.1,screamCooldown:0,screamSeq:0,alerted:false,speed:5.85,attack:7,alertRange:26,fogBorn:true});
  return true;
 }
 return false;
}


const CAVE_COMBAT_ZONES={
 west:{x:-53,z:-40,rx:5.35,rz:5.0,floorY:-7.05},
 north:{x:-47,z:-30,rx:4.7,rz:4.45,floorY:-6.48},
 east:{x:-27,z:-50,rx:6.45,rz:5.85,floorY:-7.02},
 deep:{x:-42,z:-59,rx:7.2,rz:6.4,floorY:-7.72},
 abyss:{x:-34,z:-73,rx:10.4,rz:9.0,floorY:-9.25}
};
function caveZoneContainsPlayer(p,zone,margin=1.3){
 if(!p||!Number.isFinite(Number(p.floorY))||Number(p.floorY)>-3.2)return false;
 const rx=zone.rx+margin,rz=zone.rz+margin;
 const nx=(p.x-zone.x)/rx,nz=(p.y-zone.z)/rz;
 return nx*nx+nz*nz<=1;
}
function tickCaveEnemy(a,dt,players){
 const zone=CAVE_COMBAT_ZONES[a.caveZone];if(!zone)return;
 let target=null,best=Infinity;
 for(const p of players){if(!caveZoneContainsPlayer(p,zone))continue;const d=Math.hypot(p.x-a.x,p.y-a.y);if(d<best){best=d;target=p;}}
 if(!target){a.alerted=false;return;}
 const dx=target.x-a.x,dz=target.y-a.y,d=best;
 if(d>.05)a.angle=Math.atan2(dx,dz);
 const alertRange=a.alertRange||15,attackRange=a.boss?3.2:2.35;
 if(d<alertRange){
  a.screamCooldown=(a.screamCooldown??0)-dt;
  if(!a.alerted||a.screamCooldown<=0){a.screamSeq=(a.screamSeq||0)+1;a.screamCooldown=a.boss?5.5:8.5;}
  a.alerted=true;
 }else a.alerted=false;
 const phase=a.boss&&a.hp/a.maxHp<.42;
 const speed=(a.speed||1.8)*(phase?1.32:1);
 if(d<alertRange&&d>attackRange){
  const step=Math.min(speed*dt,Math.max(0,d-attackRange));
  let nx=a.x+dx/(d||1)*step,nz=a.y+dz/(d||1)*step;
  // Keep each creature inside its chamber: no clipping through cave shells or teleporting outdoors.
  const rx=zone.rx*.82,rz=zone.rz*.82,ex=(nx-zone.x)/rx,ez=(nz-zone.z)/rz,q=Math.sqrt(ex*ex+ez*ez);
  if(q>1){nx=zone.x+ex/q*rx;nz=zone.z+ez/q*rz;}
  a.x=nx;a.y=nz;
 }
 a.attackCooldown=(a.attackCooldown||0)-dt;
 const currentDistance=Math.hypot(target.x-a.x,target.y-a.y);
 if(currentDistance<=attackRange&&a.attackCooldown<=0){
  const raw=(a.attack||12)*(phase?1.18:1);
  const reduction=(target.gear.equipped.armor?0.35:0)+(target.gear.equipped.helmet?0.10:0);
  const dealt=Math.max(1,Math.round(raw*(1-Math.min(.6,reduction))));
  target.hp=Math.max(0,target.hp-dealt);
  if(target.hp<=0){target.hp=0;target.dead=true;target.moving=false;target.running=false;target.resting=false;}
  send(target.ws,{type:'damage',amount:dealt,rawAmount:raw,hp:target.hp,dead:!!target.dead,attackerId:a.id,attackerName:a.name||'Пещерный монстр',distance:Number(currentDistance.toFixed(2))});
  a.attackCooldown=a.boss?(phase?1.65:2.35):1.8;
 }
}

function blockedByBuild(x,z){
 for(const q of world.pieces){if(!['wall','window','door','fence'].includes(q.kind))continue;if(q.kind==='door'&&q.open)continue;const dx=x-q.x,dz=z-q.y,c=Math.cos(-(q.rotation||0)),s=Math.sin(-(q.rotation||0)),lx=dx*c-dz*s,lz=dx*s+dz*c;if(Math.abs(lx)<1.08&&Math.abs(lz)<.34)return true;}
 return false;
}

wss.on('connection',ws=>{
 ws.isAlive=true;ws.on('pong',()=>{ws.isAlive=true;});
 let p=null;
 ws.on('message',raw=>{
  let m;try{m=JSON.parse(raw);}catch{return err(ws,'Некорректный запрос');}
  if(m.type==='join'){
   if(p)return;
   const now=Date.now();pruneDisconnected(now);
   const sid=String(m.sessionId||'').replace(/[^a-zA-Z0-9_-]/g,'').slice(0,80);
   // Resume this browser tab's recent session after a short network interruption.
   let resumed=sid?[...world.players.values()].find(q=>q.sessionId===sid&&!isSocketOpen(q)&&q.disconnectedAt&&now-q.disconnectedAt<=30000):null;
   if(!resumed&&connectedCount()>=4)return err(ws,'Комната заполнена: максимум 4 игрока');
   const rawX=Number(m.x),rawZ=Number(m.y),validSpawn=Number.isFinite(rawX)&&Number.isFinite(rawZ)&&Math.hypot(rawX,rawZ)<=76;
   const spawnFloor=Number.isFinite(Number(m.floorY))?Math.max(-8,Math.min(20,Number(m.floorY))):0;
   if(resumed){p=resumed;p.ws=ws;p.disconnectedAt=0;p.lastSeenAt=now;p.moving=false;p.running=false;}
   else {
    const spawn=chooseSpawn(validSpawn?rawX:0,validSpawn?rawZ:8,spawnFloor);
    p={id:'p'+Math.random().toString(36).slice(2,9),sessionId:sid||null,name:String(m.name||'Путник').slice(0,18),x:spawn.x,y:spawn.z,floorY:spawn.floorY,angle:0,jumpHeight:0,moving:false,running:false,resting:false,pose:'stand',handItem:'none',hp:Number.isFinite(Number(m.hp))?Math.max(0,Math.min(MAX_HP,Number(m.hp))):MAX_HP,dead:(Number.isFinite(Number(m.hp))&&Number(m.hp)<=0),lastMoveAt:now,lastSeenAt:now,disconnectedAt:0,ws,inventory:{wood:0,stone:0,fiber:0,berries:0,meat:0,hide:0},gear:{armor:false,pack:false,helmet:false,equipped:{armor:false,pack:false,helmet:false}},hasAxe:false,hasPickaxe:false,hasKnife:false,hasSpear:false,hasTorch:false,torchEquipped:false,hunger:100,emote:'',voiceActive:false,voiceLevel:0};
    world.players.set(p.id,p);
   }
   console.log(`KROMKA: player joined ${p.name} (${p.id}); online ${connectedCount()}/4${resumed?' (resumed)':''}`);
   send(ws,{type:'welcome',id:p.id,seed:world.seed,weather:weatherData(),nodes:world.nodes,players:connectedPlayers().map(playerData),gear:gearData(p),boulders:world.boulders,shelters:world.shelters,pieces:world.pieces,animals:world.animals,drops:world.drops,trees:world.trees.map(t=>({id:t.id,active:t.active})),inventory:inv(p),hp:p.hp});
   broadcast();return;
  }
  if(!p||p.ws!==ws)return err(ws,'Сначала подключитесь к комнате');
  if(m.type==='leave'){
   const leaving=p;
   if(leaving.ws===ws){world.players.delete(leaving.id);leaving.ws=null;leaving.disconnectedAt=Date.now();leaving.moving=false;leaving.running=false;leaving.resting=false;leaving.pose='stand';
    console.log(`KROMKA: player left ${leaving.name} (${leaving.id}); online ${connectedCount()}/4`);broadcast();}
   p=null;try{ws.close(1000,'player left');}catch(_){}return;
  }
  p.lastSeenAt=Date.now();
  if(m.type==='move'){
   if(p.dead)return;
   const x=Number(m.x),y=Number(m.y),angle=Number(m.angle);
   if(![x,y,angle].every(Number.isFinite))return err(ws,'Некорректные координаты');
   const now=Date.now(),elapsed=Math.max(.06,Math.min(.9,(now-(p.lastMoveAt||now))/1000));
   const maxSpeed=m.running?9.1:5.9,maxStep=maxSpeed*elapsed+1.0;
   if(Math.hypot(x-p.x,y-p.y)>maxStep)return err(ws,'Слишком быстрое перемещение');
   if(Math.hypot(x,y)>88)return err(ws,'Вы за пределами острова');
   if(blockedByBuild(x,y)){send(ws,{type:'moveRejected',x:p.x,y:p.y,floorY:p.floorY});return;}p.lastMoveAt=now;p.x=x;p.y=y;p.floorY=Number.isFinite(Number(m.floorY))?Math.max(-8,Math.min(20,Number(m.floorY))):p.floorY;p.angle=angle;p.resting=!!m.resting;p.pose=['lie','sit'].includes(m.pose)?m.pose:(p.resting?'lie':'stand');p.jumpHeight=Math.max(0,Math.min(3,Number(m.jumpHeight)||0));p.moving=!!m.moving;p.running=!!m.running;p.handItem=['torch','spear','axe','knife','pickaxe'].includes(m.handItem)?m.handItem:'none';p.voiceLevel=Math.max(0,Math.min(1,Number(m.voiceLevel)||0));if(Number.isFinite(Number(m.hunger)))p.hunger=Math.max(0,Math.min(100,Number(m.hunger)));if(Number.isFinite(Number(m.hp))){p.hp=Math.max(0,Math.min(MAX_HP,Number(m.hp)));if(p.hp<=0)p.dead=true;}
  }else if(m.type==='respawn'){
   p.dead=false;p.hp=MAX_HP;p.x=0;p.y=8;p.floorY=Number.isFinite(Number(m.floorY))?Math.max(-8,Math.min(20,Number(m.floorY))):0;p.jumpHeight=0;p.moving=false;p.running=false;p.resting=false;p.pose='stand';p.lastMoveAt=Date.now();
   send(ws,{type:'respawn',x:p.x,y:p.y,floorY:p.floorY,hp:p.hp});broadcast();return;
  }else if(m.type==='gather'){
   if(p.dead)return;
   const n=world.nodes.find(q=>q.id===m.nodeId);
   if(!n||!n.active)return err(ws,'Ресурс уже собран другим игроком');
   if(!near(p,n.x,n.y,GATHER_RANGE))return err(ws,'Ресурс слишком далеко — подойди ближе');
   n.active=false;n.respawnAt=Date.now()+90000;p.inventory[n.type]+=n.type==='berries'?2:1;
   send(ws,{type:'gathered',resourceType:n.type,nodeId:n.id});inventory(p);broadcast();
  }else if(m.type==='chopTree'){
   if(p.dead)return;
   const t=world.trees.find(q=>q.id===String(m.treeId||''));
   if(!t||!t.active)return err(ws,'Это дерево уже срублено');
   if(!near(p,t.x,t.y,4.2))return err(ws,'Подойди ближе к дереву');
   if(!p.hasAxe)return err(ws,'Нужен топор');
   t.hp--;if(t.hp<=0){t.active=false;p.inventory.wood+=8;send(ws,{type:'treeChopped',treeId:t.id});inventory(p);}else send(ws,{type:'treeHit',treeId:t.id,hp:t.hp});
   broadcast();
  }else if(m.type==='mineBoulder'){
   if(p.dead)return;
   const b=world.boulders.find(q=>q.id===String(m.boulderId||''));
   if(!b||!b.active)return err(ws,'Этот валун уже разрушен');
   if(!near(p,b.x,b.y,5.6))return err(ws,'Подойди ближе к валуну');
   const mineNow=Date.now();if(mineNow-(p.lastMineAt||0)<420)return; p.lastMineAt=mineNow;
   if(!p.hasPickaxe)return err(ws,'Нужна кирка');
   b.hp=Math.max(0,b.hp-1);
   if(b.hp<=0){b.active=false;b.respawnAt=Date.now()+240000;p.inventory.stone+=8;send(ws,{type:'boulderMined',boulderId:b.id,amount:8});inventory(p);}
   else send(ws,{type:'boulderHit',boulderId:b.id,hp:b.hp,maxHp:b.maxHp});
   broadcast();
  }else if(m.type==='place'){
   const x=Number(m.x),y=Number(m.z??m.y);
   if(!near(p,x,y,5))return err(ws,'Подойди ближе к месту строительства');
   if(Math.hypot(x,y)>84)return err(ws,'За пределами острова');
   const cost={wood:5,stone:3,fiber:2};for(const [k,v] of Object.entries(cost))if(p.inventory[k]<v)return err(ws,'Недостаточно ресурсов');
   for(const [k,v] of Object.entries(cost))p.inventory[k]-=v;
   world.shelters.push({id:'s'+Date.now()+Math.random().toString(36).slice(2,7),x,y,owner:p.id,open:false});inventory(p);broadcast();
  }else if(m.type==='toggleDoor'){
   const shelter=world.shelters.find(q=>q.id===String(m.shelterId||''));
   if(!shelter)return err(ws,'Дверь больше не существует');
   if(!near(p,shelter.x,shelter.y,3.2))return err(ws,'Подойди ближе к двери');
   shelter.open=!shelter.open;broadcast();
  }else if(m.type==='buildPiece'){
   const kind=String(m.kind||''),cost=buildCosts[kind];let x=Number(m.x),y=Number(m.z??m.y);const rotation=Math.round((Number(m.rotation)||0)/(Math.PI/2))*(Math.PI/2);
   if(!cost)return err(ws,'Неизвестный элемент строительства');
   if(![x,y,rotation].every(Number.isFinite)||!near(p,x,y,14)||Math.hypot(x,y)>84)return err(ws,'Недопустимое место строительства');
   const grid=['chair','armchair','sofa','bed','campfire'].includes(kind)?1:.5;x=Math.round(x/grid)*grid;y=Math.round(y/grid)*grid;
   if(Math.hypot(x-p.x,y-p.y)>14)return err(ws,'Место слишком далеко');
   const isFurniture=['chair','armchair','sofa','bed','campfire'].includes(kind);
   if(world.pieces.some(q=>{const d=Math.hypot(q.x-x,q.y-y);const otherFurniture=['chair','armchair','sofa','bed','campfire'].includes(q.kind);return (isFurniture&&otherFurniture&&d<.85)||(q.kind===kind&&d<.25);}))return err(ws,'Это место уже занято');
   for(const [k,v] of Object.entries(cost))if((p.inventory[k]||0)<v)return err(ws,'Не хватает материалов');
   for(const [k,v] of Object.entries(cost))p.inventory[k]-=v;
   const piece={id:'b'+Date.now()+Math.random().toString(36).slice(2,7),kind,x,y,rotation,owner:p.id,open:false,hp:kind==='foundation'?180:kind==='wall'?120:kind==='door'?90:kind==='window'?80:70};
   world.pieces.push(piece);inventory(p);send(ws,{type:'built',pieceId:piece.id,kind});broadcast();
  }else if(m.type==='craftGear'){
   const recipes={armor:{hide:5,fiber:3},pack:{hide:4,fiber:3,wood:2},helmet:{hide:3,fiber:2},axe:{wood:4,stone:2},pickaxe:{wood:5,stone:4},knife:{stone:3,fiber:2},spear:{wood:3,fiber:2,stone:1},torch:{wood:3,fiber:2,stone:1}};
   const key=String(m.key||''),cost=recipes[key];
   if(!cost)return err(ws,'Неизвестный предмет экипировки');
   if(key==='axe'?p.hasAxe:key==='pickaxe'?p.hasPickaxe:key==='knife'?p.hasKnife:key==='spear'?p.hasSpear:key==='torch'?p.hasTorch:p.gear[key])return err(ws,'Этот предмет уже создан');
   for(const [k,v] of Object.entries(cost))if((p.inventory[k]||0)<v)return err(ws,'Недостаточно ресурсов для создания');
   for(const [k,v] of Object.entries(cost))p.inventory[k]-=v;
   if(key==='axe')p.hasAxe=true;else if(key==='pickaxe')p.hasPickaxe=true;else if(key==='knife')p.hasKnife=true;else if(key==='spear')p.hasSpear=true;else if(key==='torch'){p.hasTorch=true;p.torchEquipped=true;}else p.gear[key]=true;inventory(p);broadcast();
  }else if(m.type==='equipGear'){
   const key=String(m.key||'');
   if(!['armor','pack','helmet'].includes(key))return err(ws,'Неизвестный слот экипировки');
   if(!p.gear[key])return err(ws,'Сначала создай этот предмет');
   p.gear.equipped[key]=m.equipped===true;
   inventory(p);broadcast();
  }else if(m.type==='toggleTorch'){
   if(!p.hasTorch)return err(ws,'Сначала создай факел');
   p.torchEquipped=!p.torchEquipped;inventory(p);broadcast();

  }else if(m.type==='chat'){
   const text=String(m.text||'').replace(/[\u0000-\u001f]/g,' ').trim().slice(0,180);if(!text)return;
   for(const q of connectedPlayers())send(q.ws,{type:'chat',from:p.id,name:p.name,text,at:Date.now()});
  }else if(m.type==='rtc'){
   const target=world.players.get(String(m.to||''));if(!target||!isSocketOpen(target))return;
   const data=m.data&&typeof m.data==='object'?m.data:null;if(!data)return;
   send(target.ws,{type:'rtc',from:p.id,data});
  }else if(m.type==='voiceState'){
   p.voiceActive=!!m.active;if(!p.voiceActive)p.voiceLevel=0;broadcast();
  }else if(m.type==='emote'){
   const allowed=['wave','happy','sad','angry','heart','help','dance','thumb'];const emote=String(m.emote||'');if(!allowed.includes(emote))return;
   p.emote=emote;p.emoteAt=Date.now();broadcast();
  }else if(m.type==='dropItem'){
   if(p.dead)return;const itemType=String(m.itemType||''),amount=Math.max(1,Math.min(20,Math.floor(Number(m.amount)||1)));
   if(!['wood','stone','fiber','berries','meat','hide'].includes(itemType))return err(ws,'Нельзя выбросить этот предмет');
   if((p.inventory[itemType]||0)<amount)return err(ws,'Недостаточно предметов');
   const x=Number(m.x),z=Number(m.z);if(![x,z].every(Number.isFinite)||!near(p,x,z,3.4))return err(ws,'Предмет можно выбросить только рядом');
   p.inventory[itemType]-=amount;const drop={id:'d'+Date.now()+Math.random().toString(36).slice(2,7),itemType,amount,x,z,createdAt:Date.now()};world.drops.push(drop);inventory(p);send(ws,{type:'dropCreated',dropId:drop.id,drops:world.drops});broadcast();
  }else if(m.type==='pickupDrop'){
   if(p.dead)return;const i=world.drops.findIndex(d=>d.id===String(m.dropId||''));if(i<0)return err(ws,'Предмет уже подобрал другой игрок');const d=world.drops[i];if(!near(p,d.x,d.z,3.8))return err(ws,'Подойди ближе к предмету');
   p.inventory[d.itemType]=(p.inventory[d.itemType]||0)+d.amount;world.drops.splice(i,1);inventory(p);send(ws,{type:'dropPicked',drops:world.drops});broadcast();
  }else if(m.type==='eatFood'){
   if(p.dead)return;const itemType=String(m.itemType||'');if(!['berries','meat'].includes(itemType))return err(ws,'Это нельзя съесть');if((p.inventory[itemType]||0)<1)return err(ws,'В рюкзаке нет еды');
   p.inventory[itemType]--;p.hunger=Math.min(100,(p.hunger??100)+(itemType==='meat'?34:18));inventory(p);send(ws,{type:'eaten',itemType,hunger:p.hunger});broadcast();
  }else if(m.type==='destroyPiece'){
   if(p.dead)return;const i=world.pieces.findIndex(q=>q.id===String(m.pieceId||''));if(i<0)return err(ws,'Постройка уже разрушена');const q=world.pieces[i];if(!near(p,q.x,q.y,5.2))return err(ws,'Подойди ближе к постройке');
   world.pieces.splice(i,1);const refund={wall:{wood:1},window:{wood:1},door:{wood:2},floor:{wood:1},foundation:{wood:1},roof:{wood:1},stairs:{wood:1},fence:{wood:1},chair:{wood:1},armchair:{wood:2},sofa:{wood:3},bed:{wood:3},campfire:{wood:1,stone:1}}[q.kind]||{};for(const[k,v]of Object.entries(refund))p.inventory[k]=(p.inventory[k]||0)+v;inventory(p);send(ws,{type:'pieceDestroyed',pieceId:q.id,drops:world.drops});broadcast();
  }else if(m.type==='toggleBuildDoor'){
   const q=world.pieces.find(v=>v.id===String(m.pieceId||'')&&v.kind==='door');if(!q)return err(ws,'Дверь не найдена');if(!near(p,q.x,q.y,4))return err(ws,'Подойди ближе к двери');q.open=!q.open;broadcast();
  }else if(m.type==='attackAnimal'){
   if(p.dead)return;
   const a=world.animals.find(q=>q.id===m.animalId);
   if(!a||a.dead)return err(ws,'Животное уже недоступно');
   if(a.cave&&Math.abs((Number(p.floorY)||0)-(Number(a.floorY)||0))>3.6)return err(ws,'Противник находится на другом уровне пещеры');
   if(!near(p,a.x,a.y,a.kind==='cave_boss'?6.5:a.cave?5.4:4.5))return err(ws,'Подойди ближе, чтобы атаковать');
   const damage=Math.max(1,Math.min(50,Number(m.damage)||10));a.hp=Math.max(0,a.hp-damage);
   if(a.hp===0){
    a.dead=true;if(a.kind==='fog')a.despawnAt=Date.now()+1400;
    if(a.kind==='cave_boss'){
     p.inventory.meat+=18;p.inventory.hide+=12;p.inventory.fiber+=24;p.inventory.stone+=45;p.inventory.wood+=18;
     for(const q of connectedPlayers())send(q.ws,{type:'bossDefeated',bossName:a.name||'Древний страж',by:p.name});
    }else if(a.cave){p.inventory.meat+=2;p.inventory.hide+=3;p.inventory.fiber+=4;p.inventory.stone+=2;}
    else{p.inventory.meat+=a.kind==='deer'?3:1;p.inventory.hide+=a.kind==='deer'?1:2;p.inventory.fiber+=1;}
    inventory(p);
   }
   broadcast();
  }
 });
 ws.on('close',()=>{if(p&&p.ws===ws){p.ws=null;p.disconnectedAt=Date.now();p.moving=false;p.running=false;p.resting=false;p.pose='stand';console.log(`KROMKA: player disconnected ${p.name} (${p.id}); online ${connectedCount()}/4`);broadcast();}});
 ws.on('error',()=>{if(p&&p.ws===ws){p.ws=null;p.disconnectedAt=Date.now();p.moving=false;p.running=false;p.resting=false;p.pose='stand';console.log(`KROMKA: player socket error ${p.name} (${p.id}); online ${connectedCount()}/4`);broadcast();}});
});
let lastTick=Date.now(),lastSnapshot=0,fogSpawnTimer=7;
setInterval(()=>{
 const now=Date.now(),dt=Math.max(0.01,Math.min(0.2,(now-lastTick)/1000));lastTick=now;
 if(pruneDisconnected(now))broadcast();
 const weather=world.weather;
 for(const p of world.players.values())if(p.emote&&now-(p.emoteAt||0)>2800)p.emote='';
 weather.clock+=dt;
 weather.day=(weather.day+dt*0.018)%(Math.PI*2);
 const phase=weather.clock%240,wasFog=weather.fogActive;
 weather.fogStrength=smooth01(92,101,phase)*(1-smooth01(116,126,phase));
 weather.fogActive=weather.fogStrength>.22;
 if(!wasFog&&weather.fogActive){fogSpawnTimer=2;console.log('KROMKA: shared fog event started');}
 if(wasFog&&!weather.fogActive){
  for(const a of world.animals)if(a.kind==='fog'&&!a.dead){a.dead=true;a.despawnAt=now+1200;}
  console.log('KROMKA: shared fog event ended');
 }
 if(weather.fogActive){
  fogSpawnTimer-=dt;
  if(fogSpawnTimer<=0){
   const living=world.animals.filter(a=>a.kind==='fog'&&!a.dead).length;
   if(living<2)spawnFogMonster();
   fogSpawnTimer=22;
  }
 }
 // Resource respawn is room-wide.
 for(const n of world.nodes)if(!n.active&&n.respawnAt&&now>=n.respawnAt){n.active=true;n.respawnAt=0;}
 for(const b of world.boulders)if(!b.active&&b.respawnAt&&now>=b.respawnAt){b.active=true;b.hp=b.maxHp;b.respawnAt=0;}
 // Server-authoritative wildlife and fog creature movement.
 const players=connectedPlayers().filter(p=>!p.dead);
 for(const a of world.animals){
  if(a.dead)continue;
  if(!players.length)continue;
  if(a.cave){tickCaveEnemy(a,dt,players);continue;}
  
  let target=null,d=Infinity;
  for(const p of players){
   if(a.kind==='fog'&&isProtected(p.x,p.y))continue;
   const dd=Math.hypot(p.x-a.x,p.y-a.y);
   if(dd<d){d=dd;target=p;}
  }
  if(!target){a.alerted=false;continue;}
  const dx=target.x-a.x,dz=target.y-a.y;
  if(a.kind==='deer'){
   if(d<5&&d>0.1){
    const step=(a.speed||2.4)*dt;
    a.angle=Math.atan2(-dx,-dz);
    a.x-=dx/d*step;a.y-=dz/d*step;
    const r=Math.hypot(a.x,a.y);if(r>72){a.x*=72/r;a.y*=72/r;}
   }
   continue;
  }
  const isFog=a.kind==='fog';
  if(d>0.05)a.angle=Math.atan2(dx,dz);
  const alertRange=isFog?(a.alertRange||26):13;
  const attackRange=isFog?1.9:1.8;
  const speed=isFog?5.85:1.8;
  const seesPlayer=d<alertRange&&!isProtected(target.x,target.y);
  if(seesPlayer){
   a.screamCooldown=(a.screamCooldown??0)-dt;
   if(!a.alerted||a.screamCooldown<=0){
    a.screamSeq=(a.screamSeq||0)+1;
    a.screamCooldown=isFog?7+Math.random()*4:9+Math.random()*5;
   }
   a.alerted=true;
  }else a.alerted=false;
  if(d<alertRange&&d>attackRange){
   const step=Math.min(speed*dt,Math.max(0,d-attackRange));
   const nx=a.x+dx/(d||1)*step,nz=a.y+dz/(d||1)*step;
   const safe=keepMonsterOutside(nx,nz,a.x,a.y);
   if(!isProtected(target.x,target.y)){a.x=safe.x;a.y=safe.z;}
  }
  a.attackCooldown=(a.attackCooldown||0)-dt;
  const currentDistance=Math.hypot(target.x-a.x,target.y-a.y);
  if(currentDistance<=attackRange&&a.attackCooldown<=0&&!isProtected(target.x,target.y)){
   const raw=isFog?(a.attack||7):8;
   const reduction=(target.gear.equipped.armor?0.35:0)+(target.gear.equipped.helmet?0.10:0);
   const dealt=Math.max(1,Math.round(raw*(1-Math.min(0.6,reduction))));
   target.hp=Math.max(0,target.hp-dealt);if(target.hp<=0){target.hp=0;target.dead=true;target.moving=false;target.running=false;target.resting=false;}
   send(target.ws,{type:'damage',amount:dealt,rawAmount:raw,hp:target.hp,dead:!!target.dead,attackerId:a.id,attackerName:isFog?'Туманник':'Лесной ищейка',distance:Number(currentDistance.toFixed(2))});
   a.attackCooldown=isFog?1.35:1.5;
  }
 }
 // Remove stale dropped items after ten minutes to keep world snapshots bounded.
 world.drops=world.drops.filter(d=>now-(d.createdAt||now)<600000);
 // Remove expired fog entities after clients have received their death state.
 world.animals=world.animals.filter(a=>!(a.kind==='fog'&&a.dead&&a.despawnAt&&now>=a.despawnAt));
 // Broadcast one authoritative snapshot to every player at 5 Hz.
 if(now-lastSnapshot>=200){lastSnapshot=now;broadcast();}
},100);
const heartbeat=setInterval(()=>{for(const ws of wss.clients){if(ws.isAlive===false){ws.terminate();continue;}ws.isAlive=false;try{ws.ping();}catch{ws.terminate();}}},15000);heartbeat.unref?.();
server.listen(PORT,'0.0.0.0',()=>console.log(`KROMKA 3.0 COMPLETE SURVIVAL listening on 0.0.0.0:${PORT}`));
