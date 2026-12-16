#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (1100x640) com PIL.
Preto âmbar editorial: masthead serifado, edição herói, sumário.
Números reais da demo (lidos de `./bin/ara246 demo`)."""
import json, os, subprocess
from PIL import Image, ImageDraw, ImageFont
RAIZ = os.path.join(os.path.dirname(__file__), ".."); L, A = 1100, 640

def fonte(t, b=False, serif=False):
    nome = ("DejaVuSerif-Bold.ttf" if b else "DejaVuSerif.ttf") if serif \
        else ("DejaVuSans-Bold.ttf" if b else "DejaVuSans.ttf")
    for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        if os.path.exists(pasta + nome):
            return ImageFont.truetype(pasta + nome, t)
    return ImageFont.load_default()

def demo():
    saida = subprocess.run([os.path.join(RAIZ, "bin", "ara246"), "demo"],
                           capture_output=True, text=True, check=True)
    return json.loads(saida.stdout)

def cena(d, pulso):
    img = Image.new("RGB", (L, A), (12, 10, 9)); dr = ImageDraw.Draw(img, "RGBA")
    dr.ellipse([720, -300, 1300, 240], fill=(69, 26, 3, 140))
    dr.text((40, 26), "ARA 246 · Newsletters Pessoais",
            font=fonte(34, True, True), fill=(254, 243, 199))
    dr.text((42, 72), "cartas regulares para uma audiência fiel — 127.0.0.1:2460",
            font=fonte(17), fill=(251, 191, 36))
    dr.line([40, 104, 1060, 104], fill=(245, 158, 11), width=3)
    dr.line([40, 110, 1060, 110], fill=(245, 158, 11, 120), width=1)
    # edição herói
    dr.rounded_rectangle([40, 132, 700, 392], 24, fill=(254, 243, 199, 14),
                         outline=(245, 158, 11, 90))
    dr.text((68, 154), "E D I Ç Ã O   H E R Ó I", font=fonte(15, True),
            fill=(245, 158, 11))
    heroi = max(d["edicoes"], key=lambda e: e["taxa_abertura"])
    dr.text((66, 186), f"#{heroi['numero']} {heroi['titulo']}",
            font=fonte(36, True, True), fill=(255, 251, 235))
    dr.text((68, 240), f"{heroi['data']} · {heroi['minutos_leitura']} min de leitura",
            font=fonte(17), fill=(253, 230, 138))
    numeros = [(str(d["assinantes_atuais"]), "assinantes"),
               (f"{d['abertura_media']}%", "abertura média"),
               (f"+{d['crescimento_total_pct']}%", "crescimento")]
    x = 68
    for valor, rotulo in numeros:
        dr.text((x, 292), valor, font=fonte(42, True), fill=(245, 158, 11))
        dr.text((x, 344), rotulo, font=fonte(15), fill=(214, 211, 209))
        x += 205
    # saúde / cadência
    dr.rounded_rectangle([724, 132, 1060, 392], 24, fill=(254, 243, 199, 14),
                         outline=(245, 158, 11, 90))
    dr.text((752, 154), "SAÚDE DA CARTA", font=fonte(15, True),
            fill=(245, 158, 11))
    dr.text((748, 180), str(d["saude"]), font=fonte(92, True),
            fill=(245, 158, 11))
    dr.text((752, 288), f"cadência {d['cadencia_dias']}d · desvio "
            f"{d['desvio_cadencia']}d", font=fonte(17), fill=(253, 230, 138))
    cor = (252, 165, 165) if d["dias_atraso"] else (253, 230, 138)
    dr.text((752, 318), f"próxima: {d['proxima_prevista']}"
            + (f" ({d['dias_atraso']}d de atraso)" if d["dias_atraso"] else ""),
            font=fonte(17, True), fill=cor)
    r = 5 + pulso
    dr.ellipse([1010 - r, 176 - r, 1010 + r, 176 + r], fill=(245, 158, 11))
    # edições em barras
    dr.rounded_rectangle([40, 412, 700, 604], 24, fill=(254, 243, 199, 12),
                         outline=(245, 158, 11, 70))
    dr.text((68, 430), "Abertura por edição", font=fonte(20, True, True),
            fill=(255, 251, 235))
    x = 84
    for e in d["edicoes"]:
        altura = int(96 * e["taxa_abertura"] / 100)
        dr.rounded_rectangle([x, 560 - altura, x + 72, 560], 10,
                             fill=(245, 158, 11))
        dr.text((x + 12, 560 - altura - 28), f"{e['taxa_abertura']}%",
                font=fonte(16, True), fill=(251, 191, 36))
        dr.text((x + 16, 568), f"#{e['numero']}", font=fonte(15),
                fill=(253, 230, 138)); x += 118
    # sumário
    dr.rounded_rectangle([724, 412, 1060, 604], 24, fill=(254, 243, 199, 12),
                         outline=(245, 158, 11, 70))
    dr.text((752, 430), "Sumário fixo", font=fonte(20, True, True),
            fill=(255, 251, 235))
    y = 472
    for s in d["secoes"]:
        dr.text((752, y), s["nome"], font=fonte(18, True, True),
                fill=(254, 243, 199))
        dr.text((752, y + 26), f"{s['edicoes']} edições · "
                f"~{s['palavras_medias']} palavras", font=fonte(14),
                fill=(214, 211, 209)); y += 58
    return img

def main():
    d = demo()
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(d, 2).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(d, i % 4) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados (1100x640, 12 quadros)")

if __name__ == "__main__":
    main()
