//! Carta da esfera armilar em SVG, gerada pelo próprio código a
//! partir da demo — determinística byte a byte (`make check` diffa).

use crate::universo::{custo, fmt_int, simular, Parametros, NIVEIS};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// SVG 920×600: esfera armilar de latão com os corpos finais da demo
/// e, embaixo, barras logarítmicas do custo por nível de detalhe.
pub fn grafico_svg() -> String {
    let p = Parametros::demo();
    let r = simular(&p).expect("demo válida");
    let (cx, cy, raio) = (300.0f64, 270.0f64, 205.0f64);
    let escala = raio / r.raio_maximo.max(1.0);
    let mut corpos = String::new();
    for c in &r.corpos {
        let x = cx + c.x * escala;
        let y = cy - c.y * escala;
        let rr = 1.6 + c.massa * 1.7;
        corpos.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"#f2d492\" stroke=\"#7a5a1e\" stroke-width=\"0.6\"/>\n",
            x, y, rr
        ));
    }
    // Barras de custo (log10 das operações) por nível de detalhe.
    let ops: Vec<f64> = (0..4).map(|d| (custo(&p, d).operacoes.max(1) as f64).log10()).collect();
    let max_log = ops.iter().cloned().fold(0.0f64, f64::max);
    let mut barras = String::new();
    for d in 0..4 {
        let x = 590.0 + d as f64 * 78.0;
        let h = 210.0 * ops[d] / max_log;
        let y = 475.0 - h;
        let cor = if d == p.detalhe { "#b8862b" } else { "#5d4a26" };
        barras.push_str(&format!(
            "<rect x=\"{:.0}\" y=\"{:.1}\" width=\"52\" height=\"{:.1}\" fill=\"{}\" stroke=\"#2e2410\"/>\n\
             <text x=\"{:.0}\" y=\"{:.1}\" class=\"peq\" text-anchor=\"middle\">{} ops</text>\n\
             <text x=\"{:.0}\" y=\"495\" class=\"peq\" text-anchor=\"middle\">nível {}</text>\n\
             <text x=\"{:.0}\" y=\"512\" class=\"peq\" text-anchor=\"middle\">{}</text>\n",
            x, y, h, cor,
            x + 26.0, y - 8.0, fmt_int(custo(&p, d).operacoes),
            x + 26.0, d,
            x + 26.0, esc(NIVEIS[d].nome),
        ));
    }
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="920" height="600" viewBox="0 0 920 600">
<title>ARA 995 · Simulação de Universos — esfera armilar de brinquedo</title>
<style>
  .tit {{ font: bold 25px Georgia, serif; fill: #e8d5a8; }}
  .sub {{ font: 14px Georgia, serif; fill: #b7a67e; }}
  .peq {{ font: 12px Georgia, serif; fill: #cbb98d; }}
</style>
<rect width="920" height="600" fill="#171208"/>
<rect x="14" y="14" width="892" height="572" fill="none" stroke="#8a6a2a" stroke-width="2"/>
<rect x="22" y="22" width="876" height="556" fill="none" stroke="#4d3c17" stroke-width="1"/>
<text x="46" y="62" class="tit">ARA 995 · Simulação de Universos</text>
<text x="46" y="86" class="sub">esfera armilar de brinquedo — {n} corpos, {passos} passos, semente {semente} (simulação didática, não é cosmologia)</text>
<!-- pedestal e eixo da esfera armilar -->
<line x1="{cx}" y1="42" x2="{cx}" y2="512" stroke="#8a6a2a" stroke-width="3"/>
<path d="M {cx} 488 L 218 548 L 382 548 Z" fill="#3a2b10" stroke="#8a6a2a" stroke-width="2"/>
<rect x="196" y="548" width="208" height="14" fill="#2e2210" stroke="#8a6a2a"/>
<!-- anéis armilares inclinados -->
<g fill="none" stroke="#c49a3f">
  <circle cx="{cx}" cy="{cy}" r="{raio}" stroke-width="5"/>
  <ellipse cx="{cx}" cy="{cy}" rx="{raio}" ry="72" stroke-width="3.5" transform="rotate(-18 {cx} {cy})"/>
  <ellipse cx="{cx}" cy="{cy}" rx="72" ry="{raio}" stroke-width="3.5" transform="rotate(14 {cx} {cy})"/>
  <ellipse cx="{cx}" cy="{cy}" rx="{raio}" ry="150" stroke-width="2.5" transform="rotate(38 {cx} {cy})"/>
  <ellipse cx="{cx}" cy="{cy}" rx="150" ry="{raio}" stroke-width="2.5" transform="rotate(-52 {cx} {cy})"/>
  <circle cx="{cx}" cy="{cy}" r="118" stroke-width="2"/>
</g>
<circle cx="{cx}" cy="{cy}" r="13" fill="#d9a83c" stroke="#7a5a1e" stroke-width="2"/>
{corpos}
<text x="590" y="150" class="sub">custo estimado por nível de detalhe</text>
<text x="590" y="172" class="peq">(barras em escala logarítmica; nível da demo em latão vivo)</text>
{barras}
<text x="46" y="578" class="peq">aglomerados {agl} · maior {maior} corpos · raio médio {rm} · detalhe não simula cada subentidade: a conta é o recado</text>
</svg>
"##,
        n = p.particulas,
        passos = p.passos,
        semente = p.semente,
        cx = cx,
        cy = cy,
        raio = raio,
        corpos = corpos,
        barras = barras,
        agl = r.aglomerados,
        maior = r.maior_aglomerado,
        rm = crate::universo::fmt(r.raio_medio, 2),
    )
}
