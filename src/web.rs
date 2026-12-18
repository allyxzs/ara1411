//! Trilingual (EN/PT/ES) dark-premium interface.
pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Rocket Launch Diary · ARA 1411</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:#070a14;color:#e8ecf8;min-height:100vh}
.wrap{max-width:1080px;margin:0 auto;padding:20px 16px 40px}
header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}
.logo{width:54px;height:54px;border-radius:16px;background:linear-gradient(135deg,#f97316,#1e293b);display:grid;place-items:center;font-weight:800;color:#0b0f1c;font-size:15px}
h1{margin:0;font-size:clamp(22px,4vw,34px)} .sub{color:#9aa7c7;margin:2px 0 0;max-width:620px}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;border:1px solid rgba(255,255,255,.12)}
.langs button{border:0;background:transparent;color:#cbd5f5;padding:7px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f97316;color:#0b0f1c}
.hero{margin:20px 0;border-radius:24px;padding:22px;background:linear-gradient(160deg,rgba(255,255,255,.09),rgba(255,255,255,.02));border:1px solid rgba(255,255,255,.13);backdrop-filter:blur(10px);overflow:hidden}
.hero .tag{color:#f97316;font-weight:800;letter-spacing:.14em;text-transform:uppercase;font-size:12px}
.hero svg{width:100%;height:auto;display:block;margin-top:10px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:16px}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.11);border-radius:20px;padding:18px;backdrop-filter:blur(8px)}
.card h2{margin:0 0 14px;font-size:17px}
.field{display:flex;flex-direction:column;gap:6px;margin-bottom:12px;color:#aebadd;font-size:13px;font-weight:600}
input{background:#0d1326;border:1px solid rgba(255,255,255,.16);color:#fff;border-radius:12px;padding:11px 12px;font-size:15px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:6px}
.btn{border:0;border-radius:999px;padding:12px 20px;font-weight:800;cursor:pointer;background:#f97316;color:#0b0f1c}
.btn.ghost{background:transparent;color:#f97316;border:1px solid #f97316}
.big{font-size:52px;font-weight:900;color:#f97316;line-height:1}
pre{white-space:pre-wrap;word-break:break-word;background:#0a0f20;border-radius:14px;padding:14px;font-size:12.5px;max-height:420px;overflow:auto}
footer{color:#7c89ab;font-size:13px;margin-top:22px;display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between}
.pill{display:inline-block;padding:4px 11px;border-radius:999px;border:1px solid #f97316;color:#f97316;font-size:12px;font-weight:700}
</style></head><body><div class="wrap">
<header><div class="brand"><div class="logo">1411</div><div>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div></div>
<nav class="langs" aria-label="language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="hero"><span class="tag" data-i18n="hero"></span><svg viewBox="0 0 900 240" role="img" aria-label="launch pad gantry"><rect x="330" y="25" width="16" height="185" fill="#f97316" opacity=".85"/><rect x="330" y="45" width="120" height="10" fill="#f97316" opacity=".7"/><rect x="330" y="95" width="120" height="10" fill="#f97316" opacity=".7"/><rect x="330" y="145" width="120" height="10" fill="#f97316" opacity=".7"/><path d="M346 55 L450 105 M346 105 L450 155" stroke="#f97316" stroke-width="4" opacity=".55"/><rect x="478" y="45" width="42" height="140" rx="20" fill="#f1f5f9"/><polygon points="478,185 520,185 499,222" fill="#f97316"/><circle cx="499" cy="85" r="9" fill="#0b1020"/><line x1="180" y1="222" x2="730" y2="222" stroke="#f97316" stroke-width="4"/><text x="610" y="80" fill="#fdba74" font-size="21" font-weight="bold">T-00:10:00</text><text x="610" y="112" fill="#9aa7c7" font-size="15">hold / go / liftoff</text></svg></section>
<div class="grid">
<section class="card"><h2 data-i18n="inputs"></h2>
<label class="field"><span data-i18n="f_name"></span><input id="name" type="text" value="Aurora-1 cubesat"></label>
<label class="field"><span data-i18n="f_vehicle"></span><input id="vehicle" type="text" value="Falcon-class"></label>
<label class="field"><span data-i18n="f_site"></span><input id="site" type="text" value="Alcântara"></label>
<label class="field"><span data-i18n="f_liftoffIso"></span><input id="liftoffIso" type="text" value="2026-12-20T14:30:00Z"></label>
<label class="field"><span data-i18n="f_distanceKm"></span><input id="distanceKm" type="number" step="any" value="18"></label>
<label class="field"><span data-i18n="f_cloudCoverPct"></span><input id="cloudCoverPct" type="number" step="any" value="25"></label>
<label class="field"><span data-i18n="f_windKmh"></span><input id="windKmh" type="number" step="any" value="14"></label>
<label class="field"><span data-i18n="f_referenceIso"></span><input id="referenceIso" type="text" value="2026-12-18T12:00:00Z"></label>

<div class="actions"><button class="btn" id="run" data-i18n="run"></button>
<button class="btn ghost" id="demo" data-i18n="demo"></button></div></section>
<section class="card"><h2 data-i18n="result"></h2>
<div class="big" id="score">–</div><p><span class="pill" data-i18n="score"></span>
<span class="pill" id="health" data-i18n="health"></span></p>
<pre id="out"></pre></section></div>
<footer><span data-i18n="footer"></span><span>127.0.0.1:14110 · ARA 1411</span></footer>
</div><script>
const I18N = {"en": {"title": "Rocket Launch Diary", "subtitle": "A launch log and countdown planner with honest viewing notes.", "hero": "Launch pad gantry", "run": "Plan this launch", "demo": "Run demo log", "result": "Result", "inputs": "Launch entry", "footer": "Local-first · no data leaves this machine", "health": "local server", "score": "viewing score / 100", "waiting": "Fill in a launch and plan it, or load the demo log.", "lang": "Language", "f_name": "Mission name", "f_vehicle": "Vehicle", "f_site": "Launch site", "f_liftoffIso": "Liftoff (ISO UTC)", "f_distanceKm": "Your distance to pad (km)", "f_cloudCoverPct": "Cloud cover %", "f_windKmh": "Wind (km/h)", "f_referenceIso": "Reference time (ISO UTC)"}, "pt": {"title": "Rocket Launch Diary", "subtitle": "Um diário de lançamentos e planejador de contagem regressiva com notas honestas de observação.", "hero": "Torre da plataforma de lançamento", "run": "Planejar este lançamento", "demo": "Rodar diário demo", "result": "Resultado", "inputs": "Registro do lançamento", "footer": "Local e privado · nenhum dado sai desta máquina", "health": "servidor local", "score": "nota de observação / 100", "waiting": "Preencha um lançamento e planeje, ou carregue o diário demo.", "lang": "Idioma", "f_name": "Nome da missão", "f_vehicle": "Veículo", "f_site": "Local de lançamento", "f_liftoffIso": "Decolagem (ISO UTC)", "f_distanceKm": "Sua distância da plataforma (km)", "f_cloudCoverPct": "Cobertura de nuvens %", "f_windKmh": "Vento (km/h)", "f_referenceIso": "Horário de referência (ISO UTC)"}, "es": {"title": "Rocket Launch Diary", "subtitle": "Un diario de lanzamientos y planificador de cuenta atrás con notas honestas de observación.", "hero": "Torre de la plataforma de lanzamiento", "run": "Planificar este lanzamiento", "demo": "Ejecutar diario demo", "result": "Resultado", "inputs": "Registro del lanzamiento", "footer": "Local y privado · ningún dato sale de esta máquina", "health": "servidor local", "score": "nota de observación / 100", "waiting": "Completa un lanzamiento y planifícalo, o carga el diario demo.", "lang": "Idioma", "f_name": "Nombre de la misión", "f_vehicle": "Vehículo", "f_site": "Sitio de lanzamiento", "f_liftoffIso": "Despegue (ISO UTC)", "f_distanceKm": "Tu distancia a la plataforma (km)", "f_cloudCoverPct": "Cobertura de nubes %", "f_windKmh": "Viento (km/h)", "f_referenceIso": "Hora de referencia (ISO UTC)"}};
const FIELDS = ["name", "vehicle", "site", "liftoffIso", "distanceKm", "cloudCoverPct", "windKmh", "referenceIso"];
const NUMERIC = ["distanceKm", "cloudCoverPct", "windKmh"];
let lang = localStorage.getItem("ara1411-lang") || "en";
if (!I18N[lang]) lang = "en";
function apply(l){ lang = l; localStorage.setItem("ara1411-lang", l);
  document.documentElement.lang = l === "pt" ? "pt-BR" : l;
  document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = I18N[l][el.dataset.i18n] || el.dataset.i18n; });
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === l));
  if (!document.getElementById("out").textContent) document.getElementById("out").textContent = I18N[l].waiting;
}
document.querySelectorAll(".langs button").forEach(b => b.addEventListener("click", () => apply(b.dataset.lang)));
function show(data){ document.getElementById("out").textContent = JSON.stringify(data, null, 2);
  const s = data.score ?? data.visibleCount ?? data.passesPerDay ?? data.nextScore;
  document.getElementById("score").textContent = (s === undefined || s === null) ? "–" : String(Math.round(s * 10) / 10); }
async function post(path, body){ const r = await fetch(path, {method:"POST", headers:{"Content-Type":"application/json"}, body: JSON.stringify(body||{})}); show(await r.json()); }
document.getElementById("run").addEventListener("click", () => { const body = {};
  FIELDS.forEach(id => { const v = document.getElementById(id).value; body[id] = NUMERIC.includes(id) ? Number(v) : v; });
  post("/api/plan", body); });
document.getElementById("demo").addEventListener("click", async () => { const r = await fetch("/api/demo"); show(await r.json()); });
fetch("/api/health").then(r => r.json()).then(h => { document.getElementById("health").textContent = "● " + h.agente + " :" + h.porta; }).catch(()=>{});
apply(lang);
</script></body></html>
"##;
