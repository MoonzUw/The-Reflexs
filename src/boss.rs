//! Os três chefes. Cada um tem uma regra de espelho que o jogador precisa entender para vencer.

use mod_api::{BossBarColor, BossBarOverlay, EntityRef, Identifier, LevelRef, LivingRef, MobRef, PlayerRef, ServerHost, SpawnReason};

use crate::creatures::*;
use crate::terrain::{ARENA_R, Dim, MIRROR_Y, PILLARS, nearest_arena};
use crate::util::*;

/// Área avisada no chão que fere quem ainda estiver nela quando o pavio acaba.
pub struct Hazard {
    pub dim: Dim,
    pub at: V3,
    pub radius: f64,
    pub fuse: u32,
    pub damage: f32,
    pub by: EntityRef,
    pub fx: Fx,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Narciso,
    Caleidoscopio,
    Reflexo,
}

impl Kind {
    pub fn of(id: &str) -> Option<Kind> {
        match id {
            NARCISO => Some(Kind::Narciso),
            CALEIDOSCOPIO => Some(Kind::Caleidoscopio),
            REFLEXO => Some(Kind::Reflexo),
            _ => None,
        }
    }
    pub fn at(dim: Dim) -> Kind {
        match dim {
            Dim::Avesso => Kind::Narciso,
            Dim::Estilhaco => Kind::Caleidoscopio,
            Dim::Fundo => Kind::Reflexo,
        }
    }
    pub fn entity(self) -> &'static str {
        match self {
            Kind::Narciso => NARCISO,
            Kind::Caleidoscopio => CALEIDOSCOPIO,
            Kind::Reflexo => REFLEXO,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::Narciso => "narciso",
            Kind::Caleidoscopio => "caleidoscopio",
            Kind::Reflexo => "reflexo",
        }
    }
    pub fn offering(self) -> &'static str {
        match self {
            Kind::Narciso => "the_reflexs:reflexo_engarrafado",
            Kind::Caleidoscopio => "the_reflexs:olho_de_vitral",
            Kind::Reflexo => "the_reflexs:pincel_vermelho",
        }
    }
}

pub struct Fight {
    pub kind: Kind,
    pub dim: Dim,
    pub boss: EntityRef,
    pub center: V3,
    age: u32,
    /// Quantas viradas de vida já aconteceram.
    stage: u8,
    /// Narciso: hipnotizado até aqui, e quando cada espelho volta a servir.
    trance: u32,
    mirrors: [u32; 4],
    /// Caleidoscópio: cópias vivas, lugar do verdadeiro, acertos e queda.
    copies: Vec<EntityRef>,
    slot: usize,
    pub hits: u32,
    fallen: u32,
    /// Reflexo: parou de imitar até/desde aqui.
    chasing: bool,
    empty: u32,
}

impl Fight {
    pub fn new(kind: Kind, dim: Dim, boss: EntityRef, seed: i64, at: V3) -> Self {
        let c = nearest_arena(dim, seed, at[0].floor() as i32, at[2].floor() as i32);
        Self {
            kind,
            dim,
            boss,
            center: [f64::from(c[0]) + 0.5, f64::from(MIRROR_Y + 1), f64::from(c[1]) + 0.5],
            age: 0,
            stage: 0,
            trance: 0,
            mirrors: [0; 4],
            copies: Vec::new(),
            slot: 0,
            hits: 0,
            fallen: 0,
            chasing: false,
            empty: 0,
        }
    }

    pub fn entranced(&self) -> bool {
        self.age < self.trance
    }
    pub fn is_fallen(&self) -> bool {
        self.age < self.fallen
    }
    pub fn owns(&self, e: EntityRef) -> bool {
        self.copies.contains(&e)
    }
    pub fn bar_id(&self) -> String {
        format!("the_reflexs:chefe_{}_{}", self.kind.name(), self.boss.id())
    }

    pub fn close(&mut self, host: &mut dyn ServerHost) {
        for c in self.copies.drain(..) {
            let _ = c.discard(host);
        }
        if let Some(bar) = host.boss_bar(&self.bar_id()) {
            for p in bar.players(host).unwrap_or_default() {
                let _ = bar.remove_player(host, p);
            }
            let _ = bar.remove(host);
        }
    }

    /// Uma cópia foi tocada: ela se quebra.
    pub fn shatter(&mut self, host: &mut dyn ServerHost, level: LevelRef, copy: EntityRef) {
        self.copies.retain(|c| *c != copy);
        if let Some(at) = copy.position(host) {
            particles(host, level, Fx::Rod, along(at, [0.0, 1.0, 0.0], 1.5), 0.9, 0.12, 40);
            sound(host, level, "minecraft:block.glass.break", at, 2.0, 0.7);
        }
        let _ = copy.discard(host);
    }

    /// Avança a luta em um tick. Devolve `false` quando ela acabou.
    pub fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, hazards: &mut Vec<Hazard>) -> bool {
        let life = LivingRef::new(self.boss);
        let (Some(at), Some(hp), Some(max)) = (self.boss.position(host), life.health(host), life.max_health(host)) else { return false };
        if hp <= 0.0 {
            return false;
        }
        self.age += 1;
        let players: Vec<_> = players_in(host, self.dim).into_iter().filter(|p| flat_dist(p.1, self.center) < 72.0).collect();
        self.empty = if players.is_empty() { self.empty + 1 } else { 0 };
        if self.empty > 1200 {
            // Ninguém por perto há um minuto: devolve a oferenda ao altar e volta a dormir.
            if let Some(s) = stack(host, self.kind.offering(), 1) {
                let [x, y, z] = self.center.map(|v| v.floor() as i32);
                let _ = level.pop_resource(host, [x, y + 1, z], s);
            }
            let _ = self.boss.discard(host);
            return false;
        }
        self.update_bar(host, &players, hp, max);
        // Quem cai ou é levado para longe volta ao centro.
        if at[1] < self.center[1] - 6.0 || flat_dist(at, self.center) > f64::from(ARENA_R) + 14.0 {
            let _ = self.boss.teleport_to(host, along(self.center, [0.0, 0.0, 1.0], 4.0), None);
        }
        let Some(prey) = nearest(&players, at) else { return true };
        let ratio = hp / max;
        match self.kind {
            Kind::Narciso => self.narciso(host, level, at, prey, ratio, hazards),
            Kind::Caleidoscopio => self.caleidoscopio(host, level, at, prey, ratio),
            Kind::Reflexo => self.reflexo(host, level, at, prey, ratio, hazards),
        }
        true
    }

    fn update_bar(&self, host: &mut dyn ServerHost, players: &[(PlayerRef, V3)], hp: f32, max: f32) {
        let id = self.bar_id();
        let bar = match host.boss_bar(&id) {
            Some(bar) => bar,
            None => {
                let name = text(&format!("boss.{}", self.kind.name()), Vec::new(), "white");
                let Ok(Some(bar)) = host.create_boss_bar(&id, name) else { return };
                let (color, overlay) = match self.kind {
                    Kind::Narciso => (BossBarColor::Yellow, BossBarOverlay::Notched10),
                    Kind::Caleidoscopio => (BossBarColor::Pink, BossBarOverlay::Notched12),
                    Kind::Reflexo => (BossBarColor::Red, BossBarOverlay::Notched20),
                };
                let _ = bar.set_color(host, color);
                let _ = bar.set_overlay(host, overlay);
                let _ = bar.set_play_boss_music(host, true);
                bar
            }
        };
        let _ = bar.set_max(host, max.ceil() as i32);
        let _ = bar.set_value(host, hp.ceil() as i32);
        if self.age % 10 == 1 {
            for old in bar.players(host).unwrap_or_default() {
                if !players.iter().any(|(p, _)| p.uuid() == old.uuid()) {
                    let _ = bar.remove_player(host, old);
                }
            }
            for (p, _) in players {
                let _ = bar.add_player(host, *p);
            }
        }
    }

    fn announce(&self, host: &mut dyn ServerHost, key: &str) {
        for (p, _) in players_in(host, self.dim) {
            bar(host, p, key, Vec::new(), "gold");
        }
    }

    fn summon(&self, host: &mut dyn ServerHost, level: LevelRef, kind: &str, n: u32, prey: PlayerRef) {
        for i in 0..n {
            let a = f64::from(i) / f64::from(n) * std::f64::consts::TAU + f64::from(self.age);
            let at = [self.center[0] + a.cos() * 9.0, self.center[1] + 1.0, self.center[2] + a.sin() * 9.0];
            if let Some(e) = level.spawn_mob(host, kind, at, SpawnReason::MobSummoned) {
                let _ = MobRef::new(e).set_target(host, Some(LivingRef::new(prey.entity())));
                particles(host, level, Fx::Rod, at, 0.4, 0.05, 16);
            }
        }
    }

    /// Narciso: quase imune de frente. Perto de um dos quatro espelhos ele para e se admira.
    fn narciso(&mut self, host: &mut dyn ServerHost, level: LevelRef, at: V3, (prey, prey_at): (PlayerRef, V3), ratio: f32, hazards: &mut Vec<Hazard>) {
        let mob = MobRef::new(self.boss);
        if self.entranced() {
            if self.age % 4 == 0 {
                particles(host, level, Fx::Rod, along(at, [0.0, 1.0, 0.0], 3.2), 0.5, 0.02, 3);
            }
            return;
        }
        // Também no primeiro tick: um mundo salvo durante o transe volta com ele acordado.
        if self.age == 1 || (self.trance != 0 && self.age == self.trance) {
            let _ = mob.set_no_ai(host, false);
        }
        for (i, [px, pz]) in PILLARS.into_iter().enumerate() {
            let pillar = [self.center[0] + f64::from(px), at[1], self.center[2] + f64::from(pz)];
            if self.age >= self.mirrors[i] && self.age > self.trance + 60 && self.age > 60 && flat_dist(at, pillar) < 3.4 {
                self.trance = self.age + 90;
                self.mirrors[i] = self.age + 700;
                let _ = mob.set_no_ai(host, true);
                let _ = self.boss.set_velocity(host, [0.0; 3]);
                let [yaw, _] = look(at, pillar);
                let _ = self.boss.set_rotation(host, yaw, 0.0);
                let _ = self.boss.set_head_yaw(host, yaw);
                sound(host, level, "minecraft:block.amethyst_block.resonate", at, 3.0, 0.6);
                self.announce(host, "msg.narciso.trance");
                return;
            }
        }
        if self.age % 20 == 0 && mob.target(host).is_none() {
            let _ = mob.set_target(host, Some(LivingRef::new(prey.entity())));
        }
        let gates = [0.65, 0.35];
        if usize::from(self.stage) < gates.len() && ratio < gates[usize::from(self.stage)] {
            self.stage += 1;
            self.summon(host, level, ECO, 2 + u32::from(self.stage), prey);
            sound(host, level, "minecraft:entity.allay.ambient_with_item", at, 3.0, 0.4);
        }
        // Pétalas: cinco círculos, um sob o jogador e os outros em volta.
        if self.age % (150 - u32::from(self.stage) * 30) == 100 {
            sound(host, level, "minecraft:block.amethyst_block.chime", at, 3.0, 0.5);
            for i in 0..5 {
                let a = f64::from(i) * std::f64::consts::FRAC_PI_2;
                let r = if i == 4 { 0.0 } else { 4.2 };
                hazards.push(Hazard {
                    dim: self.dim,
                    at: [prey_at[0] + a.cos() * r, self.center[1], prey_at[2] + a.sin() * r],
                    radius: 1.9,
                    fuse: 28,
                    damage: 8.0,
                    by: self.boss,
                    fx: Fx::Rod,
                });
            }
        }
    }

    /// Caleidoscópio: três olhos iguais giram pela arena, só um sente dor.
    fn caleidoscopio(&mut self, host: &mut dyn ServerHost, level: LevelRef, at: V3, (prey, prey_at): (PlayerRef, V3), ratio: f32) {
        let mob = MobRef::new(self.boss);
        if self.age == 1 {
            let _ = mob.set_no_ai(host, true);
            let _ = self.boss.set_no_gravity(host, true);
        }
        let angry = ratio < 0.45;
        if self.hits >= 3 && !self.is_fallen() {
            self.hits = 0;
            self.fallen = self.age + 110;
            for c in std::mem::take(&mut self.copies) {
                self.shatter(host, level, c);
            }
            sound(host, level, "minecraft:item.shield.break", at, 3.0, 0.5);
            self.announce(host, "msg.caleidoscopio.found");
        }
        if self.is_fallen() {
            let down = [at[0], (at[1] - 0.35).max(self.center[1]), at[2]];
            let _ = self.boss.teleport_to(host, down, None);
            if self.age % 5 == 0 {
                particles(host, level, Fx::Crit, along(at, [0.0, 1.0, 0.0], 1.6), 0.8, 0.1, 5);
            }
            return;
        }
        let every = if angry { 120 } else { 180 };
        if self.age % every == 1 {
            // Embaralha: repõe as cópias e troca o verdadeiro de lugar.
            while self.copies.len() < 2 {
                let Some(c) = level.spawn_mob(host, ILUSAO, at, SpawnReason::MobSummoned) else { break };
                let _ = MobRef::new(c).set_no_ai(host, true);
                let _ = c.set_no_gravity(host, true);
                self.copies.push(c);
            }
            self.slot = (self.slot + 1 + (self.boss.id() + self.age / every) as usize % 2) % 3;
            for i in 0..3 {
                particles(host, level, Fx::Rod, self.orbit(i, angry), 1.2, 0.15, 30);
            }
            sound(host, level, "minecraft:entity.illusioner.mirror_move", at, 3.0, 0.8);
        }
        let mut eyes = vec![(self.boss, self.slot)];
        eyes.extend(self.copies.iter().copied().zip((0..3).filter(|i| *i != self.slot)));
        let aim = along(prey_at, [0.0, 1.0, 0.0], 1.2);
        for (e, slot) in &eyes {
            let to = self.orbit(*slot, angry);
            let [yaw, pitch] = look(along(to, [0.0, 1.0, 0.0], 1.5), aim);
            let _ = e.teleport_to(host, to, Some([yaw, pitch]));
            let _ = e.set_head_yaw(host, yaw);
            let _ = e.set_body_yaw(host, yaw);
        }
        let rate = if angry { 16 } else { 28 };
        if self.age % rate == 0 {
            // Um de cada vez, na ordem do giro: ouvir quem atira não entrega o verdadeiro.
            let (e, _) = eyes[(self.age / rate) as usize % eyes.len()];
            shoot(host, level, e, if angry { 1.9 } else { 1.5 });
        }
        if self.stage == 0 && angry {
            self.stage = 1;
            self.summon(host, level, CACO, 2, prey);
        }
    }

    fn orbit(&self, slot: usize, angry: bool) -> V3 {
        let speed = if angry { 0.034 } else { 0.021 };
        let a = f64::from(self.age) * speed + slot as f64 * std::f64::consts::TAU / 3.0;
        let r = 9.0 + (f64::from(self.age) * 0.017).sin() * 4.0;
        // Desce até a altura da espada e volta a subir.
        let y = 2.2 + (f64::from(self.age) * 0.045 + slot as f64 * 2.1).sin() * 2.2;
        [self.center[0] + a.cos() * r, self.center[1] + y.max(0.1), self.center[2] + a.sin() * r]
    }

    /// Reflexo: o ponto simétrico do jogador através do centro. Ferido, para de imitar.
    fn reflexo(&mut self, host: &mut dyn ServerHost, level: LevelRef, at: V3, (prey, prey_at): (PlayerRef, V3), ratio: f32, hazards: &mut Vec<Hazard>) {
        let mob = MobRef::new(self.boss);
        // Depois da última virada ele alterna entre imitar e caçar.
        let chase = match self.stage {
            0 => false,
            1 => true,
            _ => (self.age / 140) % 2 == 0,
        };
        if chase != self.chasing || self.age == 1 {
            self.chasing = chase;
            let _ = mob.set_no_ai(host, !chase);
        }
        if chase {
            if self.age % 20 == 0 {
                let _ = mob.set_target(host, Some(LivingRef::new(prey.entity())));
            }
            if self.age % 110 == 0 {
                // Sai do espelho às costas do jogador, com aviso no chão.
                let back = prey.entity().view_vector(host).unwrap_or([0.0, 0.0, 1.0]);
                let to = along(prey_at, flat_dir([0.0; 3], [-back[0], 0.0, -back[2]]), 2.2);
                particles(host, level, Fx::Ink, along(at, [0.0, 1.0, 0.0], 1.0), 0.4, 0.05, 30);
                if clear(host, level, to) {
                    let _ = self.boss.teleport_to(host, to, Some(look(to, prey_at)));
                }
                sound(host, level, "minecraft:entity.enderman.teleport", to, 1.5, 0.5);
                hazards.push(Hazard { dim: self.dim, at: to, radius: 2.8, fuse: 14, damage: 9.0, by: self.boss, fx: Fx::Ink });
            }
        } else {
            let r = f64::from(ARENA_R) - 1.0;
            let mut want = [2.0 * self.center[0] - prey_at[0], prey_at[1].max(self.center[1]), 2.0 * self.center[2] - prey_at[2]];
            let d = flat_dist(want, self.center);
            if d > r {
                want = along(self.center, flat_dir(self.center, want), r);
            }
            let step = sub(want, at);
            let far = len(step);
            let to = if far > 12.0 { want } else { along(at, step, 0.5) };
            let turn = prey.entity().rotation(host).unwrap_or([0.0; 2]);
            let yaw = turn[0] + 180.0;
            let _ = self.boss.teleport_to(host, to, Some([yaw, turn[1]]));
            let _ = self.boss.set_head_yaw(host, yaw);
            let _ = self.boss.set_body_yaw(host, yaw);
            if self.age % 18 == 0 && len(sub(prey_at, at)) < 2.6 {
                let _ = LivingRef::new(self.boss).swing(host, mod_api::Hand::Main, false);
                let _ = prey.entity().hurt(host, "minecraft:mob_attack", 9.0, Some(self.boss), Some(self.boss));
            }
        }
        // O traço: uma linha de tinta do reflexo até além do jogador.
        if self.age % (120 - u32::from(self.stage) * 25) == 60 {
            let dir = flat_dir(at, prey_at);
            sound(host, level, "minecraft:item.brush.brushing.generic", at, 3.0, 0.5);
            for i in 1..=9 {
                let p = along([at[0], self.center[1], at[2]], dir, f64::from(i) * 2.6);
                hazards.push(Hazard { dim: self.dim, at: p, radius: 1.4, fuse: 18 + i * 2, damage: 8.0, by: self.boss, fx: Fx::Ink });
            }
        }
        let gates = [0.6, 0.25];
        if usize::from(self.stage) < gates.len() && ratio < gates[usize::from(self.stage)] {
            self.stage += 1;
            sound(host, level, "minecraft:block.glass.break", at, 4.0, 0.4);
            particles(host, level, Fx::Ink, along(at, [0.0, 1.0, 0.0], 1.0), 0.8, 0.2, 80);
            if self.stage == 1 {
                self.announce(host, "msg.reflexo.break");
            } else {
                self.summon(host, level, RETINTO, 2, prey);
            }
        }
    }
}

/// Cabe alguém em pé aqui?
pub fn clear(host: &dyn mod_api::Host, level: LevelRef, at: V3) -> bool {
    let Some(k) = keys() else { return false };
    let [x, y, z] = at.map(|v| v.floor() as i32);
    let is = |dy: i32| level.block(host, [x, y + dy, z]);
    is(0) == Some(k.air) && is(1) == Some(k.air) && is(-1).is_some_and(|b| b != k.air)
}

/// Dispara um estilhaço para onde a criatura está olhando.
pub fn shoot(host: &mut dyn ServerHost, level: LevelRef, from: EntityRef, power: f32) {
    let (Ok(kind), Some(s)) = (Identifier::parse("the_reflexs:estilhaco_voador"), stack(host, "the_reflexs:estilhaco_voador", 1)) else { return };
    if host.spawn_projectile_from_rotation(LivingRef::new(from), &kind, &s, 0.0, power, 3.0).is_some() {
        if let Some(at) = from.position(host) {
            sound(host, level, "minecraft:entity.breeze.shoot", at, 1.4, 1.6);
        }
    }
}

/// Queima os pavios: desenha o aviso e fere quem ficou.
pub fn tick_hazards(host: &mut dyn ServerHost, hazards: &mut Vec<Hazard>) {
    for h in hazards.iter_mut() {
        h.fuse = h.fuse.saturating_sub(1);
        let Some(level) = host.level(h.dim.id()) else { continue };
        if h.fuse > 0 {
            if h.fuse % 3 == 0 {
                let n = (h.radius * 6.0) as i32;
                for i in 0..n {
                    let a = f64::from(i) / f64::from(n) * std::f64::consts::TAU;
                    particles(host, level, h.fx, [h.at[0] + a.cos() * h.radius, h.at[1] + 0.1, h.at[2] + a.sin() * h.radius], 0.0, 0.0, 1);
                }
            }
            continue;
        }
        particles(host, level, Fx::Crit, along(h.at, [0.0, 1.0, 0.0], 0.6), h.radius * 0.4, 0.3, 14);
        sound(host, level, "minecraft:block.glass.break", h.at, 0.7, 1.2);
        for (p, at) in players_in(host, h.dim) {
            if flat_dist(at, h.at) <= h.radius + 0.3 && (at[1] - h.at[1]).abs() < 2.5 {
                let _ = p.entity().hurt(host, "minecraft:mob_attack", h.damage, Some(h.by), Some(h.by));
            }
        }
    }
    hazards.retain(|h| h.fuse > 0);
}
