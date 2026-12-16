#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (1000x620) com PIL.

Cena: o palco vinho da UI real — cronômetro-herói em anel neon
vermelho/rosa à esquerda e os blocos do roteiro com marcos à
direita. No GIF, o treino avança: o anel enche e o bloco ativo
desce pelo roteiro. Números da demo de verdade (bin/ara127 demo
--json).
"""
import json
import math
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 1000, 620
FUNDO = (26, 5, 13)
VIDRO = (42, 10, 22)
NEON = (244, 63, 94)
ROSA = (251, 113, 133)
CLARO = (255, 228, 230)
SUAVE = (253, 164, 175)


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for nome in nomes:
        for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
            caminho = pasta + nome
            if os.path.exists(caminho):
                return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def dados_demo():
    saida = subprocess.run(
        [os.path.join(RAIZ, "bin", "ara127"), "demo", "--json"],
        capture_output=True, text=True, check=True)
    return json.loads(saida.stdout)["analise"]


def fmt(seg):
    seg = int(round(seg))
    return f"{seg // 60}:{seg % 60:02d}"


def cena(analise, progresso):
    total = analise["total_seg"]
    decorrido = total * progresso
    atual = next((b for b in analise["blocos"]
                  if b["inicio_seg"] <= decorrido < b["fim_seg"]),
                 analise["blocos"][-1])
    img = Image.new("RGB", (L, A), FUNDO)
    dr = ImageDraw.Draw(img, "RGBA")
    for i in range(60):
        dr.ellipse([760 - i * 6, -260 + i * 3, 1240 - i * 6, 220 - i * 3],
                   fill=(76, 5, 25, 8))
    dr.text((36, 28), "127 · Oratória Essencial", font=fonte(34, True), fill=CLARO)
    dr.text((36, 72), "Abertura que prende, exemplo que prova, fechamento que fica.",
            font=fonte(17), fill=SUAVE)
    for i, pilula in enumerate(["Treino", "Roteiro", "Sugestões"]):
        x = 700 + i * 96
        dr.rounded_rectangle([x, 34, x + 86, 66], 16, fill=(255, 255, 255, 16),
                             outline=(251, 113, 133, 110), width=1)
        dr.text((x + 43, 50), pilula, font=fonte(14), fill=CLARO, anchor="mm")
    # cronômetro-herói
    dr.rounded_rectangle([36, 116, 430, 560], 22, fill=VIDRO + (238,),
                         outline=(251, 113, 133, 90), width=2)
    dr.text((62, 138), "CRONÔMETRO DE TREINO", font=fonte(14, True), fill=SUAVE)
    cx, cy, raio = 233, 318, 128
    dr.ellipse([cx - raio, cy - raio, cx + raio, cy + raio],
               outline=(255, 255, 255, 36), width=16)
    fim = -90 + 360 * progresso
    dr.arc([cx - raio, cy - raio, cx + raio, cy + raio], -90, fim,
           fill=NEON, width=16)
    dr.text((cx, cy - 26), fmt(decorrido), font=fonte(72, True),
            fill=(255, 241, 242), anchor="mm")
    dr.text((cx, cy + 34), f"bloco {atual['indice']} · {atual['tipo']}",
            font=fonte(17, True), fill=ROSA, anchor="mm")
    dr.text((cx, cy + 62), atual["titulo"][:30], font=fonte(14),
            fill=SUAVE, anchor="mm")
    dr.rounded_rectangle([128, 482, 338, 528], 23, fill=NEON)
    dr.text((233, 505), "▶ treinando…", font=fonte(17, True),
            fill=(255, 241, 242), anchor="mm")
    # blocos do roteiro
    dr.rounded_rectangle([454, 116, 964, 560], 22, fill=VIDRO + (238,),
                         outline=(251, 113, 133, 90), width=2)
    dr.text((480, 138), f"ROTEIRO · {fmt(total)} DE {fmt(analise['alvo_min'] * 60)} · "
            f"PREPARO {analise['indice_preparo']}/100",
            font=fonte(14, True), fill=SUAVE)
    y = 172
    for bloco in analise["blocos"]:
        ativo = bloco["indice"] == atual["indice"]
        if ativo:
            dr.rounded_rectangle([474, y - 4, 944, y + 54], 14,
                                 fill=(244, 63, 94, 44), outline=ROSA, width=2)
        dr.rounded_rectangle([486, y, 486 + 8 + dr.textlength(
            bloco["tipo"].upper(), font=fonte(13, True)) + 16, y + 28], 14, fill=NEON)
        dr.text((494, y + 14), bloco["tipo"].upper(), font=fonte(13, True),
                fill=(255, 241, 242), anchor="lm")
        dr.text((486, y + 40), bloco["titulo"][:38], font=fonte(16, True), fill=CLARO)
        dr.text((944, y + 14), f"{fmt(bloco['inicio_seg'])} → {fmt(bloco['fim_seg'])}",
                font=fonte(14), fill=SUAVE, anchor="rm")
        dr.text((944, y + 40), f"{bloco['palavras']} palavras",
                font=fonte(13), fill=SUAVE, anchor="rm")
        y += 63
    dr.text((36, 582), "local e privado · 127.0.0.1:1270 · estimativa pelo ritmo, ensaio é a prova",
            font=fonte(14), fill=SUAVE)
    return img


def main():
    analise = dados_demo()
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(analise, 0.38).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(analise, i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=380, loop=0)
    print("print.png e demo.gif gerados (1000x620, 12 quadros)")


if __name__ == "__main__":
    main()
