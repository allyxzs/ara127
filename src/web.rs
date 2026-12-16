//! Página do ARA 127: palco escuro vinho, vidro, neon vermelho/rosa.
//! Herói: o cronômetro de treino. Interação: montar o roteiro por
//! blocos (tipo, título, texto), analisar e treinar com o
//! temporizador destacando o bloco da vez pelos marcos estimados.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 127 · Oratória Essencial</title>
<style>
*{box-sizing:border-box}body{margin:0;min-height:100vh;color:#ffe4e6;
font-family:ui-sans-system,system-ui,'Segoe UI',sans-serif;
background:radial-gradient(900px 540px at 88% -12%,#4c0519 0,transparent 58%),
radial-gradient(740px 520px at -12% 112%,#500724 0,transparent 55%),
linear-gradient(165deg,#1a050d,#12030a 75%)}
.topo{max-width:1220px;margin:0 auto;padding:26px 20px 6px;display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
h1{margin:0;font-size:34px}h1 .n{color:#fb7185;text-shadow:0 0 20px #f43f5e99}
.sub{color:#fda4af;margin:4px 0 0}
.pilulas{display:flex;gap:8px;flex-wrap:wrap}
.pilulas a{color:#ffe4e6;text-decoration:none;font-size:13.5px;padding:9px 18px;
border-radius:999px;border:1px solid #fb718555;background:#ffffff10;backdrop-filter:blur(8px)}
main{max-width:1220px;margin:0 auto;padding:16px 20px 44px;display:grid;grid-template-columns:.92fr 1.35fr;gap:18px}
@media(max-width:900px){main{grid-template-columns:1fr}}
.vidro{background:linear-gradient(150deg,#ffffff12,#ffffff05);border:1px solid #fb718533;
border-radius:22px;padding:22px;backdrop-filter:blur(10px);box-shadow:0 18px 40px #00000077}
.vidro h2{margin:0 0 12px;font-size:14px;letter-spacing:2px;text-transform:uppercase;color:#fda4af;font-weight:600}
.cronometro{width:270px;height:270px;margin:6px auto;border-radius:50%;display:flex;
flex-direction:column;align-items:center;justify-content:center;position:relative;
background:conic-gradient(#f43f5e var(--grau,0deg),#ffffff14 0)}
.cronometro::before{content:"";position:absolute;inset:14px;border-radius:50%;background:#1a050df2}
.cronometro b{position:relative;font-size:74px;line-height:1;font-family:ui-monospace,monospace;
color:#fff1f2;text-shadow:0 0 26px #f43f5e88}
.cronometro span{position:relative;color:#fda4af;font-size:14px;margin-top:8px;text-align:center;padding:0 30px}
.botoes{display:flex;gap:10px;justify-content:center;flex-wrap:wrap;margin-top:16px}
button{font:inherit;font-size:14.5px;cursor:pointer;border-radius:999px;padding:11px 24px;
border:1px solid #fb718566;background:#2a0714;color:#ffe4e6}
button:hover{box-shadow:0 0 16px #f43f5e66;border-color:#fb7185}
button.primario{background:linear-gradient(120deg,#fb7185,#e11d48);color:#fff1f2;font-weight:700;border:none}
.numeros{display:grid;grid-template-columns:1fr 1fr 1fr;gap:12px;margin-top:18px}
.numero{background:#00000055;border:1px solid #fb71852a;border-radius:16px;padding:13px;text-align:center}
.numero b{display:block;font-size:38px;line-height:1;color:#fb7185;font-family:ui-monospace,monospace;text-shadow:0 0 18px #f43f5e66}
.numero span{font-size:11px;letter-spacing:1.4px;text-transform:uppercase;color:#fda4af}
.bloco{border:1px solid #fb718533;border-radius:18px;padding:16px;margin-bottom:14px;background:#00000044;transition:box-shadow .2s,border-color .2s}
.bloco.ativo{border-color:#fb7185;box-shadow:0 0 24px #f43f5e55}
.bloco .cabeca{display:flex;gap:10px;flex-wrap:wrap;align-items:center;margin-bottom:10px}
.selo{font-family:ui-monospace,monospace;font-size:12px;letter-spacing:1.2px;padding:5px 13px;
border-radius:999px;background:linear-gradient(120deg,#fb7185,#e11d48);color:#fff1f2;font-weight:700}
.marco{font-family:ui-monospace,monospace;color:#fda4af;font-size:13px}
select,input,textarea{background:#00000066;border:1px solid #fb718544;border-radius:12px;color:#fff1f2;
padding:9px 12px;font:inherit;font-size:14.5px}
input{flex:1;min-width:160px}
textarea{width:100%;min-height:92px;resize:vertical;line-height:1.65;font-family:Georgia,serif;font-size:16.5px}
.remover{padding:6px 14px;font-size:13px}
ul{margin:8px 0;padding-left:20px;line-height:1.65}
.nota{color:#fda4af;font-size:14px;line-height:1.55}
.coluna{display:flex;flex-direction:column;gap:18px}
.controles{display:flex;gap:12px;flex-wrap:wrap;align-items:center}
.controles label{color:#fda4af;font-size:14px}
.controles input{width:90px;flex:none}
</style></head><body>
<header class="topo">
<div><h1><span class="n">127</span> · Oratória Essencial</h1>
<p class="sub">Abertura que prende, exemplo que prova, fechamento que fica. — 127.0.0.1:1270</p></div>
<nav class="pilulas"><a href="#treino">Treino</a><a href="#roteiro">Roteiro</a><a href="#sugestoes">Sugestões</a></nav>
</header>
<main>
<div class="coluna">
<section class="vidro" id="treino">
<h2>Cronômetro de treino</h2>
<div class="cronometro" id="anel"><b id="relogio">0:00</b><span id="bloco-atual">aperte treinar e fale em voz alta</span></div>
<div class="botoes">
<button id="btn-treinar" class="primario">▶ Treinar</button>
<button id="btn-pausar">Pausar</button>
<button id="btn-zerar">Zerar</button>
</div>
<div class="numeros">
<div class="numero"><b id="indice">–</b><span>índice de preparo</span></div>
<div class="numero"><b id="tempo-total">–</b><span>tempo estimado</span></div>
<div class="numero"><b id="muletas">–</b><span>muletas no texto</span></div>
</div>
<p class="nota" id="resumo"></p>
</section>
<section class="vidro" id="sugestoes"><h2>Sugestões e plano de treino</h2>
<ul id="lista-sugestoes"></ul><ul id="lista-plano"></ul></section>
</div>
<section class="vidro" id="roteiro">
<h2>Roteiro por blocos</h2>
<div class="controles">
<label>Alvo (min) <input id="alvo" type="number" min="0.5" max="180" step="0.5" value="4"></label>
<label>Ritmo (palavras/min) <input id="ritmo" type="number" min="60" max="220" step="5" value="130"></label>
<button id="btn-analisar" class="primario">Analisar roteiro</button>
<button id="btn-adicionar">+ bloco</button>
</div>
<p class="nota" id="titulo-roteiro"></p>
<div id="blocos"></div>
<p class="nota">Estimativa local pelo ritmo de fala — o cronômetro do ensaio é a prova real.
Nada do roteiro sai desta máquina.</p>
</section>
</main>
<script>
const TIPOS=['abertura','contexto','ponto','exemplo','contraponto','fechamento'];
let analise=null, inicio=null, acumulado=0, rodando=false, quadro=null;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const fmt=seg=>{seg=Math.max(0,Math.round(seg));return Math.floor(seg/60)+':'+String(seg%60).padStart(2,'0')};
function desenharBlocos(){
 document.getElementById('blocos').innerHTML=analise.blocos.map(b=>
  '<div class="bloco" id="bloco-'+b.indice+'"><div class="cabeca">'+
  '<span class="selo">'+esc(b.tipo.toUpperCase())+'</span>'+
  '<span class="marco">'+fmt(b.inicio_seg)+' → '+fmt(b.fim_seg)+' · '+b.palavras+' palavras</span>'+
  '<button class="remover" data-remover="'+b.indice+'">remover</button></div>'+
  '<div class="cabeca"><select data-tipo="'+b.indice+'">'+TIPOS.map(t=>
   '<option value="'+t+'"'+(t===b.tipo?' selected':'')+'>'+t+'</option>').join('')+'</select>'+
  '<input data-titulo="'+b.indice+'" value="'+esc(b.titulo)+'"></div>'+
  '<textarea data-texto="'+b.indice+'">'+esc(b.texto)+'</textarea></div>').join('');
 document.querySelectorAll('[data-remover]').forEach(btn=>btn.onclick=()=>{
  const i=Number(btn.dataset.remover);
  analise.blocos=analise.blocos.filter(b=>b.indice!==i);
  analise.blocos.forEach((b,j)=>b.indice=j+1);desenharBlocos();});
}
function mostrar(a){
 analise=a;
 document.getElementById('titulo-roteiro').textContent=a.titulo;
 document.getElementById('alvo').value=a.alvo_min;
 document.getElementById('ritmo').value=a.ritmo_ppm;
 document.getElementById('indice').textContent=a.indice_preparo;
 document.getElementById('tempo-total').textContent=fmt(a.total_seg);
 document.getElementById('muletas').textContent=a.muletas_total;
 document.getElementById('resumo').textContent=a.total_palavras+' palavras · alvo '+
  fmt(a.alvo_min*60)+' · diferença '+fmt(Math.abs(a.diferenca_seg))+
  (a.diferenca_seg>0?' acima':a.diferenca_seg<0?' abaixo':'')+
  (a.dentro_do_alvo?' — dentro do alvo.':' — fora do alvo.')+
  ' Frases longas: '+a.frases_longas+' · perguntas: '+a.perguntas+'.';
 document.getElementById('lista-sugestoes').innerHTML=a.sugestoes.map(s=>'<li>'+esc(s)+'</li>').join('');
 document.getElementById('lista-plano').innerHTML=a.plano_treino.map(s=>'<li>'+esc(s)+'</li>').join('');
 desenharBlocos();atualizarRelogio();
}
function coletar(){
 return {titulo:analise?analise.titulo:'Minha fala',
  alvo_min:Number(document.getElementById('alvo').value),
  ritmo_ppm:Number(document.getElementById('ritmo').value),
  blocos:analise.blocos.map(b=>({tipo:document.querySelector('[data-tipo="'+b.indice+'"]').value,
   titulo:document.querySelector('[data-titulo="'+b.indice+'"]').value,
   texto:document.querySelector('[data-texto="'+b.indice+'"]').value}))};
}
document.getElementById('btn-analisar').onclick=async()=>{
 const r=await fetch('/api/analisar',{method:'POST',headers:{'content-type':'application/json'},
  body:JSON.stringify(coletar())});
 const d=await r.json();
 if(d.ok){mostrar(d.analise);zerar();}
 else document.getElementById('resumo').textContent='⚠ '+d.erro;
};
document.getElementById('btn-adicionar').onclick=()=>{
 analise.blocos.push({indice:analise.blocos.length+1,tipo:'ponto',titulo:'Novo bloco',
  texto:'Escreva aqui o que você vai falar neste bloco, com frases curtas.',
  palavras:0,segundos:0,inicio_seg:0,fim_seg:0});
 desenharBlocos();};
function decorrido(){return acumulado+(rodando?(Date.now()-inicio)/1000:0)}
function atualizarRelogio(){
 const t=decorrido();
 document.getElementById('relogio').textContent=fmt(t);
 const total=analise?analise.total_seg:1;
 document.getElementById('anel').style.setProperty('--grau',
  Math.min(360,t/total*360)+'deg');
 if(analise){
  const atual=analise.blocos.find(b=>t>=b.inicio_seg&&t<b.fim_seg);
  document.querySelectorAll('.bloco').forEach(el=>el.classList.remove('ativo'));
  if(atual){const el=document.getElementById('bloco-'+atual.indice);
   if(el)el.classList.add('ativo');
   document.getElementById('bloco-atual').textContent=
    'bloco '+atual.indice+' · '+atual.tipo+' — '+atual.titulo;}
  else if(t>=total&&total>0)document.getElementById('bloco-atual').textContent=
   'tempo estimado cumprido — como foi?';
 }
 if(rodando)quadro=requestAnimationFrame(atualizarRelogio);
}
function zerar(){rodando=false;acumulado=0;inicio=null;
 document.getElementById('btn-treinar').textContent='▶ Treinar';atualizarRelogio();}
document.getElementById('btn-treinar').onclick=e=>{
 if(rodando)return;rodando=true;inicio=Date.now();
 e.target.textContent='● treinando…';atualizarRelogio();};
document.getElementById('btn-pausar').onclick=()=>{
 if(!rodando)return;acumulado=decorrido();rodando=false;
 document.getElementById('btn-treinar').textContent='▶ Continuar';atualizarRelogio();};
document.getElementById('btn-zerar').onclick=zerar;
fetch('/api/demo').then(r=>r.json()).then(d=>mostrar(d.analise));
</script></body></html>
"##;
