//! CLI do ARA 995 · Simulação de Universos: demo, simular, niveis,
//! grafico, serve, --version/--help.

use std::process::ExitCode;

use ara995::grafico::grafico_svg;
use ara995::json::parametros_de_json;
use ara995::universo::{relatorio, relatorio_demo, relatorio_niveis, simular, Parametros};
use ara995::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara995 1.0.0";

const AJUDA: &str = "\
ARA 995 · Simulação de Universos — mundos inteiros em detalhe crescente
Universo DE BRINQUEDO rotulado: partículas/galáxias simplificadas em 2D,
níveis de detalhe (partícula → galáxia → sistema estelar → planeta) e
custo computacional estimado. Não é cosmologia nem previsão física.

Uso:
  ara995 demo                     demonstração fixa (semente 995, 48 corpos)
  ara995 simular [arquivo.json]   simula com os parâmetros do JSON
                                  (padrão: exemplo/universo.json se existir,
                                  senão os parâmetros da demo)
  ara995 niveis [arquivo.json]    tabela de custo dos 4 níveis de detalhe
  ara995 grafico [saida.svg]      esfera armilar em SVG (padrão: assets/grafico.svg)
  ara995 serve [porta]            esfera interativa em http://127.0.0.1:9950/
  ara995 --version                versão
  ara995 --help                   esta ajuda

Formato do arquivo JSON (campos ausentes usam os valores da demo):
  {\"semente\": 995, \"particulas\": 48, \"passos\": 120, \"detalhe\": 1,
   \"expansao\": 0.002, \"gravidade\": 1.0}
  particulas 2..=400 · passos 0..=5000 · detalhe 0..=3
  expansao 0..=0,1 por passo · gravidade 0..=10 (unidades do brinquedo)

Exemplos:
  ara995 simular exemplo/universo.json
  ara995 niveis exemplo/universo.json

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn carregar(arquivo: Option<&String>) -> Result<Parametros, String> {
    match arquivo {
        None => Ok(Parametros::demo()),
        Some(caminho) => {
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não consegui ler '{}': {}", caminho, e))?;
            parametros_de_json(&texto)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = if args.is_empty() { &[][..] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio_demo());
            ExitCode::SUCCESS
        }
        "simular" | "niveis" => {
            let p = match carregar(resto.first()) {
                Ok(p) => p,
                Err(e) => return erro(&e),
            };
            if comando == "niveis" {
                print!("{}", relatorio_niveis(&p));
                return ExitCode::SUCCESS;
            }
            match simular(&p) {
                Ok(r) => {
                    print!("{}", relatorio(&r));
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "grafico" => {
            let saida = resto
                .first()
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&saida, grafico_svg()) {
                Ok(()) => {
                    println!("esfera armilar gravada em {}", saida);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não consegui gravar '{}': {}", saida, e)),
            }
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        outro => erro(&format!(
            "comando desconhecido: '{}' (tente ara995 --help)",
            outro
        )),
    }
}
