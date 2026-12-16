//! Página do ARA 246: preto âmbar editorial — edição herói em serifada,
//! cadência em régua de datas e seções como sumário de revista.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 246 · Newsletters Pessoais</title><style>
*{box-sizing:border-box}body{margin:0;color:#fef3c7;background:
radial-gradient(900px 480px at 80% -10%,#451a03,transparent 60%),
radial-gradient(700px 420px at 0 0,#292524,transparent 55%),#0c0a09;
min-height:100vh;font-family:system-ui,sans-serif;padding:28px}
.wrap{max-width:1160px;margin:auto}
.masthead{border-bottom:3px double #f59e0b88;padding-bottom:14px;
display:flex;justify-content:space-between;align-items:flex-end;flex-wrap:wrap;gap:12px}
h1{font-family:Georgia,serif;font-size:42px;margin:0;letter-spacing:.5px}
h1 em{color:#f59e0b}.sub{color:#fbbf24;margin-top:4px}
.pill{border:1px solid #f59e0b66;border-radius:999px;padding:6px 14px;
color:#fde68a;background:#f59e0b14;font-size:14px}
.grade{display:grid;grid-template-columns:1.6fr 1fr;gap:18px;margin-top:20px}
@media(max-width:860px){.grade{grid-template-columns:1fr}}
.cartao{background:rgba(254,243,199,.05);border:1px solid #f59e0b33;
border-radius:24px;padding:22px;backdrop-filter:blur(8px)}
.heroi .rotulo{color:#f59e0b;letter-spacing:3px;font-size:13px;font-weight:700}
.heroi h2{font-family:Georgia,serif;font-size:40px;line-height:1.15;margin:10px 0}
.grande{font-size:72px;font-weight:800;color:#f59e0b;line-height:1}
.numeros{display:flex;gap:26px;flex-wrap:wrap;margin-top:14px}
.numeros div b{font-size:30px;display:block}.numeros span{color:#d6d3d1;font-size:14px}
.edicao{display:grid;grid-template-columns:52px 1fr auto;gap:12px;align-items:center;
padding:13px 0;border-bottom:1px solid #ffffff14}
.edicao .n{font-family:Georgia,serif;font-size:24px;color:#f59e0b}
.edicao small{color:#d6d3d1;display:block;margin-top:2px}
.barra{height:9px;border-radius:99px;background:#292524;overflow:hidden;margin-top:7px}
.barra i{display:block;height:100%;background:linear-gradient(90deg,#b45309,#fbbf24)}
.taxa{font-size:24px;font-weight:800;text-align:right}.taxa small{font-size:12px}
.secao{display:flex;justify-content:space-between;padding:11px 0;
border-bottom:1px dashed #f59e0b33}.secao b{font-family:Georgia,serif;font-size:18px}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid #f59e0b44;
background:#00000066;color:#fef3c7;padding:12px;font-family:monospace}
.acao{margin-top:10px;background:#f59e0b;color:#1c1005;border:0;border-radius:999px;
padding:10px 22px;font:inherit;font-weight:800;cursor:pointer}
li{margin:7px 0;color:#fde68a}pre{white-space:pre-wrap;color:#fcd34d;font-size:13px}
.alerta{color:#fca5a5;font-weight:700}
</style></head><body><div class="wrap">
<header class="masthead"><div><h1>ARA 246 · Newsletters <em>Pessoais</em></h1>
<div class="sub">Cartas regulares para uma audiência fiel — cadência, abertura e as seções que sustentam a edição.</div></div>
<span class="pill">local · 127.0.0.1:2460</span></header>
<div class="grade"><main>
<section class="cartao heroi"><div class="rotulo">EDIÇÃO HERÓI</div>
<h2 id="heroi">…</h2><div id="heroi-meta" class="sub"></div>
<div class="numeros">
<div><b id="assinantes">–</b><span>assinantes</span></div>
<div><b id="abertura">–</b><span>abertura média</span></div>
<div><b id="clique">–</b><span>clique médio</span></div>
<div><b id="crescimento">–</b><span>crescimento da lista</span></div>
</div></section>
<section class="cartao" style="margin-top:18px"><h3 style="font-family:Georgia,serif">Edições recentes</h3>
<div id="edicoes"></div></section>
<section class="cartao" style="margin-top:18px"><h3 style="font-family:Georgia,serif">Analisar sua carta</h3>
<p>Cole um JSON com <code>edicoes</code>. Nada sai desta máquina; nenhum e-mail é enviado.</p>
<textarea id="entrada"></textarea>
<button class="acao" id="enviar">Analisar</button><pre id="saida"></pre></section>
</main><aside>
<section class="cartao"><div class="rotulo" style="color:#f59e0b;letter-spacing:3px;font-size:13px;font-weight:700">SAÚDE DA CARTA</div>
<div class="grande" id="saude">–</div><p id="cadencia"></p><p id="proxima"></p></section>
<section class="cartao" style="margin-top:18px"><h3 style="font-family:Georgia,serif">Sumário fixo</h3>
<div id="secoes"></div></section>
<section class="cartao" style="margin-top:18px"><h3 style="font-family:Georgia,serif">Notas do editor</h3>
<ul id="recs"></ul></section>
</aside></div></div>
<script>
const $=id=>document.getElementById(id);
async function carregar(){
 const r=await (await fetch('/api/demo')).json();
 $('heroi').textContent=r.edicao_heroi;
 const heroi=r.edicoes.reduce((a,b)=>b.taxa_abertura>a.taxa_abertura?b:a);
 $('heroi-meta').textContent=`${heroi.data} · ${heroi.taxa_abertura}% de abertura · ${heroi.minutos_leitura} min de leitura`;
 $('assinantes').textContent=r.assinantes_atuais;
 $('abertura').textContent=r.abertura_media+'%';
 $('clique').textContent=r.clique_medio+'%';
 $('crescimento').textContent='+'+r.crescimento_total_pct+'%';
 $('saude').textContent=r.saude;
 $('cadencia').textContent=`Cadência meta: ${r.cadencia_dias} dias · intervalo médio ${r.intervalo_medio} · desvio máximo ${r.desvio_cadencia}d`;
 $('proxima').innerHTML=r.dias_atraso>0
   ?`<span class="alerta">Próxima edição prevista ${r.proxima_prevista} — ${r.dias_atraso} dia(s) de atraso.</span>`
   :`Próxima edição prevista: ${r.proxima_prevista}`;
 $('edicoes').innerHTML=r.edicoes.slice().reverse().map(e=>`
  <div class="edicao"><div class="n">#${e.numero}</div>
  <div><b>${e.titulo}</b><small>${e.data} · ${e.assinantes} assinantes (${e.crescimento>=0?'+':''}${e.crescimento}) · ${e.minutos_leitura} min · ${e.cancelamentos} cancelamento(s)</small>
  <div class="barra"><i style="width:${e.taxa_abertura}%"></i></div></div>
  <div class="taxa">${e.taxa_abertura}%<small>abertura</small></div></div>`).join('');
 $('secoes').innerHTML=r.secoes.map(s=>`<div class="secao"><b>${s.nome}</b>
  <span>${s.edicoes} edições · ~${s.palavras_medias} palavras</span></div>`).join('');
 $('recs').innerHTML=r.recomendacoes.map(x=>`<li>${x}</li>`).join('')||'<li>Cadência e abertura em dia.</li>';
}
carregar();
$('enviar').onclick=async()=>{
 const r=await fetch('/api/analisar',{method:'POST',
  headers:{'Content-Type':'application/json'},body:$('entrada').value});
 $('saida').textContent=JSON.stringify(await r.json(),null,1);};
</script></body></html>"##;
