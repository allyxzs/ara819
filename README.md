<p align="center">
  <img src="assets/logo.svg" width="96" alt="Logo do ARA 819 · Moda: manequim de alfaiate com vestido terracota, alfinetes e fita métrica">
</p>

# ARA 819 · Moda

> **Do tema ao cabide: coleção, look e ficha técnica no seu ateliê.**

![Demonstração do ARA 819 · Moda: o vestido do manequim trocando de cor pelos retalhos da paleta, com a agulha costurando a barra](assets/demo.gif)

`Rust (só stdlib)` · `100% local e privado` · `127.0.0.1:8190` · `sem crates externas` · `MIT`

Agente de **coleções, looks e direção de estilo** que roda inteiro na sua
máquina: você dá um tema e ele monta a coleção (paleta por harmonia de cor,
tecidos e aviamentos por estação, oito peças e moodboard em SVG); pede um
look para a ocasião e ele combina cima, baixo, pé e acessório com regras de
cor e formalidade; e fecha a **ficha técnica** da peça com grade de tamanhos
P/M/G/GG, metragem de tecido, custo e preço sugerido. Tudo determinístico e
offline — sem conta, nuvem, telemetria, CDN ou fonte externa.

![Print do ateliê do ARA 819: manequim com vestido terracota, retalhos da paleta do cerrado, look de almoço nota 9,6 e ficha de R$ 321,20](assets/print.png)

![Gráfico SVG gerado pelo próprio código: paleta análoga do cerrado ao entardecer e tabela de gradação P/M/G/GG](assets/grafico.svg)

## O que ele faz

### 1. Coleção a partir de um tema

O tema vira um **matiz-base** (palavras conhecidas têm matiz próprio —
cerrado/terra 24°, oceano 202°, floresta 138°, noite 262°…; qualquer outro
tema cai num hash estável, então o mesmo tema gera sempre a mesma coleção).
A paleta de 5 cores sai da harmonia escolhida, em HSL convertido para hex
pelo próprio código:

| Harmonia | Regra |
|---|---|
| `analoga` | matizes vizinhos (±32°) — suave, natural |
| `complementar` | base + oposto (+180°) — contraste forte |
| `triade` | base +120° e +240° — vibrante e equilibrada |
| `monocromatica` | mesmo matiz, cinco luminosidades |

Tecidos e aviamentos acompanham a estação (verão: linho, algodão voile…;
inverno: lã batida, veludo cotelê…) e as 8 peças da coleção vestem a paleta
em rodízio. Com `--moodboard arquivo.svg` ele salva o painel da coleção.

### 2. Montador de looks

Um guarda-roupa embutido de 19 peças (cima, baixo, peça única, pé,
acessório), cada uma com matiz, formalidade (1 casual – 5 gala) e ocasiões.
Para a ocasião pedida, ele pontua cada candidata por proximidade de
formalidade, afinidade com a ocasião e **nota de cor** com as peças já
escolhidas — análogas (≤40°) e complementares (≥150°) pontuam alto, o
meio-termo de ~90° (“briga” de cor) pontua baixo. Compara peça única ×
cima+baixo e fica com o melhor caminho, explicando os motivos.

### 3. Ficha técnica, gradação e custo

Grade **P/M/G/GG** a partir da base M (busto 92, cintura 74, quadril 100 cm)
com gradação fixa: busto/cintura/quadril ±4 cm, comprimento ±2 cm, manga
±1,5 cm por tamanho. A metragem parte do consumo-base da peça (vestido
2,4 m em tecido de 1,40 m) e corrige pela largura real — tecido estreito
pede mais metros. Custo = tecido + aviamentos + mão de obra (minutos de
costura × valor da hora); preço sugerido = custo × 2,2.

## Demonstração (valores conferidos)

`./bin/ara819 demo` é fixa, offline e determinística:

```text
Coleção “cerrado ao entardecer” · harmonia analoga · verao · matiz-base 24°
Paleta:
  #BE672D  base (laranja, 24°)
  #D53449  vizinha quente (vermelho, 352°)
  #B1A92F  vizinha fria (amarelo, 56°)
  #DFB69A  base clara (laranja, 24°)
  #E2DDD4  neutro quente (laranja, 36°)
Tecidos: linho, algodão voile, viscose leve, renda de algodão

Look para almoco (nota de cor 9,6 de 10):
  camisa de linho areia · cima · formalidade 3
  calça de alfaiataria bege · baixo · formalidade 4
  sapatilha nude · pe · formalidade 3
  relógio de pulseira marrom · acessorio · formalidade 3

Ficha técnica: vestido de linho (largura 1,40 m, R$ 68,00/m)
  metragem 2,40 m · tecido R$ 163,20 · aviamentos R$ 18,00 · costura 240 min (R$ 140,00)
  custo total R$ 321,20 · preço sugerido R$ 706,64
  grade (busto/cintura/quadril cm): P 88/70/96 · M 92/74/100 · G 96/78/104 · GG 100/82/108
```

Os mesmos valores estão em [`exemplo/colecao-cerrado.txt`](exemplo/colecao-cerrado.txt)
e são conferidos pelos testes.

## Como rodar

Pré-requisito: Rust (cargo) instalado. Nenhuma crate é baixada.

```sh
./bin/ara819 demo                                   # demonstração fixa
./bin/ara819 colecao --tema "oceano" --harmonia complementar --estacao verao
./bin/ara819 colecao --tema "floresta" --moodboard moodboard.svg
./bin/ara819 look --ocasiao festa
./bin/ara819 ficha --peca vestido --tecido linho --largura 1,40 --preco 68 --hora 35
./bin/ara819 grafico assets/grafico.svg             # regenera o gráfico (byte a byte)
./bin/ara819 serve                                  # ateliê web
./bin/ara819 --help
```

Também há `make build|test|demo|colecao|look|ficha|grafico|serve|assets|check|clean`.

## Interface web — o ateliê

`./bin/ara819 serve` sobe o **ateliê de costura** em
<http://127.0.0.1:8190/> (só localhost): fita métrica no topo, manequim de
alfaiate com vestido de costura tracejada e alfinetes, retalhos da paleta
clicáveis que vestem o manequim, e três moldes de papel pardo — coleção,
look e ficha — que chamam a API local e mostram os dados reais. HTML/CSS/JS
inline, sem CDN e sem fonte externa.

## API JSON (local)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara819","nome":"Moda"}` |
| `GET /api/demo` | texto da demonstração fixa |
| `GET /api/colecao?tema=oceano&harmonia=complementar&estacao=verao` | paleta, tecidos, aviamentos e peças |
| `GET /api/look?ocasiao=festa` | peças do look, nota de cor e motivos |
| `GET /api/ficha?peca=vestido&tecido=linho&largura=1,40&preco=68&hora=35` | metragem, custos e grade |

## Testes

```sh
cargo test        # ou: make test
make check        # testes + gráfico regenerado e conferido byte a byte
```

12 testes de integração cobrem conversão HSL→hex, matiz por tema, as quatro
harmonias, nota de cor, look por ocasião/formalidade, gradação P→GG, ficha
e metragem por largura, moodboard/gráfico determinísticos, demo com os
valores-chave e o servidor (health, página e rotas do domínio).

## Privacidade

100% local e privado: o servidor escuta só em `127.0.0.1:8190`, nada é
enviado para a rede e não há contas, telemetria nem dependências externas —
só a stdlib do Rust. Seus temas, coleções e custos ficam na sua máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
