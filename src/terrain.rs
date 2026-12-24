//! Terreno das três dimensões. Código puro: a mesma semente e coluna dão sempre os mesmos blocos,
//! sem depender do jogo (os testes e a prévia chamam as mesmas funções).

/// Altura do plano do espelho em todas as dimensões: o chão do jogador é `MIRROR_Y + 1`.
pub const MIRROR_Y: i32 = 64;
pub const MIN_Y: i32 = 0;
pub const HEIGHT: i32 = 192;
/// Distância entre arenas e raio do piso de cada uma.
pub const ARENA_CELL: i32 = 320;
pub const ARENA_R: i32 = 26;
/// Raio em que o relevo se aplaina em volta da arena.
const ARENA_FLAT: f32 = 44.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dim {
    Avesso,
    Estilhaco,
    Fundo,
}

impl Dim {
    pub const ALL: [Dim; 3] = [Dim::Avesso, Dim::Estilhaco, Dim::Fundo];
    pub fn id(self) -> &'static str {
        match self {
            Dim::Avesso => "the_reflexs:avesso",
            Dim::Estilhaco => "the_reflexs:estilhaco",
            Dim::Fundo => "the_reflexs:fundo",
        }
    }
    pub fn from_id(id: &str) -> Option<Dim> {
        Dim::ALL.into_iter().find(|d| d.id() == id)
    }
    fn salt(self) -> u64 {
        match self {
            Dim::Avesso => 0xA7E5,
            Dim::Estilhaco => 0xE571,
            Dim::Fundo => 0xF0D0,
        }
    }
}

macro_rules! blocks {
    ($($v:ident = $id:literal),* $(,)?) => {
        /// Blocos que o gerador coloca.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum B { $($v),* }
        impl B {
            pub const ALL: &'static [B] = &[$(B::$v),*];
            pub fn id(self) -> &'static str { match self { $(B::$v => concat!("the_reflexs:", $id)),* } }
        }
    };
}
blocks! {
    Mirror = "espelho_dagua", Ash = "rocha_cinza", Soil = "terra_fosca", Grass = "relva_prata",
    Log = "tronco_ambar", Leaf = "folha_vitral", Crystal = "cristal_avesso", Ore = "minerio_reflexo",
    Pillar = "espelho_de_pe", AltarA = "altar_narciso", Tile = "ladrilho_prata",
    Lead = "chumbo", Coral = "vitral_coral", Cobalt = "vitral_cobalto", Honey = "vitral_mel",
    Milk = "vitral_leite", Crust = "crosta", Lamp = "lume_vitral", AltarE = "altar_caleidoscopio",
    Paper = "papel", Wash = "aguada", Ink = "nanquim", Vermilion = "vermelhao", AltarF = "altar_reflexo",
}

fn mix(mut h: u64) -> u64 {
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

/// Hash estável de um ponto inteiro.
pub fn hash(seed: i64, salt: u64, x: i32, z: i32) -> u64 {
    mix((seed as u64)
        .wrapping_add(salt.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add((x as u32 as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93))
        ^ mix((z as u32 as u64).wrapping_add(0xA5A5_5A5A_1234_4321).wrapping_mul(0xCA5A_8263_9512_1157)))
}

/// O n-ésimo sorteio de 0 a 1 de um hash.
fn unit(h: u64, n: u32) -> f32 {
    (mix(h.wrapping_add(u64::from(n).wrapping_mul(0x9E37_79B9_7F4A_7C15))) >> 40) as f32 / (1u64 << 24) as f32
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Ruído de valor de -1 a 1 com células de `scale` blocos.
fn noise(seed: i64, salt: u64, x: i32, z: i32, scale: f32) -> f32 {
    let (fx, fz) = (x as f32 / scale, z as f32 / scale);
    let (ix, iz) = (fx.floor(), fz.floor());
    let (tx, tz) = (fx - ix, fz - iz);
    let (tx, tz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let (ix, iz) = (ix as i32, iz as i32);
    let v = |dx, dz| unit(hash(seed, salt, ix + dx, iz + dz), 0) * 2.0 - 1.0;
    lerp(lerp(v(0, 0), v(1, 0), tx), lerp(v(0, 1), v(1, 1), tx), tz)
}

fn fbm(seed: i64, salt: u64, x: i32, z: i32, scale: f32) -> f32 {
    noise(seed, salt, x, z, scale) * 0.57
        + noise(seed, salt + 1, x, z, scale * 0.5) * 0.28
        + noise(seed, salt + 2, x, z, scale * 0.25) * 0.15
}

/// Centro da arena mais próxima de `(x, z)`.
pub fn nearest_arena(dim: Dim, seed: i64, x: i32, z: i32) -> [i32; 2] {
    let (cx, cz) = (x.div_euclid(ARENA_CELL), z.div_euclid(ARENA_CELL));
    let mut best = ([0, 0], i64::MAX);
    for dx in -1..=1 {
        for dz in -1..=1 {
            let (gx, gz) = (cx + dx, cz + dz);
            let h = hash(seed, dim.salt() ^ 0xA2EA, gx, gz);
            let at = |c: i32, n| c * ARENA_CELL + 90 + (unit(h, n) * (ARENA_CELL - 180) as f32) as i32;
            let c = [at(gx, 1), at(gz, 2)];
            let d = i64::from(c[0] - x).pow(2) + i64::from(c[1] - z).pow(2);
            if d < best.1 {
                best = (c, d);
            }
        }
    }
    best.0
}

fn arena_dist(dim: Dim, seed: i64, x: i32, z: i32) -> ([i32; 2], f32) {
    let c = nearest_arena(dim, seed, x, z);
    let (dx, dz) = ((x - c[0]) as f32, (z - c[1]) as f32);
    (c, (dx * dx + dz * dz).sqrt())
}

/// Escrita de um bloco pelo gerador; quem chama descarta o que cai fora do chunk.
pub type Put<'a> = dyn FnMut(i32, i32, i32, B) + 'a;

pub fn fill_chunk(dim: Dim, seed: i64, cx: i32, cz: i32, put: &mut Put<'_>) {
    match dim {
        Dim::Avesso => avesso(seed, cx, cz, put),
        Dim::Estilhaco => estilhaco(seed, cx, cz, put),
        Dim::Fundo => fundo(seed, cx, cz, put),
    }
}

/// Y dos pés de quem chega em `(x, z)`: logo acima do bloco mais alto do relevo (sem árvores).
pub fn ground(dim: Dim, seed: i64, x: i32, z: i32) -> Option<i32> {
    match dim {
        Dim::Avesso => Some(MIRROR_Y + avesso_rise(seed, x, z) + 1),
        Dim::Estilhaco => estilhaco_top(seed, x, z).map(|t| t + 1),
        Dim::Fundo => Some(MIRROR_Y + fundo_rise(seed, x, z) + 1),
    }
}

/// Lugar seguro para chegar perto de `(x, z)`.
pub fn landing(dim: Dim, seed: i64, x: i32, z: i32) -> [i32; 3] {
    for r in 0..40 {
        for i in 0..(r * 8).max(1) {
            let a = i as f32 / (r * 8).max(1) as f32 * std::f32::consts::TAU;
            let (px, pz) = (x + (a.cos() * (r * 4) as f32) as i32, z + (a.sin() * (r * 4) as f32) as i32);
            if blocked(dim, seed, px, pz) {
                continue;
            }
            if let Some(y) = ground(dim, seed, px, pz) {
                return [px, y, pz];
            }
        }
    }
    let c = nearest_arena(dim, seed, x, z);
    [c[0], MIRROR_Y + 1, c[1] + 8]
}

/// Há enfeite (árvore, traço, altar) nesta coluna?
fn blocked(dim: Dim, seed: i64, x: i32, z: i32) -> bool {
    let mut hit = false;
    let ground = ground(dim, seed, x, z).unwrap_or(0);
    fill_chunk(dim, seed, x >> 4, z >> 4, &mut |bx, by, bz, _| {
        hit |= bx == x && bz == z && by >= ground && by < ground + 3;
    });
    hit
}

// ---------------------------------------------------------------- O Avesso

/// Quanto a terra sobe acima do espelho (0 = lago). Embaixo dela há a mesma terra, invertida.
fn avesso_rise(seed: i64, x: i32, z: i32) -> i32 {
    let base = fbm(seed, 11, x, z, 92.0);
    let ridge = 1.0 - noise(seed, 21, x, z, 130.0).abs() * 2.2;
    let hill = smooth(-0.08, 0.5, base) * 15.0 + smooth(0.45, 1.0, ridge) * smooth(0.0, 0.4, base) * 22.0;
    // Socalcos: degraus largos, como vidro lascado.
    let stepped = (hill / 3.0).floor() * 3.0 + smooth(0.55, 1.0, (hill / 3.0).fract()) * 3.0;
    let (_, d) = arena_dist(Dim::Avesso, seed, x, z);
    (lerp(hill, stepped, 0.7) * smooth(ARENA_R as f32 + 2.0, ARENA_FLAT + 12.0, d)).round() as i32
}

/// Coloca o bloco e o seu reflexo.
fn twin(put: &mut Put<'_>, x: i32, up: i32, z: i32, b: B) {
    put(x, MIRROR_Y + up, z, b);
    if up != 0 {
        put(x, MIRROR_Y - up, z, b);
    }
}

fn avesso(seed: i64, cx: i32, cz: i32, put: &mut Put<'_>) {
    for x in cx * 16..cx * 16 + 16 {
        for z in cz * 16..cz * 16 + 16 {
            let rise = avesso_rise(seed, x, z);
            let (c, d) = arena_dist(Dim::Avesso, seed, x, z);
            if d <= ARENA_R as f32 {
                avesso_arena(x - c[0], z - c[1], d, x, z, put);
                continue;
            }
            if rise == 0 {
                put(x, MIRROR_Y, z, B::Mirror);
                continue;
            }
            for up in 0..=rise {
                let b = if up == rise {
                    B::Grass
                } else if up + 3 > rise {
                    B::Soil
                } else if hash(seed, 700 + (up / 2) as u64, x >> 1, z >> 1) % 61 == 0 {
                    B::Ore
                } else {
                    B::Ash
                };
                twin(put, x, up, z, b);
            }
        }
    }
    // Árvores e cristais, sorteados por célula para atravessar bordas de chunk.
    for gx in (cx * 16 - 6).div_euclid(9)..=(cx * 16 + 21).div_euclid(9) {
        for gz in (cz * 16 - 6).div_euclid(9)..=(cz * 16 + 21).div_euclid(9) {
            let h = hash(seed, 55, gx, gz);
            let (x, z) = (gx * 9 + (unit(h, 1) * 9.0) as i32, gz * 9 + (unit(h, 2) * 9.0) as i32);
            let rise = avesso_rise(seed, x, z);
            if arena_dist(Dim::Avesso, seed, x, z).1 < ARENA_FLAT {
                continue;
            }
            let grove = noise(seed, 31, x, z, 70.0);
            let roll = unit(h, 3);
            if rise >= 2 && roll < 0.40 + grove * 0.55 {
                avesso_tree(h, x, rise, z, put);
            } else if roll > 0.93 {
                // Agulha de cristal: nasce também da água.
                let tall = 3 + (unit(h, 4) * 7.0) as i32;
                for k in 1..=tall {
                    twin(put, x, rise + k, z, B::Crystal);
                    if k <= tall / 3 {
                        twin(put, x + 1, rise + k, z, B::Crystal);
                        twin(put, x, rise + k, z + 1, B::Crystal);
                    }
                }
            }
        }
    }
}

/// Árvore de copa em discos finos, como lentes empilhadas.
fn avesso_tree(h: u64, x: i32, rise: i32, z: i32, put: &mut Put<'_>) {
    let tall = 6 + (unit(h, 5) * 6.0) as i32;
    let discs = 2 + (unit(h, 6) * 2.0) as i32;
    for n in 0..discs {
        let at = rise + tall - n * 3;
        let r = 1.6 + n as f32 * 0.9 + unit(h, 7) * 0.8;
        let ir = r.ceil() as i32;
        for dx in -ir..=ir {
            for dz in -ir..=ir {
                if ((dx * dx + dz * dz) as f32) <= r * r {
                    twin(put, x + dx, at, z + dz, B::Leaf);
                }
            }
        }
    }
    for k in 1..=tall {
        twin(put, x, rise + k, z, B::Log);
    }
}

/// Os quatro espelhos de pé da arena de Narciso, em relação ao centro.
pub const PILLARS: [[i32; 2]; 4] = [[15, 0], [-15, 0], [0, 15], [0, -15]];

fn avesso_arena(dx: i32, dz: i32, d: f32, x: i32, z: i32, put: &mut Put<'_>) {
    let ring = d.round() as i32;
    let floor = if ring >= ARENA_R - 1 || ring == 18 || ring == 6 { B::Tile } else { B::Mirror };
    put(x, MIRROR_Y, z, floor);
    for [px, pz] in PILLARS {
        // Espelho de 3 de largura virado para o centro, com moldura.
        let (along, across) = if px != 0 { (dz, dx - px) } else { (dx, dz - pz) };
        if across == 0 && along.abs() <= 2 {
            for up in 1..=7 {
                let frame = along.abs() == 2 || up == 7;
                twin(put, x, up, z, if frame { B::Tile } else { B::Pillar });
            }
        }
    }
    // Dentes na borda.
    if ring == ARENA_R && (dx + dz * 3).rem_euclid(5) < 2 {
        for up in 1..=(2 + (dx * dz).rem_euclid(3)) {
            twin(put, x, up, z, B::Crystal);
        }
    }
    if dx == 0 && dz == 0 {
        put(x, MIRROR_Y + 1, z, B::AltarA);
    }
}

// ---------------------------------------------------------------- Estilhaço

const PANE: i32 = 46;

#[derive(Clone, Copy)]
struct Pane {
    c: [f32; 2],
    y: f32,
    slope: [f32; 2],
    h: u64,
}

fn pane(seed: i64, gx: i32, gz: i32) -> Pane {
    let h = hash(seed, 91, gx, gz);
    let c = [
        (gx * PANE) as f32 + (0.18 + unit(h, 1) * 0.64) * PANE as f32,
        (gz * PANE) as f32 + (0.18 + unit(h, 2) * 0.64) * PANE as f32,
    ];
    Pane {
        c,
        y: MIRROR_Y as f32 + (unit(h, 3) - 0.5) * 22.0,
        slope: [(unit(h, 4) - 0.5) * 0.52, (unit(h, 5) - 0.5) * 0.52],
        h,
    }
}

/// A placa de vitral de uma coluna: `(placa, distância à borda)`.
fn pane_at(seed: i64, x: i32, z: i32) -> (Pane, f32) {
    let (gx, gz) = (x.div_euclid(PANE), z.div_euclid(PANE));
    let mut near: [(f32, Option<Pane>); 2] = [(f32::MAX, None); 2];
    for dx in -2..=2 {
        for dz in -2..=2 {
            let p = pane(seed, gx + dx, gz + dz);
            let d = (p.c[0] - x as f32).powi(2) + (p.c[1] - z as f32).powi(2);
            if d < near[0].0 {
                near[1] = near[0];
                near[0] = (d, Some(p));
            } else if d < near[1].0 {
                near[1] = (d, Some(p));
            }
        }
    }
    let (a, b) = (near[0].1.expect("25 candidatas"), near[1].1.expect("25 candidatas"));
    let gap = ((a.c[0] - b.c[0]).powi(2) + (a.c[1] - b.c[1]).powi(2)).sqrt().max(1.0);
    (a, (near[1].0 - near[0].0) / (2.0 * gap))
}

/// Topo da placa, ou nada na fenda entre duas.
fn estilhaco_top(seed: i64, x: i32, z: i32) -> Option<i32> {
    let (_, d) = arena_dist(Dim::Estilhaco, seed, x, z);
    if d <= ARENA_R as f32 {
        return Some(MIRROR_Y);
    }
    let (p, edge) = pane_at(seed, x, z);
    // Fendas largas o bastante para ver o vazio, com pontes de chumbo onde as placas quase se tocam.
    let bridge = noise(seed, 95, x, z, 17.0) > 0.42;
    if edge < if bridge { 0.0 } else { 2.4 } {
        return None;
    }
    let y = p.y + (x as f32 - p.c[0]) * p.slope[0] + (z as f32 - p.c[1]) * p.slope[1];
    Some(lerp(MIRROR_Y as f32, y, smooth(ARENA_R as f32, ARENA_FLAT, d)).round() as i32)
}

fn estilhaco(seed: i64, cx: i32, cz: i32, put: &mut Put<'_>) {
    const GLASS: [B; 4] = [B::Coral, B::Cobalt, B::Honey, B::Milk];
    for x in cx * 16..cx * 16 + 16 {
        for z in cz * 16..cz * 16 + 16 {
            let Some(top) = estilhaco_top(seed, x, z) else { continue };
            let (c, d) = arena_dist(Dim::Estilhaco, seed, x, z);
            if d <= ARENA_R as f32 {
                estilhaco_arena(x - c[0], z - c[1], d, x, z, put);
                continue;
            }
            let (p, edge) = pane_at(seed, x, z);
            // Desenho da placa: faixas radiais a partir de um foco, separadas por chumbo.
            let (rx, rz) = (x as f32 - p.c[0], z as f32 - p.c[1]);
            let spokes = 5 + (p.h % 4) as i32;
            let turn = (rz.atan2(rx) / std::f32::consts::TAU + 0.5) * spokes as f32 + unit(p.h, 8);
            let r = (rx * rx + rz * rz).sqrt();
            let band = 9.0 + unit(p.h, 9) * 4.0;
            let on_spoke = (turn.fract() - 0.5).abs() > 0.5 - (0.55 * spokes as f32 / (std::f32::consts::TAU * r.max(1.0))).min(0.5);
            let on_ring = (r - band).abs() < 0.6;
            let lead = edge < 3.6 || (on_spoke && r > band) || on_ring;
            let tone = if r < band { p.h % 4 } else { (p.h >> 5).wrapping_add(turn.floor() as u64 % spokes as u64) % 4 };
            put(x, top, z, if lead { B::Lead } else { GLASS[tone as usize] });
            // Crosta fina por baixo das bordas, para a placa ter peso de lado.
            if edge < 5.0 {
                put(x, top - 1, z, B::Crust);
                if edge < 3.6 {
                    put(x, top - 2, z, B::Crust);
                }
            }
        }
    }
    // Lâminas em pé e candeeiros.
    const G: i32 = 23;
    for gx in (cx * 16 - 9).div_euclid(G)..=(cx * 16 + 24).div_euclid(G) {
        for gz in (cz * 16 - 9).div_euclid(G)..=(cz * 16 + 24).div_euclid(G) {
            let h = hash(seed, 77, gx, gz);
            let (x, z) = (gx * G + (unit(h, 1) * G as f32) as i32, gz * G + (unit(h, 2) * G as f32) as i32);
            if arena_dist(Dim::Estilhaco, seed, x, z).1 < ARENA_FLAT - 8.0 {
                continue;
            }
            let Some(top) = estilhaco_top(seed, x, z) else { continue };
            if unit(h, 3) < 0.5 {
                // Lâmina triangular, inclinada para um lado.
                let tall = 9 + (unit(h, 4) * 16.0) as i32;
                let (ax, az) = if h & 1 == 0 { (1, 0) } else { (0, 1) };
                let lean = unit(h, 6) * 0.5 - 0.25;
                let glass = GLASS[(h >> 9) as usize % 4];
                for k in 0..=tall {
                    let t = 1.0 - k as f32 / tall as f32;
                    let w = (t * 3.6).round() as i32;
                    let s = (k as f32 * lean).round() as i32;
                    for a in -w..=w {
                        let b = if a.abs() == w || k == 0 { B::Lead } else { glass };
                        put(x + ax * (a + s), top + k, z + az * (a + s), b);
                    }
                }
            } else if unit(h, 3) < 0.72 {
                for k in 1..=3 {
                    put(x, top + k, z, B::Lead);
                }
                put(x, top + 4, z, B::Lamp);
            }
        }
    }
}

fn estilhaco_arena(dx: i32, dz: i32, d: f32, x: i32, z: i32, put: &mut Put<'_>) {
    const GLASS: [B; 4] = [B::Coral, B::Cobalt, B::Honey, B::Milk];
    // Rosácea de doze pétalas, simétrica como num caleidoscópio.
    let a = (dz as f32).atan2(dx as f32);
    let fold = ((a / std::f32::consts::TAU * 12.0).fract().abs() - 0.5).abs() * 2.0;
    let petal = d + fold * 5.0;
    let ring = (petal / 4.6).floor() as i32;
    let lead = (petal / 4.6).fract() < 0.2 || d > ARENA_R as f32 - 1.6 || d < 1.5;
    put(x, MIRROR_Y, z, if lead { B::Lead } else { GLASS[ring.rem_euclid(4) as usize] });
    put(x, MIRROR_Y - 1, z, B::Crust);
    if d > ARENA_R as f32 - 1.0 && (dx * 7 + dz * 3).rem_euclid(9) == 0 {
        for k in 1..=3 {
            put(x, MIRROR_Y + k, z, B::Lead);
        }
        put(x, MIRROR_Y + 4, z, B::Lamp);
    }
    if dx == 0 && dz == 0 {
        put(x, MIRROR_Y + 1, z, B::AltarE);
    }
}

// ---------------------------------------------------------------- O Fundo

/// Montanhas de aguada: cones finos e altos em cadeias, sobre papel liso.
fn fundo_rise(seed: i64, x: i32, z: i32) -> i32 {
    let (_, d) = arena_dist(Dim::Fundo, seed, x, z);
    let clear = smooth(ARENA_R as f32 + 6.0, ARENA_FLAT + 30.0, d);
    if clear == 0.0 {
        return 0;
    }
    const G: i32 = 58;
    let (gx, gz) = (x.div_euclid(G), z.div_euclid(G));
    let mut top = 0.0f32;
    for ix in -1..=1 {
        for iz in -1..=1 {
            let h = hash(seed, 41, gx + ix, gz + iz);
            if unit(h, 1) > 0.62 {
                continue;
            }
            let c = [((gx + ix) as f32 + unit(h, 2)) * G as f32, ((gz + iz) as f32 + unit(h, 3)) * G as f32];
            let stretch = 0.6 + unit(h, 4) * 0.8;
            let (dx, dz) = ((x as f32 - c[0]) * stretch, (z as f32 - c[1]) / stretch);
            let r = (dx * dx + dz * dz).sqrt();
            let radius = 16.0 + unit(h, 5) * 14.0;
            let t = (1.0 - r / radius).max(0.0);
            top = top.max(t.powf(1.35) * (34.0 + unit(h, 6) * 46.0));
        }
    }
    let rough = noise(seed, 43, x, z, 7.0) * 2.2 + noise(seed, 44, x, z, 3.0);
    let raw = if top > 1.0 { top + rough * smooth(1.0, 14.0, top) } else { top };
    (raw * clear).max(0.0).round() as i32
}

fn fundo(seed: i64, cx: i32, cz: i32, put: &mut Put<'_>) {
    for x in cx * 16..cx * 16 + 16 {
        for z in cz * 16..cz * 16 + 16 {
            let rise = fundo_rise(seed, x, z);
            let (c, d) = arena_dist(Dim::Fundo, seed, x, z);
            for y in MIRROR_Y - 5..MIRROR_Y {
                put(x, y, z, B::Paper);
            }
            if d <= ARENA_R as f32 {
                fundo_arena(x - c[0], z - c[1], d, x, z, put);
                continue;
            }
            // Riscos secos de pincel no papel.
            let stroke = (noise(seed, 47, x, z, 38.0) + noise(seed, 48, x, z, 11.0) * 0.12).abs() < 0.018
                && noise(seed, 49, x, z, 90.0) > 0.1;
            for up in 0..=rise {
                // Tinta cheia no cume, aguada no meio, papel (névoa) ao pé.
                let fade = up as f32 + noise(seed, 45, x, z, 9.0) * 5.0 + unit(hash(seed, 46 + up as u64, x, z), 0) * 5.0;
                let b = if rise == 0 {
                    if stroke { B::Ink } else { B::Paper }
                } else if fade > 21.0 {
                    B::Ink
                } else if fade > 10.0 {
                    B::Wash
                } else {
                    B::Paper
                };
                put(x, MIRROR_Y + up, z, b);
            }
        }
    }
    // Ensōs: círculos de tinta em pé, de um traço só, com a abertura do pincel.
    const G: i32 = 74;
    for gx in (cx * 16 - 16).div_euclid(G)..=(cx * 16 + 32).div_euclid(G) {
        for gz in (cz * 16 - 16).div_euclid(G)..=(cz * 16 + 32).div_euclid(G) {
            let h = hash(seed, 61, gx, gz);
            let (x, z) = (gx * G + (unit(h, 1) * G as f32) as i32, gz * G + (unit(h, 2) * G as f32) as i32);
            if arena_dist(Dim::Fundo, seed, x, z).1 < ARENA_FLAT + 6.0 || fundo_rise(seed, x, z) > 2 {
                continue;
            }
            if unit(h, 3) < 0.55 {
                enso(x, z, 6.0 + unit(h, 4) * 7.0, unit(h, 5), h & 1 == 0, B::Ink, put);
            } else if unit(h, 3) < 0.7 {
                torii(x, z, h & 1 == 0, put);
            }
        }
    }
}

fn enso(x: i32, z: i32, r: f32, open: f32, along_x: bool, b: B, put: &mut Put<'_>) {
    let ir = r.ceil() as i32 + 2;
    let cy = MIRROR_Y + r.round() as i32;
    for a in -ir..=ir {
        for v in -ir..=ir {
            let d = ((a * a + v * v) as f32).sqrt();
            let turn = ((v as f32).atan2(a as f32) / std::f32::consts::TAU + 0.5 + open).fract();
            // O traço começa grosso e termina ralo.
            let width = lerp(1.9, 0.35, turn);
            if turn < 0.93 && (d - r).abs() <= width && cy + v > MIRROR_Y {
                let (px, pz) = if along_x { (x + a, z) } else { (x, z + a) };
                put(px, cy + v, pz, if turn > 0.8 && b == B::Ink { B::Wash } else { b });
            }
        }
    }
}

fn torii(x: i32, z: i32, along_x: bool, put: &mut Put<'_>) {
    let mut at = |a: i32, y: i32| {
        let (px, pz) = if along_x { (x + a, z) } else { (x, z + a) };
        put(px, MIRROR_Y + y, pz, B::Vermilion);
    };
    for y in 1..=8 {
        at(-4, y);
        at(4, y);
    }
    for a in -6..=6 {
        at(a, 9);
        if a.abs() <= 5 {
            at(a, 7);
        }
    }
    at(-7, 10);
    at(7, 10);
}

fn fundo_arena(dx: i32, dz: i32, d: f32, x: i32, z: i32, put: &mut Put<'_>) {
    // Metade papel, metade tinta: o fio vermelho é o eixo do espelho, e cada disco troca de lado.
    let r = ARENA_R as f32;
    let dark = (dx > 0) != (d < 9.0 || (16.0..18.5).contains(&d));
    let b = if d > r - 1.5 || (dx == 0 && dz != 0) {
        B::Vermilion
    } else if dark {
        B::Ink
    } else {
        B::Paper
    };
    put(x, MIRROR_Y, z, b);
    if dx == 0 && dz == 0 {
        put(x, MIRROR_Y + 1, z, B::AltarF);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn world(dim: Dim, seed: i64, cx: i32, cz: i32) -> HashMap<[i32; 3], B> {
        let mut m = HashMap::new();
        fill_chunk(dim, seed, cx, cz, &mut |x, y, z, b| {
            if x >> 4 == cx && z >> 4 == cz {
                m.insert([x, y, z], b);
            }
        });
        m
    }

    #[test]
    fn everything_stays_inside_the_level() {
        for dim in Dim::ALL {
            for i in 0..80 {
                for [_, y, _] in world(dim, 7, i * 3 - 100, i * 5 - 90).keys() {
                    assert!((MIN_Y..MIN_Y + HEIGHT).contains(y), "{dim:?} y={y}");
                }
            }
        }
    }

    /// O que dá nome ao mod: cada bloco do Avesso tem um gêmeo do outro lado do espelho.
    #[test]
    fn avesso_is_its_own_reflection() {
        for i in 0..40 {
            let w = world(Dim::Avesso, 99, i - 20, i * 2 - 40);
            for ([x, y, z], b) in &w {
                if *b == B::AltarA {
                    continue;
                }
                assert_eq!(w.get(&[*x, 2 * MIRROR_Y - y, *z]), Some(b), "sem gêmeo em {x} {y} {z}");
            }
        }
    }

    /// Só a coluna do próprio chunk decide seus blocos: vizinhos gerados em qualquer ordem encaixam.
    #[test]
    fn decoration_crosses_chunk_borders_without_seams() {
        for dim in Dim::ALL {
            for i in 0..30 {
                let (cx, cz) = (i * 7 - 50, 33 - i * 4);
                let mine = world(dim, 5, cx, cz);
                // Tudo o que um vizinho escreveria aqui dentro também está no meu chunk.
                for (nx, nz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                    fill_chunk(dim, 5, cx + nx, cz + nz, &mut |x, y, z, _| {
                        if x >> 4 == cx && z >> 4 == cz {
                            assert!(mine.contains_key(&[x, y, z]), "{dim:?}: emenda em {x} {y} {z}");
                        }
                    });
                }
            }
        }
    }

    #[test]
    fn landing_is_standable() {
        for dim in Dim::ALL {
            for i in 0..60 {
                let (x, z) = (i * 137 - 4000, 2500 - i * 91);
                let [px, py, pz] = landing(dim, 12345, x, z);
                let w = world(dim, 12345, px >> 4, pz >> 4);
                assert!(w.contains_key(&[px, py - 1, pz]), "{dim:?}: sem chão");
                assert!(!w.contains_key(&[px, py, pz]) && !w.contains_key(&[px, py + 1, pz]), "{dim:?}: sufoca");
            }
        }
    }

    #[test]
    fn every_arena_has_its_altar() {
        for (dim, altar) in [(Dim::Avesso, B::AltarA), (Dim::Estilhaco, B::AltarE), (Dim::Fundo, B::AltarF)] {
            for i in 0..12 {
                let [x, z] = nearest_arena(dim, 42, i * 400 - 2000, i * 300);
                assert_eq!(nearest_arena(dim, 42, x, z), [x, z]);
                assert_eq!(world(dim, 42, x >> 4, z >> 4).get(&[x, MIRROR_Y + 1, z]), Some(&altar));
            }
        }
    }
}
