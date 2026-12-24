#!/usr/bin/env python3
"""Escreve blocos, itens, criaturas, receitas, saques, biomas, conquistas e idiomas do mod."""
import json, os, shutil
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."); ID = "the_reflexs"
def w(path, d):
    p = os.path.join(R, path); os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8") as f: json.dump(d, f, ensure_ascii=False, indent=1); f.write("\n")
def q(i): return i if ":" in i else f"{ID}:{i}"
for d in (f"assets/{ID}/blockstates", f"assets/{ID}/models", f"assets/{ID}/items", f"assets/{ID}/lang", "data"): shutil.rmtree(os.path.join(R, d), ignore_errors=True)
pt, en = {}, {}
def name(key, p, e): pt[key], en[key] = p, e

# ---------------------------------------------------------------- blocos: id, template, propriedades, PT, EN, tipo de modelo, ferramenta
GLASS = {"hardness": .6, "explosion_resistance": .6, "sounds": "minecraft:glass"}
STONE = {"hardness": 1.8, "explosion_resistance": 6.0, "sounds": "minecraft:deepslate"}
BLOCKS = [
 ("espelho_dagua", "white_stained_glass", {**GLASS, "hardness": 1.2, "explosion_resistance": 1200.0, "light": 3}, "Espelho-d'Água", "Mirrorwater", "all", "pickaxe"),
 ("rocha_cinza", "stone", {**STONE, "requires_tool": True}, "Rocha-Cinza", "Ashglass Rock", "all", "pickaxe"),
 ("terra_fosca", "dirt", {"hardness": .5}, "Terra Fosca", "Matte Soil", "all", "shovel"),
 ("relva_prata", "dirt", {"hardness": .6, "sounds": "minecraft:grass_block"}, "Relva-Prata", "Silvergrass", "grass", "shovel"),
 ("tronco_ambar", "oak_log", {"hardness": 2.0}, "Tronco de Âmbar", "Amber Log", "log", "axe"),
 ("folha_vitral", "oak_leaves", {"hardness": .2, "sounds": "minecraft:glass", "light": 4}, "Folha-Vitral", "Glasspane Leaves", "all", "hoe"),
 ("cristal_avesso", "stone", {"hardness": 1.0, "explosion_resistance": 1.5, "sounds": "minecraft:amethyst_block", "light": 12}, "Cristal do Avesso", "Obverse Crystal", "all", "pickaxe"),
 ("minerio_reflexo", "stone", {"hardness": 3.0, "explosion_resistance": 3.0, "sounds": "minecraft:deepslate", "requires_tool": True, "light": 4}, "Minério de Reflexo", "Reflection Ore", "all", "pickaxe"),
 ("espelho_de_pe", "stone", {"hardness": 1.5, "sounds": "minecraft:glass", "light": 7}, "Espelho de Pé", "Standing Mirror", "all", "pickaxe"),
 ("ladrilho_prata", "stone", {**STONE, "requires_tool": True}, "Ladrilho de Prata", "Silver Tile", "all", "pickaxe"),
 ("chumbo", "stone", {"hardness": 2.5, "explosion_resistance": 8.0, "sounds": "minecraft:netherite_block", "requires_tool": True}, "Chumbo de Vitral", "Lead Came", "all", "pickaxe"),
 ("vitral_coral", "red_stained_glass", {**GLASS, "light": 5}, "Vitral Coral", "Coral Stained Pane", "all", "pickaxe"),
 ("vitral_cobalto", "blue_stained_glass", {**GLASS, "light": 5}, "Vitral Cobalto", "Cobalt Stained Pane", "all", "pickaxe"),
 ("vitral_mel", "orange_stained_glass", {**GLASS, "light": 5}, "Vitral Mel", "Honey Stained Pane", "all", "pickaxe"),
 ("vitral_leite", "white_stained_glass", {**GLASS, "light": 5}, "Vitral Leite", "Milk Stained Pane", "all", "pickaxe"),
 ("crosta", "stone", {"hardness": 1.2, "sounds": "minecraft:calcite"}, "Crosta", "Crust", "all", "pickaxe"),
 ("lume_vitral", "stone", {"hardness": .8, "sounds": "minecraft:glass", "light": 15}, "Lume de Vitral", "Stained Lantern", "all", "pickaxe"),
 ("papel", "stone", {"hardness": .7, "sounds": "minecraft:bamboo"}, "Papel", "Paper Ground", "all", "axe"),
 ("aguada", "stone", {"hardness": 1.2, "sounds": "minecraft:calcite"}, "Aguada", "Ink Wash", "all", "pickaxe"),
 ("nanquim", "stone", {"hardness": 1.8, "sounds": "minecraft:basalt"}, "Nanquim", "Ink Stone", "all", "pickaxe"),
 ("vermelhao", "stone", {"hardness": 1.5, "sounds": "minecraft:bamboo_planks", "light": 6}, "Vermelhão", "Vermilion", "all", "axe"),
 ("altar_narciso", "stone", {"hardness": -1.0, "explosion_resistance": 3600000.0, "light": 10}, "Altar de Narciso", "Altar of Narcissus", "altar", None),
 ("altar_caleidoscopio", "stone", {"hardness": -1.0, "explosion_resistance": 3600000.0, "light": 10}, "Altar do Caleidoscópio", "Altar of the Kaleidoscope", "altar", None),
 ("altar_reflexo", "stone", {"hardness": -1.0, "explosion_resistance": 3600000.0, "light": 10}, "Altar do Reflexo", "Altar of the Reflection", "altar", None),
]
SHARD_DROP = {"vitral_coral", "vitral_cobalto", "vitral_mel", "vitral_leite"}
tools = {}
# Formato do Minecraft 26: `modifier` e `condition`, e toda peça diz o seu `type`.
def entry(i, fns=(), **k): return {"type": "minecraft:item", "name": q(i), **({"modifier": list(fns)} if fns else {}), **k}
def count(a, b): return {"type": "minecraft:set_count", "count": a if a == b else {"type": "minecraft:uniform", "min": a, "max": b}}
LOOTING = {"type": "minecraft:enchanted_count_increase", "enchantment": "minecraft:looting", "count": {"type": "minecraft:uniform", "min": 0, "max": 1}}
for b, tpl, props, p, e, kind, tool in BLOCKS:
    d = {"template": f"minecraft:{tpl}", "properties": props}
    if kind == "altar": d["components"] = {"minecraft:rarity": "epic"}
    w(f"data/{ID}/horizon/block/{b}.json", d); name(f"block.{ID}.{b}", p, e)
    t = f"{ID}:block/{b}"
    if kind == "all": model = {"parent": "minecraft:block/cube_all", "textures": {"all": t}}
    elif kind == "grass": model = {"parent": "minecraft:block/cube_bottom_top", "textures": {"top": t + "_top", "side": t + "_side", "bottom": f"{ID}:block/terra_fosca"}}
    elif kind == "log": model = {"parent": "minecraft:block/cube_column", "textures": {"end": t + "_top", "side": t}}
    else: model = {"parent": "minecraft:block/cube_bottom_top", "textures": {"top": t + "_top", "side": t + "_side", "bottom": t + "_side"}}
    w(f"assets/{ID}/models/block/{b}.json", model)
    if kind == "log":
        w(f"assets/{ID}/blockstates/{b}.json", {"variants": {"axis=y": {"model": t}, "axis=z": {"model": t, "x": 90}, "axis=x": {"model": t, "x": 90, "y": 90}}})
    else: w(f"assets/{ID}/blockstates/{b}.json", {"variants": {"": {"model": t}}})
    w(f"assets/{ID}/items/{b}.json", {"model": {"type": "minecraft:model", "model": t}})
    if tool: tools.setdefault(tool, []).append(q(b))
    if kind == "altar": continue
    survive = {"type": "minecraft:survives_explosion"}
    if b == "minerio_reflexo": pool = [entry("gota_de_mercurio", [count(1, 3), {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune", "formula": "minecraft:ore_drops"}])]
    elif b == "folha_vitral": pool = [entry("seiva_ambar", condition={"type": "minecraft:random_chance", "chance": .12})]
    elif b == "relva_prata": pool = [entry("terra_fosca")]
    elif b in SHARD_DROP: pool = [entry("lasca_vitral", [count(1, 2)])]
    elif b == "cristal_avesso": pool = [entry("po_de_prata", [count(1, 3)])]
    else: pool = [entry(b)]
    w(f"data/{ID}/loot_table/blocks/{b}.json", {"type": "minecraft:block", "random_sequence": f"{ID}:blocks/{b}", "pools": [{"rolls": 1, "entries": pool, "condition": survive}]})
for t, v in tools.items(): w(f"data/minecraft/tags/block/mineable/{t}.json", {"values": v})
w("data/minecraft/tags/block/logs_that_burn.json", {"values": [q("tronco_ambar")]}); w("data/minecraft/tags/item/logs_that_burn.json", {"values": [q("tronco_ambar")]})
w("data/minecraft/tags/block/leaves.json", {"values": [q("folha_vitral")]})
# Tudo o que devolve a sua imagem: os espelhos de mão também funcionam apontados para água.
w(f"data/{ID}/tags/block/refletores.json", {"values": [q("espelho_dagua"), q("espelho_de_pe")]})

# ---------------------------------------------------------------- itens
def mod(kind, amount, slot, ident=None, op="add_value"):
    return {"type": f"minecraft:{kind}", "id": ident or f"minecraft:base_{kind}", "amount": amount, "operation": op, "slot": slot}
def weapon(tpl, dmg, speed, dur):
    return {"template": f"minecraft:{tpl}", "rarity": "rare", "components": {"minecraft:max_damage": dur, "minecraft:attribute_modifiers": [mod("attack_damage", dmg - 1, "mainhand"), mod("attack_speed", speed - 4, "mainhand")]}}
def armor(tpl, slot, piece, a, dur):
    return {"template": f"minecraft:{tpl}", "rarity": "rare", "components": {"minecraft:max_damage": dur,
        "minecraft:equippable": {"slot": slot, "asset_id": f"{ID}:mercurio", "equip_sound": "minecraft:item.armor.equip_chain"},
        "minecraft:attribute_modifiers": [mod("armor", a, slot, f"{ID}:armor.{piece}"), mod("armor_toughness", 2.5, slot, f"{ID}:toughness.{piece}")]}}
plain = lambda rarity="common", stack=64: {"template": "minecraft:stick", "max_stack_size": stack, "rarity": rarity}
glint = lambda d: {**d, "components": {**d.get("components", {}), "minecraft:enchantment_glint_override": True}}
ITEMS = [
 ("diario", plain("uncommon", 1), "Diário dos Reflexos", "Journal of Reflections", "gen"),
 ("caco_de_espelho", plain(), "Caco de Espelho", "Mirror Shard", "gen"),
 ("po_de_prata", plain(), "Pó de Prata", "Silver Dust", "gen"),
 ("gota_de_mercurio", plain(), "Gota de Mercúrio", "Quicksilver Drop", "gen"),
 ("seiva_ambar", plain(), "Seiva de Âmbar", "Amber Sap", "gen"),
 ("lasca_vitral", plain(), "Lasca de Vitral", "Stained Splinter", "gen"),
 ("chumbo_fundido", plain(), "Chumbo Fundido", "Molten Lead", "gen"),
 ("tinta_viva", plain(), "Tinta Viva", "Living Ink", "gen"),
 ("espelho_de_mao", plain("uncommon", 1), "Espelho de Mão", "Hand Mirror", "hand"),
 ("espelho_partido", plain("rare", 1), "Espelho Partido", "Broken Mirror", "hand"),
 ("espelho_negro", plain("epic", 1), "Espelho Negro", "Black Mirror", "hand"),
 ("reflexo_engarrafado", glint(plain("uncommon", 16)), "Reflexo Engarrafado", "Bottled Reflection", "gen"),
 ("olho_de_vitral", glint(plain("rare", 16)), "Olho de Vitral", "Stained Eye", "gen"),
 ("pincel_vermelho", glint(plain("rare", 16)), "Pincel Vermelho", "Red Brush", "gen"),
 ("coracao_de_narciso", glint(plain("epic", 16)), "Coração de Narciso", "Heart of Narcissus", "gen"),
 ("lente_caleidoscopica", glint(plain("epic", 16)), "Lente Caleidoscópica", "Kaleidoscope Lens", "gen"),
 ("rosto_do_reflexo", glint(plain("epic", 16)), "Rosto do Reflexo", "Face of the Reflection", "gen"),
 ("estilhaco_voador", plain("common", 64), "Estilhaço de Arremesso", "Throwing Shard", "gen"),
 ("lamina_reflexa", weapon("diamond_sword", 8, 1.7, 1600), "Lâmina Reflexa", "Reflex Blade", "hand"),
 ("martelo_vitral", weapon("diamond_axe", 11, .9, 1900), "Martelo de Vitral", "Stained Hammer", "hand"),
 ("pincel_do_fundo", weapon("netherite_sword", 13, 1.5, 2600), "Pincel do Fundo", "Brush of the Deep", "hand"),
 ("elmo_de_mercurio", armor("diamond_helmet", "head", "elmo", 3, 460), "Elmo de Mercúrio", "Quicksilver Helmet", "gen"),
 ("peitoral_de_mercurio", armor("diamond_chestplate", "chest", "peitoral", 8, 660), "Peitoral de Mercúrio", "Quicksilver Chestplate", "gen"),
 ("calcas_de_mercurio", armor("diamond_leggings", "legs", "calcas", 6, 620), "Calças de Mercúrio", "Quicksilver Leggings", "gen"),
 ("botas_de_mercurio", armor("diamond_boots", "feet", "botas", 3, 540), "Botas de Mercúrio", "Quicksilver Boots", "gen"),
]
LORE = {
 "espelho_de_mao": ("Use olhando para água: leva ao Avesso. Use lá dentro para voltar.", "Use it on water to enter the Obverse. Use it there to go home."),
 "espelho_partido": ("Use olhando para água ou espelho: leva ao Estilhaço.", "Use it on water or a mirror to enter the Shatter."),
 "espelho_negro": ("Use olhando para água ou espelho: leva ao Fundo.", "Use it on water or a mirror to enter the Deep."),
 "reflexo_engarrafado": ("Oferenda do Altar de Narciso.", "Offering for the Altar of Narcissus."),
 "olho_de_vitral": ("Oferenda do Altar do Caleidoscópio.", "Offering for the Altar of the Kaleidoscope."),
 "pincel_vermelho": ("Oferenda do Altar do Reflexo.", "Offering for the Altar of the Reflection."),
 "lamina_reflexa": ("Usar: troca você para as costas do alvo.", "Use: steps you behind your target."),
 "martelo_vitral": ("Usar: estilhaça tudo ao redor.", "Use: shatters everything around you."),
 "pincel_do_fundo": ("Usar: risca uma linha que apaga o que toca.", "Use: draws a line that erases what it touches."),
 "peitoral_de_mercurio": ("Conjunto completo: devolve 30% do dano corpo a corpo.", "Full set: returns 30% of melee damage."),
}
for i, d, p, e, kind in ITEMS:
    if i in LORE:
        key = f"item.{ID}.{i}.desc"; name(key, *LORE[i]); d = {**d, "components": {**d.get("components", {}), "minecraft:lore": [{"translate": key, "color": "gray", "italic": False}]}}
    w(f"data/{ID}/horizon/item/{i}.json", d); name(f"item.{ID}.{i}", p, e)
    w(f"assets/{ID}/models/item/{i}.json", {"parent": "minecraft:item/" + ("handheld" if kind == "hand" else "generated"), "textures": {"layer0": f"{ID}:item/{i}"}})
    w(f"assets/{ID}/items/{i}.json", {"model": {"type": "minecraft:model", "model": f"{ID}:item/{i}"}})
w(f"assets/{ID}/equipment/mercurio.json", {"layers": {"humanoid": [{"texture": f"{ID}:mercurio"}], "humanoid_leggings": [{"texture": f"{ID}:mercurio"}]}})
for t, ids in {"swords": ["lamina_reflexa", "pincel_do_fundo"], "axes": ["martelo_vitral"], "head_armor": ["elmo_de_mercurio"], "chest_armor": ["peitoral_de_mercurio"], "leg_armor": ["calcas_de_mercurio"], "foot_armor": ["botas_de_mercurio"]}.items():
    w(f"data/minecraft/tags/item/{t}.json", {"values": [q(i) for i in ids]})
w(f"data/{ID}/horizon/creative_tab/reflexos.json", {"title": f"itemGroup.{ID}.reflexos", "icon": q("espelho_de_mao"), "items": [q(i[0]) for i in ITEMS] + [q(b[0]) for b in BLOCKS]})
name(f"itemGroup.{ID}.reflexos", "The Reflexs", "The Reflexs")

# ---------------------------------------------------------------- criaturas: id, template, atributos, caixa, sons, xp, PT, EN
def snd(amb, hurt, death, pitch=1.0): return {"ambient": amb, "hurt": hurt, "death": death, "voice_pitch": pitch}
G = "minecraft:block.glass."; AM = "minecraft:block.amethyst_block."
MOBS = [
 ("vitreo", "vindicator", dict(max_health=26, attack_damage=5, movement_speed=.32, follow_range=28), (.7, 2.3), snd(AM + "chime", G + "hit", G + "break", .8), 1.4, "Vítreo", "Vitreous"),
 ("eco", "vex", dict(max_health=14, attack_damage=3), (.6, .8), snd(AM + "resonate", G + "hit", G + "break", 1.6), 1.2, "Eco", "Echo"),
 ("raposa", "wolf", dict(max_health=24, attack_damage=5, movement_speed=.34), (.6, .85), None, 1.0, "Raposa-Mercúrio", "Quicksilver Fox"),
 ("caco", "spider", dict(max_health=30, attack_damage=6, movement_speed=.33), (1.2, .9), snd("minecraft:block.chain.step", G + "hit", G + "break", .6), 1.4, "Caco", "Shardling"),
 ("lasca", "silverfish", dict(max_health=6, attack_damage=3, movement_speed=.34), (.4, .5), snd(AM + "hit", G + "hit", G + "break", 1.8), .5, "Lasca", "Splinter"),
 ("prisma", "vex", dict(max_health=22, attack_damage=4), (.9, 1.1), snd(AM + "chime", G + "hit", G + "break", 1.2), 1.6, "Prisma", "Prism"),
 ("retinto", "creaking", dict(max_health=40, attack_damage=9, movement_speed=.36), (.7, 2.7), snd("minecraft:entity.squid.ambient", "minecraft:entity.squid.hurt", "minecraft:entity.squid.death", .5), 2.0, "Retinto", "Inkbound"),
 ("vidraceiro", "wandering_trader", dict(max_health=60), (.6, 1.95), None, 0.0, "O Vidraceiro", "The Glazier"),
 ("narciso", "vindicator", dict(max_health=260, attack_damage=9, movement_speed=.3, knockback_resistance=.9, follow_range=48), (1.3, 3.4), snd(AM + "chime", AM + "break", "minecraft:entity.allay.death", .5), 20.0, "Narciso", "Narcissus"),
 ("caleidoscopio", "vex", dict(max_health=340, attack_damage=8), (2.2, 3.0), snd(AM + "resonate", G + "hit", G + "break", .6), 60.0, "Caleidoscópio", "Kaleidoscope"),
 ("ilusao", "vex", dict(max_health=20, attack_damage=4), (2.2, 3.0), snd("none", G + "hit", G + "break", 1.0), 0.0, "Caleidoscópio", "Kaleidoscope"),
 ("reflexo", "vindicator", dict(max_health=420, attack_damage=10, movement_speed=.36, knockback_resistance=.8, follow_range=64), (.6, 1.95), snd("none", "minecraft:entity.player.hurt", "minecraft:entity.player.death", .7), 60.0, "O Reflexo", "The Reflection"),
]
for m, tpl, attrs, (bw, bh), s, xp, p, e in MOBS:
    d = {"template": f"minecraft:{tpl}", "width": bw, "height": bh, "attributes": {f"minecraft:{k}": float(v) for k, v in attrs.items()}, "experience_multiplier": xp}
    if s: d["sounds"] = s
    w(f"data/{ID}/horizon/entity_type/{m}.json", d); name(f"entity.{ID}.{m}", p, e)
w(f"data/{ID}/horizon/entity_type/estilhaco_voador.json", {"template": "minecraft:snowball", "item": q("estilhaco_voador"), "damage": 5.0}); name(f"entity.{ID}.estilhaco_voador", "Estilhaço", "Shard")
DROPS = {"vitreo": [("caco_de_espelho", 1, 3, 1), ("seiva_ambar", 1, 1, .15)], "eco": [("gota_de_mercurio", 1, 2, 1), ("po_de_prata", 0, 2, 1)], "raposa": [("gota_de_mercurio", 0, 1, 1)],
 "caco": [("lasca_vitral", 1, 3, 1), ("chumbo_fundido", 0, 2, 1)], "lasca": [("lasca_vitral", 0, 1, 1)], "prisma": [("lasca_vitral", 2, 4, 1), ("estilhaco_voador", 2, 6, 1)], "retinto": [("tinta_viva", 1, 3, 1)],
 "narciso": [("coracao_de_narciso", 1, 1, 1), ("gota_de_mercurio", 8, 14, 1), ("caco_de_espelho", 6, 12, 1)], "caleidoscopio": [("lente_caleidoscopica", 1, 1, 1), ("lasca_vitral", 10, 18, 1), ("chumbo_fundido", 6, 10, 1)],
 "reflexo": [("rosto_do_reflexo", 1, 1, 1), ("tinta_viva", 8, 14, 1), ("minecraft:netherite_scrap", 2, 4, 1)], "vidraceiro": [], "ilusao": []}
for m, ds in DROPS.items():
    boss = m in ("narciso", "caleidoscopio", "reflexo")
    w(f"data/{ID}/loot_table/entities/{m}.json", {"type": "minecraft:entity", "random_sequence": f"{ID}:entities/{m}", "pools": [{"rolls": 1, "entries": [entry(i, [count(a, b)] + ([] if boss else [LOOTING]))], **({"condition": {"type": "minecraft:random_chance", "chance": c}} if c < 1 else {})} for i, a, b, c in ds]})

# ---------------------------------------------------------------- receitas
def shaped(out, n, pat, key, cat="misc"): w(f"data/{ID}/recipe/{out}.json", {"type": "minecraft:crafting_shaped", "category": cat, "pattern": pat, "key": {k: q(v) if ":" not in v else v for k, v in key.items()}, "result": {"id": q(out), "count": n}})
def shapeless(out, n, ing, cat="misc", as_=None): w(f"data/{ID}/recipe/{as_ or out}.json", {"type": "minecraft:crafting_shapeless", "category": cat, "ingredients": [q(i) if ":" not in i else i for i in ing], "result": {"id": q(out), "count": n}})
MC = "minecraft:"
shapeless("caco_de_espelho", 4, [MC + "glass"] * 3 + [MC + "iron_ingot"])
shapeless("diario", 1, [MC + "book", "caco_de_espelho"])
shaped("espelho_de_mao", 1, [" CC", " CC", "S  "], {"C": "caco_de_espelho", "S": MC + "stick"}, "equipment")
shaped("espelho_partido", 1, ["ACA", "CHC", "AEA"], {"A": MC + "amethyst_shard", "C": "caco_de_espelho", "H": "coracao_de_narciso", "E": "espelho_de_mao"}, "equipment")
shaped("espelho_negro", 1, ["OLO", "LVL", "OEO"], {"O": MC + "obsidian", "L": "chumbo_fundido", "V": "lente_caleidoscopica", "E": "espelho_partido"}, "equipment")
shapeless("reflexo_engarrafado", 1, [MC + "glass_bottle"] + ["caco_de_espelho"] * 4 + ["gota_de_mercurio"] * 2 + ["seiva_ambar"])
shaped("olho_de_vitral", 1, ["LCL", "CPC", "LCL"], {"L": "lasca_vitral", "C": "chumbo_fundido", "P": MC + "ender_pearl"})
shaped("pincel_vermelho", 1, ["  T", "TF ", "VT "], {"T": "tinta_viva", "F": MC + "feather", "V": "vermelhao"})
shaped("lamina_reflexa", 1, [" GC", "GCG", "SA "], {"G": "gota_de_mercurio", "C": "caco_de_espelho", "S": MC + "diamond", "A": "seiva_ambar"}, "equipment")
shaped("martelo_vitral", 1, ["LCL", "LCL", " S "], {"L": "lasca_vitral", "C": "chumbo_fundido", "S": MC + "stick"}, "equipment")
shaped("pincel_do_fundo", 1, [" TR", " PT", "S  "], {"T": "tinta_viva", "R": "rosto_do_reflexo", "P": "pincel_vermelho", "S": "vermelhao"}, "equipment")
shapeless("estilhaco_voador", 8, ["caco_de_espelho", "lasca_vitral"])
for i, pat in {"elmo_de_mercurio": ["GCG", "G G"], "peitoral_de_mercurio": ["G G", "GCG", "GGG"], "calcas_de_mercurio": ["GCG", "G G", "G G"], "botas_de_mercurio": ["G G", "G G"]}.items():
    shaped(i, 1, pat, {k: v for k, v in {"G": "gota_de_mercurio", "C": "seiva_ambar"}.items() if any(k in r for r in pat)}, "equipment")
for c, dye in (("coral", "red_dye"), ("cobalto", "blue_dye"), ("mel", "orange_dye"), ("leite", "white_dye")): shapeless("vitral_" + c, 4, ["lasca_vitral"] * 4 + [MC + dye], "building")
shaped("ladrilho_prata", 4, ["RP", "PR"], {"R": "rocha_cinza", "P": "po_de_prata"}, "building")
shaped("espelho_de_pe", 2, ["CCC", "CPC", "CCC"], {"C": "caco_de_espelho", "P": "po_de_prata"}, "building")
shaped("chumbo", 2, ["CC", "CC"], {"C": "chumbo_fundido"}, "building")
shaped("lume_vitral", 2, ["LCL", "CGC", "LCL"], {"L": "lasca_vitral", "C": "chumbo_fundido", "G": MC + "glowstone_dust"}, "building")
shapeless("vermelhao", 4, ["papel"] * 4 + [MC + "red_dye"], "building")
shapeless("oak_planks", 4, ["tronco_ambar"], "building", "tabuas_de_ambar"); f = os.path.join(R, f"data/{ID}/recipe/tabuas_de_ambar.json"); s = open(f).read().replace(f"{ID}:oak_planks", "minecraft:oak_planks"); open(f, "w").write(s)

# ---------------------------------------------------------------- biomas
def biome(i, sky, fog, water, grass, particle, prob, music, loop, p, e):
    w(f"data/{ID}/worldgen/biome/{i}.json", {"attributes": {
        "minecraft:gameplay/natural_mob_spawns": {"argument": {"spawn_costs": {}, "spawns_by_category": {}}, "modifier": "overlay"},
        "minecraft:visual/sky_color": sky, "minecraft:visual/fog_color": fog, "minecraft:visual/water_fog_color": water,
        "minecraft:visual/ambient_particles": [{"particle": {"type": f"minecraft:{particle}"}, "probability": prob}],
        "minecraft:audio/ambient_sounds": {"loop": f"minecraft:{loop}", "mood": {"sound": "minecraft:ambient.cave", "tick_delay": 6000, "block_search_extent": 8, "offset": 2.0}},
        "minecraft:audio/background_music": {"default": {"sound": f"minecraft:{music}", "min_delay": 2400, "max_delay": 9600}}},
        "carvers": [], "downfall": 0.0, "effects": {"water_color": water, "foliage_color": grass, "grass_color": grass}, "features": [[] for _ in range(11)], "has_precipitation": False, "temperature": 0.7})
    name(f"biome.{ID}.{i}", p, e)
biome("avesso", "#1c5a66", "#93d3c8", "#5fa6a3", "#a5dccf", "end_rod", .0012, "music.overworld.lush_caves", "ambient.soul_sand_valley.loop", "O Avesso", "The Obverse")
biome("estilhaco", "#e8604a", "#ffc09a", "#ff8a5c", "#ffb42c", "white_ash", .012, "music.overworld.deep_dark", "ambient.basalt_deltas.loop", "Estilhaço", "The Shatter")
biome("fundo", "#d9d1bf", "#ece5d6", "#8b8a8b", "#8b8a8b", "ash", .010, "music.end", "ambient.nether_wastes.loop", "O Fundo", "The Deep")

# ---------------------------------------------------------------- conquistas: a história em árvore
ADV = [
 ("raiz", None, "diario", "task", "The Reflexs", "Há alguém do outro lado do espelho.", "The Reflexs", "There is someone on the other side of the mirror."),
 ("avesso", "raiz", "espelho_de_mao", "task", "Do lado de lá", "Atravesse a água com o Espelho de Mão.", "The Other Side", "Cross the water with the Hand Mirror."),
 ("raposa", "avesso", "gota_de_mercurio", "task", "Focinho de prata", "Dome uma Raposa-Mercúrio.", "Silver Snout", "Tame a Quicksilver Fox."),
 ("vidraceiro", "avesso", "lume_vitral", "task", "O homem-lanterna", "Fale com o Vidraceiro.", "The Lantern Man", "Talk to the Glazier."),
 ("narciso", "avesso", "coracao_de_narciso", "challenge", "Afogado em si", "Derrote Narciso.", "Drowned in Himself", "Defeat Narcissus."),
 ("estilhaco", "narciso", "espelho_partido", "task", "Sete anos de azar", "Chegue ao Estilhaço.", "Seven Years of Bad Luck", "Reach the Shatter."),
 ("caleidoscopio", "estilhaco", "lente_caleidoscopica", "challenge", "Qual deles é você?", "Derrote o Caleidoscópio.", "Which One Is You?", "Defeat the Kaleidoscope."),
 ("fundo", "caleidoscopio", "espelho_negro", "task", "Tinta e papel", "Chegue ao Fundo.", "Ink and Paper", "Reach the Deep."),
 ("reflexo", "fundo", "rosto_do_reflexo", "challenge", "Inteiro", "Derrote o Reflexo.", "Whole", "Defeat the Reflection."),
]
for i, parent, icon, frame, tp, dp, te, de in ADV:
    k = f"advancement.{ID}.{i}"; name(k + ".title", tp, te); name(k + ".desc", dp, de)
    disp = {"icon": {"id": q(icon)}, "title": {"translate": k + ".title"}, "description": {"translate": k + ".desc"}, "frame": frame, "announce_to_chat": i != "raiz", "show_toast": i != "raiz"}
    if not parent: disp["background"] = f"{ID}:gui/fundo_conquistas"
    w(f"data/{ID}/advancement/{i}.json", {**({"parent": q(parent)} if parent else {}), "display": disp, "criteria": {"feito": {"trigger": "minecraft:impossible"}}})
w(f"data/{ID}/advancement/receitas.json", {"criteria": {"entrou": {"trigger": "minecraft:tick"}}, "rewards": {"recipes": [f"{ID}:{f[:-5]}" for f in sorted(os.listdir(os.path.join(R, f"data/{ID}/recipe")))]}})

# ---------------------------------------------------------------- textos do código
T = json.load(open(os.path.join(R, "tools/textos.json"), encoding="utf-8"))
for k, (p, e) in T.items(): name(f"{ID}.{k}", p, e)
w(f"assets/{ID}/lang/pt_br.json", dict(sorted(pt.items()))); w(f"assets/{ID}/lang/en_us.json", dict(sorted(en.items())))
print("dados ok:", len(BLOCKS), "blocos,", len(ITEMS), "itens,", len(MOBS), "criaturas,", len(pt), "textos")
