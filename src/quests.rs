//! Missões e progresso de cada jogador. Código puro, sem depender do jogo.

use std::collections::{BTreeMap, BTreeSet};

use crate::creatures::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// Acontecimento contado por `Progress::add` (matar, visitar, falar, domar).
    Event(&'static str, u32),
    /// Ter o item no inventário; `true` = ele é entregue ao receber a recompensa.
    Item(&'static str, u32, bool),
}

pub struct Quest {
    pub id: &'static str,
    pub chapter: u8,
    pub icon: &'static str,
    pub goal: Goal,
    pub reward: &'static [(&'static str, u32)],
    pub xp: u32,
}

const fn quest(
    chapter: u8,
    id: &'static str,
    icon: &'static str,
    goal: Goal,
    reward: &'static [(&'static str, u32)],
    xp: u32,
) -> Quest {
    Quest { id, chapter, icon, goal, reward, xp }
}

pub const CHAPTERS: u8 = 4;
/// Capítulo dos contratos, que se repetem.
pub const CONTRACTS: u8 = 3;

use Goal::{Event, Item};

/// Em cada capítulo da história, uma missão se abre quando a anterior é recebida.
pub const QUESTS: &[Quest] = &[
    quest(0, "espelho", "the_reflexs:espelho_de_mao", Item("the_reflexs:espelho_de_mao", 1, false), &[("minecraft:bread", 8), ("minecraft:torch", 16)], 20),
    quest(0, "travessia", "the_reflexs:espelho_dagua", Event("visita:the_reflexs:avesso", 1), &[("the_reflexs:caco_de_espelho", 6), ("minecraft:bone", 6)], 40),
    quest(0, "costas", "the_reflexs:caco_de_espelho", Event("mata:the_reflexs:vitreo", 5), &[("the_reflexs:lamina_reflexa", 1)], 80),
    quest(0, "ecos", "the_reflexs:gota_de_mercurio", Event("mata:the_reflexs:eco", 6), &[("the_reflexs:gota_de_mercurio", 8), ("minecraft:golden_apple", 1)], 80),
    quest(0, "raposa", "minecraft:bone", Event("doma:the_reflexs:raposa", 1), &[("minecraft:cooked_beef", 12)], 60),
    quest(0, "vidraceiro", "the_reflexs:lume_vitral", Event("fala:the_reflexs:vidraceiro", 1), &[("the_reflexs:reflexo_engarrafado", 1)], 40),
    quest(0, "narciso", "the_reflexs:coracao_de_narciso", Event("mata:the_reflexs:narciso", 1), &[("minecraft:amethyst_shard", 8), ("minecraft:diamond", 4)], 300),
    quest(1, "estilhaco", "the_reflexs:espelho_partido", Event("visita:the_reflexs:estilhaco", 1), &[("the_reflexs:estilhaco_voador", 24)], 60),
    quest(1, "cacos", "the_reflexs:lasca_vitral", Event("mata:the_reflexs:caco", 6), &[("the_reflexs:chumbo_fundido", 8), ("minecraft:golden_apple", 2)], 100),
    quest(1, "prismas", "the_reflexs:estilhaco_voador", Event("mata:the_reflexs:prisma", 5), &[("minecraft:ender_pearl", 4)], 120),
    quest(1, "janela", "the_reflexs:vitral_coral", Item("the_reflexs:lasca_vitral", 12, true), &[("the_reflexs:olho_de_vitral", 1), ("the_reflexs:lume_vitral", 8)], 100),
    quest(1, "caleidoscopio", "the_reflexs:lente_caleidoscopica", Event("mata:the_reflexs:caleidoscopio", 1), &[("minecraft:obsidian", 8), ("minecraft:diamond", 6)], 500),
    quest(2, "fundo", "the_reflexs:espelho_negro", Event("visita:the_reflexs:fundo", 1), &[("minecraft:golden_carrot", 16)], 80),
    quest(2, "retintos", "the_reflexs:nanquim", Event("mata:the_reflexs:retinto", 6), &[("the_reflexs:tinta_viva", 6), ("minecraft:golden_apple", 3)], 160),
    quest(2, "tinteiro", "the_reflexs:tinta_viva", Item("the_reflexs:tinta_viva", 8, true), &[("the_reflexs:pincel_vermelho", 1)], 160),
    quest(2, "reflexo", "the_reflexs:rosto_do_reflexo", Event("mata:the_reflexs:reflexo", 1), &[("minecraft:netherite_ingot", 1), ("minecraft:enchanted_golden_apple", 1)], 900),
    quest(3, "c_vitreo", "the_reflexs:caco_de_espelho", Event("mata:the_reflexs:vitreo", 10), &[("minecraft:emerald", 6), ("the_reflexs:gota_de_mercurio", 3)], 60),
    quest(3, "c_caco", "the_reflexs:chumbo_fundido", Event("mata:the_reflexs:caco", 10), &[("minecraft:emerald", 10), ("minecraft:diamond", 1)], 90),
    quest(3, "c_retinto", "the_reflexs:tinta_viva", Event("mata:the_reflexs:retinto", 8), &[("minecraft:diamond", 3)], 140),
];

pub fn by_id(id: &str) -> Option<&'static Quest> {
    QUESTS.iter().find(|q| q.id == id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Locked,
    Active,
    Ready,
    Claimed,
}

/// O que o jogador fez (contadores) e as missões cuja recompensa já recebeu.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    counts: BTreeMap<String, u32>,
    claimed: BTreeSet<String>,
}

impl Progress {
    pub const fn new() -> Self {
        Self { counts: BTreeMap::new(), claimed: BTreeSet::new() }
    }

    pub fn count(&self, key: &str) -> u32 {
        self.counts.get(key).copied().unwrap_or(0)
    }

    pub fn add(&mut self, key: &str, n: u32) {
        let c = self.counts.entry(key.to_owned()).or_default();
        *c = c.saturating_add(n);
    }

    pub fn set(&mut self, key: &str, n: u32) {
        self.counts.insert(key.to_owned(), n);
    }

    pub fn is_claimed(&self, id: &str) -> bool {
        self.claimed.contains(id)
    }

    fn unlocked(&self, q: &Quest) -> bool {
        if q.chapter == CONTRACTS {
            // Contratos: depois de conhecer o Vidraceiro e a criatura pedida.
            let Event(key, _) = q.goal else { return true };
            return self.count(&format!("fala:{VIDRACEIRO}")) > 0 && self.count(key) > 0;
        }
        let at = QUESTS.iter().position(|o| o.id == q.id).unwrap_or(0);
        at == 0 || self.claimed.contains(QUESTS[at - 1].id)
    }

    /// `(feito, pedido)` da missão, com o feito limitado ao pedido.
    pub fn amount(&self, q: &Quest) -> (u32, u32) {
        let (have, need) = match q.goal {
            Event(key, n) => (self.count(key).saturating_sub(self.count(&format!("base:{}", q.id))), n),
            Item(id, n, _) => (self.count(&format!("tem:{id}")), n),
        };
        if self.claimed.contains(q.id) { (need, need) } else { (have.min(need), need) }
    }

    pub fn status(&self, q: &Quest) -> Status {
        if self.claimed.contains(q.id) {
            return Status::Claimed;
        }
        if !self.unlocked(q) {
            return Status::Locked;
        }
        let (have, need) = self.amount(q);
        if have >= need { Status::Ready } else { Status::Active }
    }

    /// Marca a recompensa como recebida; um contrato volta ao zero em vez de fechar.
    pub fn claim(&mut self, q: &Quest) -> bool {
        if self.status(q) != Status::Ready {
            return false;
        }
        match q.goal {
            Event(key, n) if q.chapter == CONTRACTS => {
                let base = format!("base:{}", q.id);
                let next = self.count(&base) + n;
                debug_assert!(next <= self.count(key));
                self.set(&base, next);
            }
            _ => {
                self.claimed.insert(q.id.to_owned());
            }
        }
        true
    }

    /// A missão que a tela do jogo acompanha.
    pub fn tracked(&self) -> Option<&'static Quest> {
        QUESTS.iter().filter(|q| q.chapter != CONTRACTS).find(|q| matches!(self.status(q), Status::Active | Status::Ready))
    }

    pub fn encode(&self) -> String {
        let counts: Vec<_> = self.counts.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let claimed: Vec<_> = self.claimed.iter().map(String::as_str).collect();
        format!("{}|{}", counts.join(";"), claimed.join(";"))
    }

    pub fn decode(text: &str) -> Self {
        let (counts, claimed) = text.split_once('|').unwrap_or((text, ""));
        Self {
            counts: counts
                .split(';')
                .filter_map(|pair| {
                    let (k, v) = pair.split_once('=')?;
                    Some((k.to_owned(), v.parse().ok()?))
                })
                .collect(),
            claimed: claimed.split(';').filter(|s| !s.is_empty()).map(str::to_owned).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finish(p: &mut Progress, q: &Quest) {
        match q.goal {
            Event(key, n) => p.add(key, n),
            Item(id, n, _) => p.set(&format!("tem:{id}"), n),
        }
    }

    /// A história inteira se completa em ordem, e nada se recebe antes da hora ou duas vezes.
    #[test]
    fn the_story_can_be_finished_in_order() {
        let mut p = Progress::default();
        for q in QUESTS.iter().filter(|q| q.chapter != CONTRACTS) {
            assert_eq!(p.tracked().map(|t| t.id), Some(q.id));
            if p.status(q) != Status::Ready {
                assert!(!p.claim(q), "{} recebida sem fazer", q.id);
                finish(&mut p, q);
            }
            assert!(p.claim(q), "{} não fecha", q.id);
            assert!(!p.claim(q), "{} recebida duas vezes", q.id);
        }
        assert!(p.tracked().is_none());
    }

    #[test]
    fn contracts_repeat_and_keep_the_surplus() {
        let q = by_id("c_vitreo").unwrap();
        let mut p = Progress::default();
        p.add("mata:the_reflexs:vitreo", 23);
        assert_eq!(p.status(q), Status::Locked);
        p.add("fala:the_reflexs:vidraceiro", 1);
        assert!(p.claim(q) && p.claim(q) && !p.claim(q));
        assert_eq!(p.amount(q), (3, 10));
    }

    #[test]
    fn progress_survives_saving() {
        let mut p = Progress::default();
        p.add("mata:the_reflexs:eco", 4);
        p.set("tem:the_reflexs:espelho_de_mao", 1);
        assert!(p.claim(&QUESTS[0]));
        assert_eq!(Progress::decode(&p.encode()), p);
        assert_eq!(Progress::decode(""), Progress::default());
        assert_eq!(Progress::decode("lixo|"), Progress::default());
    }

    /// Todo item, criatura e texto citado existe nos arquivos do mod.
    #[test]
    fn everything_a_quest_names_exists() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let lang = std::fs::read_to_string(root.join("assets/the_reflexs/lang/pt_br.json")).unwrap();
        let exists = |id: &str| {
            let Some(name) = id.strip_prefix("the_reflexs:") else { return };
            let found = ["item", "block", "entity_type"].iter().any(|k| root.join(format!("data/the_reflexs/horizon/{k}/{name}.json")).exists());
            assert!(found, "não existe: {id}");
        };
        for q in QUESTS {
            for key in [format!("the_reflexs.q.{}", q.id), format!("the_reflexs.q.{}.d", q.id)] {
                assert!(lang.contains(&format!("\"{key}\"")), "sem texto: {key}");
            }
            exists(q.icon);
            q.reward.iter().for_each(|(id, _)| exists(id));
            match q.goal {
                Item(id, ..) => exists(id),
                Event(key, _) if !key.starts_with("visita:") => exists(key.split_once(':').unwrap().1),
                Event(key, _) => assert!(crate::terrain::Dim::from_id(key.split_once(':').unwrap().1).is_some()),
            }
        }
    }
}
