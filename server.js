const http=require('http'),fs=require('fs'),path=require('path'),WebSocket=require('ws');
const PORT=Number(process.env.PORT||3000),ROOT=__dirname;
const mime={'.html':'text/html; charset=utf-8','.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.json':'application/json; charset=utf-8'};
const server=http.createServer((req,res)=>{
 const pathname=decodeURIComponent((req.url||'/').split('?')[0]),file=pathname==='/'?'index.html':pathname.replace(/^\/+/,'');
 const full=path.resolve(ROOT,file);
 if(!full.startsWith(ROOT+path.sep)&&full!==path.join(ROOT,'index.html')){res.writeHead(403);return res.end('Forbidden');}
 if(!fs.existsSync(full)||!fs.statSync(full).isFile()){res.writeHead(404);return res.end('Not found');}
 res.writeHead(200,{'Content-Type':mime[path.extname(full)]||'application/octet-stream','Cache-Control':'no-store'});fs.createReadStream(full).pipe(res);
});
const wss=new WebSocket.Server({server});
const world={players:new Map(),nodes:[],trees:[],shelters:[],pieces:[],animals:[],seed:1042};
const buildCosts={foundation:{wood:4,stone:2},floor:{wood:2},wall:{wood:3},door:{wood:4,fiber:2},window:{wood:3,stone:1},roof:{wood:4,fiber:1},stairs:{wood:3},fence:{wood:2},campfire:{wood:3,stone:2},chair:{wood:3},armchair:{wood:5,fiber:2},sofa:{wood:7,fiber:3},bed:{wood:6,fiber:3}};
function rng(n){const x=Math.sin(n*127.1+world.seed*311.7)*43758.5453;return x-Math.floor(x);}
function reset(){
 world.nodes=[];world.trees=[];world.shelters=[];world.pieces=[];
 for(let i=0;i<180;i++){const a=i*2.399963229728653+.37,r=13+((i*37)%6100)/100,x=Math.cos(a)*r,y=Math.sin(a)*r;if(Math.hypot(x,y)>84||Math.hypot(x,y)<9)continue;world.trees.push({id:'tree-'+i,x,y,hp:3,active:true});}
 for(let i=0;i<125;i++){const a=rng(i+1)*Math.PI*2,r=6+rng(i+100)*76,x=Math.cos(a)*r,y=Math.sin(a)*r;if(Math.hypot(x,y)>84)continue;world.nodes.push({id:'r'+i,x,y,type:['wood','stone','fiber','berries'][i%4],active:true});}
 world.animals=[];
 for(let i=0;i<2;i++){const a=rng(500+i)*Math.PI*2,r=17+rng(600+i)*10;world.animals.push({id:'a'+i,kind:'stalker',x:Math.cos(a)*r,y:Math.sin(a)*r,hp:65,maxHp:65,dead:false,attackCooldown:0});}
 for(let i=0;i<4;i++){const a=rng(700+i)*Math.PI*2,r=9+rng(800+i)*17;world.animals.push({id:'a'+(i+5),kind:'deer',x:Math.cos(a)*r,y:Math.sin(a)*r,hp:30,maxHp:30,dead:false,attackCooldown:0});}
}
reset();
function send(ws,o){if(ws.readyState===WebSocket.OPEN)ws.send(JSON.stringify(o));}
function inv(p){return {...p.inventory};}
function gearData(p){return {armor:!!p.gear.armor,pack:!!p.gear.pack,helmet:!!p.gear.helmet,axe:!!p.hasAxe,equipped:{...p.gear.equipped}};}
function state(){return{type:'state',trees:world.trees.map(t=>({id:t.id,active:t.active})),players:[...world.players.values()].map(p=>({id:p.id,name:p.name,x:p.x,y:p.y,angle:p.angle,resting:!!p.resting,jumpHeight:p.jumpHeight||0,moving:!!p.moving,running:!!p.running,gear:gearData(p)})),nodes:world.nodes.map(n=>({id:n.id,active:n.active})),shelters:world.shelters,pieces:world.pieces,animals:world.animals};}
function broadcast(){const s=state();for(const p of world.players.values())send(p.ws,s);}
function err(ws,message){send(ws,{type:'error',message});}
function inventory(p){send(p.ws,{type:'inventory',inventory:inv(p),gear:gearData(p)});}
function near(p,x,y,r){return Number.isFinite(x)&&Number.isFinite(y)&&Math.hypot(x-p.x,y-p.y)<=r;}
wss.on('connection',ws=>{
 let p=null;
 ws.on('message',raw=>{
  let m;try{m=JSON.parse(raw);}catch{return err(ws,'Некорректный запрос');}
  if(m.type==='join'){
   if(p)return;if(world.players.size>=4)return err(ws,'Комната заполнена: максимум 4 игрока');
   p={id:'p'+Math.random().toString(36).slice(2,9),name:String(m.name||'Путник').slice(0,18),x:0,y:8,angle:0,jumpHeight:0,moving:false,running:false,ws,inventory:{wood:0,stone:0,fiber:0,berries:0,meat:0,hide:0},gear:{armor:false,pack:false,helmet:false,equipped:{armor:false,pack:false,helmet:false}},hasAxe:false};
   world.players.set(p.id,p);
   send(ws,{type:'welcome',id:p.id,seed:world.seed,nodes:world.nodes,players:[...world.players.values()].map(q=>({id:q.id,name:q.name,x:q.x,y:q.y,angle:q.angle,resting:!!q.resting,jumpHeight:q.jumpHeight||0,moving:!!q.moving,running:!!q.running,gear:gearData(q)})),gear:gearData(p),shelters:world.shelters,pieces:world.pieces,animals:world.animals,trees:world.trees.map(t=>({id:t.id,active:t.active})),inventory:inv(p)});
   broadcast();return;
  }
  if(!p)return err(ws,'Сначала подключитесь к комнате');
  if(m.type==='move'){
   const x=Number(m.x),y=Number(m.y),angle=Number(m.angle);
   if(![x,y,angle].every(Number.isFinite))return err(ws,'Некорректные координаты');
   if(Math.hypot(x-p.x,y-p.y)>2.5)return err(ws,'Слишком быстрое перемещение');
   if(Math.hypot(x,y)>88)return err(ws,'Вы за пределами острова');
   p.x=x;p.y=y;p.angle=angle;p.resting=!!m.resting;p.jumpHeight=Math.max(0,Math.min(3,Number(m.jumpHeight)||0));p.moving=!!m.moving;p.running=!!m.running;broadcast();
  }else if(m.type==='gather'){
   const n=world.nodes.find(q=>q.id===m.nodeId);
   if(!n||!n.active)return err(ws,'Ресурс уже собран другим игроком');
   if(!near(p,n.x,n.y,3.2))return err(ws,'Подойди ближе к ресурсу');
   n.active=false;n.respawnAt=Date.now()+90000;p.inventory[n.type]+=n.type==='berries'?2:1;
   send(ws,{type:'gathered',resourceType:n.type,nodeId:n.id});inventory(p);broadcast();
  }else if(m.type==='chopTree'){
   const t=world.trees.find(q=>q.id===String(m.treeId||''));
   if(!t||!t.active)return err(ws,'Это дерево уже срублено');
   if(!near(p,t.x,t.y,4.2))return err(ws,'Подойди ближе к дереву');
   if(!p.hasAxe)return err(ws,'Нужен топор');
   t.hp--;if(t.hp<=0){t.active=false;p.inventory.wood+=8;send(ws,{type:'treeChopped',treeId:t.id});inventory(p);}else send(ws,{type:'treeHit',treeId:t.id,hp:t.hp});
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
   const kind=String(m.kind||''),cost=buildCosts[kind],x=Number(m.x),y=Number(m.z??m.y),rotation=Number(m.rotation)||0;
   if(!cost)return err(ws,'Неизвестный элемент строительства');
   if(![x,y,rotation].every(Number.isFinite)||!near(p,x,y,14)||Math.hypot(x,y)>84)return err(ws,'Недопустимое место строительства');
   const grid=['chair','armchair','sofa','bed','campfire'].includes(kind)?1:2;
   if(Math.abs(x/ grid-Math.round(x/grid))>.001||Math.abs(y/grid-Math.round(y/grid))>.001)return err(ws,'Постройка должна стоять по сетке');
   const isFurniture=['chair','armchair','sofa','bed','campfire'].includes(kind);
   if(world.pieces.some(q=>{const d=Math.hypot(q.x-x,q.y-y);const otherFurniture=['chair','armchair','sofa','bed','campfire'].includes(q.kind);return (isFurniture&&otherFurniture&&d<.85)||(q.kind===kind&&d<.25);}))return err(ws,'Это место уже занято');
   for(const [k,v] of Object.entries(cost))if((p.inventory[k]||0)<v)return err(ws,'Не хватает материалов');
   for(const [k,v] of Object.entries(cost))p.inventory[k]-=v;
   const piece={id:'b'+Date.now()+Math.random().toString(36).slice(2,7),kind,x,y,rotation,owner:p.id};
   world.pieces.push(piece);inventory(p);broadcast();
  }else if(m.type==='craftGear'){
   const recipes={armor:{hide:5,fiber:3},pack:{hide:4,fiber:3,wood:2},helmet:{hide:3,fiber:2},axe:{wood:4,stone:2}};
   const key=String(m.key||''),cost=recipes[key];
   if(!cost)return err(ws,'Неизвестный предмет экипировки');
   if(key==='axe'?p.hasAxe:p.gear[key])return err(ws,'Этот предмет уже создан');
   for(const [k,v] of Object.entries(cost))if((p.inventory[k]||0)<v)return err(ws,'Недостаточно ресурсов для создания');
   for(const [k,v] of Object.entries(cost))p.inventory[k]-=v;
   if(key==='axe')p.hasAxe=true;else p.gear[key]=true;inventory(p);broadcast();
  }else if(m.type==='equipGear'){
   const key=String(m.key||'');
   if(!['armor','pack','helmet'].includes(key))return err(ws,'Неизвестный слот экипировки');
   if(!p.gear[key])return err(ws,'Сначала создай этот предмет');
   p.gear.equipped[key]=m.equipped===true;
   inventory(p);broadcast();
  }else if(m.type==='attackAnimal'){
   const a=world.animals.find(q=>q.id===m.animalId);
   if(!a||a.dead)return err(ws,'Животное уже недоступно');
   if(!near(p,a.x,a.y,4.5))return err(ws,'Подойди ближе, чтобы атаковать');
   const damage=Math.max(1,Math.min(50,Number(m.damage)||10));a.hp=Math.max(0,a.hp-damage);
   if(a.hp===0){a.dead=true;p.inventory.meat+=a.kind==='deer'?3:1;p.inventory.hide+=a.kind==='deer'?1:2;p.inventory.fiber+=1;inventory(p);}
   broadcast();
  }
 });
 ws.on('close',()=>{if(p){world.players.delete(p.id);broadcast();}});
});
setInterval(()=>{
 const now=Date.now();for(const n of world.nodes){if(!n.active&&n.respawnAt&&now>=n.respawnAt){n.active=true;n.respawnAt=0;}}
 for(const a of world.animals){if(a.dead)continue;const targets=[...world.players.values()];if(!targets.length)continue;
  let nearest=null,d=Infinity;for(const p of targets){const dd=Math.hypot(p.x-a.x,p.y-a.y);if(dd<d){d=dd;nearest=p;}}
  if(a.kind==='stalker'&&nearest&&d<13&&d>1.5){const step=.045;a.x+=(nearest.x-a.x)/d*step;a.y+=(nearest.y-a.y)/d*step;}
  if(a.kind==='deer'&&nearest&&d<5&&d>.1){const step=.08;a.x-=(nearest.x-a.x)/d*step;a.y-=(nearest.y-a.y)/d*step;}
  if(a.kind==='stalker'&&nearest&&d<=1.8){a.attackCooldown-=.25;if(a.attackCooldown<=0){const reduction=(nearest.gear.equipped.armor?0.35:0)+(nearest.gear.equipped.helmet?0.10:0);const dealt=Math.max(1,Math.round(8*(1-Math.min(0.6,reduction))));send(nearest.ws,{type:'damage',amount:dealt,rawAmount:8,attackerId:a.id,attackerName:'Лесной ищейка',distance:Number(d.toFixed(2))});a.attackCooldown=1.35;}}
 }
 broadcast();
},250);
server.listen(PORT,'0.0.0.0',()=>console.log(`KROMKA 2.1 HOMESTEAD FOREST listening on 0.0.0.0:${PORT}`));
