//! CLI do ARA 819 · Moda: demo, grafico, serve, colecao, look, ficha.

use std::process::ExitCode;

use ara819::grafico::grafico_svg;
use ara819::nucleo::{colecao, demo_texto, ficha, fmt1, fmt2, montar_look, moodboard_svg, nome_da_cor};
use ara819::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 819 · Moda — coleções, looks e direção de estilo
Ateliê local em português: paleta por harmonia, look por ocasião,
ficha técnica com gradação, metragem e custo. Sem rede, sem nuvem.

Uso:
  ara819 demo                    demonstração fixa (offline, determinística)
  ara819 colecao [opções]        coleção a partir de um tema
  ara819 look [opções]           monta um look para a ocasião
  ara819 ficha [opções]          ficha técnica, grade e custo da peça
  ara819 grafico [caminho]       gera o SVG (padrão: assets/grafico.svg)
  ara819 serve [porta]           ateliê em http://127.0.0.1:8190/
  ara819 help                    esta ajuda

Opções:
  colecao: --tema \"...\" --harmonia analoga|complementar|triade|monocromatica
           --estacao verao|meia-estacao|inverno --moodboard caminho.svg
  look:    --ocasiao almoco|trabalho|passeio|jantar|festa|formatura|praia
  ficha:   --peca vestido|camisa|calca|saia|blazer|blusa|short|macacao
           --tecido linho --largura 1,40 --preco 68 --hora 35

Exemplos:
  ara819 colecao --tema \"oceano\" --harmonia complementar --estacao verao
  ara819 look --ocasiao festa
  ara819 ficha --peca vestido --tecido linho --preco 68

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1.
Sem crates externas — só a stdlib do Rust.";

fn opcao(args: &[String], nome: &str, padrao: &str) -> String {
    args.windows(2)
        .find(|w| w[0] == nome)
        .map(|w| w[1].clone())
        .unwrap_or_else(|| padrao.to_string())
}

fn numero(args: &[String], nome: &str, padrao: f64) -> f64 {
    opcao(args, nome, "")
        .replace(',', ".")
        .parse::<f64>()
        .unwrap_or(padrao)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "demo" => {
            print!("{}", demo_texto());
            ExitCode::SUCCESS
        }
        "colecao" => {
            let c = colecao(
                &opcao(&args, "--tema", "cerrado ao entardecer"),
                &opcao(&args, "--harmonia", "analoga"),
                &opcao(&args, "--estacao", "verao"),
            );
            println!(
                "Coleção “{}” · harmonia {} · {} · matiz-base {}°",
                c.tema, c.harmonia, c.estacao, c.matiz_base as i64
            );
            for cor in &c.paleta {
                println!("  {}  {} ({}, {}°)", cor.hex, cor.nome, nome_da_cor(cor.matiz), cor.matiz as i64);
            }
            println!("Tecidos: {}", c.tecidos.join(", "));
            println!("Aviamentos: {}", c.aviamentos.join(", "));
            for p in &c.pecas {
                println!("  {} — {} em {}", p.nome, c.paleta[p.cor].hex, p.tecido);
            }
            let mood = opcao(&args, "--moodboard", "");
            if !mood.is_empty() {
                match std::fs::write(&mood, moodboard_svg(&c)) {
                    Ok(()) => println!("Moodboard salvo em {}", mood),
                    Err(e) => {
                        eprintln!("não consegui salvar o moodboard: {}", e);
                        return ExitCode::FAILURE;
                    }
                }
            }
            ExitCode::SUCCESS
        }
        "look" => {
            let look = montar_look(&opcao(&args, "--ocasiao", "almoco"));
            println!("Look para {} (nota de cor {} de 10):", look.ocasiao, fmt1(look.nota));
            for p in &look.pecas {
                println!("  {} · {} · formalidade {}", p.nome, p.categoria, p.formalidade);
            }
            for m in &look.motivos {
                println!("  · {}", m);
            }
            ExitCode::SUCCESS
        }
        "ficha" => {
            let f = ficha(
                &opcao(&args, "--peca", "vestido"),
                &opcao(&args, "--tecido", "linho"),
                numero(&args, "--largura", 1.40),
                numero(&args, "--preco", 68.0),
                numero(&args, "--hora", 35.0),
            );
            println!(
                "Ficha técnica: {} de {} (largura {} m, R$ {}/m)",
                f.peca,
                f.tecido,
                fmt2(f.largura_tecido_m),
                fmt2(f.preco_tecido_m)
            );
            println!(
                "  metragem {} m · tecido R$ {} · aviamentos R$ {} · costura {} min (R$ {})",
                fmt2(f.metragem_m),
                fmt2(f.custo_tecido),
                fmt2(f.custo_aviamentos),
                f.minutos_costura,
                fmt2(f.custo_mao_de_obra)
            );
            println!(
                "  custo total R$ {} · preço sugerido R$ {}",
                fmt2(f.custo_total),
                fmt2(f.preco_sugerido)
            );
            println!("  grade (cm):  tamanho  busto  cintura  quadril  comprimento  manga");
            for m in &f.grade {
                println!(
                    "               {:<8} {:>5}  {:>7}  {:>7}  {:>11}  {:>5}",
                    m.tamanho,
                    fmt1(m.busto),
                    fmt1(m.cintura),
                    fmt1(m.quadril),
                    fmt1(m.comprimento),
                    fmt1(m.manga)
                );
            }
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("Gráfico salvo em {}", caminho);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui salvar o gráfico: {}", e);
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o ateliê na porta {}: {}", porta, e);
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "version" => {
            println!("ara819 1.0.0");
            ExitCode::SUCCESS
        }
        "help" | "--help" | "-h" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA);
            ExitCode::FAILURE
        }
    }
}
