//! Modelos das criaturas: caixas articuladas lidas de `models_data.rs` (feito por `tools/gen_models.py`)
//! e desenhadas a cada quadro com animações próprias.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use mod_api::serde_json::{self, Value};
use mod_api::{BlockEntityDrawContext, CubeFace, EntityRenderState, EntityRenderer};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anim {
    /// Balanço no passo: amplitude em graus.
    Walk,
    /// Balanço contínuo: amplitude em graus.
    Idle,
    /// Giro contínuo: graus por tick.
    Spin,
    /// Vaivém: amplitude em texels.
    Bob,
}

#[derive(Debug)]
pub struct Motion {
    pub kind: Anim,
    pub axis: usize,
    pub amount: f32,
    pub speed: f32,
    pub phase: f32,
}

#[derive(Debug)]
pub struct CubeDef {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub material: u8,
    pub front: u8,
}

#[derive(Debug)]
pub struct Part {
    pub pivot: [f32; 3],
    pub turn: [f32; 3],
    pub cubes: Vec<CubeDef>,
    pub motions: Vec<Motion>,
    pub head: bool,
    pub bright: bool,
    pub kids: Vec<Part>,
}

#[derive(Debug)]
pub struct Model {
    pub parts: Vec<Part>,
}

fn triple(v: &Value) -> [f32; 3] {
    std::array::from_fn(|i| v[i].as_f64().unwrap_or(0.0) as f32)
}

fn parse_part(v: &Value) -> Part {
    let list = |key: &str| v[key].as_array().cloned().unwrap_or_default();
    let num = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
    Part {
        pivot: triple(&v["p"]),
        turn: triple(&v["r"]),
        cubes: list("b")
            .iter()
            .map(|b| {
                let material = b[6].as_u64().unwrap_or(0) as u8;
                CubeDef {
                    from: std::array::from_fn(|i| num(&b[i])),
                    to: std::array::from_fn(|i| num(&b[i + 3])),
                    material,
                    front: b[7].as_u64().map_or(material, |m| m as u8),
                }
            })
            .collect(),
        motions: list("a")
            .iter()
            .map(|a| Motion {
                kind: match a[0].as_str() {
                    Some("walk") => Anim::Walk,
                    Some("spin") => Anim::Spin,
                    Some("bob") => Anim::Bob,
                    _ => Anim::Idle,
                },
                axis: a[1].as_u64().unwrap_or(0).min(2) as usize,
                amount: num(&a[2]),
                speed: num(&a[3]),
                phase: num(&a[4]),
            })
            .collect(),
        head: v["head"].as_bool().unwrap_or(false),
        bright: v["u"].as_bool().unwrap_or(false),
        kids: list("k").iter().map(parse_part).collect(),
    }
}

/// Todos os modelos, lidos uma vez.
pub fn all() -> &'static HashMap<String, Arc<Model>> {
    static MODELS: OnceLock<HashMap<String, Arc<Model>>> = OnceLock::new();
    MODELS.get_or_init(|| {
        let json: Value = serde_json::from_str(crate::models_data::MODELS).unwrap_or(Value::Null);
        let Some(map) = json.as_object() else { return HashMap::new() };
        map.iter()
            .map(|(name, v)| {
                let parts = v["parts"].as_array().map(|p| p.iter().map(parse_part).collect()).unwrap_or_default();
                (name.clone(), Arc::new(Model { parts }))
            })
            .collect()
    })
}

/// UV (em 16 por lado) de um recorte `w` x `h` texels do material na folha 4x4.
fn uv(material: u8, w: f32, h: f32) -> [f32; 4] {
    let (u, v) = (f32::from(material % 4) * 4.0, f32::from(material / 4) * 4.0);
    // Margem mínima para o filtro não puxar o material vizinho.
    let e = 0.02;
    [u + e, v + e, u + (w.min(16.0) / 4.0).max(0.25) - e, v + (h.min(16.0) / 4.0).max(0.25) - e]
}

pub struct CreatureRenderer {
    pub name: &'static str,
    pub scale: f32,
    pub model: Arc<Model>,
}

struct Pose {
    age: f32,
    walk: f32,
    speed: f32,
    head: [f32; 2],
    tint: u32,
}

const AXES: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn draw_part(part: &Part, pose: &Pose, sprite: &str, bright: bool, draw: &mut dyn BlockEntityDrawContext) {
    let mut at = part.pivot;
    let mut turn = part.turn;
    for m in &part.motions {
        match m.kind {
            Anim::Walk => turn[m.axis] += (pose.walk * 0.6662 * m.speed + m.phase).cos() * m.amount * pose.speed,
            Anim::Idle => turn[m.axis] += (pose.age * m.speed + m.phase).sin() * m.amount,
            Anim::Spin => turn[m.axis] += (pose.age * m.amount).rem_euclid(360.0),
            Anim::Bob => at[m.axis] += (pose.age * m.speed + m.phase).sin() * m.amount,
        }
    }
    if part.head {
        turn[1] -= pose.head[0];
        turn[0] += pose.head[1];
    }
    draw.push();
    draw.translate(at.map(|v| v / 16.0));
    for axis in [2, 1, 0] {
        if turn[axis] != 0.0 {
            draw.rotate_about(AXES[axis], turn[axis], [0.0; 3]);
        }
    }
    let bright = bright || part.bright;
    draw.unlit(bright);
    for c in &part.cubes {
        let [w, h, d] = std::array::from_fn(|i| c.to[i] - c.from[i]);
        let face = |m: u8, w: f32, h: f32| Some(CubeFace::new(sprite).with_uv(uv(m, w, h)));
        // Ordem das faces: baixo, cima, norte, sul, oeste, leste. A frente é o sul.
        let faces = [
            face(c.material, w, d),
            face(c.material, w, d),
            face(c.material, w, h),
            face(c.front, w, h),
            face(c.material, d, h),
            face(c.material, d, h),
        ];
        draw.cube(c.from, c.to, faces, pose.tint);
    }
    for kid in &part.kids {
        draw_part(kid, pose, sprite, bright, draw);
    }
    draw.pop();
}

impl EntityRenderer for CreatureRenderer {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let sprite = format!("the_reflexs:block/mob/{}", self.name);
        let living = entity.living.as_ref();
        let pose = Pose {
            age: entity.age,
            walk: living.map_or(0.0, |l| l.walk_animation_pos),
            speed: living.map_or(0.0, |l| l.walk_animation_speed.min(1.0)),
            head: living.map_or([0.0; 2], |l| [l.y_rot.clamp(-70.0, 70.0), l.x_rot.clamp(-60.0, 60.0)]),
            tint: if living.is_some_and(|l| l.has_red_overlay) { 0xFF_8C7C } else { 0xFF_FFFF },
        };
        let body = living.map_or(entity.yaw, |l| l.body_rot);
        draw.rotate_about([0.0, 1.0, 0.0], -body, [0.0; 3]);
        if let Some(l) = living {
            if l.death_time > 0.0 {
                // Cai para trás como um espelho que perde o apoio.
                let t = (l.death_time / 20.0).min(1.0);
                draw.rotate_about([1.0, 0.0, 0.0], -90.0 * t * t, [0.0; 3]);
            }
            let s = self.scale * l.scale * l.age_scale;
            draw.scale([s; 3]);
        }
        for part in &self.model.parts {
            draw_part(part, &pose, &sprite, false, draw);
        }
        draw.unlit(false);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_creature_has_a_model_with_valid_materials() {
        fn check(p: &Part) -> usize {
            for c in &p.cubes {
                assert!(c.material < 16 && c.front < 16);
                assert!((0..3).all(|i| c.to[i] > c.from[i]), "caixa invertida: {c:?}");
            }
            p.cubes.len() + p.kids.iter().map(check).sum::<usize>()
        }
        for (name, _) in crate::creatures::MODELS {
            let model = all().get(*name).unwrap_or_else(|| panic!("falta o modelo {name}"));
            assert!(model.parts.iter().map(check).sum::<usize>() > 3, "{name}");
        }
    }

    #[test]
    fn uvs_stay_on_the_sheet() {
        for m in 0..16 {
            let [u0, v0, u1, v1] = uv(m, 40.0, 0.4);
            assert!(u0 >= 0.0 && v0 >= 0.0 && u1 <= 16.0 && v1 <= 16.0 && u1 > u0 && v1 > v0);
        }
    }
}
