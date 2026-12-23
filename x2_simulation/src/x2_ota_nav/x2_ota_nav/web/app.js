'use strict';
const el=id=>document.getElementById(id);
const canvas=el('canvas'),ctx=canvas.getContext('2d');
let catalog={maps:[],tasks:[],observed:[]},live={},map=null,draft={},dirty=false,image=null;
let zoom=1,pan=[0,0],gesture=null,imageKey='',loaded=false;
function note(s){el('notice').textContent=s;}
async function api(url,data){
  const response=await fetch(url,data===undefined?{}:{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data)});
  const json=await response.json();if(!response.ok)throw Error(json.error||response.status);return json;
}
function btn(text,fn,cls=''){const b=document.createElement('button');b.textContent=text;b.className=cls;b.onclick=fn;return b;}
function cleanDraft(task){draft=task?structuredClone(task):{id:null,map_id:map?.id,name:'',points:[]};dirty=false;el('name').value=draft.name;render();}
function canLeave(){return !dirty||confirm('放弃尚未保存的修改？');}
function chooseMap(id){
  map=catalog.maps.find(m=>m.id===id)||null;el('maps').value=map?.id||'';
  zoom=1;pan=[0,0];imageKey='';updateImage();cleanDraft(null);note('');
}
function updateImage(){
  const key=map?.info?map.id+'/'+map.generation:'';
  if(imageKey===key&&key)return;imageKey=key;image=null;
  if(key){const im=new Image();im.onload=()=>{if(imageKey===key){image=im;draw();}};im.onerror=()=>{if(imageKey===key){imageKey='';note('栅格加载失败');}};im.src='/map/'+map.id+'?v='+map.generation;}
  draw();
}
async function reload(){
  catalog=await api('/api/library');
  el('maps').replaceChildren(...catalog.maps.map(m=>new Option(m.name+' · '+catalog.tasks.filter(t=>t.map_id===m.id).length+' 个本地任务',m.id)));
  if(!map||!catalog.maps.some(m=>m.id===map.id)){chooseMap(catalog.maps.find(m=>m.id===live.map)?.id||catalog.maps[0]?.id);}
  else{map=catalog.maps.find(m=>m.id===map.id);el('maps').value=map.id;updateImage();render(false);}
}
function render(points=true){
  el('mapTitle').textContent=map?.name||'地图预览';el('mapId').textContent=map?'ID '+map.id:'等待地图';
  const source=map?.info?.source;
  const label={png:'导入的机载图片', stored:'官方保存地图栅格', topic:'导航栅格 /map'};
  el('source').textContent=map?.info?(label[source]||'旧版缓存 · 来源未标记')+(live.map===map.id?'':' · 离线缓存'):'';
  const tasks=catalog.tasks.filter(t=>t.map_id===map?.id);
  el('count').textContent=tasks.length;
  el('list').replaceChildren(...tasks.map(t=>btn(t.name+' · '+t.points.length+' 点'+(t.result?' · '+t.result:''),()=>{if(canLeave())cleanDraft(t);},'item '+(t.id===draft.id?'active':''))));
  const obs=catalog.observed.filter(t=>t.map_id===map?.id);
  el('official').textContent=obs.map(t=>'已观测 · '+t.name+' ('+t.id+')').join('\n')||'暂无运行记录';
  if(live.idle_record?.map===map?.id && live.idle_record && !obs.some(t=>t.id===live.idle_record.id))el('official').textContent+='\n空闲状态记录（待核实） · '+live.idle_record.name;
  if(points){
    el('npoints').textContent=draft.points.length;
    el('points').replaceChildren(...draft.points.map((p,i)=>{
      const div=document.createElement('div');div.className='point';
      const row=document.createElement('div');row.className='section';
      const title=document.createElement('strong');title.textContent='P'+(i+1);row.append(title);
      for(const [txt,n] of [['↑',i-1],['↓',i+1]]){const b=btn(txt,()=>{[draft.points[n],draft.points[i]]=[p,draft.points[n]];change();});b.disabled=n<0||n>=draft.points.length;row.append(b);}
      row.append(btn('移除',()=>{draft.points.splice(i,1);change();}));div.append(row);
      const input=document.createElement('input');input.type='number';input.step='any';input.value=p.yaw_deg;input.setAttribute('aria-label','P'+(i+1)+' 朝向');
      input.onchange=()=>{if(!input.value||!Number.isFinite(input.valueAsNumber)){input.value=p.yaw_deg;return;}p.yaw_deg=input.valueAsNumber;dirty=true;controls();draw();};
      div.append(p.x.toFixed(2)+', '+p.y.toFixed(2)+' m · ',input,'°');return div;
    }));
  }
  controls();draw();
}
function outOfBounds(){
  if(!map?.info||!live.pose||live.map!==map.id)return false;
  const {i,s,l,t}=layout(),[x,y]=toScreen(...live.pose);
  return x<l||x>=l+i.width*s||y<=t||y>t+i.height*s;
}
function controls(){
  el('save').disabled=!map?.info||!draft.points?.length||!draft.name?.trim()||!dirty;
  el('copy').disabled=!draft.id;el('newTask').disabled=!map?.info;
  el('start').disabled=!live.enabled||live.running||!draft.id||dirty||!live.pose||outOfBounds()||live.map!==map?.id;
  el('stop').disabled=!live.running;
  el('runHint').textContent=live.enabled?'执行需要实时定位在所选地图。':'浏览与编辑模式';
}
function change(){dirty=true;render();}
function layout(){
  const i=map?.info;if(!i)return null;
  const w=canvas.clientWidth,h=canvas.clientHeight,s=Math.min(w/i.width,h/i.height)*zoom;
  return {i,s,l:(w-i.width*s)/2+pan[0],t:(h-i.height*s)/2+pan[1]};
}
function toScreen(x,y){
  const {i,s,l,t}=layout(),dx=x-i.x,dy=y-i.y,c=Math.cos(i.yaw),v=Math.sin(i.yaw);
  return [l+(c*dx+v*dy)*s/i.resolution,t+(i.height-(-v*dx+c*dy)/i.resolution)*s];
}
function toMap(a,b){
  const {i,s,l,t}=layout(),u=(a-l)/s,v=i.height-(b-t)/s;
  if(u<0||v<0||u>=i.width||v>=i.height)return null;
  return {x:i.x+(u*Math.cos(i.yaw)-v*Math.sin(i.yaw))*i.resolution,
          y:i.y+(u*Math.sin(i.yaw)+v*Math.cos(i.yaw))*i.resolution,yaw_deg:0};
}
function line(pts,color,dash){
  ctx.beginPath();pts.forEach(([x,y],i)=>{const p=toScreen(x,y);if(i)ctx.lineTo(...p);else ctx.moveTo(...p);});
  ctx.strokeStyle=color;ctx.lineWidth=2.5;ctx.setLineDash(dash);ctx.stroke();ctx.setLineDash([]);
}
function arrow(x,y,angle,color){
  ctx.save();ctx.translate(x,y);ctx.rotate(-angle);ctx.beginPath();ctx.moveTo(17,0);ctx.lineTo(-7,-7);ctx.lineTo(-4,0);ctx.lineTo(-7,7);ctx.closePath();ctx.fillStyle=color;ctx.fill();ctx.restore();
}
function draw(){
  const w=canvas.clientWidth,h=canvas.clientHeight,dpr=devicePixelRatio||1;
  if(canvas.width!==Math.round(w*dpr)||canvas.height!==Math.round(h*dpr)){canvas.width=Math.round(w*dpr);canvas.height=Math.round(h*dpr);}
  ctx.setTransform(dpr,0,0,dpr,0,0);ctx.clearRect(0,0,w,h);
  el('empty').textContent=image?'':map?'等待读取此地图的栅格':'等待地图数据';
  if(!image||!map?.info)return;
  const {i,s,l,t}=layout();ctx.imageSmoothingEnabled=false;ctx.drawImage(image,l,t,i.width*s,i.height*s);
  const pts=draft.points||[];line(pts.map(p=>[p.x,p.y]),'#08796d',[5,5]);
  pts.forEach((p,j)=>{const [x,y]=toScreen(p.x,p.y);arrow(x,y,p.yaw_deg*Math.PI/180-i.yaw,'#096c61');ctx.fillStyle='#073e39';ctx.font='bold 14px sans-serif';ctx.fillText('P'+(j+1),x+7,y-10);});
  if(live.map===map.id&&live.pose){line(live.trail||[],'#346fad',[]);arrow(...toScreen(...live.pose),live.pose[2]*Math.PI/180-i.yaw,'#d35c23');}
}
function xy(e){const r=canvas.getBoundingClientRect();return [e.clientX-r.left,e.clientY-r.top];}
canvas.onpointerdown=e=>{if(!image||e.button!==0)return;gesture={xy:xy(e),pan:[...pan],move:e.shiftKey};canvas.setPointerCapture(e.pointerId);};
canvas.onpointermove=e=>{if(gesture?.move){const p=xy(e);pan=p.map((v,i)=>gesture.pan[i]+v-gesture.xy[i]);draw();}};
canvas.onpointercancel=()=>gesture=null;
canvas.onpointerup=e=>{if(!gesture)return;const g=gesture;gesture=null;if(g.move)return;const p=toMap(...g.xy),end=xy(e);if(!p)return;
 if(Math.hypot(end[0]-g.xy[0],end[1]-g.xy[1])>4)p.yaw_deg=Math.round((Math.atan2(g.xy[1]-end[1],end[0]-g.xy[0])+map.info.yaw)*180/Math.PI);
 draft.points.push(p);change();};
canvas.onwheel=e=>{if(!image)return;e.preventDefault();zoom=Math.min(8,Math.max(.5,zoom*(e.deltaY<0?1.15:1/1.15)));draw();};
el('fit').onclick=()=>{zoom=1;pan=[0,0];draw();};
el('maps').onchange=e=>{if(canLeave())chooseMap(e.target.value);else el('maps').value=map.id;};
el('newTask').onclick=()=>{if(canLeave()){cleanDraft(null);el('name').focus();}};
el('name').oninput=e=>{draft.name=e.target.value;dirty=true;controls();};
el('copy').onclick=()=>{draft.id=null;draft.name+=' 副本';el('name').value=draft.name;change();};
el('save').onclick=async()=>{try{const {id}=await api('/api/save',draft);await reload();cleanDraft(catalog.tasks.find(t=>t.id===id));note('任务已保存');}catch(e){note(e.message);}};
el('start').onclick=async()=>{if(!confirm('在真机上执行「'+draft.name+'」共 '+draft.points.length+' 个点位？'))return;try{await api('/api/start',{id:draft.id,version:draft.version});await poll();}catch(e){note(e.message);}};
el('stop').onclick=async()=>{try{await api('/api/stop',{});note('已请求停止，请核对机器人状态');}catch(e){note(e.message);}};
let ticks=0;
async function poll(){try{live=await api('/api/live');el('connection').textContent=live.map?'定位在线':'离线 / 等待定位';
 el('state').textContent=live.status+(live.pose?'\n位置 '+live.pose[0].toFixed(2)+', '+live.pose[1].toFixed(2)+' m · 朝向 '+live.pose[2].toFixed(1)+'°':'')+(outOfBounds()?'\n定位超出所选地图范围，请核对真机定位。':'');el('runState').textContent=live.message;if(!loaded||ticks++%4===0){await reload();loaded=true;}controls();draw();
 }catch(e){live={};controls();draw();el('connection').textContent='连接中断';note(e.message);}}
new ResizeObserver(draw).observe(canvas);
async function loop(){await poll();setTimeout(loop,1000);}loop();
