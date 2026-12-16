//! Servidor web local (só 127.0.0.1) e a esfera armilar antiga.
//! Sem CDN, sem fontes externas: 100% offline. Os anéis de latão
//! giram devagar (CSS), as estrelas vêm da API local e as manivelas
//! da base ajustam semente, corpos, passos e nível de detalhe.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json::{demo_json, escapar, parametros_de_json, resultado_json};
use crate::universo::simular;

pub const PORTA_PADRAO: u16 = 9950;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 995 · Simulação de Universos — esfera armilar em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara995\",\"nome\":\"Simulação de Universos\",\"porta\":9950}"
                .to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, demo_json()),
        ("POST", "/api/simular") => match parametros_de_json(corpo) {
            Ok(p) => match simular(&p) {
                Ok(r) => ("200 OK", JSON, resultado_json(&r)),
                Err(e) => erro("400 Bad Request", &e),
            },
            Err(e) => erro("400 Bad Request", &e),
        },
        ("GET", _) | ("POST", _) => erro("404 Not Found", "rota não existe nesta esfera"),
        _ => erro("405 Method Not Allowed", "método não aceito nesta esfera"),
    }
}

/// A página-objeto: esfera armilar antiga de latão sobre pedestal de
/// madeira, numa sala de instrumentos escura. Anéis inclinados giram
/// em ritmos diferentes; as estrelas dentro são os corpos simulados.
pub fn pagina() -> String {
    r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 995 · Simulação de Universos — esfera armilar</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; min-height:100vh; color:#e8d5a8; font-family:Georgia,'Times New Roman',serif;
    background:
      radial-gradient(ellipse 900px 520px at 38% 30%, #2b2010 0%, transparent 65%),
      repeating-linear-gradient(90deg,#171208 0 118px,#1a1409 118px 120px),
      #171208; }
  header { text-align:center; padding:26px 16px 4px; }
  h1 { margin:0; font-size:34px; letter-spacing:.14em; font-variant:small-caps; color:#e8d5a8; }
  .slogan { color:#b7a67e; font-style:italic; margin-top:4px; }
  .selo { display:inline-block; margin-top:10px; padding:3px 14px; border:1px solid #8a6a2a;
    border-radius:999px; color:#d9b96a; font-size:13px; letter-spacing:.06em; background:#241a0a; }
  main { display:flex; flex-wrap:wrap; gap:8px 34px; justify-content:center; align-items:flex-start;
    padding:14px 20px 40px; max-width:1180px; margin:0 auto; }
  .esfera { width:min(560px,92vw); }
  svg { width:100%; height:auto; display:block; filter:drop-shadow(0 18px 22px rgba(0,0,0,.55)); }
  .anel { transform-origin:300px 270px; animation:gira 46s linear infinite; }
  .anel.b { animation-duration:71s; animation-direction:reverse; }
  .anel.c { animation-duration:103s; }
  .anel.d { animation-duration:29s; animation-direction:reverse; }
  @keyframes gira { to { transform:rotate(360deg); } }
  .painel { width:min(400px,92vw); background:linear-gradient(180deg,#3a2a14,#2c1f0e);
    border:2px solid #8a6a2a; border-radius:10px; padding:20px 22px 22px;
    box-shadow:inset 0 0 0 4px #241a0a, 0 14px 28px rgba(0,0,0,.5); }
  .painel h2 { margin:0 0 4px; font-size:19px; font-variant:small-caps; letter-spacing:.1em; color:#e8d5a8; }
  .painel p { color:#c9b586; font-size:14.5px; line-height:1.5; }
  label.manivela { display:block; margin:15px 0 2px; font-size:14px; letter-spacing:.05em; color:#d9c48f; }
  label.manivela b { float:right; color:#f2d492; font-variant-numeric:tabular-nums; }
  input[type=range] { width:100%; accent-color:#c49a3f; height:26px; cursor:pointer; }
  select { width:100%; padding:8px; margin-top:5px; background:#241a0a; color:#f2d492;
    border:1px solid #8a6a2a; border-radius:6px; font-family:inherit; font-size:15px; }
  button { width:100%; margin-top:20px; padding:13px; font-family:inherit; font-size:17px;
    font-variant:small-caps; letter-spacing:.12em; color:#241a0a; cursor:pointer;
    background:linear-gradient(180deg,#e3bc5e,#b8862b); border:1px solid #7a5a1e; border-radius:8px;
    box-shadow:0 4px 0 #5d4517; }
  button:active { transform:translateY(3px); box-shadow:0 1px 0 #5d4517; }
  .placa { margin-top:18px; background:#1c1408; border:1px solid #6d5423; border-radius:8px;
    padding:13px 15px; font-size:14.5px; line-height:1.65; color:#e8d5a8; white-space:pre-line;
    font-variant-numeric:tabular-nums; }
  .placa .erro { color:#e08a6a; }
  footer { text-align:center; color:#8a7a52; font-size:13px; padding:0 16px 30px; font-style:italic; }
</style>
</head>
<body>
<header>
  <h1>Simulação de Universos</h1>
  <div class="slogan">mundos inteiros, em detalhe crescente — gire a manivela e veja o custo</div>
  <span class="selo">ARA 995 · simulação de brinquedo rotulada · 100% local</span>
</header>
<main>
  <div class="esfera" aria-label="Esfera armilar antiga de latão com órbitas e estrelas">
    <svg viewBox="0 0 600 600" role="img">
      <line x1="300" y1="26" x2="300" y2="512" stroke="#8a6a2a" stroke-width="4"/>
      <circle cx="300" cy="26" r="9" fill="#d9a83c" stroke="#7a5a1e" stroke-width="2"/>
      <path d="M300 482 L196 552 L404 552 Z" fill="#3a2b10" stroke="#8a6a2a" stroke-width="2"/>
      <rect x="168" y="552" width="264" height="16" rx="3" fill="#2c1f0e" stroke="#8a6a2a"/>
      <rect x="150" y="568" width="300" height="14" rx="3" fill="#241a0a" stroke="#6d5423"/>
      <g fill="none" stroke="#c49a3f">
        <circle cx="300" cy="270" r="218" stroke-width="6"/>
        <circle cx="300" cy="270" r="124" stroke-width="2"/>
        <g class="anel"><ellipse cx="300" cy="270" rx="218" ry="74" stroke-width="4" transform="rotate(-18 300 270)"/></g>
        <g class="anel b"><ellipse cx="300" cy="270" rx="74" ry="218" stroke-width="4" transform="rotate(14 300 270)"/></g>
        <g class="anel c"><ellipse cx="300" cy="270" rx="218" ry="158" stroke-width="2.5" transform="rotate(38 300 270)"/></g>
        <g class="anel d"><ellipse cx="300" cy="270" rx="158" ry="218" stroke-width="2.5" transform="rotate(-52 300 270)"/></g>
      </g>
      <g id="estrelas"></g>
      <circle cx="300" cy="270" r="14" fill="#d9a83c" stroke="#7a5a1e" stroke-width="2"/>
    </svg>
  </div>
  <section class="painel">
    <h2>Manivelas do instrumento</h2>
    <p>Universo <b>de brinquedo</b>: partículas/galáxias simplificadas em 2D,
       unidades arbitrárias. Não é cosmologia — é um modelo didático para
       sentir como cada nível de detalhe multiplica o custo.</p>
    <label class="manivela">semente do universo <b id="v-semente">995</b></label>
    <input type="range" id="semente" min="1" max="9999" value="995">
    <label class="manivela">corpos (partículas/galáxias) <b id="v-particulas">48</b></label>
    <input type="range" id="particulas" min="2" max="160" value="48">
    <label class="manivela">passos de tempo <b id="v-passos">120</b></label>
    <input type="range" id="passos" min="0" max="600" step="10" value="120">
    <label class="manivela">nível de detalhe</label>
    <select id="detalhe">
      <option value="0">0 · partícula — um ponto com massa</option>
      <option value="1" selected>1 · galáxia — disco + halo resumidos</option>
      <option value="2">2 · sistema estelar — estrelas e planetas resumidos</option>
      <option value="3">3 · planeta — superfície e clima resumidos</option>
    </select>
    <button id="girar">Girar a manivela</button>
    <div class="placa" id="placa">carregando a demo gravada na placa…</div>
  </section>
</main>
<footer>ARA 995 · nada sai da sua máquina — servidor só em 127.0.0.1:9950, sem rede, sem telemetria</footer>
<script>
const $ = id => document.getElementById(id);
const fmt = (v,c) => Number(v).toFixed(c).replace('.', ',');
const inteiro = v => Number(v).toLocaleString('pt-BR');
for (const id of ['semente','particulas','passos']) {
  $(id).addEventListener('input', () => $('v-'+id).textContent = $(id).value);
}
function desenhar(r) {
  const escala = 205 / Math.max(r.raio_maximo, 1);
  $('estrelas').innerHTML = r.corpos.map(c =>
    '<circle cx="'+(300 + c.x*escala).toFixed(1)+'" cy="'+(270 - c.y*escala).toFixed(1)+
    '" r="'+(1.6 + c.massa*1.7).toFixed(1)+'" fill="#f2d492" stroke="#7a5a1e" stroke-width="0.6"/>'
  ).join('');
  $('placa').textContent =
    'nível '+r.detalhe+' ('+r.nome_detalhe+') · '+r.particulas+' corpos × '+r.passos+' passos\n'+
    'entidades representadas: '+inteiro(r.custo.entidades_representadas)+'\n'+
    'custo estimado: '+inteiro(r.custo.operacoes)+' operações (~'+fmt(r.custo.segundos_estimados,3)+' s)\n'+
    'energia '+fmt(r.energia_inicial,3)+' → '+fmt(r.energia_final,3)+
    ' · raio médio '+fmt(r.raio_medio,2)+'\n'+
    'aglomerados: '+r.aglomerados+' · maior: '+r.maior_aglomerado+' corpos';
}
async function simular() {
  const corpo = { semente:+$('semente').value, particulas:+$('particulas').value,
    passos:+$('passos').value, detalhe:+$('detalhe').value, expansao:0.002, gravidade:1.0 };
  try {
    const resp = await fetch('/api/simular', { method:'POST',
      headers:{'Content-Type':'application/json'}, body:JSON.stringify(corpo) });
    const dados = await resp.json();
    if (!resp.ok) throw new Error(dados.erro || 'falhou');
    desenhar(dados);
  } catch (e) {
    $('placa').innerHTML = '<span class="erro">a manivela travou: '+e.message+'</span>';
  }
}
$('girar').addEventListener('click', simular);
fetch('/api/demo').then(r => r.json()).then(desenhar)
  .catch(() => $('placa').textContent = 'não consegui ler a demo local.');
</script>
</body>
</html>
"##
    .to_string()
}
