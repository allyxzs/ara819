//! grafico.svg do ARA 819: paleta da coleção demo + grade de tamanhos
//! (gradação P/M/G/GG), gerado pelo próprio código, byte a byte estável.

use crate::nucleo::{colecao, escapar, fmt1, medidas, nome_da_cor, TAMANHOS};

pub fn grafico_svg() -> String {
    let c = colecao("cerrado ao entardecer", "analoga", "verao");
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#fbf6ea\"/>\n");
    // fita métrica no topo
    s.push_str("<rect x=\"0\" y=\"0\" width=\"820\" height=\"26\" fill=\"#f7d774\"/>\n");
    for i in 0..=82 {
        let x = i * 10;
        let alt = if i % 10 == 0 { 16 } else if i % 5 == 0 { 11 } else { 7 };
        s.push_str(&format!("<line x1=\"{x}\" y1=\"26\" x2=\"{x}\" y2=\"{}\" stroke=\"#8a6d1f\" stroke-width=\"1\"/>\n", 26 - alt));
        if i % 10 == 0 && i > 0 {
            s.push_str(&format!("<text x=\"{}\" y=\"12\" font-family=\"monospace\" font-size=\"9\" fill=\"#8a6d1f\">{}</text>\n", x - 4, i));
        }
    }
    s.push_str("<text x=\"36\" y=\"66\" font-family=\"Georgia,serif\" font-size=\"26\" fill=\"#3a2a1c\">ARA 819 · Moda — coleção “cerrado ao entardecer”</text>\n");
    s.push_str("<text x=\"36\" y=\"92\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#7a5c3e\">paleta análoga (matiz-base 24°) e grade de tamanhos com gradação</text>\n");
    // retalhos da paleta
    for (i, cor) in c.paleta.iter().enumerate() {
        let x = 36 + i as i32 * 118;
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"112\" width=\"104\" height=\"104\" fill=\"{}\" stroke=\"#3a2a1c\" stroke-width=\"1\" stroke-dasharray=\"5 4\"/>\n",
            cor.hex
        ));
        s.push_str(&format!(
            "<text x=\"{x}\" y=\"238\" font-family=\"monospace\" font-size=\"13\" fill=\"#3a2a1c\">{}</text>\n<text x=\"{x}\" y=\"256\" font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#7a5c3e\">{} · {}°</text>\n",
            cor.hex,
            escapar(&cor.nome),
            cor.matiz as i64
        ));
        let _ = nome_da_cor(cor.matiz);
    }
    // tabela de gradação como molde de papel
    s.push_str("<g font-family=\"monospace\" font-size=\"14\" fill=\"#3a2a1c\">\n");
    s.push_str("<rect x=\"36\" y=\"282\" width=\"748\" height=\"140\" fill=\"#fffdf6\" stroke=\"#c9a86a\" stroke-dasharray=\"7 5\"/>\n");
    let colunas = ["tamanho", "busto", "cintura", "quadril", "comprimento", "manga"];
    for (j, col) in colunas.iter().enumerate() {
        s.push_str(&format!("<text x=\"{}\" y=\"310\" font-weight=\"bold\">{}</text>\n", 56 + j * 124, col));
    }
    for (i, t) in TAMANHOS.iter().enumerate() {
        let m = medidas(t).unwrap();
        let y = 338 + i * 22;
        let valores = [
            t.to_string(),
            format!("{} cm", fmt1(m.busto)),
            format!("{} cm", fmt1(m.cintura)),
            format!("{} cm", fmt1(m.quadril)),
            format!("{} cm", fmt1(m.comprimento)),
            format!("{} cm", fmt1(m.manga)),
        ];
        for (j, v) in valores.iter().enumerate() {
            s.push_str(&format!("<text x=\"{}\" y=\"{y}\">{}</text>\n", 56 + j * 124, v));
        }
    }
    s.push_str("</g>\n<text x=\"36\" y=\"448\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#7a5c3e\">gradação: busto/cintura/quadril ±4 cm · comprimento ±2 cm · manga ±1,5 cm por tamanho (base M)</text>\n</svg>\n");
    s
}
