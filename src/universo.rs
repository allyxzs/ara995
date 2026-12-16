//! Núcleo: universo de brinquedo 2D determinístico.
//!
//! Corpos (partículas/galáxias simplificadas) nascem num disco com
//! semente fixa (xorshift64*), orbitam sob gravidade mútua suavizada
//! (softening, para não explodir em encontros próximos), com expansão
//! fracionária por passo. Os níveis de detalhe NÃO simulam cada
//! subentidade: eles declaram quantas entidades cada corpo representa
//! e quanto custaria detalhá-lo — é exatamente essa conta que o
//! agente ensina. Tudo rotulado como brinquedo didático.

/// Parâmetros de uma simulação de brinquedo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parametros {
    pub semente: u64,
    pub particulas: usize,
    pub passos: usize,
    /// 0 partícula · 1 galáxia · 2 sistema estelar · 3 planeta.
    pub detalhe: usize,
    /// Expansão fracionária das posições a cada passo (0 = sem expansão).
    pub expansao: f64,
    /// Constante gravitacional do brinquedo (unidades arbitrárias).
    pub gravidade: f64,
}

impl Parametros {
    pub fn demo() -> Self {
        Parametros {
            semente: 995,
            particulas: 48,
            passos: 120,
            detalhe: 1,
            expansao: 0.002,
            gravidade: 1.0,
        }
    }

    pub fn validar(&self) -> Result<(), String> {
        if !(2..=400).contains(&self.particulas) {
            return Err(format!(
                "particulas fora do intervalo 2..=400: {}",
                self.particulas
            ));
        }
        if self.passos > 5000 {
            return Err(format!("passos fora do intervalo 0..=5000: {}", self.passos));
        }
        if self.detalhe > 3 {
            return Err(format!("detalhe fora do intervalo 0..=3: {}", self.detalhe));
        }
        if !(0.0..=0.1).contains(&self.expansao) || !self.expansao.is_finite() {
            return Err(format!("expansao fora do intervalo 0..=0,1: {}", self.expansao));
        }
        if !(0.0..=10.0).contains(&self.gravidade) || !self.gravidade.is_finite() {
            return Err(format!(
                "gravidade fora do intervalo 0..=10: {}",
                self.gravidade
            ));
        }
        Ok(())
    }
}

/// Um nível de detalhe: o que cada corpo passa a representar e o custo.
#[derive(Clone, Copy, Debug)]
pub struct Nivel {
    pub nome: &'static str,
    pub descricao: &'static str,
    /// Subentidades representadas por corpo neste nível.
    pub subentidades: u64,
    /// Bytes de metadados por corpo neste nível.
    pub bytes_por_corpo: u64,
    /// Multiplicador de custo de cálculo em relação ao nível 0.
    pub fator_custo: u64,
}

pub const NIVEIS: [Nivel; 4] = [
    Nivel {
        nome: "partícula",
        descricao: "um ponto com massa, posição e velocidade",
        subentidades: 1,
        bytes_por_corpo: 32,
        fator_custo: 1,
    },
    Nivel {
        nome: "galáxia",
        descricao: "cada corpo vira uma galáxia agregada (disco + halo resumidos)",
        subentidades: 120,
        bytes_por_corpo: 96,
        fator_custo: 8,
    },
    Nivel {
        nome: "sistema estelar",
        descricao: "estrelas e planetas resumidos dentro de cada galáxia",
        subentidades: 850,
        bytes_por_corpo: 256,
        fator_custo: 64,
    },
    Nivel {
        nome: "planeta",
        descricao: "superfície, clima e relevo resumidos por planeta",
        subentidades: 5200,
        bytes_por_corpo: 1024,
        fator_custo: 512,
    },
];

/// Custo computacional estimado de um nível para os parâmetros dados.
/// Estimativa de ordem de grandeza, rotulada: supõe ~80 milhões de
/// interações simples por segundo numa máquina comum.
#[derive(Clone, Copy, Debug)]
pub struct Custo {
    pub entidades_representadas: u64,
    pub operacoes: u64,
    pub memoria_bytes: u64,
    pub segundos_estimados: f64,
}

pub fn custo(p: &Parametros, detalhe: usize) -> Custo {
    let nivel = &NIVEIS[detalhe.min(3)];
    let n = p.particulas as u64;
    // Gravidade par a par: N×(N−1) interações por passo, vezes o
    // fator do nível de detalhe.
    let operacoes = n
        .saturating_mul(n.saturating_sub(1))
        .saturating_mul(p.passos as u64)
        .saturating_mul(nivel.fator_custo);
    Custo {
        entidades_representadas: n.saturating_mul(nivel.subentidades),
        operacoes,
        memoria_bytes: n.saturating_mul(nivel.bytes_por_corpo),
        segundos_estimados: operacoes as f64 / 80_000_000.0,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Corpo {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub massa: f64,
}

/// Resultado completo de uma simulação (estado final + métricas).
#[derive(Clone, Debug)]
pub struct Resultado {
    pub parametros: Parametros,
    pub corpos: Vec<Corpo>,
    pub energia_inicial: f64,
    pub energia_final: f64,
    pub momento_angular: f64,
    pub raio_medio: f64,
    pub raio_maximo: f64,
    /// Aglomerados: componentes ligados por distância < 1,5.
    pub aglomerados: usize,
    pub maior_aglomerado: usize,
    pub custo: Custo,
}

/// xorshift64* — gerador determinístico minúsculo, sem crates.
struct Aleatorio(u64);

impl Aleatorio {
    fn proximo(&mut self) -> u64 {
        let mut x = if self.0 == 0 { 0x9E37_79B9_7F4A_7C15 } else { self.0 };
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Uniforme em [0, 1).
    fn unidade(&mut self) -> f64 {
        (self.proximo() >> 11) as f64 / (1u64 << 53) as f64
    }
}

const DT: f64 = 0.02;
const SUAVIZACAO: f64 = 0.35; // softening: evita força infinita no encontro

fn corpos_iniciais(p: &Parametros) -> Vec<Corpo> {
    let mut rng = Aleatorio(p.semente ^ 0xA995_0000_0000_0001);
    (0..p.particulas)
        .map(|_| {
            let angulo = rng.unidade() * std::f64::consts::TAU;
            let raio = 1.0 + 9.0 * rng.unidade().sqrt();
            let massa = 0.5 + rng.unidade();
            // Velocidade tangencial de órbita preguiçosa + pitada radial.
            let vt = 0.55 / (raio + 0.5).sqrt();
            let vr = (rng.unidade() - 0.5) * 0.04;
            Corpo {
                x: raio * angulo.cos(),
                y: raio * angulo.sin(),
                vx: -vt * angulo.sin() + vr * angulo.cos(),
                vy: vt * angulo.cos() + vr * angulo.sin(),
                massa,
            }
        })
        .collect()
}

fn energia(corpos: &[Corpo], gravidade: f64) -> f64 {
    let cinetica: f64 = corpos
        .iter()
        .map(|c| 0.5 * c.massa * (c.vx * c.vx + c.vy * c.vy))
        .sum();
    let mut potencial = 0.0;
    for i in 0..corpos.len() {
        for j in (i + 1)..corpos.len() {
            let dx = corpos[j].x - corpos[i].x;
            let dy = corpos[j].y - corpos[i].y;
            let dist = (dx * dx + dy * dy + SUAVIZACAO * SUAVIZACAO).sqrt();
            potencial -= gravidade * corpos[i].massa * corpos[j].massa / dist;
        }
    }
    cinetica + potencial
}

/// Roda a simulação de brinquedo inteira (determinística na semente).
pub fn simular(p: &Parametros) -> Result<Resultado, String> {
    p.validar()?;
    let mut corpos = corpos_iniciais(p);
    let energia_inicial = energia(&corpos, p.gravidade);
    let n = corpos.len();
    let mut ax = vec![0.0f64; n];
    let mut ay = vec![0.0f64; n];
    for _ in 0..p.passos {
        for i in 0..n {
            let (mut fx, mut fy) = (0.0, 0.0);
            for j in 0..n {
                if i == j {
                    continue;
                }
                let dx = corpos[j].x - corpos[i].x;
                let dy = corpos[j].y - corpos[i].y;
                let d2 = dx * dx + dy * dy + SUAVIZACAO * SUAVIZACAO;
                let inv = p.gravidade * corpos[j].massa / (d2 * d2.sqrt());
                fx += dx * inv;
                fy += dy * inv;
            }
            ax[i] = fx;
            ay[i] = fy;
        }
        let escala = 1.0 + p.expansao;
        for i in 0..n {
            corpos[i].vx += ax[i] * DT;
            corpos[i].vy += ay[i] * DT;
            corpos[i].x = (corpos[i].x + corpos[i].vx * DT) * escala;
            corpos[i].y = (corpos[i].y + corpos[i].vy * DT) * escala;
        }
    }
    let energia_final = energia(&corpos, p.gravidade);
    let momento_angular: f64 = corpos
        .iter()
        .map(|c| c.massa * (c.x * c.vy - c.y * c.vx))
        .sum();
    let raios: Vec<f64> = corpos.iter().map(|c| (c.x * c.x + c.y * c.y).sqrt()).collect();
    let raio_medio = raios.iter().sum::<f64>() / n as f64;
    let raio_maximo = raios.iter().cloned().fold(0.0f64, f64::max);
    // Aglomerados por ligação simples (distância < 1,5), BFS.
    let mut visto = vec![false; n];
    let (mut aglomerados, mut maior) = (0usize, 0usize);
    for inicio in 0..n {
        if visto[inicio] {
            continue;
        }
        aglomerados += 1;
        let mut tamanho = 0usize;
        let mut pilha = vec![inicio];
        visto[inicio] = true;
        while let Some(i) = pilha.pop() {
            tamanho += 1;
            for j in 0..n {
                if !visto[j] {
                    let dx = corpos[j].x - corpos[i].x;
                    let dy = corpos[j].y - corpos[i].y;
                    if dx * dx + dy * dy < 2.25 {
                        visto[j] = true;
                        pilha.push(j);
                    }
                }
            }
        }
        maior = maior.max(tamanho);
    }
    Ok(Resultado {
        parametros: *p,
        corpos,
        energia_inicial,
        energia_final,
        momento_angular,
        raio_medio,
        raio_maximo,
        aglomerados,
        maior_aglomerado: maior,
        custo: custo(p, p.detalhe),
    })
}

/// Formata com vírgula decimal (pt-BR), casas fixas.
pub fn fmt(v: f64, casas: usize) -> String {
    format!("{:.*}", casas, v).replace('.', ",")
}

/// Inteiro com separador de milhar pt-BR (ponto).
pub fn fmt_int(v: u64) -> String {
    let s = v.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

fn linha_custo(p: &Parametros, detalhe: usize) -> String {
    let nivel = &NIVEIS[detalhe];
    let c = custo(p, detalhe);
    format!(
        "  nível {} {:<16} representa {:>10} entidades · {:>14} operações · memória {} bytes · ~{} s estimados",
        detalhe,
        nivel.nome,
        fmt_int(c.entidades_representadas),
        fmt_int(c.operacoes),
        fmt_int(c.memoria_bytes),
        fmt(c.segundos_estimados, 3),
    )
}

/// Tabela de custo dos quatro níveis para os parâmetros dados.
pub fn relatorio_niveis(p: &Parametros) -> String {
    let mut out = format!(
        "Custo do detalhe — {} corpos × {} passos (estimativa de ordem de grandeza,\n~80 milhões de interações simples/s; detalhe não simula cada subentidade):\n",
        p.particulas, p.passos
    );
    for d in 0..4 {
        out.push_str(&linha_custo(p, d));
        out.push('\n');
        out.push_str(&format!("      {}\n", NIVEIS[d].descricao));
    }
    out
}

/// Relatório textual de uma simulação (demo e comando principal).
pub fn relatorio(r: &Resultado) -> String {
    let p = &r.parametros;
    let nivel = &NIVEIS[p.detalhe];
    let deriva = if r.energia_inicial != 0.0 {
        (r.energia_final - r.energia_inicial) / r.energia_inicial.abs() * 100.0
    } else {
        0.0
    };
    format!(
        "ARA 995 · Simulação de Universos — esfera armilar de brinquedo\n\
         SIMULAÇÃO DE BRINQUEDO (didática, rotulada): partículas/galáxias simplificadas\n\
         em 2D, unidades arbitrárias. Não é cosmologia nem previsão física.\n\n\
         semente {} · {} corpos · {} passos · detalhe {} ({}) · expansão {} /passo · gravidade {}\n\
         entidades representadas neste nível: {} (subentidades resumidas, não simuladas uma a uma)\n\n\
         energia inicial {} → final {} (deriva {}%)\n\
         momento angular total {}\n\
         raio médio {} · raio máximo {}\n\
         aglomerados (ligação < 1,5): {} · maior aglomerado: {} corpos\n\n\
         custo estimado deste nível: {} operações · {} bytes de metadados · ~{} s\n\
         (estimativa de ordem de grandeza: ~80 milhões de interações simples/s)\n\n\
         {}",
        p.semente,
        p.particulas,
        p.passos,
        p.detalhe,
        nivel.nome,
        fmt(p.expansao, 4),
        fmt(p.gravidade, 2),
        fmt_int(r.custo.entidades_representadas),
        fmt(r.energia_inicial, 4),
        fmt(r.energia_final, 4),
        fmt(deriva, 2),
        fmt(r.momento_angular, 4),
        fmt(r.raio_medio, 3),
        fmt(r.raio_maximo, 3),
        r.aglomerados,
        r.maior_aglomerado,
        fmt_int(r.custo.operacoes),
        fmt_int(r.custo.memoria_bytes),
        fmt(r.custo.segundos_estimados, 3),
        relatorio_niveis(p),
    )
}

pub fn relatorio_demo() -> String {
    let r = simular(&Parametros::demo()).expect("demo válida");
    format!(
        "{}\nData de referência fixa da demo: 2026-12-16 · dados fictícios, offline.\n",
        relatorio(&r)
    )
}
