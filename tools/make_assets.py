#!/usr/bin/env python3
"""Gera assets/logo.svg, assets/print.png e assets/demo.gif do ARA 995.

Print e GIF desenhados com PIL: esfera armilar antiga de latão sobre
pedestal de madeira, anéis inclinados, estrelas dentro e a placa de
custo ao lado. O grafico.svg NÃO sai daqui: quem gera é o próprio
código Rust (comando `grafico`), determinístico byte a byte.
"""
import math
import os
import random

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(RAIZ, "assets")
os.makedirs(ASSETS, exist_ok=True)

FUNDO = (23, 18, 8)
LATAO = (196, 154, 63)
LATAO_VIVO = (242, 212, 146)
LATAO_ESCURO = (122, 90, 30)
MADEIRA = (58, 43, 16)
PERGAMINHO = (232, 213, 168)
SUAVE = (183, 166, 126)


def fonte(tamanho, negrito=False, serifada=True):
    base = "/usr/share/fonts/truetype/dejavu/"
    nome = ("DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf") if serifada \
        else ("DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf")
    try:
        return ImageFont.truetype(base + nome, tamanho)
    except OSError:
        return ImageFont.load_default()


def estrelas_demo(n=48, semente=995):
    """Pontos determinísticos no disco, só para o desenho dos assets."""
    rng = random.Random(semente)
    pontos = []
    for _ in range(n):
        ang = rng.uniform(0, math.tau)
        raio = 0.12 + 0.82 * math.sqrt(rng.random())
        pontos.append((raio * math.cos(ang), raio * math.sin(ang), rng.uniform(0.5, 1.5)))
    return pontos


def desenha_esfera(d, cx, cy, r, giro=0.0, pontos=None):
    """Esfera armilar: eixo, pedestal, anéis inclinados e estrelas."""
    # eixo e remate
    d.line([(cx, cy - r - 34), (cx, cy + r + 26)], fill=LATAO_ESCURO, width=max(3, r // 55))
    d.ellipse([cx - 10, cy - r - 46, cx + 10, cy - r - 26], fill=(217, 168, 60),
              outline=LATAO_ESCURO, width=2)
    # pedestal de madeira
    d.polygon([(cx, cy + r + 8), (cx - r * 0.52, cy + r + 78), (cx + r * 0.52, cy + r + 78)],
              fill=MADEIRA, outline=LATAO_ESCURO)
    d.rectangle([cx - r * 0.62, cy + r + 78, cx + r * 0.62, cy + r + 94],
                fill=(44, 31, 14), outline=LATAO_ESCURO)
    d.rectangle([cx - r * 0.72, cy + r + 94, cx + r * 0.72, cy + r + 108],
                fill=(36, 26, 10), outline=LATAO_ESCURO)
    # estrelas dentro da esfera
    for (px, py, massa) in (pontos or estrelas_demo()):
        ang = giro * (0.4 + 0.6 / (0.35 + math.hypot(px, py)))
        ca, sa = math.cos(ang), math.sin(ang)
        x, y = cx + (px * ca - py * sa) * r, cy + (px * sa + py * ca) * r
        rr = 2 + massa * 2.2
        d.ellipse([x - rr, y - rr, x + rr, y + rr], fill=LATAO_VIVO, outline=LATAO_ESCURO)
    # anéis armilares (elipses inclinadas desenhadas por polígono)
    def anel(rx, ry, inclinacao, largura, cor=LATAO):
        pts = []
        for i in range(121):
            t = i / 120 * math.tau
            x0, y0 = rx * math.cos(t), ry * math.sin(t)
            ca, sa = math.cos(inclinacao), math.sin(inclinacao)
            pts.append((cx + x0 * ca - y0 * sa, cy + x0 * sa + y0 * ca))
        d.line(pts, fill=cor, width=largura, joint="curve")

    anel(r, r, 0, max(4, r // 38))
    anel(r * 0.57, r * 0.57, 0, 2, LATAO_ESCURO)
    anel(r, r * 0.34, math.radians(-18) + giro * 0.35, max(3, r // 55))
    anel(r * 0.34, r, math.radians(14) - giro * 0.22, max(3, r // 55))
    anel(r, r * 0.73, math.radians(38) + giro * 0.13, 2)
    anel(r * 0.73, r, math.radians(-52) - giro * 0.5, 2)
    # sol central
    d.ellipse([cx - 15, cy - 15, cx + 15, cy + 15], fill=(217, 168, 60),
              outline=LATAO_ESCURO, width=2)


def print_png():
    img = Image.new("RGB", (1200, 760), FUNDO)
    d = ImageDraw.Draw(img)
    for x in range(0, 1200, 120):  # tábuas da sala de instrumentos
        d.line([(x, 0), (x, 760)], fill=(26, 20, 9), width=2)
    d.rectangle([14, 14, 1186, 746], outline=LATAO_ESCURO, width=2)
    d.text((600, 52), "SIMULAÇÃO DE UNIVERSOS", font=fonte(38, True),
           fill=PERGAMINHO, anchor="mm")
    d.text((600, 92), "mundos inteiros, em detalhe crescente — ARA 995",
           font=fonte(20), fill=SUAVE, anchor="mm")
    desenha_esfera(d, 330, 385, 212, giro=0.35)
    # placa de madeira com manivelas e custo
    d.rounded_rectangle([700, 150, 1130, 640], radius=12, fill=(44, 31, 14),
                        outline=LATAO_ESCURO, width=3)
    d.text((915, 192), "MANIVELAS DO INSTRUMENTO", font=fonte(19, True),
           fill=PERGAMINHO, anchor="mm")
    linhas = [
        ("semente do universo", "995"),
        ("corpos", "48"),
        ("passos de tempo", "120"),
        ("nível de detalhe", "1 · galáxia"),
    ]
    y = 240
    for rotulo, valor in linhas:
        d.text((732, y), rotulo, font=fonte(18), fill=SUAVE)
        d.text((1098, y), valor, font=fonte(18, True), fill=LATAO_VIVO, anchor="ra")
        d.rounded_rectangle([732, y + 30, 1098, y + 40], radius=5, fill=(28, 20, 8),
                            outline=LATAO_ESCURO)
        d.ellipse([900, y + 26, 924, y + 44], fill=LATAO, outline=LATAO_ESCURO)
        y += 72
    d.rounded_rectangle([732, y + 2, 1098, y + 52], radius=8, fill=(184, 134, 43),
                        outline=LATAO_ESCURO, width=2)
    d.text((915, y + 27), "GIRAR A MANIVELA", font=fonte(20, True),
           fill=(36, 26, 10), anchor="mm")
    d.text((600, 722), "simulação de brinquedo rotulada · 100% local em 127.0.0.1:9950",
           font=fonte(17), fill=SUAVE, anchor="mm")
    img.save(os.path.join(ASSETS, "print.png"))


def demo_gif():
    quadros = []
    pontos = estrelas_demo()
    for i in range(24):
        giro = i / 24 * math.tau
        img = Image.new("RGB", (720, 480), FUNDO)
        d = ImageDraw.Draw(img)
        d.rectangle([8, 8, 712, 472], outline=LATAO_ESCURO, width=2)
        d.text((360, 34), "ARA 995 · SIMULAÇÃO DE UNIVERSOS", font=fonte(21, True),
               fill=PERGAMINHO, anchor="mm")
        desenha_esfera(d, 250, 252, 152, giro=giro, pontos=pontos)
        # barras de custo crescendo com o detalhe, acendendo em sequência
        d.text((470, 120), "custo do detalhe", font=fonte(18, True), fill=SUAVE)
        niveis = ["partícula", "galáxia", "sistema", "planeta"]
        for nivel in range(4):
            x = 472 + nivel * 56
            altura = 34 + nivel * 52
            aceso = (i // 6) >= nivel
            cor = (184, 134, 43) if aceso else (70, 55, 26)
            d.rectangle([x, 360 - altura, x + 40, 360], fill=cor, outline=LATAO_ESCURO)
            d.text((x + 20, 378), niveis[nivel], font=fonte(13), fill=SUAVE, anchor="mm")
            d.text((x + 20, 352 - altura), f"×{8 ** nivel}", font=fonte(14, True),
                   fill=LATAO_VIVO if aceso else SUAVE, anchor="mm")
        d.text((360, 448), "brinquedo didático rotulado — detalhe custa caro",
               font=fonte(16), fill=SUAVE, anchor="mm")
        quadros.append(img)
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=110, loop=0)


def logo_svg():
    svg = """<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240">
<title>ARA 995 · Simulação de Universos</title>
<rect width="240" height="240" rx="28" fill="#171208"/>
<line x1="120" y1="18" x2="120" y2="196" stroke="#8a6a2a" stroke-width="4"/>
<g fill="none" stroke="#c49a3f">
  <circle cx="120" cy="112" r="82" stroke-width="6"/>
  <ellipse cx="120" cy="112" rx="82" ry="28" stroke-width="4" transform="rotate(-18 120 112)"/>
  <ellipse cx="120" cy="112" rx="28" ry="82" stroke-width="4" transform="rotate(14 120 112)"/>
  <ellipse cx="120" cy="112" rx="82" ry="60" stroke-width="2.5" transform="rotate(38 120 112)"/>
</g>
<g fill="#f2d492" stroke="#7a5a1e">
  <circle cx="76" cy="78" r="5"/><circle cx="158" cy="66" r="4"/><circle cx="172" cy="140" r="5"/>
  <circle cx="88" cy="158" r="4"/><circle cx="140" cy="168" r="3.5"/><circle cx="64" cy="124" r="3.5"/>
</g>
<circle cx="120" cy="112" r="11" fill="#d9a83c" stroke="#7a5a1e" stroke-width="2"/>
<path d="M120 188 L78 216 L162 216 Z" fill="#3a2b10" stroke="#8a6a2a" stroke-width="2"/>
<rect x="62" y="216" width="116" height="9" rx="2" fill="#2c1f0e" stroke="#8a6a2a"/>
</svg>
"""
    with open(os.path.join(ASSETS, "logo.svg"), "w", encoding="utf-8") as f:
        f.write(svg)


if __name__ == "__main__":
    logo_svg()
    print_png()
    demo_gif()
    print("assets gerados: logo.svg, print.png, demo.gif")
