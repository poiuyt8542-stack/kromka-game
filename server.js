const http=require('http'),fs=require('fs'),path=require('path'),WebSocket=require('ws');
const PORT=Number(process.env.PORT||3000),ROOT=__dirname;
const mime={'.html':'text/html; charset=utf-8','.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.json':'application/json; charset=utf-8'};
const server=http.createServer((req,res)=>{const pathname=decodeURIComponent((req.url||'/').split('?')[0]);const file=pathname==='/'?'index.html':pathname.replace(/^\/+/,'');const full=path.resolve(ROOT,file);if(!full.startsWith(ROOT+path.sep)&&full!==path.join(ROOT,'index.html')){res.writeHead(403);return res.end('Forbidden');}if(!fs.existsSync(full)||!fs.statSync(full).isFile()){res.writeHead(404);return res.end('Not found');}res.writeHead(200,{'Content-Type':mime[path.extname(full)]||'application/octet-stream','Cache-Control':'no-store'});fs.createReadStream(full).pipe(res);});
const wss=new WebSocket.Server({server});const world={players:new Map(),nodes:[],shelters:[],seed:1042};
function rng(n){const x=Math.sin(n*127.1+world.seed*311.7)*43758.5453;return x-Math.floor(x);}
function reset(){world.nodes=[];world.shelters=[];for(let i=0;i<95;i++){const a=rng(i+1)*Math.PI*2,r=5+rng(i+100)*25,x=Math.cos(a)*r,y=Math.sin(a)*r;if(Math.hypot(x,y)>30)continue;world.nodes.push({id:'r'+i,x,y,type:['wood','stone','fiber','berries'][i%4],active:true});}}
reset();
function send(ws,o){if(ws.readyState===WebSocket.OPEN)ws.send(JSON.stringify(o));}
function state(){return{type:'state',players:[...world.players.values()].map(p=>({id:p.id,name:p.name,x:p.x,y:p.y,angle:p.angle})),nodes:world.nodes.map(n=>({id:n.id,active:n.active})),shelters:world.shelters};}
function broadcast(){const s=state();for(const p of world.players.values())send(p.ws,s);}
function error(ws,message){send(ws,{type:'error',message});}
wss.on('connection',ws=>{let player=null;ws.on('message',raw=>{let m;try{m=JSON.parse(raw);}catch{return error(ws,'Некорректный запрос');}
 if(m.type==='join'){if(player)return;if(world.players.size>=4)return error(ws,'Комната заполнена: максимум 4 игрока');player={id:'p'+Math.random().toString(36).slice(2,9),name:String(m.name||'Путник').slice(0,18),x:0,y:8,angle:0,ws};world.players.set(player.id,player);send(ws,{type:'welcome',id:player.id,seed:world.seed,nodes:world.nodes,players:[...world.players.values()].map(p=>({id:p.id,name:p.name,x:p.x,y:p.y,angle:p.angle})),shelters:world.shelters});broadcast();return;}
 if(!player)return error(ws,'Сначала подключитесь к комнате');
 if(m.type==='move'){const x=Number(m.x),y=Number(m.y),angle=Number(m.angle);if(![x,y,angle].every(Number.isFinite))return error(ws,'Некорректные координаты');if(Math.hypot(x-player.x,y-player.y)>2.5)return error(ws,'Слишком быстрое перемещение');if(Math.hypot(x,y)>32)return error(ws,'Вы за пределами острова');player.x=x;player.y=y;player.angle=angle;broadcast();}
 else if(m.type==='gather'){const n=world.nodes.find(n=>n.id===m.nodeId);if(!n||!n.active)return error(ws,'Ресурс уже собран');if(Math.hypot(n.x-player.x,n.y-player.y)>3.2)return error(ws,'Слишком далеко для сбора');n.active=false;send(ws,{type:'gathered',resourceType:n.type,nodeId:n.id});broadcast();}
 else if(m.type==='place'){const x=Number(m.x),y=Number(m.z??m.y);if(!Number.isFinite(x)||!Number.isFinite(y)||Math.hypot(x-player.x,y-player.y)>5)return error(ws,'Недопустимое место строительства');if(Math.hypot(x,y)>30)return error(ws,'За пределами острова');if(world.shelters.some(s=>Math.hypot(s.x-x,s.y-y)<3))return error(ws,'Слишком близко к другой постройке');world.shelters.push({id:'s'+Date.now()+Math.random(),x,y,owner:player.id});broadcast();}
 });ws.on('close',()=>{if(player){world.players.delete(player.id);broadcast();}});});
server.listen(PORT,'0.0.0.0',()=>console.log(`КРОМКА 0.2 server: http://localhost:${PORT}`));
