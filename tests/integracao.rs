//! Testes do ARA 819 · Moda: núcleo, demo determinística e servidor.

use ara819::grafico::grafico_svg;
use ara819::nucleo::*;
use ara819::web::responder;

#[test]
fn hsl_vira_hex_conhecido() {
    assert_eq!(hsl_para_hex(0.0, 1.0, 0.5), "#FF0000");
    assert_eq!(hsl_para_hex(120.0, 1.0, 0.25), "#008000");
    assert_eq!(hsl_para_hex(360.0, 1.0, 0.5), "#FF0000");
}

#[test]
fn tema_conhecido_tem_matiz_fixo_e_desconhecido_e_estavel() {
    assert_eq!(matiz_do_tema("cerrado ao entardecer"), 24.0);
    assert_eq!(matiz_do_tema("Oceano profundo"), 202.0);
    assert_eq!(matiz_do_tema("tema inventado xyz"), matiz_do_tema("tema inventado xyz"));
}

#[test]
fn harmonias_tem_cinco_cores_e_relacoes_certas() {
    let comp = paleta(24.0, "complementar");
    assert_eq!(comp.len(), 5);
    assert_eq!(distancia_matiz(comp[0].matiz, comp[2].matiz), 180.0);
    let tri = paleta(24.0, "triade");
    assert_eq!(distancia_matiz(tri[0].matiz, tri[1].matiz), 120.0);
    let mono = paleta(24.0, "monocromatica");
    assert!(mono.iter().all(|c| c.matiz == 24.0));
    assert!(mono[0].luz < mono[4].luz);
    let ana = paleta(24.0, "analoga");
    assert!(ana.iter().all(|c| distancia_matiz(c.matiz, 24.0) <= 32.0 || c.nome == "neutro quente"));
}

#[test]
fn colecao_demo_e_a_do_readme() {
    let c = colecao("cerrado ao entardecer", "analoga", "verao");
    assert_eq!(c.matiz_base, 24.0);
    assert_eq!(c.paleta.len(), 5);
    assert_eq!(c.pecas.len(), 8);
    assert_eq!(c.tecidos[0], "linho");
    assert_eq!(c.pecas[0].nome, "Vestido envelope");
    for cor in &c.paleta {
        assert_eq!(cor.hex.len(), 7);
        assert!(cor.hex.starts_with('#'));
    }
}

#[test]
fn nota_de_cor_premia_analogas_e_complementares() {
    assert!(nota_cor(24.0, 40.0) > 9.0);
    assert!(nota_cor(24.0, 204.0) > 9.0);
    assert!(nota_cor(24.0, 114.0) < 4.0);
    assert_eq!(distancia_matiz(350.0, 10.0), 20.0);
}

#[test]
fn look_de_almoco_e_festa_respeitam_formalidade() {
    let almoco = montar_look("almoco");
    assert!(almoco.pecas.len() >= 3);
    assert!(almoco.nota > 5.0);
    assert!(almoco.pecas.iter().any(|p| p.categoria == "pe"));
    assert!(almoco.pecas.iter().any(|p| p.categoria == "acessorio"));
    let festa = montar_look("festa");
    let media: f64 = festa.pecas.iter().map(|p| p.formalidade as f64).sum::<f64>()
        / festa.pecas.len() as f64;
    assert!(media >= 4.0, "look de festa formal demais: média {}", media);
    // determinístico
    assert_eq!(montar_look("almoco").pecas, almoco.pecas);
}

#[test]
fn gradacao_sobe_de_p_para_gg() {
    let p = medidas("P").unwrap();
    let m = medidas("M").unwrap();
    let gg = medidas("GG").unwrap();
    assert_eq!((p.busto, m.busto, gg.busto), (88.0, 92.0, 100.0));
    assert_eq!((p.cintura, m.cintura, gg.cintura), (70.0, 74.0, 82.0));
    assert_eq!(gg.manga - p.manga, 4.5);
    assert!(medidas("XGG").is_none());
}

#[test]
fn ficha_do_vestido_bate_com_a_demo() {
    let f = ficha("vestido", "linho", 1.40, 68.0, 35.0);
    assert!((f.metragem_m - 2.4).abs() < 1e-9);
    assert!((f.custo_tecido - 163.20).abs() < 1e-9);
    assert_eq!(f.minutos_costura, 240);
    assert!((f.custo_mao_de_obra - 140.0).abs() < 1e-9);
    assert!((f.custo_total - 321.20).abs() < 1e-9);
    assert!((f.preco_sugerido - 706.64).abs() < 1e-9);
    assert_eq!(f.grade.len(), 4);
}

#[test]
fn tecido_estreito_pede_mais_metragem() {
    let largo = ficha("saia", "viscose", 1.40, 40.0, 35.0);
    let estreito = ficha("saia", "viscose", 0.70, 40.0, 35.0);
    assert!((estreito.metragem_m - largo.metragem_m * 2.0).abs() < 1e-9);
}

#[test]
fn moodboard_e_grafico_sao_svg_deterministicos() {
    let c = colecao("cerrado ao entardecer", "analoga", "verao");
    let mb = moodboard_svg(&c);
    assert!(mb.starts_with("<svg"));
    assert!(mb.contains(&c.paleta[0].hex));
    assert_eq!(mb, moodboard_svg(&c));
    let g = grafico_svg();
    assert!(g.contains("grade de tamanhos") || g.contains("gradação"));
    assert!(g.contains(&c.paleta[0].hex));
    assert_eq!(g, grafico_svg());
}

#[test]
fn demo_e_deterministica_e_tem_os_valores_chave() {
    let d = demo_texto();
    assert_eq!(d, demo_texto());
    assert!(d.contains("cerrado ao entardecer"));
    assert!(d.contains("matiz-base 24°"));
    assert!(d.contains("custo total R$ 321,20"));
    assert!(d.contains("preço sugerido R$ 706,64"));
    assert!(d.contains("P 88/70/96"));
    assert!(d.contains("GG 100/82/108"));
}

#[test]
fn servidor_responde_health_e_rotas_do_dominio() {
    let (status, _, corpo) = responder("GET", "/api/health");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ara819\""));
    let (status, tipo, corpo) = responder("GET", "/");
    assert_eq!(status, 200);
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("manequim") || corpo.contains("Manequim"));
    let (status, _, corpo) = responder("GET", "/api/colecao?tema=oceano&harmonia=complementar");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"matiz_base\":202"));
    let (status, _, corpo) = responder("GET", "/api/look?ocasiao=festa");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ocasiao\":\"festa\""));
    let (status, _, corpo) = responder("GET", "/api/ficha?peca=vestido&preco=68");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"custo_total\":321.20"));
    assert_eq!(responder("GET", "/nada").0, 404);
    assert_eq!(responder("POST", "/api/health").0, 405);
}
