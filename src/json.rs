//! JSON mínimo escrito à mão (sem crates): serialização da API e
//! leitura dos campos numéricos do arquivo de exemplo e dos POSTs.

use crate::universo::{custo, Parametros, Resultado, NIVEIS};

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Lê um campo numérico de um objeto JSON simples: `"campo": 1.5`.
pub fn campo_numero(corpo: &str, campo: &str) -> Option<f64> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(resto.len());
    if fim == 0 {
        return None;
    }
    resto[..fim].parse::<f64>().ok()
}

/// Parâmetros a partir de JSON: campos ausentes caem nos da demo;
/// campo presente mas inválido é erro nomeado.
pub fn parametros_de_json(texto: &str) -> Result<Parametros, String> {
    if !texto.trim_start().starts_with('{') {
        return Err("esperado um objeto JSON { ... } com os parâmetros".to_string());
    }
    let mut p = Parametros::demo();
    let inteiro = |campo: &str| -> Result<Option<i64>, String> {
        match campo_numero(texto, campo) {
            None => {
                if texto.contains(&format!("\"{}\"", campo)) {
                    Err(format!("campo '{}' precisa ser um número inteiro", campo))
                } else {
                    Ok(None)
                }
            }
            Some(v) if v.fract() == 0.0 && v.abs() < 9.0e15 => Ok(Some(v as i64)),
            Some(_) => Err(format!("campo '{}' precisa ser um número inteiro", campo)),
        }
    };
    if let Some(v) = inteiro("semente")? {
        if v < 0 {
            return Err("semente não pode ser negativa".to_string());
        }
        p.semente = v as u64;
    }
    if let Some(v) = inteiro("particulas")? {
        p.particulas = v.max(0) as usize;
        if v < 0 {
            return Err("particulas não pode ser negativo".to_string());
        }
    }
    if let Some(v) = inteiro("passos")? {
        if v < 0 {
            return Err("passos não pode ser negativo".to_string());
        }
        p.passos = v as usize;
    }
    if let Some(v) = inteiro("detalhe")? {
        if v < 0 {
            return Err("detalhe não pode ser negativo".to_string());
        }
        p.detalhe = v as usize;
    }
    if let Some(v) = campo_numero(texto, "expansao") {
        p.expansao = v;
    } else if texto.contains("\"expansao\"") {
        return Err("campo 'expansao' precisa ser um número".to_string());
    }
    if let Some(v) = campo_numero(texto, "gravidade") {
        p.gravidade = v;
    } else if texto.contains("\"gravidade\"") {
        return Err("campo 'gravidade' precisa ser um número".to_string());
    }
    p.validar()?;
    Ok(p)
}

fn custo_json(p: &Parametros, detalhe: usize) -> String {
    let c = custo(p, detalhe);
    format!(
        "{{\"detalhe\":{},\"nome\":\"{}\",\"entidades_representadas\":{},\"operacoes\":{},\"memoria_bytes\":{},\"segundos_estimados\":{:.6}}}",
        detalhe,
        escapar(NIVEIS[detalhe].nome),
        c.entidades_representadas,
        c.operacoes,
        c.memoria_bytes,
        c.segundos_estimados
    )
}

/// Resultado da simulação em JSON, com os corpos finais para a esfera.
pub fn resultado_json(r: &Resultado) -> String {
    let p = &r.parametros;
    let corpos: Vec<String> = r
        .corpos
        .iter()
        .map(|c| {
            format!(
                "{{\"x\":{:.4},\"y\":{:.4},\"massa\":{:.4}}}",
                c.x, c.y, c.massa
            )
        })
        .collect();
    let niveis: Vec<String> = (0..4).map(|d| custo_json(p, d)).collect();
    format!(
        "{{\"brinquedo\":true,\"rotulo\":\"simulação de brinquedo didática, não é cosmologia\",\
         \"semente\":{},\"particulas\":{},\"passos\":{},\"detalhe\":{},\"nome_detalhe\":\"{}\",\
         \"expansao\":{},\"gravidade\":{},\"energia_inicial\":{:.6},\"energia_final\":{:.6},\
         \"momento_angular\":{:.6},\"raio_medio\":{:.6},\"raio_maximo\":{:.6},\
         \"aglomerados\":{},\"maior_aglomerado\":{},\"custo\":{},\"niveis\":[{}],\"corpos\":[{}]}}",
        p.semente,
        p.particulas,
        p.passos,
        p.detalhe,
        escapar(NIVEIS[p.detalhe].nome),
        p.expansao,
        p.gravidade,
        r.energia_inicial,
        r.energia_final,
        r.momento_angular,
        r.raio_medio,
        r.raio_maximo,
        r.aglomerados,
        r.maior_aglomerado,
        custo_json(p, p.detalhe),
        niveis.join(","),
        corpos.join(",")
    )
}

pub fn demo_json() -> String {
    let r = crate::universo::simular(&Parametros::demo()).expect("demo válida");
    resultado_json(&r)
}
