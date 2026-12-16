//! Testes de integração do ARA 995: núcleo, custo, JSON, API e esfera.

use ara995::grafico::grafico_svg;
use ara995::json::{campo_numero, demo_json, parametros_de_json, resultado_json};
use ara995::universo::{
    custo, fmt, fmt_int, relatorio_demo, relatorio_niveis, simular, Parametros, NIVEIS,
};
use ara995::web::{pagina, rotear};

fn perto(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() < tol
}

#[test]
fn demo_ancoras() {
    let r = simular(&Parametros::demo()).unwrap();
    assert_eq!(r.corpos.len(), 48);
    assert_eq!(r.parametros.detalhe, 1);
    // 48 corpos × 120 subentidades do nível galáxia.
    assert_eq!(r.custo.entidades_representadas, 5760);
    // 48×47×120×8 (fator do nível 1).
    assert_eq!(r.custo.operacoes, 2_165_760);
    assert_eq!(r.custo.memoria_bytes, 48 * 96);
    assert!(r.raio_maximo >= r.raio_medio && r.raio_medio > 0.0);
    assert!(r.aglomerados >= 1 && r.maior_aglomerado >= 1);
    assert!(r.maior_aglomerado <= 48);
    assert!(r.energia_inicial.is_finite() && r.energia_final.is_finite());
}

#[test]
fn deterministico_na_semente() {
    let a = simular(&Parametros::demo()).unwrap();
    let b = simular(&Parametros::demo()).unwrap();
    assert_eq!(a.corpos[0].x, b.corpos[0].x);
    assert_eq!(a.corpos[47].y, b.corpos[47].y);
    assert_eq!(a.energia_final, b.energia_final);
    // Outra semente, outro universo.
    let mut p = Parametros::demo();
    p.semente = 996;
    let c = simular(&p).unwrap();
    assert!((a.corpos[0].x - c.corpos[0].x).abs() > 1e-9);
}

#[test]
fn zero_passos_mantem_estado_inicial() {
    let mut p = Parametros::demo();
    p.passos = 0;
    let r = simular(&p).unwrap();
    assert!(perto(r.energia_inicial, r.energia_final, 1e-12));
    assert_eq!(r.custo.operacoes, 0);
    assert_eq!(r.custo.segundos_estimados, 0.0);
}

#[test]
fn sem_gravidade_sem_expansao_voa_reto() {
    let mut p = Parametros::demo();
    p.gravidade = 0.0;
    p.expansao = 0.0;
    p.passos = 50;
    let r = simular(&p).unwrap();
    // Sem forças, a energia (só cinética) se conserva exatamente.
    assert!(perto(r.energia_inicial, r.energia_final, 1e-9));
}

#[test]
fn expansao_afasta_os_corpos() {
    let mut sem = Parametros::demo();
    sem.expansao = 0.0;
    sem.gravidade = 0.0;
    let mut com = sem;
    com.expansao = 0.01;
    let a = simular(&sem).unwrap();
    let b = simular(&com).unwrap();
    assert!(b.raio_medio > a.raio_medio);
}

#[test]
fn validacao_de_parametros() {
    let mut p = Parametros::demo();
    p.particulas = 1;
    assert!(simular(&p).unwrap_err().contains("particulas"));
    p = Parametros::demo();
    p.particulas = 401;
    assert!(simular(&p).is_err());
    p = Parametros::demo();
    p.passos = 5001;
    assert!(simular(&p).unwrap_err().contains("passos"));
    p = Parametros::demo();
    p.detalhe = 4;
    assert!(simular(&p).unwrap_err().contains("detalhe"));
    p = Parametros::demo();
    p.expansao = -0.1;
    assert!(simular(&p).is_err());
    p = Parametros::demo();
    p.gravidade = f64::NAN;
    assert!(simular(&p).is_err());
}

#[test]
fn custo_cresce_com_o_detalhe() {
    let p = Parametros::demo();
    let custos: Vec<_> = (0..4).map(|d| custo(&p, d)).collect();
    for par in custos.windows(2) {
        assert!(par[1].operacoes > par[0].operacoes);
        assert!(par[1].entidades_representadas > par[0].entidades_representadas);
        assert!(par[1].memoria_bytes > par[0].memoria_bytes);
        assert!(par[1].segundos_estimados > par[0].segundos_estimados);
    }
    // Nível 3 custa 512× o nível 0; nível 0 é a conta crua N(N−1)×passos.
    assert_eq!(custos[0].operacoes, 48 * 47 * 120);
    assert_eq!(custos[3].operacoes, custos[0].operacoes * 512);
    assert_eq!(NIVEIS[3].nome, "planeta");
    assert_eq!(NIVEIS[0].subentidades, 1);
}

#[test]
fn json_do_exemplo_e_erros() {
    let texto = std::fs::read_to_string("exemplo/universo.json").unwrap();
    let p = parametros_de_json(&texto).unwrap();
    assert_eq!(p, Parametros::demo());
    // Campo ausente cai no padrão da demo.
    let p2 = parametros_de_json("{\"particulas\": 10}").unwrap();
    assert_eq!(p2.particulas, 10);
    assert_eq!(p2.semente, 995);
    // Erros nomeados.
    assert!(parametros_de_json("não é json").is_err());
    assert!(parametros_de_json("{\"particulas\": \"muitas\"}").is_err());
    assert!(parametros_de_json("{\"particulas\": 2.5}").is_err());
    assert!(parametros_de_json("{\"detalhe\": 9}").is_err());
    assert!(parametros_de_json("{\"semente\": -1}").is_err());
    assert_eq!(campo_numero("{\"expansao\": 0.002}", "expansao"), Some(0.002));
    assert_eq!(campo_numero("{}", "expansao"), None);
}

#[test]
fn relatorios_rotulam_o_brinquedo() {
    let demo = relatorio_demo();
    assert!(demo.contains("SIMULAÇÃO DE BRINQUEDO"));
    assert!(demo.contains("Não é cosmologia"));
    assert!(demo.contains("5.760"));
    assert!(demo.contains("2026-12-16"));
    let niveis = relatorio_niveis(&Parametros::demo());
    for nome in ["partícula", "galáxia", "sistema estelar", "planeta"] {
        assert!(niveis.contains(nome), "faltou {}", nome);
    }
    assert_eq!(fmt(1.5, 2), "1,50");
    assert_eq!(fmt_int(2_165_760), "2.165.760");
    assert_eq!(fmt_int(48), "48");
}

#[test]
fn grafico_deterministico_e_completo() {
    let a = grafico_svg();
    let b = grafico_svg();
    assert_eq!(a, b);
    assert!(a.starts_with("<svg"));
    assert!(a.contains("ARA 995"));
    assert!(a.contains("não é cosmologia"));
    // Um círculo por corpo da demo, mais os anéis e o centro.
    assert!(a.matches("<circle").count() >= 48);
    for d in 0..4 {
        assert!(a.contains(&format!("nível {}", d)));
    }
}

#[test]
fn api_health_demo_e_post() {
    let (status, tipo, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("application/json"));
    assert!(corpo.contains("\"agente\":\"ara995\""));
    assert!(corpo.contains("\"porta\":9950"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"brinquedo\":true"));
    assert!(corpo.contains("\"entidades_representadas\":5760"));
    assert_eq!(corpo, demo_json());

    let (status, _, corpo) = rotear(
        "POST",
        "/api/simular",
        "{\"semente\":7,\"particulas\":10,\"passos\":20,\"detalhe\":3}",
    );
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"nome_detalhe\":\"planeta\""));
    assert!(corpo.contains("\"entidades_representadas\":52000"));

    // POST inválido e rota inexistente.
    let (status, _, corpo) = rotear("POST", "/api/simular", "{\"detalhe\":9}");
    assert_eq!(status, "400 Bad Request");
    assert!(corpo.contains("erro"));
    assert_eq!(rotear("GET", "/nada", "").0, "404 Not Found");
    assert_eq!(rotear("DELETE", "/api/demo", "").0, "405 Method Not Allowed");
}

#[test]
fn resultado_json_tem_corpos_e_niveis() {
    let r = simular(&Parametros::demo()).unwrap();
    let j = resultado_json(&r);
    assert_eq!(j.matches("\"massa\"").count(), 48);
    assert_eq!(j.matches("\"segundos_estimados\"").count(), 5); // custo + 4 níveis
    assert!(j.contains("\"aglomerados\""));
}

#[test]
fn pagina_e_esfera_armilar() {
    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("text/html"));
    assert_eq!(corpo, pagina());
    assert!(corpo.contains("Simulação de Universos"));
    assert!(corpo.contains("esfera armilar") || corpo.contains("Esfera armilar"));
    assert!(corpo.contains("simulação de brinquedo rotulada"));
    assert!(corpo.contains("/api/simular"));
    assert!(corpo.contains("127.0.0.1:9950"));
    // Nada de CDN ou fonte externa.
    assert!(!corpo.contains("http://") && !corpo.contains("https://"));
}
