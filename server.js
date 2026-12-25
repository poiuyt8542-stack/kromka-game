'use strict';
const http = require('node:http');
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const WebSocket = require('ws');
const PORT = Number(process.env.PORT || 3000);
const ROOT = __dirname;
const MIME = { '.html':'text/html; charset=utf-8', '.js':'text/javascript; charset=utf-8', '.css':'text/css; charset=utf-8', '.json':'application/json; charset=utf-8', '.svg':'image/svg+xml' };
const server = http.createServer((req,res)=>{
  let pathname;
  try { pathname = decodeURIComponent(new URL(req.url,'http://localhost').pathname); } catch { res.writeHead(400); return res.end('Bad request'); }
  const relative = pathname === '/' ? 'index.html' : pathname.replace(/^\/+/, '');
  const file = path.resolve(ROOT, relative);
  if (!file.startsWith(ROOT + path.sep) && file !== path.join(ROOT,'index.html')) { res.writeHead(403); return res.end('Forbidden'); }
  fs.stat(file,(err,stat)=>{
    if(err || !stat.isFile()){res.writeHead(404);return res.end('Not found');}
    res.writeHead(200,{'Content-Type':MIME[path.extname(file)]||'application/octet-stream','Cache-Control':'no-store'});
    fs.createReadStream(file).pipe(res);
  });
});
const wss = new WebSocket.Server({ server, maxPayload: 16 * 1024 });
const MAX_PLAYERS = 4, ISLAND_RADIUS = 78;
const world = { players:new Map(), resources:[], buildings:[], creatures:[], day:1 };
const costs = { hut:{wood:12,stone:4}, wall:{wood:4}, floor:{wood:5}, campfire:{wood:3,stone:2} };
function rand(seed){const x=Math.sin(seed*127.1+91.7)*43758.5453;return x-Math.floor(x);}
function resetWorld(){
  world.resources=[]; world.buildings=[]; world.creatures=[];
  const types=['wood','stone','fiber','berries'];
  for(let i=0;i<100;i++){
    const a=i*2.399963, r=12+rand(i+10)*62, x=Math.cos(a)*r, z=Math.sin(a)*r;
    if(Math.hypot(x,z)<10) continue;
    world.resources.push({id:`res-${i}`,type:types[i%4],x,z,active:true,respawnAt:0});
  }
  for(let i=0;i<90;i++){
    const a=i*2.399963+.4,r=17+rand(i+300)*54;
    world.resources.push({id:`tree-${i}`,type:'tree',x:Math.cos(a)*r,z:Math.sin(a)*r,active:true,hp:3,respawnAt:0});
  }
  for(let i=0;i<5;i++){
    const a=rand(i+700)*Math.PI*2,r=23+rand(i+800)*35;
    world.creatures.push({id:`deer-${i}`,kind:'deer',x:Math.cos(a)*r,z:Math.sin(a)*r,hp:30,alive:true});
  }
  for(let i=0;i<2;i++){
    const a=rand(i+900)*Math.PI*2,r=30+rand(i+950)*25;
    world.creatures.push({id:`stalker-${i}`,kind:'stalker',x:Math.cos(a)*r,z:Math.sin(a)*r,hp:60,alive:true,cooldown:0});
  }
}
resetWorld();
function safeSend(ws,data){if(ws.readyState===WebSocket.OPEN)ws.send(JSON.stringify(data));}
function publicPlayer(p){return {id:p.id,name:p.name,x:p.x,z:p.z,yaw:p.yaw,hp:p.hp,stamina:p.stamina,food:p.food,inventory:p.inventory};}
function snapshot(){return {type:'snapshot',day:world.day,players:[...world.players.values()].map(publicPlayer),resources:world.resources.map(({id,type,x,z,active,hp})=>({id,type,x,z,active,hp})),buildings:world.buildings,creatures:world.creatures.map(({id,kind,x,z,hp,alive})=>({id,kind,x,z,hp,alive}))};}
function broadcast(){const data=JSON.stringify(snapshot());for(const p of world.players.values())if(p.ws.readyState===WebSocket.OPEN)p.ws.send(data);}
function reply(p,type,extra={}){safeSend(p.ws,{type,...extra});}
function within(p,x,z,r){return Number.isFinite(x)&&Number.isFinite(z)&&Math.hypot(p.x-x,p.z-z)<=r;}
function sendInventory(p){reply(p,'inventory',{inventory:p.inventory,hp:p.hp,stamina:p.stamina,food:p.food});}
const wssClients=wss;
wssClients.on('connection',ws=>{
 let player=null;
 ws.on('message',raw=>{
  let m; try{m=JSON.parse(raw.toString());}catch{return safeSend(ws,{type:'error',message:'Некорректный пакет'});}
  if(!m||typeof m.type!=='string')return;
  if(m.type==='join'){
   if(player)return;
   if(world.players.size>=MAX_PLAYERS)return safeSend(ws,{type:'error',message:'Комната заполнена — максимум 4 игрока'});
   player={id:crypto.randomUUID().slice(0,8),name:String(m.name||'Путник').replace(/[<>]/g,'').slice(0,18)||'Путник',x:0,z:4,yaw:0,hp:100,stamina:100,food:100,ws,inventory:{wood:0,stone:0,fiber:0,berries:0,meat:0}};
   world.players.set(player.id,player); reply(player,'joined',{id:player.id,inventory:player.inventory}); broadcast(); return;
  }
  if(!player)return safeSend(ws,{type:'error',message:'Сначала войдите в игру'});
  if(m.type==='move'){
   const x=Number(m.x),z=Number(m.z),yaw=Number(m.yaw);
   if(![x,z,yaw].every(Number.isFinite)||Math.hypot(x-player.x,z-player.z)>4||Math.hypot(x,z)>ISLAND_RADIUS)return;
   player.x=x;player.z=z;player.yaw=yaw;player.hp=Math.max(0,Math.min(100,player.hp));
   broadcast();
  } else if(m.type==='gather'){
   const r=world.resources.find(q=>q.id===m.id);
   if(!r||!r.active)return reply(player,'error',{message:'Ресурс уже собран'});
   if(!within(player,r.x,r.z,4.2))return reply(player,'error',{message:'Подойди ближе'});
   if(r.type==='tree'){
    r.hp=(r.hp||3)-1;
    if(r.hp<=0){r.active=false;r.respawnAt=Date.now()+120000;player.inventory.wood+=5;}
   }else{r.active=false;r.respawnAt=Date.now()+90000;player.inventory[r.type]=(player.inventory[r.type]||0)+(r.type==='berries'?2:1);}
   sendInventory(player);broadcast();
  } else if(m.type==='build'){
   const kind=String(m.kind||''),cost=costs[kind],x=Number(m.x),z=Number(m.z),yaw=Number(m.yaw)||0;
   if(!cost||![x,z,yaw].every(Number.isFinite)||!within(player,x,z,12)||Math.hypot(x,z)>ISLAND_RADIUS-4)return reply(player,'error',{message:'Нельзя строить здесь'});
   if(world.buildings.some(b=>Math.hypot(b.x-x,b.z-z)<(kind==='hut'?5:2.2)))return reply(player,'error',{message:'Это место занято'});
   for(const [k,v] of Object.entries(cost))if((player.inventory[k]||0)<v)return reply(player,'error',{message:'Не хватает материалов'});
   for(const [k,v] of Object.entries(cost))player.inventory[k]-=v;
   world.buildings.push({id:crypto.randomUUID().slice(0,8),kind,x,z,yaw,owner:player.id});sendInventory(player);broadcast();
  } else if(m.type==='attack'){
   const c=world.creatures.find(q=>q.id===m.id&&q.alive);if(!c)return;
   if(!within(player,c.x,c.z,4.5))return reply(player,'error',{message:'Подойди ближе'});
   c.hp=Math.max(0,c.hp-12);if(c.hp===0){c.alive=false;player.inventory.meat+=c.kind==='deer'?2:1;player.inventory.fiber+=1;sendInventory(player);}broadcast();
  } else if(m.type==='eat'){
   if(player.inventory.berries<1)return reply(player,'error',{message:'Нет ягод'});
   player.inventory.berries--;player.food=Math.min(100,player.food+28);sendInventory(player);
  }
 });
 ws.on('close',()=>{if(player){world.players.delete(player.id);broadcast();}});
});
setInterval(()=>{
 const now=Date.now();for(const r of world.resources)if(!r.active&&r.respawnAt&&now>=r.respawnAt){r.active=true;r.respawnAt=0;if(r.type==='tree')r.hp=3;}
 for(const c of world.creatures){if(!c.alive)continue;let target=null,dist=Infinity;for(const p of world.players.values()){const d=Math.hypot(p.x-c.x,p.z-c.z);if(d<dist){dist=d;target=p;}}
  if(!target)continue;
  if(c.kind==='deer'&&dist<12){const dx=(c.x-target.x)/(dist||1),dz=(c.z-target.z)/(dist||1);c.x+=dx*.12;c.z+=dz*.12;}
  if(c.kind==='stalker'&&dist<17&&dist>1.7){const dx=(target.x-c.x)/(dist||1),dz=(target.z-c.z)/(dist||1);c.x+=dx*.075;c.z+=dz*.075;}
  if(c.kind==='stalker'&&dist<=1.7){c.cooldown=(c.cooldown||0)-.25;if(c.cooldown<=0){target.hp=Math.max(0,target.hp-7);safeSend(target.ws,{type:'damage',amount:7});c.cooldown=1.5;}}
 }
 broadcast();
},250);
setInterval(()=>{for(const p of world.players.values()){p.food=Math.max(0,p.food-.12);if(p.food<=0)p.hp=Math.max(0,p.hp-.08);}},1000);
server.listen(PORT,'0.0.0.0',()=>console.log(`KROMKA 3.0 listening on ${PORT}`));
