//! Núcleo do ARA 819 · Moda: coleções por tema/harmonia de cor, montador
//! de looks com regras de cor e ocasião, ficha técnica com gradação de
//! tamanhos, metragem e custo — tudo determinístico, só stdlib.

#[derive(Debug, Clone, PartialEq)]
pub struct Cor {
    pub nome: String,
    pub matiz: f64,      // 0–360
    pub saturacao: f64,  // 0–1
    pub luz: f64,        // 0–1
    pub hex: String,
}

pub fn hsl_para_hex(h: f64, s: f64, l: f64) -> String {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let f = |v: f64| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    format!("#{:02X}{:02X}{:02X}", f(r), f(g), f(b))
}

pub fn nome_da_cor(h: f64) -> &'static str {
    let h = ((h % 360.0) + 360.0) % 360.0;
    match h {
        x if x < 15.0 => "vermelho",
        x if x < 45.0 => "laranja",
        x if x < 70.0 => "amarelo",
        x if x < 160.0 => "verde",
        x if x < 200.0 => "turquesa",
        x if x < 255.0 => "azul",
        x if x < 290.0 => "violeta",
        x if x < 345.0 => "magenta",
        _ => "vermelho",
    }
}

fn cor(nome: &str, h: f64, s: f64, l: f64) -> Cor {
    Cor {
        nome: nome.to_string(),
        matiz: ((h % 360.0) + 360.0) % 360.0,
        saturacao: s,
        luz: l,
        hex: hsl_para_hex(h, s, l),
    }
}

/// Matiz-base de um tema: palavras conhecidas têm matiz próprio; qualquer
/// outro tema cai num hash estável (mesmo tema → mesma coleção, sempre).
pub fn matiz_do_tema(tema: &str) -> f64 {
    let t = tema.to_lowercase();
    let conhecidos: &[(&[&str], f64)] = &[
        (&["cerrado", "entardecer", "terra", "argila", "outono"], 24.0),
        (&["oceano", "mar", "praia", "rio"], 202.0),
        (&["floresta", "mata", "jardim", "primavera"], 138.0),
        (&["noite", "festa", "galáxia", "galaxia"], 262.0),
        (&["areia", "deserto", "trigo"], 42.0),
        (&["rosa", "flores", "cerejeira"], 332.0),
        (&["inverno", "gelo", "neve"], 210.0),
        (&["verão", "verao", "sol", "tropical"], 48.0),
    ];
    for (palavras, matiz) in conhecidos {
        if palavras.iter().any(|p| t.contains(p)) {
            return *matiz;
        }
    }
    let mut h: u32 = 2166136261;
    for b in t.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    (h % 360) as f64
}

/// Paleta de 5 cores por harmonia: análoga, complementar, tríade ou monocromática.
pub fn paleta(matiz_base: f64, harmonia: &str) -> Vec<Cor> {
    let b = matiz_base;
    match harmonia {
        "complementar" => vec![
            cor("base", b, 0.62, 0.46),
            cor("base clara", b, 0.55, 0.72),
            cor("complementar", b + 180.0, 0.60, 0.44),
            cor("complementar suave", b + 180.0, 0.42, 0.68),
            cor("neutro quente", b + 30.0, 0.18, 0.86),
        ],
        "triade" | "tríade" => vec![
            cor("base", b, 0.62, 0.46),
            cor("tríade A", b + 120.0, 0.55, 0.44),
            cor("tríade B", b + 240.0, 0.55, 0.46),
            cor("base clara", b, 0.50, 0.74),
            cor("neutro frio", b + 200.0, 0.14, 0.84),
        ],
        "monocromatica" | "monocromática" => vec![
            cor("profunda", b, 0.58, 0.26),
            cor("base", b, 0.62, 0.46),
            cor("média", b, 0.52, 0.62),
            cor("clara", b, 0.44, 0.78),
            cor("véu", b, 0.30, 0.90),
        ],
        _ => vec![
            // análoga (padrão)
            cor("base", b, 0.62, 0.46),
            cor("vizinha quente", b - 32.0, 0.66, 0.52),
            cor("vizinha fria", b + 32.0, 0.58, 0.44),
            cor("base clara", b, 0.52, 0.74),
            cor("neutro quente", b + 12.0, 0.20, 0.86),
        ],
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PecaColecao {
    pub nome: &'static str,
    pub tipo: &'static str,
    pub cor: usize, // índice na paleta
    pub tecido: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Colecao {
    pub tema: String,
    pub harmonia: String,
    pub estacao: String,
    pub matiz_base: f64,
    pub paleta: Vec<Cor>,
    pub tecidos: Vec<&'static str>,
    pub aviamentos: Vec<&'static str>,
    pub pecas: Vec<PecaColecao>,
}

pub fn colecao(tema: &str, harmonia: &str, estacao: &str) -> Colecao {
    let matiz = matiz_do_tema(tema);
    let pal = paleta(matiz, harmonia);
    let (tecidos, aviamentos): (Vec<&str>, Vec<&str>) = match estacao {
        "inverno" => (
            vec!["lã batida", "veludo cotelê", "malha encorpada", "couro sintético"],
            vec!["botões de madeira", "zíper metálico", "forro de cetim", "entretela colante"],
        ),
        "meia-estacao" | "meia-estação" => (
            vec!["sarja leve", "linho misto", "malha de algodão", "viscose"],
            vec!["botões de madrepérola", "elástico de 3 cm", "viés de algodão", "linha 120"],
        ),
        _ => (
            // verão (padrão)
            vec!["linho", "algodão voile", "viscose leve", "renda de algodão"],
            vec!["botões de coco", "elástico de 2 cm", "viés de algodão", "linha 120"],
        ),
    };
    let molde: &[(&str, &str)] = &[
        ("Vestido envelope", "vestido"),
        ("Camisa ampla", "camisa"),
        ("Calça cenoura", "calca"),
        ("Saia midi godê", "saia"),
        ("Blazer leve", "blazer"),
        ("Blusa de alcinha", "blusa"),
        ("Short de alfaiataria", "short"),
        ("Macacão pantacourt", "macacao"),
    ];
    let pecas = molde
        .iter()
        .enumerate()
        .map(|(i, (nome, tipo))| PecaColecao {
            nome,
            tipo,
            cor: i % pal.len(),
            tecido: tecidos[i % tecidos.len()],
        })
        .collect();
    Colecao {
        tema: tema.to_string(),
        harmonia: harmonia.to_string(),
        estacao: estacao.to_string(),
        matiz_base: matiz,
        paleta: pal,
        tecidos,
        aviamentos,
        pecas,
    }
}

// ---------- Montador de looks ----------

#[derive(Debug, Clone, PartialEq)]
pub struct PecaLook {
    pub nome: &'static str,
    pub categoria: &'static str, // cima, baixo, pe, acessorio, peca-unica
    pub matiz: f64,
    pub formalidade: u8, // 1 casual … 5 gala
    pub ocasioes: &'static [&'static str],
}

pub const GUARDA_ROUPA: &[PecaLook] = &[
    PecaLook { nome: "camisa de linho areia", categoria: "cima", matiz: 42.0, formalidade: 3, ocasioes: &["trabalho", "almoco", "passeio"] },
    PecaLook { nome: "blusa terracota", categoria: "cima", matiz: 18.0, formalidade: 2, ocasioes: &["passeio", "almoco"] },
    PecaLook { nome: "camiseta branca", categoria: "cima", matiz: 45.0, formalidade: 1, ocasioes: &["passeio", "esporte"] },
    PecaLook { nome: "blazer azul-marinho", categoria: "cima", matiz: 222.0, formalidade: 5, ocasioes: &["trabalho", "festa", "formatura"] },
    PecaLook { nome: "top de cetim violeta", categoria: "cima", matiz: 272.0, formalidade: 4, ocasioes: &["festa", "jantar"] },
    PecaLook { nome: "calça de alfaiataria bege", categoria: "baixo", matiz: 40.0, formalidade: 4, ocasioes: &["trabalho", "almoco", "formatura"] },
    PecaLook { nome: "jeans reto azul", categoria: "baixo", matiz: 214.0, formalidade: 2, ocasioes: &["passeio", "almoco", "trabalho"] },
    PecaLook { nome: "saia midi verde", categoria: "baixo", matiz: 145.0, formalidade: 3, ocasioes: &["almoco", "passeio", "jantar"] },
    PecaLook { nome: "short de linho cru", categoria: "baixo", matiz: 44.0, formalidade: 1, ocasioes: &["passeio", "praia"] },
    PecaLook { nome: "calça social preta", categoria: "baixo", matiz: 240.0, formalidade: 5, ocasioes: &["trabalho", "festa", "formatura"] },
    PecaLook { nome: "vestido longo magenta", categoria: "peca-unica", matiz: 328.0, formalidade: 5, ocasioes: &["festa", "formatura", "jantar"] },
    PecaLook { nome: "vestido curto floral", categoria: "peca-unica", matiz: 95.0, formalidade: 2, ocasioes: &["passeio", "almoco", "praia"] },
    PecaLook { nome: "mocassim de couro marrom", categoria: "pe", matiz: 26.0, formalidade: 4, ocasioes: &["trabalho", "almoco", "formatura"] },
    PecaLook { nome: "tênis branco", categoria: "pe", matiz: 45.0, formalidade: 1, ocasioes: &["passeio", "esporte", "praia"] },
    PecaLook { nome: "sandália de salto dourada", categoria: "pe", matiz: 46.0, formalidade: 5, ocasioes: &["festa", "formatura", "jantar"] },
    PecaLook { nome: "sapatilha nude", categoria: "pe", matiz: 30.0, formalidade: 3, ocasioes: &["trabalho", "almoco", "passeio"] },
    PecaLook { nome: "brinco de argola dourado", categoria: "acessorio", matiz: 46.0, formalidade: 4, ocasioes: &["festa", "jantar", "almoco", "formatura"] },
    PecaLook { nome: "lenço estampado turquesa", categoria: "acessorio", matiz: 186.0, formalidade: 2, ocasioes: &["passeio", "almoco", "praia"] },
    PecaLook { nome: "relógio de pulseira marrom", categoria: "acessorio", matiz: 28.0, formalidade: 3, ocasioes: &["trabalho", "almoco"] },
];

pub fn formalidade_da_ocasiao(ocasiao: &str) -> u8 {
    match ocasiao {
        "festa" | "formatura" => 5,
        "jantar" => 4,
        "trabalho" => 4,
        "almoco" | "almoço" => 3,
        "praia" | "esporte" => 1,
        _ => 2, // passeio e demais
    }
}

/// Distância circular entre matizes, 0–180.
pub fn distancia_matiz(a: f64, b: f64) -> f64 {
    let d = ((a - b) % 360.0 + 360.0) % 360.0;
    if d > 180.0 { 360.0 - d } else { d }
}

/// Nota de cor entre duas peças: análoga (perto) e complementar (~180)
/// pontuam alto; o meio do caminho (90°, “briga”) pontua baixo.
pub fn nota_cor(a: f64, b: f64) -> f64 {
    let d = distancia_matiz(a, b);
    if d <= 40.0 {
        10.0 - d * 0.05
    } else if d >= 150.0 {
        8.0 + (d - 150.0) * 0.04
    } else {
        (6.0 - (d - 40.0) * 0.045).max(1.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub ocasiao: String,
    pub pecas: Vec<&'static PecaLook>,
    pub nota: f64, // 0–10
    pub motivos: Vec<String>,
}

fn pontuar_candidata(p: &PecaLook, ocasiao: &str, escolhidas: &[&PecaLook]) -> f64 {
    let alvo = formalidade_da_ocasiao(ocasiao) as f64;
    let mut nota = 10.0 - (p.formalidade as f64 - alvo).abs() * 2.2;
    if p.ocasioes.contains(&ocasiao) {
        nota += 2.0;
    }
    for e in escolhidas {
        nota += (nota_cor(p.matiz, e.matiz) - 5.0) * 0.35;
    }
    nota
}

/// Monta o look categoria a categoria (cima+baixo ou peça única, pé,
/// acessório), sempre escolhendo a maior pontuação — determinístico.
pub fn montar_look(ocasiao: &str) -> Look {
    let oc = ocasiao.to_lowercase();
    let oc = if oc == "almoço" { "almoco".to_string() } else { oc };
    let melhor = |categoria: &str, escolhidas: &[&'static PecaLook]| -> &'static PecaLook {
        GUARDA_ROUPA
            .iter()
            .filter(|p| p.categoria == categoria)
            .max_by(|a, b| {
                pontuar_candidata(a, &oc, escolhidas)
                    .partial_cmp(&pontuar_candidata(b, &oc, escolhidas))
                    .unwrap()
            })
            .unwrap()
    };
    // Compara o caminho peça-única com cima+baixo e fica com o melhor.
    let unica = melhor("peca-unica", &[]);
    let cima = melhor("cima", &[]);
    let baixo = melhor("baixo", &[cima]);
    let nota_unica = pontuar_candidata(unica, &oc, &[]);
    let nota_par = (pontuar_candidata(cima, &oc, &[]) + pontuar_candidata(baixo, &oc, &[cima])) / 2.0;
    let mut pecas: Vec<&'static PecaLook> = if nota_unica > nota_par + 0.5 {
        vec![unica]
    } else {
        vec![cima, baixo]
    };
    let pe = melhor("pe", &pecas);
    pecas.push(pe);
    let acessorio = melhor("acessorio", &pecas);
    pecas.push(acessorio);

    let mut soma = 0.0;
    let mut pares = 0;
    for i in 0..pecas.len() {
        for j in (i + 1)..pecas.len() {
            soma += nota_cor(pecas[i].matiz, pecas[j].matiz);
            pares += 1;
        }
    }
    let nota = if pares > 0 { soma / pares as f64 } else { 10.0 };
    let mut motivos = vec![format!(
        "formalidade alvo {} para “{}”",
        formalidade_da_ocasiao(&oc),
        oc
    )];
    if pecas.len() >= 2 {
        let d = distancia_matiz(pecas[0].matiz, pecas[1].matiz);
        motivos.push(if d <= 40.0 {
            format!("{} e {} são análogas ({}° de distância)", nome_da_cor(pecas[0].matiz), nome_da_cor(pecas[1].matiz), d as i64)
        } else if d >= 150.0 {
            format!("{} e {} são complementares ({}°)", nome_da_cor(pecas[0].matiz), nome_da_cor(pecas[1].matiz), d as i64)
        } else {
            format!("contraste intermediário de {}° entre as peças principais", d as i64)
        });
    }
    Look { ocasiao: oc, pecas, nota, motivos }
}

// ---------- Ficha técnica, gradação, metragem e custo ----------

pub const TAMANHOS: [&str; 4] = ["P", "M", "G", "GG"];

#[derive(Debug, Clone, PartialEq)]
pub struct Medidas {
    pub tamanho: &'static str,
    pub busto: f64,
    pub cintura: f64,
    pub quadril: f64,
    pub comprimento: f64,
    pub manga: f64,
}

/// Base M + gradação fixa por tamanho (cm): busto/cintura/quadril ±4,
/// comprimento ±2, manga ±1,5.
pub fn medidas(tamanho: &str) -> Option<Medidas> {
    let idx = TAMANHOS.iter().position(|t| *t == tamanho.to_uppercase())? as f64;
    let passo = idx - 1.0; // M é o índice 1
    Some(Medidas {
        tamanho: TAMANHOS[idx as usize],
        busto: 92.0 + passo * 4.0,
        cintura: 74.0 + passo * 4.0,
        quadril: 100.0 + passo * 4.0,
        comprimento: 98.0 + passo * 2.0,
        manga: 60.0 + passo * 1.5,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ficha {
    pub peca: String,
    pub tecido: String,
    pub largura_tecido_m: f64,
    pub metragem_m: f64,
    pub preco_tecido_m: f64,
    pub custo_tecido: f64,
    pub custo_aviamentos: f64,
    pub minutos_costura: u32,
    pub custo_mao_de_obra: f64,
    pub custo_total: f64,
    pub preco_sugerido: f64,
    pub grade: Vec<Medidas>,
}

/// Consumo-base (m de tecido de 1,40 m) e tempo de costura por tipo de peça.
fn consumo_base(tipo: &str) -> (f64, u32, f64) {
    // (metragem, minutos, aviamentos R$)
    match tipo {
        "vestido" => (2.4, 240, 18.0),
        "macacao" | "macacão" => (2.8, 300, 22.0),
        "blazer" => (1.8, 360, 35.0),
        "calca" | "calça" => (1.6, 180, 15.0),
        "saia" => (1.5, 120, 10.0),
        "camisa" => (1.7, 210, 14.0),
        "short" => (0.9, 90, 8.0),
        _ => (1.1, 90, 6.0), // blusa e demais
    }
}

pub fn ficha(peca: &str, tecido: &str, largura_m: f64, preco_m: f64, valor_hora: f64) -> Ficha {
    let (base, minutos, aviamentos) = consumo_base(&peca.to_lowercase());
    // Tecido mais estreito pede mais metragem (área constante).
    let metragem = base * 1.40 / largura_m.max(0.5);
    let custo_tecido = metragem * preco_m;
    let mao = minutos as f64 / 60.0 * valor_hora;
    let total = custo_tecido + aviamentos + mao;
    Ficha {
        peca: peca.to_string(),
        tecido: tecido.to_string(),
        largura_tecido_m: largura_m,
        metragem_m: metragem,
        preco_tecido_m: preco_m,
        custo_tecido,
        custo_aviamentos: aviamentos,
        minutos_costura: minutos,
        custo_mao_de_obra: mao,
        custo_total: total,
        preco_sugerido: total * 2.2,
        grade: TAMANHOS.iter().map(|t| medidas(t).unwrap()).collect(),
    }
}

// ---------- Moodboard e demo ----------

pub fn moodboard_svg(c: &Colecao) -> String {
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#f3ead9\"/>\n");
    s.push_str(&format!(
        "<text x=\"36\" y=\"52\" font-family=\"Georgia,serif\" font-size=\"30\" fill=\"#3a2a1c\">Moodboard · {}</text>\n",
        escapar(&c.tema)
    ));
    s.push_str(&format!(
        "<text x=\"36\" y=\"80\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#7a5c3e\">harmonia {} · {} · matiz-base {}°</text>\n",
        escapar(&c.harmonia),
        escapar(&c.estacao),
        c.matiz_base as i64
    ));
    for (i, cor) in c.paleta.iter().enumerate() {
        let x = 36 + i as i32 * 150;
        s.push_str(&format!(
            "<g transform=\"rotate({} {} 150)\"><rect x=\"{}\" y=\"110\" width=\"132\" height=\"170\" fill=\"{}\" stroke=\"#fffdf6\" stroke-width=\"8\"/></g>\n",
            [-3, 2, -1, 3, -2][i],
            x + 66,
            x,
            cor.hex
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"312\" font-family=\"monospace\" font-size=\"14\" fill=\"#3a2a1c\">{}</text>\n<text x=\"{}\" y=\"332\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#7a5c3e\">{} · {}</text>\n",
            x, cor.hex, x, escapar(&cor.nome), nome_da_cor(cor.matiz)
        ));
    }
    s.push_str(&format!(
        "<text x=\"36\" y=\"386\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#3a2a1c\">Tecidos: {}</text>\n",
        escapar(&c.tecidos.join(", "))
    ));
    s.push_str(&format!(
        "<text x=\"36\" y=\"414\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#3a2a1c\">Aviamentos: {}</text>\n</svg>\n",
        escapar(&c.aviamentos.join(", "))
    ));
    s
}

pub fn escapar(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn fmt2(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}
pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

/// Demonstração fixa: coleção “cerrado ao entardecer”, look de almoço e
/// ficha do vestido de linho. Valores conferidos no README e nos testes.
pub fn demo_texto() -> String {
    let c = colecao("cerrado ao entardecer", "analoga", "verao");
    let look = montar_look("almoco");
    let f = ficha("vestido", "linho", 1.40, 68.0, 35.0);
    let mut s = String::new();
    s.push_str("ARA 819 · Moda — demonstração fixa (offline)\n\n");
    s.push_str(&format!(
        "Coleção “{}” · harmonia {} · {} · matiz-base {}°\nPaleta:\n",
        c.tema, c.harmonia, c.estacao, c.matiz_base as i64
    ));
    for cor in &c.paleta {
        s.push_str(&format!("  {}  {} ({}, {}°)\n", cor.hex, cor.nome, nome_da_cor(cor.matiz), cor.matiz as i64));
    }
    s.push_str(&format!("Tecidos: {}\nAviamentos: {}\nPeças da coleção:\n", c.tecidos.join(", "), c.aviamentos.join(", ")));
    for p in &c.pecas {
        s.push_str(&format!("  {} — {} em {}\n", p.nome, c.paleta[p.cor].hex, p.tecido));
    }
    s.push_str(&format!("\nLook para {} (nota de cor {} de 10):\n", look.ocasiao, fmt1(look.nota)));
    for p in &look.pecas {
        s.push_str(&format!("  {} · {} · formalidade {}\n", p.nome, p.categoria, p.formalidade));
    }
    for m in &look.motivos {
        s.push_str(&format!("  · {}\n", m));
    }
    s.push_str(&format!(
        "\nFicha técnica: {} de {} (largura {} m, R$ {}/m)\n  metragem {} m · tecido R$ {} · aviamentos R$ {} · costura {} min (R$ {})\n  custo total R$ {} · preço sugerido R$ {}\n  grade (busto/cintura/quadril cm): {}\n",
        f.peca,
        f.tecido,
        fmt2(f.largura_tecido_m),
        fmt2(f.preco_tecido_m),
        fmt2(f.metragem_m),
        fmt2(f.custo_tecido),
        fmt2(f.custo_aviamentos),
        f.minutos_costura,
        fmt2(f.custo_mao_de_obra),
        fmt2(f.custo_total),
        fmt2(f.preco_sugerido),
        f.grade
            .iter()
            .map(|m| format!("{} {}/{}/{}", m.tamanho, m.busto as i64, m.cintura as i64, m.quadril as i64))
            .collect::<Vec<_>>()
            .join(" · ")
    ));
    s
}
