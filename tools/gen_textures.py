#!/usr/bin/env python3
"""Desenha todas as texturas do mod. Rode de novo depois de mexer: python3 tools/gen_textures.py"""
import math, os, random
from PIL import Image

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "the_reflexs", "textures")

def rgb(h, a=255):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) + (a,)

def mixc(a, b, t):
    return tuple(int(round(x + (y - x) * t)) for x, y in zip(a, b))

class Img:
    def __init__(s, w=16, h=16, fill=(0, 0, 0, 0)):
        s.im = Image.new("RGBA", (w, h), fill); s.px = s.im.load(); s.w, s.h = w, h
    def set(s, x, y, c):
        if 0 <= x < s.w and 0 <= y < s.h: s.px[x, y] = c
    def rect(s, x0, y0, x1, y1, c):
        for x in range(x0, x1 + 1):
            for y in range(y0, y1 + 1): s.set(x, y, c)
    def line(s, x0, y0, x1, y1, c):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(n + 1): s.set(round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n), c)
    def save(s, name):
        p = os.path.join(ROOT, name + ".png"); os.makedirs(os.path.dirname(p), exist_ok=True); s.im.save(p)

def art(rows, pal):
    im = Img(max(len(r) for r in rows), len(rows))
    for y, r in enumerate(rows):
        for x, ch in enumerate(r):
            if ch in pal: im.set(x, y, pal[ch])
    return im

def shards(seed, cols, n=9, edge=None, size=16, alpha=None):
    """Mosaico de lascas que se repete sem emenda (Voronoi num toro)."""
    r = random.Random(seed); im = Img(size, size)
    pts = [(r.uniform(0, size), r.uniform(0, size), r.choice(cols)) for _ in range(n)]
    for x in range(size):
        for y in range(size):
            d = sorted((min(abs(x - a), size - abs(x - a)) ** 2 + min(abs(y - b), size - abs(y - b)) ** 2, i) for i, (a, b, _) in enumerate(pts))
            c = pts[d[0][1]][2]
            if edge and math.sqrt(d[1][0]) - math.sqrt(d[0][0]) < 0.9: c = edge
            im.set(x, y, c if alpha is None else c[:3] + (alpha,))
    return im

def speckle(im, seed, c, n):
    r = random.Random(seed)
    for _ in range(n): im.set(r.randrange(im.w), r.randrange(im.h), c)
    return im

# ------------------------------------------------------------------ paletas
ASH = [rgb(c) for c in ("#5d6f78", "#667a83", "#71868e", "#566770")]
SOIL = [rgb(c) for c in ("#34434b", "#3c4d55", "#2e3b43")]
SILVER = [rgb(c) for c in ("#8fc9bd", "#a5dccf", "#7bb8ae", "#b9eadf")]
AMBER = [rgb(c) for c in ("#e8902a", "#f6ad3f", "#d3711f", "#ffcb6b")]
STEEL = [rgb(c) for c in ("#cfe0e2", "#a9c0c4", "#e9f5f4", "#879fa5")]
LEAD, LEAD2, LEAD3 = rgb("#24232c"), rgb("#34333f"), rgb("#4a4957")
CORAL, COBALT, HONEY, MILK = rgb("#ff5b45"), rgb("#2b49dc"), rgb("#ffb42c"), rgb("#fdf0de")
PAPER = [rgb(c) for c in ("#ece4d2", "#f1eadb", "#e6ddc9")]
INK, INK2, INK3 = rgb("#141318"), rgb("#1d1c23"), rgb("#2a2932")
RED, RED2 = rgb("#d9391e"), rgb("#f0563a")
T = (0, 0, 0, 0)

def blocks():
    # --- Avesso
    im = Img(fill=rgb("#c9eeee", 78))
    for x, y, n, a in ((2, 6, 5, 120), (4, 6, 3, 100), (10, 13, 3, 95)):
        for i in range(n): im.set(x + i, y - i, rgb("#f2ffff", a))
    im.save("block/espelho_dagua")
    shards(3, ASH, 8, rgb("#4a5a62")).save("block/rocha_cinza")
    speckle(shards(4, SOIL, 10), 1, rgb("#4a5f68"), 7).save("block/terra_fosca")
    top = shards(5, SILVER, 14); speckle(top, 2, rgb("#c9f2e8"), 4).save("block/relva_prata_top")
    side = shards(4, SOIL, 10)
    r = random.Random(8)
    for x in range(16):
        d = 2 + r.randrange(4)
        for y in range(d): side.set(x, y, SILVER[r.randrange(4)])
        side.set(x, d, rgb("#5f958d"))
    side.save("block/relva_prata_side")
    im = Img()
    for x in range(16):
        for y in range(16): im.set(x, y, [rgb("#5b2d17"), rgb("#6d381c"), rgb("#4b2412")][(x * 5 + (y // 5) * (x % 3)) % 3])
    for x, y, l in ((3, 2, 5), (9, 7, 6), (13, 0, 4), (6, 12, 3)):
        for k in range(l): im.set(x, (y + k) % 16, AMBER[k % 2])
    im.save("block/tronco_ambar")
    im = Img()
    for x in range(16):
        for y in range(16):
            d = max(abs(x - 7.5), abs(y - 7.5)); im.set(x, y, rgb("#5b2d17") if d > 6.5 else AMBER[int(d) % 3])
    im.save("block/tronco_ambar_top")
    im = shards(9, [c[:3] + (225,) for c in AMBER] + [rgb("#ff8a5c", 225)], 9, rgb("#9c4a17"))
    im.save("block/folha_vitral")
    im = shards(11, [rgb("#b5fff0"), rgb("#7ff0dd"), rgb("#e6fffa"), rgb("#58d6c6")], 7, rgb("#3bb3a6")); im.save("block/cristal_avesso")
    ore = shards(3, ASH, 8, rgb("#4a5a62"))
    for x, y in ((3, 3), (11, 5), (6, 11), (12, 12)):
        for dx, dy, c in ((0, -1, "#ffffff"), (-1, 0, "#cfe0e2"), (0, 0, "#e9f5f4"), (1, 0, "#a9c0c4"), (0, 1, "#879fa5"), (1, 1, "#4a5a62"), (1, -1, "#ffcb6b")): ore.set(x + dx, y + dy, rgb(c))
    ore.save("block/minerio_reflexo")
    im = Img()
    for x in range(16):
        for y in range(16): im.set(x, y, mixc(rgb("#7fb9bd"), rgb("#e6fbfa"), ((x + y) % 23) / 22))
    for i in range(16): im.set(i, 15 - i, rgb("#ffffff")); im.set(i, (9 - i) % 16, rgb("#f4ffff"))
    im.save("block/espelho_de_pe")
    im = Img(fill=STEEL[1])
    im.rect(0, 0, 15, 0, STEEL[2]); im.rect(0, 0, 0, 15, STEEL[2]); im.rect(0, 15, 15, 15, STEEL[3]); im.rect(15, 0, 15, 15, STEEL[3])
    for i in range(8): im.set(4 + i, 4, STEEL[3]); im.set(4, 4 + i, STEEL[3]); im.set(4 + i, 11, STEEL[0]); im.set(11, 4 + i, STEEL[0])
    im.rect(7, 7, 8, 8, AMBER[1]); im.save("block/ladrilho_prata")
    # --- Estilhaço
    im = Img(fill=LEAD); speckle(im, 4, LEAD2, 60); speckle(im, 5, LEAD3, 14)
    im.line(0, 0, 15, 0, LEAD3); im.line(0, 15, 15, 15, rgb("#18171e")); im.save("block/chumbo")
    for n, (name, c) in enumerate((("coral", CORAL), ("cobalto", COBALT), ("mel", HONEY), ("leite", MILK))):
        im = Img(); r = random.Random(n + 40)
        for x in range(16):
            for y in range(16):
                w = math.sin(x * 0.7 + n) * 1.3 + math.sin((x + y) * 0.39 + n * 2)
                t = (math.sin(y * 0.8 + w) + 1) / 2
                q = mixc(c, (255, 255, 255, 255), 0.26 * t) if t > .5 else mixc(c, (0, 0, 0, 255), 0.17 * (1 - t))
                im.set(x, y, q[:3] + (205,))
        for _ in range(3): im.set(r.randrange(16), r.randrange(16), (255, 255, 255, 235))
        im.save("block/vitral_" + name)
    shards(17, [rgb("#e9c8b4"), rgb("#f3d9c6"), rgb("#dcb39c")], 9, rgb("#c6957e")).save("block/crosta")
    im = Img(fill=LEAD)
    for bx, by, c in ((1, 1, HONEY), (9, 1, CORAL), (1, 9, MILK), (9, 9, HONEY)):
        im.rect(bx, by, bx + 5, by + 5, c); im.rect(bx + 1, by + 1, bx + 3, by + 3, mixc(c, (255, 255, 255, 255), .6))
    im.save("block/lume_vitral")
    # --- Fundo
    im = Img(); r = random.Random(12)
    for x in range(16):
        for y in range(16): im.set(x, y, PAPER[0] if r.random() < .7 else r.choice(PAPER))
    for _ in range(4):
        x, y = r.randrange(16), r.randrange(16)
        for k in range(r.randrange(2, 5)): im.set((x + k) % 16, (y + k // 2) % 16, rgb("#d9ceb6"))
    im.save("block/papel")
    im = Img(); r = random.Random(13)
    for y in range(16):
        base = r.uniform(.35, .6)
        for x in range(16): im.set(x, y, mixc(PAPER[0], INK3, min(1, max(0, base + r.uniform(-.09, .09)))))
    im.save("block/aguada")
    im = Img(fill=INK); speckle(im, 14, INK2, 70); speckle(im, 15, INK3, 14); im.save("block/nanquim")
    im = Img(fill=RED); speckle(im, 16, RED2, 40); speckle(im, 17, rgb("#b32a13"), 34); im.save("block/vermelhao")
    # --- altares: topo e lado
    for name, base, hi, eye in (("altar_narciso", STEEL, AMBER[1], AMBER[3]), ("altar_caleidoscopio", [LEAD3, LEAD2, LEAD3, LEAD], CORAL, HONEY), ("altar_reflexo", [INK3, INK2, INK3, INK], RED, RED2)):
        im = Img(fill=base[1])
        for x in range(16):
            for y in range(16):
                d = math.hypot(x - 7.5, y - 7.5); a = math.atan2(y - 7.5, x - 7.5)
                petal = 4.2 + 2.4 * abs(math.cos(a * 3))
                im.set(x, y, eye if d < 1.8 else base[3] if d < 2.8 else hi if d < petal else base[0] if d > 7.6 else base[1])
        im.save(f"block/{name}_top")
        im = Img(fill=base[1]); im.rect(0, 0, 15, 2, base[0]); im.rect(0, 13, 15, 15, base[3]); im.rect(3, 3, 12, 12, base[3]); im.rect(5, 5, 10, 10, base[1])
        for k in range(3): im.line(7 - k, 7, 7, 5 - k // 2, hi); im.line(8 + k, 7, 8, 5 - k // 2, hi)
        im.rect(7, 7, 8, 10, eye); im.save(f"block/{name}_side")

def items():
    P = {"w": rgb("#ffffff"), "s": STEEL[0], "S": STEEL[1], "d": STEEL[3], "k": rgb("#3a4a52"), "a": AMBER[1], "A": AMBER[0], "y": AMBER[3], "b": rgb("#5b2d17"),
         "c": CORAL, "C": rgb("#c23a29"), "u": COBALT, "h": HONEY, "m": MILK, "l": LEAD, "L": LEAD3, "i": INK, "I": INK3, "r": RED, "R": RED2, "p": PAPER[0], "P": rgb("#cbbf a5".replace(" ", "")), "t": rgb("#8fc9bd"), "T": rgb("#4f8f87")}
    A = {
    "caco_de_espelho": ["", "", "          kk", "        kkwsk", "       kwwsSk", "      kwwsSSk", "     kwwssSk", "    kwwssSSk", "    kwssSSk", "   kwssSSdk", "   kssSSdk", "   ksSSdk", "    kSdk", "     kk"],
    "po_de_prata": ["", "", "", "       w", "     w", "         w", "      kk", "    kkssk  w", "   ksswsSk", "  kswssSsSk", " ksssSwSSSdk", " ksSSSSSddk", "  kkkkkkkk"],
    "gota_de_mercurio": ["", "", "       k", "       k", "      kwk", "      kwk", "     kwwsk", "     kwssk", "    kwwssSk", "    kwssSSk", "    kwssSSk", "    ksSSSdk", "     kSddk", "      kkk"],
    "seiva_ambar": ["", "", "      bbb", "     bAyab", "    bAyyaAb", "   bAyyaaAb", "   bAyaaaAb", "  bAayaaaAb", "  bAaaaaAb", "  bAAaaAAb", "   bbAAbb", "     bb"],
    "lasca_vitral": ["", "         ll", "        lcl", "       lccl", "      lcccl", "     lllllll", "    luulhhhl", "   luuulhhl", "  luuuulhl", "  lllllll", "  lmmmml", "   lmmml", "    lmml", "     lml", "      ll"],
    "chumbo_fundido": ["", "", "", "", "     llllll", "    lLLLLLLl", "   lLwLLLLLLl", "  lLLLLLLLLLLl", "  llllllllllll", "  lLLlLLLlLLLl", "  lLLLLLLLLLLl", "   llllllllll"],
    "tinta_viva": ["", "      pp", "     pPPp", "      PP", "     pPPp", "    pIIIIp", "   pIiiiiIp", "  pIiiriiiIp", "  pIiirriiIp", "  pIiiiriiIp", "  pIiiiiiiIp", "   pIiiiiIp", "    pppppp"],
    "reflexo_engarrafado": ["", "      bb", "     bAAb", "      ss", "     swws", "    swttws", "   swtTTtws", "   stTyyTts", "   stTyyTts", "   stTTTTts", "   stTyyTts", "    sttttS", "     SSSS"],
    "olho_de_vitral": ["", "", "", "     llllll", "   llcclhhll", "  lccclllhhhl", " lcccluuulhhhl", " lllluuwuullll", " lmmmluuulcccl", "  lmmmlllcccl", "   llmmlccll", "     llllll"],
    "pincel_vermelho": ["            rr", "           rRr", "          rRr", "         rRr", "        rRr", "       rRr", "      lLl", "     lLl", "    PpP", "   PppP", "  Pppi", "  Ppii", " Piii", " iii", " i"],
    "coracao_de_narciso": ["", "      ss", "   ss swws ss", "  swwsswwsswws", "  swwwsyyswwws", "   sswyAAyws", "  swwyAbbAywws", " swwwyAbbAywwws", "  sswwyAAywwss", "    swwyywws", "   swwwsswwws", "   swws  swws", "    ss    ss"],
    "lente_caleidoscopica": ["", "     LLLLLL", "   LLccLhhLL", "  LccccLhhhhL", "  LccccLhhhhL", " LLLcccLhhhLLL", " LuuLLwwwwLLmmL", " LuuuLwwwwLmmmL", " LuuuLwwwwLmmmL", " LuuLLwwwwLLmmL", " LLLhhhLcccLLL", "  LhhhhLccccL", "  LhhhhLccccL", "   LLhhLccLL", "     LLLLLL"],
    "rosto_do_reflexo": ["", "    iiiiiii", "   iIIIIIIIi", "  iIIIIIIIIIi", "  iIIIIrIIIIi", "  iIppIrIppIi", "  iIppIrIppIi", "  iIIIrrIIIIi", "  iIIIrIIIIIi", "  iIIIrIIIIIi", "  iIIIrrIIIIi", "   iIIIrIIIi", "    iIIrIIi", "     iirii"],
    "diario": ["", "  lllllllllll", "  lSSSSlSSSSSl", "  lSwsSlSsSSSl", "  lSwsslssSSSl", "  lSswwlwsSSSl", "  lSsyyyywsSSl", "  lSSyAAywsSSl", "  lSswyywwsSSl", "  lSwwslwwsSSl", "  lSwssllssSSl", "  lSssSlSSSSSl", "  lSSSSlSSSSSl", "  lllllllllllp", "   pppppppppp"],
    "estilhaco_voador": ["", "", "         www", "        wssk", "       wwsk", "      wwsSk", "   k wwsSk", "   kwwsSk", "   kwssk", "   wssSk", "  wskkk", "  kk"],
    }
    for n, rows in A.items():
        im = art([r.ljust(16) for r in rows] + [" " * 16] * (16 - len(rows)), P); im.im = im.im.crop((0, 0, 16, 16)); im.save("item/" + n)
    # Espelhos de mão: o mesmo cabo, três vidros.
    for n, frame, hi, glass in (("espelho_de_mao", STEEL[3], STEEL[0], [rgb("#bff0ee"), rgb("#8fd6d3"), rgb("#f4ffff")]),
                                ("espelho_partido", LEAD, LEAD3, [CORAL, COBALT, HONEY]), ("espelho_negro", INK, RED, [INK2, INK3, rgb("#5a5966")])):
        im = Img()
        for x in range(16):
            for y in range(16):
                d = math.hypot((x - 9.5) * 1.1, y - 5.5)
                if d < 3.7:
                    if n == "espelho_partido": c = glass[int((math.atan2(y - 5.5, x - 9.5) + math.pi) / 2.1) % 3]
                    else: c = glass[2] if (x + y) in (12, 13) else glass[1] if x + y > 15 else glass[0]
                    im.set(x, y, c)
                elif d < 5.3: im.set(x, y, hi if x + y < 14 else frame)
        for k in range(5): im.set(5 - k, 10 + k, frame); im.set(6 - k, 10 + k, hi)
        im.save("item/" + n)
    # Armas
    im = Img()
    for k in range(10):
        x, y = 4 + k, 11 - k
        im.set(x, y, rgb("#ffffff")); im.set(x + 1, y, STEEL[0]); im.set(x, y - 1, rgb("#8fd6d3"))
        if k % 3 == 1: im.set(x + 1, y + 1, STEEL[3])
    im.line(2, 9, 6, 13, AMBER[0]); im.line(3, 9, 6, 12, AMBER[3]); im.line(1, 14, 3, 12, rgb("#5b2d17")); im.set(0, 15, AMBER[1]); im.save("item/lamina_reflexa")
    im = Img()
    for k in range(9): im.set(1 + k, 14 - k, LEAD3); im.set(2 + k, 14 - k, LEAD)
    for x in range(16):
        for y in range(16):
            u, v = (x - 10.5) + (y - 4.5), (x - 10.5) - (y - 4.5)
            if abs(u) <= 3 and abs(v) <= 7:
                edge = abs(u) > 2 or abs(v) > 6 or abs(v) == 2
                im.set(x, y, LEAD if edge else (CORAL if v < -2 else COBALT if v > 2 else HONEY))
    im.save("item/martelo_vitral")
    im = Img()
    for k in range(9): im.set(1 + k, 14 - k, RED); im.set(2 + k, 14 - k, rgb("#b32a13"))
    im.rect(9, 5, 11, 6, PAPER[0]); im.set(10, 4, PAPER[0]); im.set(9, 7, rgb("#cbbfa5"))
    for x, y in ((11, 4), (12, 4), (12, 3), (13, 3), (13, 2), (14, 2), (14, 1), (15, 0), (11, 3), (12, 2), (13, 1), (12, 5), (13, 4), (14, 3), (15, 1)): im.set(x, y, INK)
    im.set(13, 2, INK3); im.save("item/pincel_do_fundo")
    # Armadura
    arm = {"elmo": ["", "", "", "    kkkkkkkk", "   kswwssSSdk", "   kswwssSSdk", "   ksskkkkSdk", "   ksk yy kdk", "   kskyAAykdk", "   ksk yy kdk", "   kkk    kkk"],
           "peitoral": ["", "  kkk    kkk", " kswsk  kSSdk", " kswsskkSSSdk", " kkswsssSSSkk", "   kswyyssk", "   ksyAAySk", "   kswyysSk", "   kswssSSk", "   ksssSSdk", "   kssSSSdk", "    kkkkkk"],
           "calcas": ["", "", "   kkkkkkkkk", "   kswyAySdk", "   ksssSSSdk", "   kswkkkSdk", "   kswk kSdk", "   kssk kSdk", "   kssk kSdk", "   kssk kSdk", "   kSSk kddk", "   kkkk kkkk"],
           "botas": ["", "", "", "", "   kkk  kkk", "   ksk  ksk", "   ksk  ksk", "   ksk  ksk", "  kwsk  kwsk", " kwssk kwssk", " kyAsk kyAsk", " kkkkk kkkkk"]}
    for n, rows in arm.items():
        im = art([r.ljust(16) for r in rows] + [" " * 16] * (16 - len(rows)), P); im.im = im.im.crop((0, 0, 16, 16)); im.save("item/" + n + "_de_mercurio")
    for layer in ("humanoid", "humanoid_leggings"):
        im = Img(64, 32); r = random.Random(3)
        for x in range(64):
            for y in range(32):
                g = mixc(STEEL[3], STEEL[2], ((x * 3 + y * 2) % 13) / 12); im.set(x, y, g)
        for x in range(64):
            for y in range(32):
                if y % 8 == 7: im.set(x, y, rgb("#4f656c"))
                if (x + 2 * y) % 19 == 0: im.set(x, y, rgb("#ffffff"))
        # Abre o rosto do elmo e põe o âmbar no peito.
        im.rect(9, 11, 14, 14, T); im.rect(32, 0, 63, 15, T)
        im.rect(23, 21, 24, 22, AMBER[3]); im.rect(22, 23, 25, 23, AMBER[0])
        im.save(f"entity/equipment/{layer}/mercurio")

def mobs():
    """Folhas 64x64 com 16 materiais de 16x16; os modelos citam o número do material."""
    def sheet(name, tiles):
        out = Image.new("RGBA", (64, 64))
        for i, t in tiles.items(): out.paste(t.im.crop((0, 0, 16, 16)), (i % 4 * 16, i // 4 * 16))
        p = os.path.join(ROOT, "block/mob", name + ".png"); os.makedirs(os.path.dirname(p), exist_ok=True); out.save(p)
    def solid(c, seed=0, var=.10, n=60):
        im = Img(fill=c); r = random.Random(seed)
        for _ in range(n):
            t = r.uniform(0, var); im.set(r.randrange(16), r.randrange(16), mixc(c, (255, 255, 255, 255) if r.random() < .5 else (0, 0, 0, 255), t))
        return im
    def pane(c, border=LEAD):
        im = solid(c, 5, .25, 80); im.rect(0, 0, 15, 0, border); im.rect(0, 0, 0, 15, border); im.rect(0, 15, 15, 15, border); im.rect(15, 0, 15, 15, border)
        im.line(2, 9, 9, 2, mixc(c, (255, 255, 255, 255), .6)); return im
    def mirror():
        im = Img()
        for x in range(16):
            for y in range(16): im.set(x, y, mixc(rgb("#7fb9bd"), rgb("#effffe"), min(1, (x + y) / 26)))
        im.line(0, 7, 7, 0, rgb("#ffffff")); im.line(0, 9, 9, 0, rgb("#ffffff")); return im
    glass = shards(21, [rgb("#9fded8"), rgb("#7cc4c2"), rgb("#c4f3ec"), rgb("#69aeb0")], 8, rgb("#e9fffb"))
    face = mirror(); face.line(3, 0, 5, 5, rgb("#2f4b52")); face.line(5, 5, 2, 9, rgb("#2f4b52")); face.line(5, 5, 7, 9, rgb("#2f4b52"))
    sheet("vitreo", {0: glass, 1: face, 2: solid(STEEL[1], 1), 3: solid(rgb("#2a4750"), 2), 4: solid(AMBER[1], 3, .3), 5: solid(rgb("#e9fffb"), 4, .1)})
    mask = solid(rgb("#e8f4f2"), 6, .06)
    for x in (1, 2, 5, 6): mask.rect(x, 3, x, 4, rgb("#1d3a40"))
    mask.rect(3, 7, 4, 8, rgb("#1d3a40")); mask.set(2, 5, rgb("#7fb9bd")); mask.set(2, 6, rgb("#7fb9bd"))
    sheet("eco", {0: solid(rgb("#e8f4f2"), 6, .06), 1: mask, 2: solid(rgb("#a8cfcd"), 7), 3: solid(rgb("#6fa3a5"), 8), 4: solid(AMBER[1], 9)})
    fur = Img()
    for x in range(16):
        for y in range(16): fur.set(x, y, mixc(rgb("#8fa9b0"), rgb("#f2fbfb"), (math.sin(x * .9 + math.sin(y * .7) * 1.5) + 1) / 2))
    ff = Img(fill=rgb("#d6e6e8")); ff.rect(0, 3, 1, 5, rgb("#ffffff")); ff.rect(6, 3, 7, 5, rgb("#ffffff")); ff.set(1, 2, AMBER[1]); ff.set(6, 2, AMBER[1]); ff.set(1, 1, INK); ff.set(6, 1, INK)
    sheet("raposa", {0: fur, 1: ff, 2: solid(rgb("#f7ffff"), 3, .04), 3: solid(rgb("#5c757d"), 4), 4: solid(INK, 5), 5: solid(AMBER[1], 6)})
    st = {0: pane(CORAL), 1: pane(COBALT), 2: pane(HONEY), 3: pane(MILK), 4: solid(LEAD, 1, .16), 5: solid(LEAD3, 2, .16), 6: solid(rgb("#fff3c2"), 3, .05)}
    def eye(n):
        im = Img(fill=LEAD); c = (n - 1) / 2; u = n / 16
        for x in range(n):
            for y in range(n):
                d = math.hypot(x - c, y - c) / u; a = int((math.atan2(y - c, x - c) + math.pi) / math.pi * 6)
                im.set(x, y, LEAD if d > 8 else [CORAL, HONEY, COBALT][a % 3] if d > 3.8 else LEAD if d > 2 else rgb("#ffffff"))
        return im
    st[7], st[8] = eye(10), eye(7)
    for n in ("caco", "lasca", "prisma", "caleidoscopio"): sheet(n, st)
    ghost = {k: (lambda im: im)(v) for k, v in st.items()}
    def pale(im):
        o = Img()
        for x in range(16):
            for y in range(16): o.set(x, y, mixc(im.px[x, y], rgb("#ffd9c4"), .28))
        return o
    sheet("ilusao", {k: pale(v) for k, v in ghost.items()})
    ink = solid(INK, 1, .13, 50); drip = solid(INK, 2, .08)
    r = random.Random(5)
    for x in range(16): drip.rect(x, r.randrange(9, 16), x, 15, T)
    pm = solid(PAPER[0], 3, .05); pm.rect(3, 1, 4, 8, RED); pm.set(3, 0, RED); pm.set(4, 9, RED); pm.rect(1, 3, 1, 4, INK); pm.rect(6, 3, 6, 4, INK)
    sheet("retinto", {0: ink, 1: pm, 2: drip, 3: solid(PAPER[0], 4, .06), 4: solid(RED, 5), 5: solid(rgb("#77767a"), 6)})
    coat = solid(rgb("#3b4a63"), 7, .10); coat.rect(7, 0, 8, 15, rgb("#29344a")); coat.set(6, 3, HONEY); coat.set(6, 7, HONEY); coat.set(6, 11, HONEY)
    apron = solid(rgb("#8a5a34"), 8, .12)
    lamp = pane(HONEY); lamp.rect(7, 0, 8, 15, LEAD); lamp.rect(0, 7, 15, 8, LEAD); lamp.rect(2, 2, 5, 5, rgb("#fff6cf")); lamp.rect(10, 10, 13, 13, CORAL)
    lf = Img(fill=HONEY); lf.rect(0, 0, 7, 0, LEAD); lf.rect(0, 0, 0, 7, LEAD); lf.rect(7, 0, 7, 7, LEAD); lf.rect(0, 7, 7, 7, LEAD); lf.rect(2, 3, 2, 4, INK); lf.rect(5, 3, 5, 4, INK); lf.set(3, 5, CORAL); lf.set(4, 5, CORAL)
    sheet("vidraceiro", {0: coat, 1: lf, 2: lamp, 3: apron, 4: solid(LEAD, 9, .15), 5: pane(COBALT), 6: pane(CORAL), 7: solid(rgb("#e7c9a4"), 10, .06)})
    petal = Img()
    for x in range(16):
        for y in range(16): petal.set(x, y, mixc(rgb("#fffdf2"), rgb("#f3dfae"), y / 15 * .8))
    petal.line(4, 0, 4, 15, rgb("#e9cf95"))
    robe = Img()
    for x in range(16):
        for y in range(16): robe.set(x, y, mixc(rgb("#3f7f7c"), rgb("#a5dccf"), ((x * 3) % 7) / 7))
    face = mirror()
    for i in range(16): face.set(i, 0, AMBER[0]); face.set(i, 15, AMBER[0])
    sheet("narciso", {0: robe, 1: face, 2: petal, 3: solid(AMBER[1], 11, .2), 4: solid(AMBER[2], 12, .15), 5: solid(rgb("#e4efe9"), 13, .06), 6: glass, 7: solid(rgb("#274b4f"), 14)})
    crack = solid(INK, 15, .10); crack.line(9, 0, 6, 5, RED); crack.line(6, 5, 9, 9, RED2); crack.line(9, 9, 5, 15, RED)
    rf = Img(fill=INK); rf.rect(1, 3, 2, 4, PAPER[1]); rf.rect(5, 3, 6, 4, PAPER[1]); rf.line(4, 0, 3, 3, RED); rf.line(3, 3, 4, 7, RED2)
    sheet("reflexo", {0: ink, 1: rf, 2: crack, 3: solid(PAPER[0], 16, .05), 4: solid(RED, 17), 5: drip, 6: solid(rgb("#5a5966"), 18)})

def gui():
    im = Img(128, 128)
    for x in range(128):
        for y in range(128): im.set(x, y, INK2 if (x * 7 + y * 3) % 31 else INK3)
    im.save("gui/sprites/fundo")
    Image.open(os.path.join(ROOT, "block/papel.png")).save(os.path.join(ROOT, "gui/fundo_conquistas.png"))

if __name__ == "__main__":
    blocks(); items(); mobs(); gui(); print("texturas ok")
