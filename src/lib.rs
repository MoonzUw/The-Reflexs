//! The Reflexs: três dimensões de espelho, suas criaturas, seus chefes e as missões que as ligam.

pub mod boss;
pub mod creatures;
pub mod journal;
pub mod models;
mod models_data;
pub mod quests;
pub mod terrain;
pub mod util;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use mod_api::{
    self, BlockKey, ChunkAccess, ChunkGenerator, Despawn, DimensionSettings, EntityRef, EquipmentSlot, Flow, Hooks, Host,
    HostSide, InteractionResult, ItemPart, LivingRef, MobRef, PlayerRef, RegistrationContext, Registrar, ServerHost,
    ServerTickPhase, SpawnReason, Text, VarInt,
};

use boss::{Fight, Hazard, Kind};
use creatures::*;
use quests::{Goal, Progress, Status};
use terrain::{B, Dim, HEIGHT, MIN_Y, MIRROR_Y};
use util::*;

pub const MOD_ID: &str = "the_reflexs";
const HOME: &str = "the_reflexs_home";
const GOT_JOURNAL: &str = "the_reflexs_journal";

// ------------------------------------------------------------------ servidor: estado em memória

/// O que um golpe pediu e só pode acontecer depois dele: os ganchos de dano não escrevem no mundo.
enum Pending {
    /// Devolve dano a quem bateu.
    Reflect { from: u32, to: u32, amount: f32 },
    /// Um jogador apanhou corpo a corpo: a armadura completa responde.
    Armor { player: u32, attacker: u32, amount: f32 },
    Swap { eco: u32, player: u32 },
    Shatter { copy: u32 },
    Notice { player: u32, key: &'static str },
    Split { dim: Dim, at: V3 },
}

#[derive(Default)]
struct State {
    tick: u64,
    fights: Vec<Fight>,
    hazards: Vec<Hazard>,
    pending: Vec<Pending>,
    /// Quando cada poder volta: `(jogador, item)` -> tick.
    cooldowns: HashMap<(u128, &'static str), u64>,
    /// Último estado mandado a cada cliente.
    sent: HashMap<u128, String>,
    /// O que os ganchos de dano precisam saber de cada chefe, mesmo com a luta em andamento.
    views: HashMap<u32, Snapshot>,
}

#[derive(Clone, Copy)]
struct Snapshot {
    entranced: bool,
    fallen: bool,
    /// Acertos no Caleidoscópio desde o último tick da luta.
    hits: u32,
    /// Tick do último acerto contado: cliques seguidos valem um só.
    last_hit: u64,
}

impl State {
    fn fight(&self, boss: u32) -> Option<Snapshot> {
        self.views.get(&boss).copied()
    }
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Nunca chame o host aqui dentro: um gancho aninhado travaria esperando a mesma trava.
fn state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(State::default))
}

// ------------------------------------------------------------------ rede

#[derive(mod_api::PayloadCodec)]
struct Request {
    /// 0 = sincronizar, 1 = receber a recompensa de `quest`.
    action: VarInt,
    quest: String,
}

#[derive(mod_api::PayloadCodec)]
struct Sync {
    progress: String,
    has_arena: bool,
    arena_x: VarInt,
    arena_z: VarInt,
}

const CH_REQUEST: &str = "the_reflexs:request";
const CH_SYNC: &str = "the_reflexs:sync";
static SYNC: OnceLock<mod_api::ToClient<Sync>> = OnceLock::new();

/// O progresso que o cliente vê inclui quantos itens pedidos o jogador carrega.
fn seen_progress(host: &dyn Host, player: PlayerRef) -> Progress {
    let mut p = load(host, player);
    for q in quests::QUESTS {
        if let (Goal::Item(id, ..), false) = (q.goal, p.is_claimed(q.id)) {
            p.set(&format!("tem:{id}"), count_item(host, player, id));
        }
    }
    p
}

fn sync_of(host: &dyn Host, player: PlayerRef) -> Sync {
    let arena = player.level(host).zip(player.entity().position(host)).and_then(|(level, at)| {
        let dim = dim_of(host, player.entity())?;
        Some(terrain::nearest_arena(dim, level.seed(host)?, at[0].floor() as i32, at[2].floor() as i32))
    });
    let [x, z] = arena.unwrap_or_default();
    Sync { progress: seen_progress(host, player).encode(), has_arena: arena.is_some(), arena_x: VarInt(x), arena_z: VarInt(z) }
}

fn handle_request(req: Request, cx: &mut dyn mod_api::IPayloadContext) -> Result<(), String> {
    let player = cx.player().map_err(|e| format!("{e:?}"))?;
    let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
    if req.action.0 == 1 {
        claim(host, player, &req.quest);
    }
    let sync = sync_of(host, player);
    match SYNC.get() {
        Some(token) => token.reply(cx, &sync).map(drop).map_err(|e| format!("{e:?}")),
        None => Ok(()),
    }
}

/// Entrega a recompensa. O servidor confere tudo de novo: o cliente só pede.
fn claim(host: &mut dyn ServerHost, player: PlayerRef, id: &str) {
    let Some(q) = quests::by_id(id) else { return };
    let mut seen = seen_progress(host, player);
    if seen.status(q) != Status::Ready {
        return;
    }
    if let Goal::Item(item, n, true) = q.goal {
        if !take_item(host, player, item, n) {
            return;
        }
    }
    if !seen.claim(q) {
        return;
    }
    save(host, player, &seen);
    for (item, n) in q.reward {
        give(host, player, item, *n);
    }
    let _ = player.give_experience_points(host, q.xp);
    let _ = player.play_sound(host, "minecraft:ui.toast.challenge_complete", mod_api::SoundSource::Players, 0.6, 1.2);
}

/// Conta um acontecimento e avisa se uma missão ficou pronta com ele.
fn count_event(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let mut p = load(host, player);
    let ready = |p: &Progress| -> Vec<&'static str> {
        let matches = |q: &&quests::Quest| matches!(q.goal, Goal::Event(k, _) if k == key);
        quests::QUESTS.iter().filter(matches).filter(|q| p.status(q) == Status::Ready).map(|q| q.id).collect()
    };
    let before = ready(&p);
    p.add(key, 1);
    for id in ready(&p).into_iter().filter(|id| !before.contains(id)) {
        let title = Text::translate(format!("the_reflexs.q.{id}"), Vec::new());
        let _ = player.tell(host, text("msg.ready", vec![title], "aqua"));
        let _ = player.play_sound(host, "minecraft:block.amethyst_block.chime", mod_api::SoundSource::Players, 1.0, 1.4);
    }
    save(host, player, &p);
}

// ------------------------------------------------------------------ cliente: a tela

struct Client {
    progress: Progress,
    known: bool,
    chapter: u8,
    selected: usize,
    arena: Option<[i32; 2]>,
    size: [f32; 2],
    ask: bool,
}

static CLIENT: Mutex<Client> =
    Mutex::new(Client { progress: Progress::new(), known: false, chapter: 0, selected: 0, arena: None, size: [427.0, 240.0], ask: false });

fn client<R>(f: impl FnOnce(&mut Client) -> R) -> R {
    f(&mut CLIENT.lock().unwrap_or_else(|e| e.into_inner()))
}

fn send_request(host: &dyn mod_api::ClientHost, action: i32, quest: &str) {
    let req = Request { action: VarInt(action), quest: quest.to_owned() };
    if let Ok(bytes) = mod_api::encode_payload(&req, 256) {
        let _ = host.queue_payload_to_server(&mod_api::PayloadId(CH_REQUEST.into()), mod_api::PayloadBytes(bytes));
    }
}

fn translate(host: &dyn mod_api::ClientHost, key: &str) -> String {
    host.translate(key).unwrap_or_else(|| key.to_owned())
}

/// Abre o diário na missão que o jogador está fazendo.
fn open_journal(host: &mut dyn mod_api::ClientHost) {
    if host.mod_screen_open(MOD_ID) {
        client(|c| {
            c.ask = true;
            if let Some(q) = c.progress.tracked() {
                c.chapter = q.chapter;
                c.selected = journal::quests_of(q.chapter).position(|o| o.id == q.id).unwrap_or(0);
            }
        });
    }
}

// ------------------------------------------------------------------ itens

struct Journal;
#[mod_api::horizon_part]
impl ItemPart for Journal {
    fn use_item(&self, host: HostSide, _: &mut mod_api::UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Client(host) = host {
            open_journal(host);
        }
        Some(InteractionResult::Success)
    }
}

struct Mirror(Dim);
#[mod_api::horizon_part]
impl ItemPart for Mirror {
    fn use_item(&self, host: HostSide, event: &mut mod_api::UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            if let Some(player) = host.player(event.player) {
                use_mirror(host, player, self.0);
            }
        }
        Some(InteractionResult::Success)
    }
}

/// Espelho e dimensão de cada um.
const MIRRORS: [(&str, Dim); 3] =
    [("the_reflexs:espelho_de_mao", Dim::Avesso), ("the_reflexs:espelho_partido", Dim::Estilhaco), ("the_reflexs:espelho_negro", Dim::Fundo)];

/// `true` se o poder pode ser usado agora; já começa a recarga.
fn ready(host: &mut dyn ServerHost, player: PlayerRef, what: &'static str, ticks: u64) -> bool {
    let left = state(|s| {
        let until = s.cooldowns.entry((player.uuid(), what)).or_default();
        if *until > s.tick {
            return *until - s.tick;
        }
        *until = s.tick + ticks;
        0
    });
    if left > 0 {
        bar(host, player, "msg.cooldown", vec![Text::literal(format!("{:.1}", left as f64 / 20.0))], "gray");
    }
    left == 0
}

fn use_mirror(host: &mut dyn ServerHost, player: PlayerRef, dim: Dim) {
    let e = player.entity();
    let here = dim_of(host, e);
    if here == Some(dim) {
        if ready(host, player, "espelho", 40) {
            go_home(host, player);
        }
        return;
    }
    let hit = e.pick_with_fluids(host, 6.0, true).filter(|h| !h.miss);
    let reflects = hit.zip(player.level(host)).and_then(|(h, level)| level.block(host, h.block)).zip(keys()).is_some_and(|(b, k)| b == k.water || k.mirrors.contains(&b));
    if !reflects {
        bar(host, player, "msg.no_reflection", Vec::new(), "gray");
        return;
    }
    if ready(host, player, "espelho", 40) {
        enter(host, player, dim);
    }
}

fn enter(host: &mut dyn ServerHost, player: PlayerRef, dim: Dim) {
    let e = player.entity();
    let (Some(at), Some(level), Some(from)) = (e.position(host), player.level(host), player.dimension(host)) else { return };
    // Entre as dimensões do mod, a volta continua sendo o mundo de onde o jogador saiu.
    if dim_of(host, e).is_none() {
        write_data(host, player, HOME, &format!("{from};{};{};{}", at[0], at[1], at[2]));
    }
    let Some(seed) = level.seed(host) else { return };
    let [x, y, z] = terrain::landing(dim, seed, at[0].floor() as i32, at[2].floor() as i32);
    particles(host, level, Fx::Rod, along(at, [0.0, 1.0, 0.0], 1.0), 0.5, 0.1, 40);
    sound(host, level, "minecraft:block.glass.break", at, 1.0, 0.5);
    let _ = e.set_velocity(host, [0.0; 3]);
    let _ = e.reset_fall_distance(host);
    let _ = e.teleport_to_level(host, dim.id(), [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5], None);
}

fn parse_home(text: &str) -> Option<(String, V3)> {
    let mut parts = text.split(';');
    let dim = parts.next()?.to_owned();
    let mut n = || parts.next()?.parse::<f64>().ok().filter(|v| v.is_finite());
    Some((dim, [n()?, n()?, n()?]))
}

fn go_home(host: &mut dyn ServerHost, player: PlayerRef) {
    let e = player.entity();
    let saved = read_data(host, player, HOME).and_then(|s| parse_home(&s));
    let (dim, at) = saved.unwrap_or_else(|| match player.respawn_config(host).flatten() {
        Some(c) => {
            let p = c.position.pos();
            (c.position.dimension().to_string(), [f64::from(p.x) + 0.5, f64::from(p.y) + 1.0, f64::from(p.z) + 0.5])
        }
        None => ("minecraft:overworld".to_owned(), [0.5, 160.0, 0.5]),
    });
    // O chão de casa pode ter mudado, ou nem ser conhecido: a queda nunca machuca.
    if let Some(slow) = host.effect_key("minecraft:slow_falling") {
        let _ = LivingRef::new(e).add_effect(host, &mod_api::ActiveEffect::new(slow, 160, 0, false, false, true));
    }
    let _ = e.set_velocity(host, [0.0; 3]);
    let _ = e.reset_fall_distance(host);
    let _ = e.teleport_to_level(host, &dim, at, None);
}

/// Inimigos vivos em volta de um ponto.
fn targets(host: &dyn ServerHost, level: mod_api::LevelRef, at: V3, r: f64) -> Vec<(EntityRef, V3)> {
    let near = level.entities_in(host, along(at, [-1.0; 3], r), along(at, [1.0; 3], r)).unwrap_or_default();
    near.into_iter().filter(|e| is_target(host, *e)).filter_map(|e| Some((e, e.position(host)?))).filter(|(_, p)| len(sub(*p, at)) <= r + 1.0).collect()
}

#[derive(Clone, Copy)]
enum Power {
    Lamina,
    Martelo,
    Pincel,
}

struct Weapon(Power);
#[mod_api::horizon_part]
impl ItemPart for Weapon {
    fn use_item(&self, host: HostSide, event: &mut mod_api::UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            if let Some(player) = host.player(event.player) {
                use_power(host, player, self.0);
            }
        }
        Some(InteractionResult::Success)
    }
}

fn use_power(host: &mut dyn ServerHost, player: PlayerRef, power: Power) {
    let me = player.entity();
    let (Some(at), Some(eye), Some(view), Some(level)) = (me.position(host), me.eye_position(host), me.view_vector(host), player.level(host)) else { return };
    match power {
        Power::Lamina => {
            // O alvo mais próximo da mira, até 14 blocos.
            let aim = |p: V3| {
                let d = sub(along(p, [0.0, 1.0, 0.0], 1.0), eye);
                (d[0] * view[0] + d[1] * view[1] + d[2] * view[2]) / len(d).max(1e-6)
            };
            let mut found: Vec<_> = targets(host, level, at, 14.0).into_iter().filter(|(_, p)| aim(*p) > 0.93).collect();
            found.sort_by(|a, b| aim(b.1).total_cmp(&aim(a.1)));
            let seen = found.into_iter().find(|(e, _)| LivingRef::new(me).has_line_of_sight(host, *e) == Some(true));
            let Some((e, p)) = seen else {
                bar(host, player, "msg.no_target", Vec::new(), "gray");
                return;
            };
            let back = e.view_vector(host).unwrap_or(view);
            let width = e.dimensions(host).map_or(0.6, |d| d[0]);
            let to = along(p, flat_dir([0.0; 3], [-back[0], 0.0, -back[2]]), 1.0 + width);
            if !boss::clear(host, level, to) || !ready(host, player, "lamina", 100) {
                return;
            }
            particles(host, level, Fx::Rod, along(at, [0.0, 1.0, 0.0], 1.0), 0.3, 0.05, 20);
            let _ = me.teleport_to(host, to, Some(look(to, p)));
            sound(host, level, "minecraft:entity.illusioner.mirror_move", to, 1.0, 1.4);
        }
        Power::Martelo => {
            if !ready(host, player, "martelo", 160) {
                return;
            }
            for i in 0..24 {
                let a = f64::from(i) / 24.0 * std::f64::consts::TAU;
                particles(host, level, Fx::Crit, [at[0] + a.cos() * 4.0, at[1] + 0.3, at[2] + a.sin() * 4.0], 0.2, 0.2, 3);
            }
            sound(host, level, "minecraft:block.glass.break", at, 1.6, 0.5);
            for (e, p) in targets(host, level, at, 5.0) {
                let _ = e.hurt(host, "minecraft:player_attack", 9.0, Some(me), Some(me));
                let d = flat_dir(at, p);
                let _ = e.push(host, [d[0] * 0.9, 0.45, d[2] * 0.9]);
            }
        }
        Power::Pincel => {
            if !ready(host, player, "pincel", 120) {
                return;
            }
            let wall = me.pick(host, 18.0).filter(|h| !h.miss).map_or(18.0, |h| len(sub(h.location, eye)));
            for i in 1..=(wall * 1.5) as i32 {
                particles(host, level, Fx::Ink, along(eye, view, f64::from(i) / 1.5), 0.05, 0.01, 2);
            }
            sound(host, level, "minecraft:item.brush.brushing.generic", at, 2.0, 0.6);
            for (e, p) in targets(host, level, along(eye, view, wall / 2.0), wall / 2.0 + 1.0) {
                let mid = along(p, [0.0, 1.0, 0.0], e.dimensions(host).map_or(1.0, |d| d[1] / 2.0));
                let d = sub(mid, eye);
                let t = (d[0] * view[0] + d[1] * view[1] + d[2] * view[2]).clamp(0.0, wall);
                if len(sub(mid, along(eye, view, t))) < 1.5 {
                    let _ = e.hurt(host, "minecraft:player_attack", 16.0, Some(me), Some(me));
                }
            }
        }
    }
}

// ------------------------------------------------------------------ altares

struct Altar(Dim);
#[mod_api::horizon_part]
impl mod_api::BlockPart for Altar {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut mod_api::UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        if let Some(player) = host.player(event.click.player) {
            wake(host, player, self.0, event.click.pos);
        }
        Some(InteractionResult::Success)
    }
}

fn wake(host: &mut dyn ServerHost, player: PlayerRef, dim: Dim, altar: [i32; 3]) {
    let kind = Kind::at(dim);
    let Some(level) = player.level(host) else { return };
    let center = [f64::from(altar[0]) + 0.5, f64::from(altar[1]), f64::from(altar[2]) + 0.5];
    // Só o altar do centro de uma arena responde.
    let arena = level.seed(host).map(|seed| terrain::nearest_arena(dim, seed, altar[0], altar[2]));
    if dim_of(host, player.entity()) != Some(dim) || arena != Some([altar[0], altar[2]]) {
        return;
    }
    if level.difficulty(host) == Some("peaceful") {
        bar(host, player, "msg.altar.peaceful", Vec::new(), "gray");
        return;
    }
    let near = level.entities_in(host, along(center, [-1.0; 3], 60.0), along(center, [1.0; 3], 60.0)).unwrap_or_default();
    if near.iter().any(|e| kind_of(host, *e).as_deref() == Some(kind.entity())) {
        bar(host, player, "msg.altar.busy", Vec::new(), "gray");
        return;
    }
    if !take_item(host, player, kind.offering(), 1) {
        let name = Text::translate(format!("item.{}", kind.offering().replace(':', ".")), Vec::new());
        bar(host, player, "msg.altar.need", vec![name], "gold");
        return;
    }
    let at = along(center, [0.0, 0.0, 1.0], 5.0);
    let Some(e) = level.spawn_mob(host, kind.entity(), at, SpawnReason::Event) else {
        give(host, player, kind.offering(), 1);
        return;
    };
    let _ = MobRef::new(e).set_persistence_required(host);
    particles(host, level, Fx::Rod, along(at, [0.0, 1.0, 0.0], 1.5), 1.0, 0.2, 80);
    let _ = level.strike_lightning(host, at, true);
    for (p, pos) in players_in(host, dim) {
        if flat_dist(pos, center) < 72.0 {
            let _ = p.title_times(host, 10, 50, 20);
            let _ = p.title(host, text(&format!("boss.{}", kind.name()), Vec::new(), "gold"));
            let _ = p.tell(host, text(&format!("msg.{}.wake", kind.name()), Vec::new(), "gray"));
        }
    }
}

// ------------------------------------------------------------------ terreno

struct Generator {
    keys: Vec<BlockKey>,
}

impl ChunkGenerator for Generator {
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let Some(dim) = Dim::from_id(chunk.level()) else { return };
        let states: Vec<_> = B::ALL
            .iter()
            .zip(&self.keys)
            .map(|(b, key)| match b {
                // Sem isto as copas murchariam: são largas demais para o tronco.
                B::Leaf => chunk.state_with(*key, &[("persistent", "true")]),
                _ => chunk.state(*key),
            })
            .collect();
        let (cx, cz, seed) = (chunk.pos().x, chunk.pos().z, chunk.seed());
        terrain::fill_chunk(dim, seed, cx, cz, &mut |x, y, z, b| {
            if x >> 4 == cx && z >> 4 == cz {
                chunk.set_block([x, y, z], states[b as usize]);
            }
        });
    }
}

fn dimension(dim: Dim) -> (&'static str, DimensionSettings) {
    let (name, sky, fog, light) = match dim {
        Dim::Avesso => ("avesso", "#1c5a66", "#93d3c8", 0.55),
        Dim::Estilhaco => ("estilhaco", "#e8604a", "#ffc09a", 0.65),
        Dim::Fundo => ("fundo", "#d9d1bf", "#ece5d6", 0.75),
    };
    let settings = DimensionSettings {
        min_y: MIN_Y,
        height: HEIGHT,
        logical_height: HEIGHT,
        generator: "the_reflexs:espelho".into(),
        biome: format!("the_reflexs:{name}"),
        has_fixed_time: true,
        day_cycle: "none".into(),
        ambient_light: light,
        sky_color: Some(sky.into()),
        fog_color: Some(fog.into()),
        // Nuvens fora de vista: o céu destas dimensões é liso.
        cloud_height: Some(1000.0),
        sea_level: Some(MIRROR_Y),
        bed_can_sleep: "never".into(),
        bed_can_set_spawn: "never".into(),
        ..Default::default()
    };
    (name, settings)
}

// ------------------------------------------------------------------ mundo vivo

/// Quem aparece em cada dimensão, com o peso no sorteio.
fn natives(dim: Dim) -> &'static [(&'static str, u32)] {
    match dim {
        Dim::Avesso => &[(VITREO, 10), (ECO, 7), (RAPOSA, 4), (VIDRACEIRO, 1)],
        Dim::Estilhaco => &[(CACO, 10), (PRISMA, 6), (LASCA, 4), (VIDRACEIRO, 1)],
        Dim::Fundo => &[(RETINTO, 10), (ECO, 3), (VIDRACEIRO, 1)],
    }
}

/// As dimensões têm luz própria, então o mod cuida das aparições em vez da regra de escuridão.
fn populate(host: &mut dyn ServerHost, tick: u64) {
    for dim in Dim::ALL {
        for (player, at) in players_in(host, dim) {
            let Some(level) = player.level(host) else { continue };
            let Some(seed) = level.seed(host) else { continue };
            let h = terrain::hash(seed ^ tick as i64, player.uuid() as u64, at[0] as i32, at[2] as i32);
            let near = level.entities_in(host, along(at, [-1.0; 3], 72.0), along(at, [1.0; 3], 72.0)).unwrap_or_default();
            let kinds: Vec<String> = near.iter().filter_map(|e| kind_of(host, *e)).filter(|k| k.starts_with("the_reflexs:")).collect();
            // Nada nasce no meio de uma luta de chefe.
            if kinds.iter().any(|k| Kind::of(k).is_some()) || kinds.len() >= 12 {
                continue;
            }
            let total: u32 = natives(dim).iter().map(|n| n.1).sum();
            let mut roll = (h % u64::from(total)) as u32;
            let Some((kind, _)) = natives(dim).iter().find(|(_, w)| {
                let here = roll < *w;
                roll = roll.saturating_sub(*w);
                here
            }) else { continue };
            // O primeiro Vidraceiro vem logo: há uma missão à espera dele.
            let met = load(host, player).count("fala:the_reflexs:vidraceiro") > 0;
            let kind = if !met && !kinds.iter().any(|k| k == VIDRACEIRO) { VIDRACEIRO } else { *kind };
            let peaceful = level.difficulty(host) == Some("peaceful");
            if (peaceful && kind != RAPOSA && kind != VIDRACEIRO) || (kind == VIDRACEIRO && kinds.iter().any(|k| k == VIDRACEIRO)) || (kind == RAPOSA && kinds.iter().filter(|k| *k == RAPOSA).count() >= 3) {
                continue;
            }
            let a = (h >> 16) as f64 / 97.0;
            let r = 22.0 + ((h >> 40) % 18) as f64;
            let (x, z) = ((at[0] + a.cos() * r).floor() as i32, (at[2] + a.sin() * r).floor() as i32);
            let Some(y) = terrain::ground(dim, seed, x, z) else { continue };
            let spot = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
            if !level.is_loaded(host, [x, y, z]) || !boss::clear(host, level, spot) {
                continue;
            }
            let lift = if kind == ECO || kind == PRISMA { 2.0 } else { 0.0 };
            let _ = level.spawn_mob(host, kind, along(spot, [0.0, 1.0, 0.0], lift), SpawnReason::Natural);
        }
    }
}

/// Prismas atiram de longe; quem cai no vazio volta para casa.
fn patrol(host: &mut dyn ServerHost, tick: u64) {
    for dim in Dim::ALL {
        let players = players_in(host, dim);
        for (player, at) in &players {
            if at[1] < f64::from(MIN_Y) + 4.0 {
                go_home(host, *player);
                let _ = player.tell(host, text("msg.fell", Vec::new(), "gray"));
            }
        }
        if dim != Dim::Estilhaco || tick % 50 != 0 {
            continue;
        }
        let mut shot = Vec::new();
        for (player, at) in &players {
            let Some(level) = player.level(host) else { continue };
            for e in level.entities_in(host, along(*at, [-1.0; 3], 24.0), along(*at, [1.0; 3], 24.0)).unwrap_or_default() {
                if shot.contains(&e) || kind_of(host, e).as_deref() != Some(PRISMA) || player.is_creative(host) == Some(true) {
                    continue;
                }
                let Some(p) = e.position(host) else { continue };
                if LivingRef::new(e).has_line_of_sight(host, player.entity()) != Some(true) {
                    continue;
                }
                let [yaw, pitch] = look(along(p, [0.0, 1.0, 0.0], 0.6), along(*at, [0.0, 1.0, 0.0], 1.2));
                let _ = e.set_rotation(host, yaw, pitch);
                let _ = e.set_head_yaw(host, yaw);
                boss::shoot(host, level, e, 1.4);
                shot.push(e);
            }
        }
    }
}

/// Descobre chefes que ainda não têm luta (recém-invocados ou de um mundo recarregado) e avança as outras.
fn run_fights(host: &mut dyn ServerHost, tick: u64) {
    // A luta sai do estado enquanto anda: o que ela fizer pode disparar ganchos que leem o estado.
    let mut hazards = state(|s| std::mem::take(&mut s.hazards));
    if tick % 10 == 0 {
        for dim in Dim::ALL {
            for (player, at) in players_in(host, dim) {
                let Some((level, seed)) = player.level(host).and_then(|l| Some((l, l.seed(host)?))) else { continue };
                for e in level.entities_in(host, along(at, [-1.0; 3], 64.0), along(at, [1.0; 3], 64.0)).unwrap_or_default() {
                    let Some(id) = kind_of(host, e) else { continue };
                    let known = state(|s| s.fights.iter().any(|f| f.boss == e || f.owns(e)));
                    if known {
                        continue;
                    }
                    if id == ILUSAO {
                        // Cópia órfã de uma sessão anterior.
                        let _ = e.discard(host);
                    } else if let (Some(kind), Some(p)) = (Kind::of(&id), e.position(host)) {
                        if LivingRef::new(e).health(host).is_some_and(|h| h > 0.0) {
                            state(|s| s.fights.push(Fight::new(kind, dim, e, seed, p)));
                        }
                    }
                }
            }
        }
    }
    let ids: Vec<EntityRef> = state(|s| s.fights.iter().map(|f| f.boss).collect());
    for id in ids {
        let Some(mut fight) = state(|s| s.fights.iter().position(|f| f.boss == id).map(|i| s.fights.swap_remove(i))) else { continue };
        fight.hits += state(|s| s.views.get_mut(&id.id()).map_or(0, |v| std::mem::take(&mut v.hits)));
        let alive = match host.level(fight.dim.id()) {
            Some(level) => fight.tick(host, level, &mut hazards),
            None => false,
        };
        if alive {
            state(|s| {
                let (hits, last_hit) = s.fight(id.id()).map_or((0, 0), |v| (v.hits, v.last_hit));
                s.views.insert(id.id(), Snapshot { entranced: fight.entranced(), fallen: fight.is_fallen(), hits, last_hit });
                s.fights.push(fight);
            });
        } else {
            state(|s| s.views.remove(&id.id()));
            fight.close(host);
        }
    }
    boss::tick_hazards(host, &mut hazards);
    state(|s| s.hazards.append(&mut hazards));
}

fn run_pending(host: &mut dyn ServerHost) {
    for p in state(|s| std::mem::take(&mut s.pending)) {
        match p {
            Pending::Reflect { from, to, amount } => {
                if let (Some(from), Some(to)) = (host.entity(from), host.entity(to)) {
                    let _ = to.hurt(host, "minecraft:thorns", amount, Some(from), Some(from));
                }
            }
            Pending::Armor { player, attacker, amount } => {
                let (Some(me), Some(foe)) = (host.entity(player), host.entity(attacker)) else { continue };
                let wearing = [
                    (EquipmentSlot::Head, "the_reflexs:elmo_de_mercurio"),
                    (EquipmentSlot::Chest, "the_reflexs:peitoral_de_mercurio"),
                    (EquipmentSlot::Legs, "the_reflexs:calcas_de_mercurio"),
                    (EquipmentSlot::Feet, "the_reflexs:botas_de_mercurio"),
                ]
                .into_iter()
                .all(|(slot, id)| LivingRef::new(me).equipment(host, slot).is_some_and(|s| stack(host, id, 1).is_some_and(|w| w.item() == s.item())));
                if wearing {
                    let _ = foe.hurt(host, "minecraft:thorns", amount * 0.3, Some(me), Some(me));
                }
            }
            Pending::Swap { eco, player } => {
                let (Some(eco), Some(me)) = (host.entity(eco), host.entity(player)) else { continue };
                let (Some(a), Some(b), Some(level)) = (eco.position(host), me.position(host), me.level(host)) else { continue };
                if LivingRef::new(eco).health(host).is_none_or(|h| h <= 0.0) {
                    continue;
                }
                // O Eco voa: o jogador vai para o chão logo abaixo dele.
                let floor = (0..6).map(|d| [a[0], a[1].floor() - f64::from(d), a[2]]).find(|p| boss::clear(host, level, *p));
                let Some(a) = floor else {
                    // Sem chão sob o Eco a troca seria uma sentença: ele só escapa para as costas do jogador.
                    let back = me.view_vector(host).unwrap_or([0.0, 0.0, 1.0]);
                    let _ = eco.teleport_to(host, along(along(b, [-back[0], 0.0, -back[2]], 3.0), [0.0, 1.0, 0.0], 1.2), None);
                    continue;
                };
                let _ = me.reset_fall_distance(host);
                let _ = me.teleport_to(host, a, None);
                let _ = eco.teleport_to(host, along(b, [0.0, 1.0, 0.0], 0.8), None);
                particles(host, level, Fx::Rod, along(a, [0.0, 1.0, 0.0], 0.8), 0.3, 0.05, 14);
                sound(host, level, "minecraft:entity.illusioner.mirror_move", a, 1.0, 1.7);
                if let Some(p) = LivingRef::new(me).player(host) {
                    bar(host, p, "msg.eco.swap", Vec::new(), "aqua");
                }
            }
            Pending::Shatter { copy } => {
                let Some(e) = host.entity(copy) else { continue };
                let Some(level) = e.level(host) else { continue };
                let fight = state(|s| s.fights.iter().position(|f| f.owns(e)).map(|i| s.fights.swap_remove(i)));
                if let Some(mut f) = fight {
                    f.shatter(host, level, e);
                    state(|s| s.fights.push(f));
                }
            }
            Pending::Notice { player, key } => {
                if let Some(p) = host.entity(player).and_then(|e| LivingRef::new(e).player(host)) {
                    bar(host, p, key, Vec::new(), "aqua");
                }
            }
            Pending::Split { dim, at } => {
                let Some(level) = host.level(dim.id()) else { continue };
                for dx in [-0.5, 0.5] {
                    let _ = level.spawn_mob(host, LASCA, [at[0] + dx, at[1] + 0.2, at[2]], SpawnReason::Triggered);
                }
            }
        }
    }
}

/// Manda o progresso a quem teve mudança.
fn sync_all(host: &mut dyn ServerHost) {
    let Some(token) = SYNC.get() else { return };
    for player in host.players().server_players() {
        let sync = sync_of(host, player);
        let mark = format!("{}#{}#{},{}", sync.progress, sync.has_arena, sync.arena_x.0, sync.arena_z.0);
        let fresh = state(|s| s.sent.insert(player.uuid(), mark.clone()).is_none_or(|old| old != mark));
        if fresh {
            let _ = token.send(host, player, &sync);
        }
    }
}

// ------------------------------------------------------------------ ganchos

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        resolve_keys(r);
        let keys = B::ALL.iter().map(|b| r.block_key(b.id())).collect();
        r.register_chunk_generator("espelho", Generator { keys });
        for dim in Dim::ALL {
            let (name, settings) = dimension(dim);
            r.register_dimension(name, settings);
        }
        for (id, dim) in MIRRORS {
            let key = r.item_key(id);
            r.item_part(key, Mirror(dim));
        }
        for (id, power) in [("lamina_reflexa", Power::Lamina), ("martelo_vitral", Power::Martelo), ("pincel_do_fundo", Power::Pincel)] {
            let key = r.item_key(&format!("the_reflexs:{id}"));
            r.item_part(key, Weapon(power));
        }
        let key = r.item_key("the_reflexs:diario");
        r.item_part(key, Journal);
        for (altar, dim) in [(B::AltarA, Dim::Avesso), (B::AltarE, Dim::Estilhaco), (B::AltarF, Dim::Fundo)] {
            let key = r.block_key(altar.id());
            r.block_part(key, Altar(dim));
        }
        let mut payloads = r.payload_handlers();
        let mut channel = payloads.registrar("1");
        channel.play_to_server_typed::<Request>(mod_api::PayloadId(CH_REQUEST.into()), handle_request);
        let sync = channel.play_to_client_typed::<Sync>(mod_api::PayloadId(CH_SYNC.into()), |v, _| {
            client(|c| {
                c.progress = Progress::decode(&v.progress);
                c.arena = v.has_arena.then_some([v.arena_x.0, v.arena_z.0]);
                c.known = true;
            });
            Ok(())
        });
        let _ = SYNC.set(sync);
    }

    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
        for (name, scale) in creatures::MODELS {
            let Some(model) = models::all().get(*name) else { continue };
            event.renderers.register(format!("the_reflexs:{name}"), Arc::new(models::CreatureRenderer { name, scale: *scale, model: model.clone() }));
        }
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        for line in ["reflexs kit", "reflexs arena", "reflexs reset", "reflexs casa"] {
            event.commands.push(mod_api::Command::op(line, 2));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> Flow {
        let mod_api::CommandSource::Player { player, .. } = event.source else { return Flow::Continue };
        let player = *player;
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        match words.as_slice() {
            ["reflexs", "kit"] => {
                for id in ["diario", "espelho_de_mao", "espelho_partido", "espelho_negro", "lamina_reflexa", "martelo_vitral", "pincel_do_fundo", "elmo_de_mercurio", "peitoral_de_mercurio", "calcas_de_mercurio", "botas_de_mercurio", "reflexo_engarrafado", "olho_de_vitral", "pincel_vermelho"] {
                    give(host, player, &format!("the_reflexs:{id}"), 1);
                }
                let _ = player.tell(host, text("cmd.unlock", Vec::new(), "aqua"));
            }
            ["reflexs", "arena"] => {
                let e = player.entity();
                let (Some(dim), Some(at), Some(seed)) = (dim_of(host, e), e.position(host), player.level(host).and_then(|l| l.seed(host))) else { return Flow::Cancel };
                let [x, z] = terrain::nearest_arena(dim, seed, at[0].floor() as i32, at[2].floor() as i32);
                let _ = e.teleport_to_level(host, dim.id(), [f64::from(x) + 0.5, f64::from(MIRROR_Y + 1), f64::from(z) + 10.5], Some([180.0, 0.0]));
            }
            ["reflexs", "reset"] => {
                save(host, player, &Progress::default());
                let _ = player.tell(host, text("cmd.reset", Vec::new(), "aqua"));
            }
            ["reflexs", "casa"] => go_home(host, player),
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerLoggedInEvent<'_>) {
        let Some(player) = host.player(event.player) else { return };
        state(|s| s.sent.remove(&event.player));
        award(host, player, "raiz");
        if read_data(host, player, GOT_JOURNAL).is_none() {
            write_data(host, player, GOT_JOURNAL, "1");
            give(host, player, "the_reflexs:diario", 1);
        }
    }

    fn player_changed_dimension(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerChangedDimensionEvent<'_>) {
        let (Some(dim), Some(player)) = (Dim::from_id(event.to), host.player(event.player)) else { return };
        let name = dim.id().trim_start_matches("the_reflexs:");
        let color = match dim {
            Dim::Avesso => "aqua",
            Dim::Estilhaco => "#ff5b45",
            Dim::Fundo => "#d9391e",
        };
        let _ = player.title_times(host, 15, 45, 25);
        let _ = player.title(host, text(&format!("msg.enter.{name}"), Vec::new(), color));
        award(host, player, name);
        count_event(host, player, &format!("visita:{}", dim.id()));
    }

    // As criaturas do mod nascem sem o equipamento e os bônus sorteados do molde (o machado do vingador, por exemplo).
    fn finalize_spawn(&self, _: &dyn Host, event: &mut mod_api::FinalizeSpawnEvent<'_>) -> Flow {
        if event.kind.starts_with("the_reflexs:") && event.kind != RAPOSA { Flow::Cancel } else { Flow::Continue }
    }

    fn mob_despawn(&self, _: &dyn Host, event: &mut mod_api::MobDespawnEvent<'_>) {
        if Kind::of(event.kind).is_some() || event.kind == ILUSAO {
            *event.result = Despawn::Deny;
        }
    }

    /// As regras de espelho de cada criatura ao ser atingida.
    fn living_incoming_damage(&self, _: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingIncomingDamageEvent<'_>) -> Flow {
        let amount = event.container.new_damage();
        let (victim, causing) = (event.entity as u32, event.source.causing);
        // Dano devolvido não volta a ser devolvido.
        if causing < 0 || causing == event.entity || event.source.damage_type == "minecraft:thorns" || amount <= 0.0 {
            return Flow::Continue;
        }
        let attacker = causing as u32;
        let melee = event.source.direct == causing;
        let front = event.source.position.is_some_and(|p| is_frontal(event.victim.position, event.victim.view, p));
        match event.kind {
            VITREO if front => {
                event.container.set_new_damage(amount * 0.35);
                state(|s| {
                    s.pending.push(Pending::Reflect { from: victim, to: attacker, amount: (amount * 0.4).min(6.0) });
                    s.pending.push(Pending::Notice { player: attacker, key: "msg.vitreo.front" });
                });
            }
            VITREO => event.container.set_new_damage(amount * 1.75),
            ECO if melee => state(|s| s.pending.push(Pending::Swap { eco: victim, player: attacker })),
            NARCISO => {
                let entranced = state(|s| s.fight(victim).is_some_and(|f| f.entranced));
                event.container.set_new_damage(amount * if entranced { 2.0 } else if front { 0.2 } else { 0.8 });
                if front && !entranced && melee {
                    state(|s| s.pending.push(Pending::Reflect { from: victim, to: attacker, amount: (amount * 0.25).min(5.0) }));
                }
            }
            ILUSAO => {
                state(|s| s.pending.push(Pending::Shatter { copy: victim }));
                return Flow::Cancel;
            }
            CALEIDOSCOPIO => {
                let fallen = state(|s| {
                    let fallen = s.fight(victim).is_some_and(|f| f.fallen);
                    let now = s.tick;
                    if let (false, Some(v)) = (fallen, s.views.get_mut(&victim)) {
                        if now >= v.last_hit + 10 {
                            v.hits += 1;
                            v.last_hit = now;
                        }
                    }
                    fallen
                });
                event.container.set_new_damage(amount * if fallen { 1.5 } else { 0.6 });
            }
            "minecraft:player" if melee => state(|s| s.pending.push(Pending::Armor { player: victim, attacker, amount })),
            _ => {}
        }
        Flow::Continue
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDeathEvent<'_>) -> Flow {
        let kind = event.kind.to_owned();
        if !kind.starts_with("the_reflexs:") {
            return Flow::Continue;
        }
        let (killer, dead) = (event.source.causing, host.entity(event.entity));
        let at = dead.and_then(|e| e.position(host));
        let dim = dead.and_then(|e| dim_of(host, e));
        let key = format!("mata:{kind}");
        if let Some(boss) = Kind::of(&kind) {
            // Chefe: conta para todos os que estavam na arena.
            let (Some(dim), Some(at)) = (dim, at) else { return Flow::Continue };
            for (p, pos) in players_in(host, dim) {
                if flat_dist(pos, at) < 72.0 {
                    count_event(host, p, &key);
                    award(host, p, boss.name());
                }
            }
            if let Some(level) = host.level(dim.id()) {
                particles(host, level, Fx::Rod, along(at, [0.0, 1.0, 0.0], 1.5), 1.5, 0.3, 120);
                sound(host, level, "minecraft:block.glass.break", at, 4.0, 0.3);
            }
            return Flow::Continue;
        }
        if let (true, Some(dim), Some(at)) = (kind == CACO, dim, at) {
            state(|s| s.pending.push(Pending::Split { dim, at }));
        }
        let player = u32::try_from(killer).ok().and_then(|id| host.entity(id)).and_then(|e| LivingRef::new(e).player(host));
        if let Some(p) = player {
            count_event(host, p, &key);
        }
        Flow::Continue
    }

    fn entity_tame(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityTameEvent<'_>) {
        if let (RAPOSA, Some(p)) = (event.kind, event.owner.and_then(|u| host.player(u))) {
            count_event(host, p, "doma:the_reflexs:raposa");
            award(host, p, "raposa");
        }
    }

    // O Vidraceiro não vende: conversa, entrega o diário e assina os contratos.
    fn entity_interact(&self, host: HostSide, event: &mut mod_api::EntityInteractEvent<'_>) -> Option<InteractionResult> {
        if event.kind != VIDRACEIRO {
            return None;
        }
        if let (HostSide::Server(host), mod_api::Hand::Main) = (host, event.hand) {
            if let Some(player) = host.players().acting_player() {
                if ready(host, player, "vidraceiro", 20) {
                    let _ = player.tell(host, text("msg.glazier.hello", Vec::new(), "gold"));
                    let _ = player.play_sound(host, "minecraft:block.lantern.place", mod_api::SoundSource::Neutral, 1.0, 0.8);
                    if count_item(host, player, "the_reflexs:diario") == 0 {
                        give(host, player, "the_reflexs:diario", 1);
                    }
                    count_event(host, player, "fala:the_reflexs:vidraceiro");
                    award(host, player, "vidraceiro");
                }
            }
        }
        Some(InteractionResult::Success)
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut mod_api::ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { world_running: true }) {
            return;
        }
        let tick = state(|s| {
            s.tick += 1;
            s.tick
        });
        run_pending(host);
        run_fights(host, tick);
        if tick % 5 == 0 {
            patrol(host, tick);
        }
        if tick % 60 == 0 {
            populate(host, tick);
        }
        if tick % 20 == 0 {
            sync_all(host);
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        // Outro mundo começa limpo.
        *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    // -------------------------------------------------------------- cliente

    fn client_tick_pre(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::ClientTickPreEvent) {
        if client(|c| std::mem::take(&mut c.ask)) {
            send_request(host, 0, "");
        }
    }

    fn gui_render_post(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::GuiRenderPostEvent<'_>) {
        if event.gui_hidden || host.mod_screen().is_some() || host.camera().is_none_or(|c| Dim::from_id(&c.dimension).is_none()) {
            return;
        }
        let progress = client(|c| c.known.then(|| c.progress.clone()));
        if let Some(p) = progress {
            journal::hud(&|key| translate(host, key), event.batch, &p);
        }
    }

    fn screen_render_post(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            return;
        }
        let mouse = event.screen.mouse;
        let size = event.draw.size();
        let (progress, known, chapter, selected, arena) = client(|c| {
            c.size = size;
            (c.progress.clone(), c.known, c.chapter, c.selected, c.arena)
        });
        let arena = arena.zip(host.camera()).map(|([x, z], cam)| {
            let d = ((f64::from(x) - cam.position[0]).powi(2) + (f64::from(z) - cam.position[2]).powi(2)).sqrt();
            ([x, z], d as i32)
        });
        let view = journal::View { progress: &progress, known, chapter, selected, arena };
        journal::render(host, &|key| translate(host, key), event.draw, mouse, &view);
    }

    fn screen_mouse_button_pressed_pre(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) || event.button != 0 {
            return Flow::Continue;
        }
        let ask = client(|c| match journal::click(c.size, event.screen.mouse, c.chapter) {
            journal::Click::Chapter(i) => {
                (c.chapter, c.selected) = (i, 0);
                None
            }
            journal::Click::Quest(i) => {
                c.selected = i;
                None
            }
            journal::Click::Claim => journal::quests_of(c.chapter).nth(c.selected).filter(|q| c.progress.status(q) == Status::Ready).map(|q| q.id),
            journal::Click::None => None,
        });
        if let Some(id) = ask {
            send_request(host, 1, id);
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_read_back() {
        assert_eq!(parse_home("minecraft:overworld;1.5;64;-20.25"), Some(("minecraft:overworld".into(), [1.5, 64.0, -20.25])));
        assert_eq!(parse_home("minecraft:overworld;1.5;NaN;0"), None);
        assert_eq!(parse_home(""), None);
    }

    /// Cada bloco, espelho e oferenda citado no código existe nos arquivos.
    #[test]
    fn code_ids_exist_in_the_data() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/the_reflexs/horizon");
        let has = |kind: &str, id: &str| root.join(kind).join(format!("{}.json", id.trim_start_matches("the_reflexs:"))).exists();
        assert!(B::ALL.iter().all(|b| has("block", b.id())));
        assert!(MIRRORS.iter().all(|(id, _)| has("item", id)));
        for dim in Dim::ALL {
            assert!(has("item", Kind::at(dim).offering()) && has("entity_type", Kind::at(dim).entity()));
            assert!(natives(dim).iter().all(|(id, _)| has("entity_type", id)));
        }
        assert!(creatures::MODELS.iter().all(|(id, _)| has("entity_type", id)));
    }
}
