//! Servidor local do ARA 819 (só 127.0.0.1, stdlib) e a UI-objeto:
//! um ateliê de costura — manequim de alfaiate, retalhos clicáveis,
//! fita métrica, alfinetes e moldes de papel pardo.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::nucleo::{colecao, demo_texto, ficha, montar_look, nome_da_cor};

pub const PORTA_PADRAO: u16 = 8190;

fn json_esc(t: &str) -> String {
    let mut s = String::new();
    for ch in t.chars() {
        match ch {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s
}

fn parametro(query: &str, nome: &str) -> Option<String> {
    for par in query.split('&') {
        if let Some((k, v)) = par.split_once('=') {
            if k == nome {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn colecao_json(tema: &str, harmonia: &str, estacao: &str) -> String {
    let c = colecao(tema, harmonia, estacao);
    let paleta: Vec<String> = c
        .paleta
        .iter()
        .map(|cor| {
            format!(
                "{{\"nome\":\"{}\",\"hex\":\"{}\",\"matiz\":{},\"familia\":\"{}\"}}",
                json_esc(&cor.nome),
                cor.hex,
                cor.matiz as i64,
                nome_da_cor(cor.matiz)
            )
        })
        .collect();
    let pecas: Vec<String> = c
        .pecas
        .iter()
        .map(|p| {
            format!(
                "{{\"nome\":\"{}\",\"tipo\":\"{}\",\"hex\":\"{}\",\"tecido\":\"{}\"}}",
                json_esc(p.nome),
                p.tipo,
                c.paleta[p.cor].hex,
                json_esc(p.tecido)
            )
        })
        .collect();
    format!(
        "{{\"tema\":\"{}\",\"harmonia\":\"{}\",\"estacao\":\"{}\",\"matiz_base\":{},\"paleta\":[{}],\"tecidos\":[{}],\"aviamentos\":[{}],\"pecas\":[{}]}}",
        json_esc(&c.tema),
        json_esc(&c.harmonia),
        json_esc(&c.estacao),
        c.matiz_base as i64,
        paleta.join(","),
        c.tecidos.iter().map(|t| format!("\"{}\"", json_esc(t))).collect::<Vec<_>>().join(","),
        c.aviamentos.iter().map(|t| format!("\"{}\"", json_esc(t))).collect::<Vec<_>>().join(","),
        pecas.join(",")
    )
}

fn look_json(ocasiao: &str) -> String {
    let look = montar_look(ocasiao);
    let pecas: Vec<String> = look
        .pecas
        .iter()
        .map(|p| {
            format!(
                "{{\"nome\":\"{}\",\"categoria\":\"{}\",\"matiz\":{},\"formalidade\":{}}}",
                json_esc(p.nome),
                p.categoria,
                p.matiz as i64,
                p.formalidade
            )
        })
        .collect();
    format!(
        "{{\"ocasiao\":\"{}\",\"nota\":{:.1},\"pecas\":[{}],\"motivos\":[{}]}}",
        json_esc(&look.ocasiao),
        look.nota,
        pecas.join(","),
        look.motivos.iter().map(|m| format!("\"{}\"", json_esc(m))).collect::<Vec<_>>().join(",")
    )
}

fn ficha_json(peca: &str, tecido: &str, largura: f64, preco: f64, hora: f64) -> String {
    let f = ficha(peca, tecido, largura, preco, hora);
    let grade: Vec<String> = f
        .grade
        .iter()
        .map(|m| {
            format!(
                "{{\"tamanho\":\"{}\",\"busto\":{},\"cintura\":{},\"quadril\":{},\"comprimento\":{},\"manga\":{}}}",
                m.tamanho, m.busto, m.cintura, m.quadril, m.comprimento, m.manga
            )
        })
        .collect();
    format!(
        "{{\"peca\":\"{}\",\"tecido\":\"{}\",\"metragem_m\":{:.2},\"custo_tecido\":{:.2},\"custo_aviamentos\":{:.2},\"minutos_costura\":{},\"custo_mao_de_obra\":{:.2},\"custo_total\":{:.2},\"preco_sugerido\":{:.2},\"grade\":[{}]}}",
        json_esc(&f.peca),
        json_esc(&f.tecido),
        f.metragem_m,
        f.custo_tecido,
        f.custo_aviamentos,
        f.minutos_costura,
        f.custo_mao_de_obra,
        f.custo_total,
        f.preco_sugerido,
        grade.join(",")
    )
}

/// Roteador puro (testável sem abrir socket): devolve (status, tipo, corpo).
pub fn responder(metodo: &str, caminho: &str) -> (u16, &'static str, String) {
    if metodo != "GET" {
        return (405, "application/json", "{\"erro\":\"método não suportado\"}".to_string());
    }
    let (rota, query) = match caminho.split_once('?') {
        Some((r, q)) => (r, q),
        None => (caminho, ""),
    };
    match rota {
        "/" => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        "/api/health" => (200, "application/json", "{\"ok\":true,\"agente\":\"ara819\",\"nome\":\"Moda\"}".to_string()),
        "/api/demo" => (
            200,
            "application/json",
            format!("{{\"demo\":\"{}\"}}", json_esc(&demo_texto())),
        ),
        "/api/colecao" => {
            let tema = parametro(query, "tema").unwrap_or_else(|| "cerrado ao entardecer".into());
            let harmonia = parametro(query, "harmonia").unwrap_or_else(|| "analoga".into());
            let estacao = parametro(query, "estacao").unwrap_or_else(|| "verao".into());
            (200, "application/json", colecao_json(&tema, &harmonia, &estacao))
        }
        "/api/look" => {
            let ocasiao = parametro(query, "ocasiao").unwrap_or_else(|| "almoco".into());
            (200, "application/json", look_json(&ocasiao))
        }
        "/api/ficha" => {
            let peca = parametro(query, "peca").unwrap_or_else(|| "vestido".into());
            let tecido = parametro(query, "tecido").unwrap_or_else(|| "linho".into());
            let num = |n: &str, padrao: f64| {
                parametro(query, n)
                    .and_then(|v| v.replace(',', ".").parse::<f64>().ok())
                    .unwrap_or(padrao)
            };
            (
                200,
                "application/json",
                ficha_json(&peca, &tecido, num("largura", 1.40), num("preco", 68.0), num("hora", 35.0)),
            )
        }
        _ => (404, "application/json", "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 819 · Moda — ateliê em http://127.0.0.1:{}/ (Ctrl+C para fechar)", porta);
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let mut partes = req.split_whitespace();
            let metodo = partes.next().unwrap_or("GET").to_string();
            let caminho = partes.next().unwrap_or("/").to_string();
            let (status, tipo, corpo) = responder(&metodo, &caminho);
            let razao = match status {
                200 => "OK",
                404 => "Not Found",
                _ => "Method Not Allowed",
            };
            let resp = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                status,
                razao,
                tipo,
                corpo.len(),
                corpo
            );
            let _ = s.write_all(resp.as_bytes());
        }
    }
    Ok(())
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 819 · Moda — ateliê de costura</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#3a2a1c;
background:repeating-linear-gradient(0deg,#e8dcc3 0 3px,#e2d3b4 3px 6px)}
.fita{height:34px;background:#f7d774;border-bottom:2px solid #c9a227;overflow:hidden;white-space:nowrap;
font-family:ui-monospace,monospace;font-size:11px;color:#8a6d1f;line-height:34px;letter-spacing:14px}
header{padding:18px 28px 4px;display:flex;gap:18px;align-items:baseline;flex-wrap:wrap}
h1{margin:0;font-size:34px;font-weight:normal}h1 b{color:#a34a24}
.sub{font-style:italic;color:#7a5c3e}
.atelie{display:grid;grid-template-columns:340px 1fr;gap:22px;padding:16px 28px 30px;max-width:1180px;margin:auto}
@media(max-width:820px){.atelie{grid-template-columns:1fr}}
.manequim{background:radial-gradient(circle at 50% 30%,#fdf8ec,#efe2c8 70%);border:2px dashed #b98d4f;
border-radius:6px;padding:14px;text-align:center;position:relative}
.manequim::before{content:"✂ - - - - - - - - - - - - -";position:absolute;top:6px;left:12px;color:#b98d4f;font-size:13px}
.molde{background:#fff8e8;border:1.5px solid #c9a86a;box-shadow:3px 3px 0 #d8c49a;padding:16px 18px;margin-bottom:18px;position:relative}
.molde::before{content:"";position:absolute;inset:5px;border:1px dashed #c9a86a;pointer-events:none}
.molde h2{margin:2px 0 10px;font-size:20px;font-weight:normal;color:#a34a24}
label{font-size:14px;color:#7a5c3e}input,select{font-family:inherit;font-size:15px;padding:5px 8px;
border:1px solid #b98d4f;background:#fffdf6;border-radius:3px;margin:2px 6px 8px 0}
button{font-family:inherit;font-size:15px;background:#a34a24;color:#fff8e8;border:none;padding:7px 16px;
border-radius:20px;cursor:pointer;box-shadow:0 2px 0 #6e2f14}button:hover{background:#bc5a2e}
.retalhos{display:flex;gap:10px;flex-wrap:wrap;margin:10px 0}
.retalho{width:86px;height:86px;border:2px dashed #fffdf6;outline:1px solid #b98d4f;cursor:pointer;position:relative;
transition:transform .15s}.retalho:hover{transform:rotate(-3deg) scale(1.05)}
.retalho span{position:absolute;bottom:-20px;left:0;font-family:ui-monospace,monospace;font-size:11px;color:#3a2a1c}
.alfinete{position:absolute;top:-7px;right:8px;width:13px;height:13px;border-radius:50%;
background:radial-gradient(circle at 35% 35%,#fff,#d33 60%);box-shadow:0 2px 3px rgba(0,0,0,.35)}
ul{margin:6px 0;padding-left:20px}li{margin:3px 0}
table{border-collapse:collapse;font-family:ui-monospace,monospace;font-size:13px;margin-top:8px}
td,th{border:1px dashed #c9a86a;padding:4px 10px;text-align:right}th{background:#f3e5c3}
.nota{font-size:26px;color:#a34a24}.pequeno{font-size:13px;color:#7a5c3e;font-style:italic}
footer{text-align:center;padding:0 20px 26px;color:#7a5c3e;font-style:italic;font-size:14px}
</style></head><body>
<div class="fita" id="fita"></div>
<header><h1>ARA <b>819</b> · Moda</h1><span class="sub">coleções, looks e direção de estilo — no seu ateliê, sem sair da máquina</span></header>
<div class="atelie">
  <section class="manequim" aria-label="Manequim de alfaiate">
    <svg width="260" height="430" viewBox="0 0 260 430" role="img" aria-label="Manequim com vestido">
      <ellipse cx="130" cy="412" rx="86" ry="12" fill="#d8c49a"/>
      <rect x="126" y="330" width="8" height="76" fill="#6e4a26"/>
      <path d="M130 406 L78 424 M130 406 L182 424 M130 406 L130 426" stroke="#6e4a26" stroke-width="7" stroke-linecap="round"/>
      <circle cx="130" cy="34" r="13" fill="#8a5a33"/><rect x="124" y="44" width="12" height="18" fill="#8a5a33"/>
      <path id="vestido" d="M96 66 Q130 54 164 66 L156 150 Q178 250 196 338 Q130 356 64 338 Q82 250 104 150 Z"
        fill="#C65A2E" stroke="#3a2a1c" stroke-width="2" stroke-dasharray="7 5"/>
      <path d="M104 150 Q130 162 156 150" fill="none" stroke="#3a2a1c" stroke-width="3"/>
      <path d="M96 66 Q70 120 78 176 M164 66 Q190 120 182 176" fill="none" stroke="#c9a86a" stroke-width="10" stroke-linecap="round"/>
      <circle cx="112" cy="120" r="6" fill="#d33"/><line x1="112" y1="120" x2="126" y2="142" stroke="#888" stroke-width="2"/>
      <circle cx="152" cy="210" r="6" fill="#2470a3"/><line x1="152" y1="210" x2="138" y2="232" stroke="#888" stroke-width="2"/>
      <path d="M60 92 Q40 210 66 330" fill="none" stroke="#f7d774" stroke-width="13"/>
      <path d="M60 92 Q40 210 66 330" fill="none" stroke="#8a6d1f" stroke-width="13" stroke-dasharray="2 14"/>
    </svg>
    <p class="pequeno">clique num retalho da paleta para vestir o manequim</p>
    <p id="corAtual" class="pequeno"></p>
  </section>
  <div>
    <section class="molde"><h2>✂ Coleção a partir de um tema</h2>
      <label>Tema <input id="tema" value="cerrado ao entardecer" size="26"></label>
      <label>Harmonia <select id="harmonia"><option value="analoga">análoga</option>
      <option value="complementar">complementar</option><option value="triade">tríade</option>
      <option value="monocromatica">monocromática</option></select></label>
      <label>Estação <select id="estacao"><option value="verao">verão</option>
      <option value="meia-estacao">meia-estação</option><option value="inverno">inverno</option></select></label>
      <button onclick="colecao()">Cortar a coleção</button>
      <div class="retalhos" id="retalhos"></div>
      <div id="colecaoOut" style="margin-top:26px"></div>
    </section>
    <section class="molde"><h2>👗 Montador de looks</h2>
      <label>Ocasião <select id="ocasiao"><option value="almoco">almoço</option>
      <option value="trabalho">trabalho</option><option value="passeio">passeio</option>
      <option value="jantar">jantar</option><option value="festa">festa</option>
      <option value="formatura">formatura</option><option value="praia">praia</option></select></label>
      <button onclick="look()">Provar o look</button>
      <div id="lookOut"></div>
    </section>
    <section class="molde"><h2>🧵 Ficha técnica e custo</h2>
      <label>Peça <select id="peca"><option>vestido</option><option>camisa</option><option>calca</option>
      <option>saia</option><option>blazer</option><option>blusa</option><option>short</option><option>macacao</option></select></label>
      <label>Tecido <input id="tecido" value="linho" size="10"></label>
      <label>Largura (m) <input id="largura" value="1,40" size="5"></label>
      <label>Preço/m (R$) <input id="preco" value="68" size="5"></label>
      <label>Hora (R$) <input id="hora" value="35" size="5"></label>
      <button onclick="ficha()">Fechar a ficha</button>
      <div id="fichaOut"></div>
    </section>
  </div>
</div>
<footer>ARA 819 · Moda — 100% local e privado em 127.0.0.1:8190 · sem nuvem, sem CDN, só stdlib do Rust</footer>
<script>
document.getElementById('fita').textContent = Array.from({length:82},(_,i)=>i%10===0?i/10:'|').join(' ');
const $=id=>document.getElementById(id);
const br=v=>Number(v).toFixed(2).replace('.',',');
async function colecao(){
  const q=new URLSearchParams({tema:$('tema').value,harmonia:$('harmonia').value,estacao:$('estacao').value});
  const c=await (await fetch('/api/colecao?'+q)).json();
  $('retalhos').innerHTML=c.paleta.map((cor,i)=>
    `<div class="retalho" style="background:${cor.hex}" title="${cor.nome}" onclick="vestir('${cor.hex}','${cor.nome}')">
     <i class="alfinete"></i><span>${cor.hex}</span></div>`).join('');
  vestir(c.paleta[0].hex,c.paleta[0].nome);
  $('colecaoOut').innerHTML=`<p>Matiz-base <b>${c.matiz_base}°</b> · tecidos: ${c.tecidos.join(', ')}<br>
    aviamentos: ${c.aviamentos.join(', ')}</p><ul>`+
    c.pecas.map(p=>`<li>${p.nome} — <span style="color:${p.hex}">■</span> ${p.hex} em ${p.tecido}</li>`).join('')+'</ul>';
}
function vestir(hex,nome){$('vestido').setAttribute('fill',hex);
  $('corAtual').textContent='no manequim: '+nome+' · '+hex;}
async function look(){
  const l=await (await fetch('/api/look?ocasiao='+$('ocasiao').value)).json();
  $('lookOut').innerHTML=`<p>Nota de cor <span class="nota">${String(l.nota).replace('.',',')}</span> de 10</p><ul>`+
    l.pecas.map(p=>`<li>${p.nome} <span class="pequeno">(${p.categoria}, formalidade ${p.formalidade})</span></li>`).join('')+
    '</ul><p class="pequeno">'+l.motivos.join(' · ')+'</p>';
}
async function ficha(){
  const q=new URLSearchParams({peca:$('peca').value,tecido:$('tecido').value,largura:$('largura').value,
    preco:$('preco').value,hora:$('hora').value});
  const f=await (await fetch('/api/ficha?'+q)).json();
  $('fichaOut').innerHTML=`<p>Metragem <b>${br(f.metragem_m)} m</b> · tecido R$ ${br(f.custo_tecido)} ·
    aviamentos R$ ${br(f.custo_aviamentos)} · costura ${f.minutos_costura} min (R$ ${br(f.custo_mao_de_obra)})<br>
    <b>Custo total R$ ${br(f.custo_total)}</b> · preço sugerido R$ ${br(f.preco_sugerido)}</p>
    <table><tr><th>tam</th><th>busto</th><th>cintura</th><th>quadril</th><th>compr.</th><th>manga</th></tr>`+
    f.grade.map(m=>`<tr><td>${m.tamanho}</td><td>${m.busto}</td><td>${m.cintura}</td><td>${m.quadril}</td>
      <td>${m.comprimento}</td><td>${m.manga}</td></tr>`).join('')+'</table>';
}
colecao();look();ficha();
</script></body></html>
"##;
