#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) do ARA 819 · Moda:
o ateliê de costura — manequim, retalhos da paleta demo, fita métrica e
alfinetes. No GIF, o vestido troca de cor pelos retalhos da coleção.
Dados reais da demo: paleta do “cerrado ao entardecer”, look de almoço
(nota 9,6) e ficha do vestido (R$ 321,20)."""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
W, H = 820, 460
PALETA = ["#BE672D", "#D53449", "#B1A92F", "#DFB69A", "#E2DDD4"]
PAPEL = (243, 234, 217)
TINTA = (58, 42, 28)
MARROM = (122, 92, 62)
TERRACOTA = (163, 74, 36)


def fonte(tamanho, negrito=False):
    nomes = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for nome in nomes:
        try:
            return ImageFont.truetype(nome, tamanho)
        except OSError:
            continue
    return ImageFont.load_default()


def hex_rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def cena(cor_vestido, indice, passo=0):
    img = Image.new("RGB", (W, H), PAPEL)
    d = ImageDraw.Draw(img)
    # parede de linho listrado
    for x in range(0, W, 6):
        d.line([(x, 0), (x, H)], fill=(238, 226, 201))
    # fita métrica no topo
    d.rectangle([0, 0, W, 30], fill=(247, 215, 116))
    for i in range(0, 83):
        x = i * 10
        alt = 17 if i % 10 == 0 else 12 if i % 5 == 0 else 8
        d.line([(x, 30), (x, 30 - alt)], fill=(138, 109, 31), width=1)
        if i % 10 == 0 and i:
            d.text((x - 4, 3), str(i // 10), font=fonte(10), fill=(138, 109, 31))
    d.text((36, 44), "ARA 819 · Moda", font=fonte(34, True), fill=TINTA)
    d.text((36, 86), "coleção “cerrado ao entardecer” · harmonia análoga · matiz 24°",
           font=fonte(17), fill=MARROM)

    # manequim de alfaiate
    cx = 180
    d.ellipse([cx - 92, 414, cx + 92, 436], fill=(216, 196, 154))
    d.rectangle([cx - 4, 336, cx + 4, 418], fill=(110, 74, 38))
    for dx in (-56, 0, 56):
        d.line([(cx, 416), (cx + dx, 434)], fill=(110, 74, 38), width=7)
    d.ellipse([cx - 14, 118, cx + 14, 146], fill=(138, 90, 51))
    d.rectangle([cx - 6, 142, cx + 6, 160], fill=(138, 90, 51))
    vestido = [(cx - 36, 162), (cx + 36, 162), (cx + 28, 238),
               (cx + 70, 352), (cx - 70, 352), (cx - 28, 238)]
    d.polygon(vestido, fill=hex_rgb(cor_vestido), outline=TINTA, width=2)
    # costura tracejada
    for t in range(0, 100, 6):
        x = cx - 66 + t * 1.32
        d.line([(x, 344), (x + 4, 344)], fill=(255, 248, 232), width=2)
    d.arc([cx - 30, 226, cx + 30, 256], 0, 180, fill=TINTA, width=4)
    # alfinetes
    for (px, py, cor) in [(cx - 18, 206, (221, 51, 51)), (cx + 24, 286, (36, 112, 163))]:
        d.line([(px, py), (px + 14, py + 22)], fill=(120, 120, 120), width=2)
        d.ellipse([px - 7, py - 7, px + 7, py + 7], fill=cor, outline=(255, 255, 255))
    # fita pendurada no pescoço
    d.line([(cx - 58, 168), (cx - 76, 330)], fill=(247, 215, 116), width=13)
    for t in range(0, 160, 16):
        y = 176 + t
        d.line([(cx - 64 - t // 9, y), (cx - 56 - t // 9, y)], fill=(138, 109, 31), width=2)
    d.text((cx - 66, 442 - 22), cor_vestido, font=fonte(14, True), fill=TINTA)
    # agulha com linha costurando a barra (anima no GIF)
    ax = cx - 62 + passo * 11
    d.line([(ax, 330), (ax + 16, 312)], fill=(90,90,90), width=3)
    d.arc([ax - 26, 300, ax + 18, 348], 200, 340, fill=TERRACOTA, width=2)

    # retalhos da paleta
    x0, y0 = 330, 128
    for i, cor in enumerate(PALETA):
        x = x0 + i * 92
        d.rectangle([x, y0, x + 80, y0 + 80], fill=hex_rgb(cor), outline=(185, 141, 79), width=2)
        if i == indice:
            d.rectangle([x - 4, y0 - 4, x + 84, y0 + 84], outline=TERRACOTA, width=4)
        d.ellipse([x + 62, y0 - 8, x + 76, y0 + 6], fill=(221, 51, 51), outline=(255, 255, 255))
        d.text((x, y0 + 88), cor, font=fonte(12), fill=TINTA)

    # molde de papel com look + ficha (dados reais da demo)
    d.rectangle([330, 246, 788, 428], fill=(255, 248, 232), outline=(201, 168, 106), width=2)
    d.rectangle([336, 252, 782, 422], outline=(201, 168, 106), width=1)
    linhas = [
        ("Look de almoço — nota de cor 9,6 de 10", True, TERRACOTA),
        ("camisa de linho areia + calça de alfaiataria bege", False, TINTA),
        ("sapatilha nude + relógio de pulseira marrom", False, TINTA),
        ("Ficha: vestido de linho · 2,40 m · 240 min", True, TERRACOTA),
        ("custo R$ 321,20 · preço sugerido R$ 706,64", False, TINTA),
        ("grade busto: P 88 · M 92 · G 96 · GG 100 cm", False, TINTA),
    ]
    y = 264
    for texto, negrito, cor in linhas:
        d.text((352, y), texto, font=fonte(17, negrito), fill=cor)
        y += 26
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena(PALETA[0], 0).save(assets / "print.png")
    quadros = []
    for i in range(12):
        idx = (i // 2) % len(PALETA) if i < 10 else 0
        quadros.append(cena(PALETA[idx], idx, passo=i))
    quadros[0].save(assets / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=420, loop=0)
    print("print.png e demo.gif gerados em", assets)


if __name__ == "__main__":
    main()
