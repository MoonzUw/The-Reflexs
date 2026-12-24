//! Atalhos sobre o host usados por todo o mod.

use mod_api::{
    BlockKey, Compound, EntityRef, Host, Identifier, ItemStack, LevelRef, LivingRef, ParticleKey, ParticleOptions, PlayerRef,
    Registrar, ServerHost, SoundSource, Tag, Text,
};
use std::sync::OnceLock;

use crate::quests::Progress;
use crate::terrain::Dim;

pub type V3 = [f64; 3];

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn along(a: V3, dir: V3, t: f64) -> V3 {
    [a[0] + dir[0] * t, a[1] + dir[1] * t, a[2] + dir[2] * t]
}
pub fn len(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
pub fn flat_dist(a: V3, b: V3) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
/// Direção horizontal unitária de `a` para `b`.
pub fn flat_dir(a: V3, b: V3) -> V3 {
    let d = flat_dist(a, b).max(1e-6);
    [(b[0] - a[0]) / d, 0.0, (b[2] - a[2]) / d]
}
/// `[yaw, pitch]` de quem está em `from` olhando para `to`.
pub fn look(from: V3, to: V3) -> [f32; 2] {
    let d = sub(to, from);
    let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
    [(-d[0]).atan2(d[2]).to_degrees() as f32, (-d[1]).atan2(flat).to_degrees() as f32]
}

/// O golpe veio da frente de quem olha para `view`?
pub fn is_frontal(victim: V3, view: V3, attacker: V3) -> bool {
    let to = flat_dir(victim, attacker);
    let l = (view[0] * view[0] + view[2] * view[2]).sqrt().max(1e-6);
    (view[0] * to[0] + view[2] * to[2]) / l > 0.1
}

pub struct Keys {
    pub spark: ParticleKey,
    pub rod: ParticleKey,
    pub ink: ParticleKey,
    pub crit: ParticleKey,
    pub water: BlockKey,
    pub air: BlockKey,
    pub mirrors: [BlockKey; 2],
}
static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn resolve_keys(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        spark: r.particle_key("minecraft:electric_spark"),
        rod: r.particle_key("minecraft:end_rod"),
        ink: r.particle_key("minecraft:squid_ink"),
        crit: r.particle_key("minecraft:crit"),
        water: r.block_key("minecraft:water"),
        air: r.block_key("minecraft:air"),
        mirrors: [r.block_key("the_reflexs:espelho_dagua"), r.block_key("the_reflexs:espelho_de_pe")],
    });
}
pub fn keys() -> Option<&'static Keys> {
    KEYS.get()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    Spark,
    Rod,
    Ink,
    Crit,
}

pub fn particles(host: &mut dyn ServerHost, level: LevelRef, fx: Fx, at: V3, spread: f64, speed: f64, count: i32) {
    let Some(k) = keys() else { return };
    let key = match fx {
        Fx::Spark => k.spark,
        Fx::Rod => k.rod,
        Fx::Ink => k.ink,
        Fx::Crit => k.crit,
    };
    let _ = level.send_particles(host, &ParticleOptions::simple(key), None, at, [spread; 3], speed, count);
}

pub fn sound(host: &mut dyn ServerHost, level: LevelRef, id: &str, at: V3, volume: f32, pitch: f32) {
    let _ = level.play_sound(host, id, at, SoundSource::Hostile, volume, pitch);
}

/// Texto traduzido de `the_reflexs.<key>`.
pub fn text(key: &str, args: Vec<Text>, color: &str) -> Text {
    let mut t = Text::translate(format!("the_reflexs.{key}"), args);
    t.style.color = Some(color.to_owned());
    t
}

pub fn bar(host: &mut dyn ServerHost, player: PlayerRef, key: &str, args: Vec<Text>, color: &str) {
    let _ = player.action_bar(host, text(key, args, color));
}

pub fn dim_of(host: &dyn Host, e: EntityRef) -> Option<Dim> {
    Dim::from_id(&e.level(host)?.dimension().id(host)?)
}

pub fn kind_of(host: &dyn Host, e: EntityRef) -> Option<String> {
    e.kind(host).map(|k| k.id(host).to_string())
}

/// Jogadores vivos (fora do espectador) de um nível, com a posição.
pub fn players_in(host: &dyn ServerHost, dim: Dim) -> Vec<(PlayerRef, V3)> {
    host.players()
        .server_players()
        .into_iter()
        .filter(|p| p.dimension(host).is_some_and(|d| d.to_string() == dim.id()))
        .filter(|p| p.entity().spectator(host) != Some(true) && p.entity().is_alive(host) != Some(false))
        .filter_map(|p| Some((p, p.entity().position(host)?)))
        .collect()
}

pub fn nearest(players: &[(PlayerRef, V3)], at: V3) -> Option<(PlayerRef, V3)> {
    players.iter().copied().min_by(|a, b| len(sub(a.1, at)).total_cmp(&len(sub(b.1, at))))
}

/// Criatura viva que não é jogador nem bicho domado.
pub fn is_target(host: &dyn Host, e: EntityRef) -> bool {
    let l = LivingRef::new(e);
    l.health(host).is_some_and(|h| h > 0.0) && l.player(host).is_none() && l.is_tamed(host) != Some(true)
        && kind_of(host, e).is_some_and(|k| k != crate::creatures::VIDRACEIRO && k != "minecraft:armor_stand")
}

pub fn stack(host: &dyn Host, id: &str, n: u32) -> Option<ItemStack> {
    ItemStack::new(host.item_key(&Identifier::parse(id).ok()?)?, n)
}

/// Entrega itens; o que não cabe no inventário cai aos pés.
pub fn give(host: &mut dyn ServerHost, player: PlayerRef, id: &str, n: u32) {
    let mut left = n;
    while left > 0 {
        let Some(key) = Identifier::parse(id).ok().and_then(|i| host.item_key(&i)) else { return };
        let batch = left.min(host.max_stack_size(key).unwrap_or(64).max(1));
        left -= batch;
        if let Some(s) = ItemStack::new(key, batch) {
            let _ = player.give_stack(host, s);
        }
    }
}

pub fn count_item(host: &dyn Host, player: PlayerRef, id: &str) -> u32 {
    let Some(key) = Identifier::parse(id).ok().and_then(|i| host.item_key(&i)) else { return 0 };
    player.inventory(host).unwrap_or_default().iter().filter(|s| s.item() == key).map(ItemStack::count).sum()
}

/// Tira `n` itens do inventário; não tira nada se não houver todos.
pub fn take_item(host: &mut dyn ServerHost, player: PlayerRef, id: &str, n: u32) -> bool {
    if count_item(host, player, id) < n {
        return false;
    }
    let Some(key) = Identifier::parse(id).ok().and_then(|i| host.item_key(&i)) else { return false };
    let mut left = n;
    for (slot, s) in player.inventory_slots(host).unwrap_or_default() {
        if left == 0 {
            break;
        }
        if s.item() != key {
            continue;
        }
        let used = s.count().min(left);
        if player.set_inventory_slot(host, slot, s.shrink(used)).is_ok() {
            left -= used;
        }
    }
    left == 0
}

// O jogo só passa ao jogador renascido o que está neste subcomposto.
const PERSISTED: &str = "PlayerPersisted";

pub fn read_data(host: &dyn Host, player: PlayerRef, key: &str) -> Option<String> {
    let data = player.persistent_data(host)?;
    let Some(Tag::Compound(kept)) = data.get(&PERSISTED.into()) else { return None };
    match kept.get(&key.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    }
}

pub fn write_data(host: &mut dyn ServerHost, player: PlayerRef, key: &str, value: &str) {
    let mut data = player.persistent_data(host).unwrap_or_default();
    let mut kept = match data.get(&PERSISTED.into()) {
        Some(Tag::Compound(kept)) => kept.clone(),
        _ => Compound::new(),
    };
    kept.insert(key.into(), Tag::String(value.into()));
    data.insert(PERSISTED.into(), Tag::Compound(kept));
    let _ = player.set_persistent_data(host, data);
}

const PROGRESS: &str = "the_reflexs_progress";

pub fn load(host: &dyn Host, player: PlayerRef) -> Progress {
    read_data(host, player, PROGRESS).map(|s| Progress::decode(&s)).unwrap_or_default()
}
pub fn save(host: &mut dyn ServerHost, player: PlayerRef, p: &Progress) {
    write_data(host, player, PROGRESS, &p.encode());
}

pub fn award(host: &mut dyn ServerHost, player: PlayerRef, id: &str) {
    if let Ok(id) = Identifier::parse(format!("the_reflexs:{id}").as_str()) {
        let _ = player.award_advancement(host, &id, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontal_hits_are_told_from_back_hits() {
        let south = [0.0, 0.0, 1.0];
        assert!(is_frontal([0.0; 3], south, [0.0, 0.0, 3.0]));
        assert!(is_frontal([0.0; 3], south, [1.0, 5.0, 3.0]));
        assert!(!is_frontal([0.0; 3], south, [0.0, 0.0, -3.0]));
        assert!(!is_frontal([0.0; 3], south, [3.0, 0.0, -0.1]));
    }

    #[test]
    fn look_matches_the_games_angles() {
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3;
        assert!(near(look([0.0; 3], [0.0, 0.0, 5.0]), [0.0, 0.0]));
        assert!(near(look([0.0; 3], [-5.0, 0.0, 0.0]), [90.0, 0.0]));
        assert!(near(look([0.0; 3], [0.0, -5.0, 5.0]), [0.0, 45.0]));
    }
}
