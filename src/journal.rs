//! O Diário dos Reflexos: tela de missões desenhada pelo mod. Página escura à esquerda (a lista),
//! página de espelho à direita (os detalhes) e, entre as duas, a rachadura.

use mod_api::{DrawContext, Host, Identifier};

use crate::quests::{CHAPTERS, CONTRACTS, Goal, Progress, QUESTS, Quest, Status};

const INK: u32 = 0xF2_12_16_1C;
const INK_SOFT: u32 = 0xFF_1E_26_2E;
const PALE: u32 = 0xF4_DD_EC_EC;
const PALE_LOW: u32 = 0xF4_A9_C6_C8;
const BONE: u32 = 0xFF_EC_E5_D6;
const MUTED: u32 = 0xFF_7D_8F_96;
const DARK: u32 = 0xFF_1A_2A_30;
const DARK_SOFT: u32 = 0xFF_3F_58_60;
/// Cor de cada capítulo: a da sua dimensão.
const ACCENT: [u32; CHAPTERS as usize] = [0xFF_5F_D6_C6, 0xFF_FF_5B_45, 0xFF_D9_39_1E, 0xFF_FF_B4_2C];

const W: f32 = 368.0;
const H: f32 = 210.0;
const TAB_H: f32 = 18.0;
const ROW_H: f32 = 22.0;

pub struct View<'a> {
    pub progress: &'a Progress,
    pub known: bool,
    pub chapter: u8,
    pub selected: usize,
    /// Arena mais próxima e distância, quando o jogador está numa das dimensões.
    pub arena: Option<([i32; 2], i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Chapter(u8),
    Quest(usize),
    Claim,
    None,
}

fn origin(size: [f32; 2]) -> [f32; 2] {
    [((size[0] - W) / 2.0).floor(), ((size[1] - H) / 2.0).floor()]
}

fn tab(o: [f32; 2], i: u8) -> [f32; 4] {
    [o[0] + 8.0 + f32::from(i) * 88.0, o[1] + 6.0, 86.0, TAB_H - 3.0]
}

fn row(o: [f32; 2], i: usize) -> [f32; 4] {
    [o[0] + 8.0, o[1] + TAB_H + 14.0 + i as f32 * ROW_H, 148.0, ROW_H - 2.0]
}

fn claim(o: [f32; 2]) -> [f32; 4] {
    [o[0] + W - 176.0, o[1] + H - 30.0, 164.0, 18.0]
}

fn inside(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]
}

pub fn quests_of(chapter: u8) -> impl Iterator<Item = &'static Quest> {
    QUESTS.iter().filter(move |q| q.chapter == chapter)
}

pub fn click(size: [f32; 2], mouse: [f32; 2], chapter: u8) -> Click {
    let o = origin(size);
    if let Some(i) = (0..CHAPTERS).find(|i| inside(tab(o, *i), mouse)) {
        return Click::Chapter(i);
    }
    if let Some(i) = (0..quests_of(chapter).count()).find(|i| inside(row(o, *i), mouse)) {
        return Click::Quest(i);
    }
    if inside(claim(o), mouse) { Click::Claim } else { Click::None }
}

/// Parte `text` em linhas de no máximo `max` de largura.
pub fn wrap(text: &str, max: f32, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let longer = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if width(&longer) > max && !line.is_empty() {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = longer;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn item(host: &dyn Host, draw: &mut dyn DrawContext, id: &str, at: [f32; 2]) {
    if let Some(key) = Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) {
        draw.item(key, at, 16.0);
    }
}

/// Texto que cabe em `max`, com reticências se for preciso.
fn fit(draw: &dyn DrawContext, text: &str, max: f32) -> String {
    if draw.text_width(text) <= max {
        return text.to_owned();
    }
    let mut cut: String = text.to_owned();
    while !cut.is_empty() && draw.text_width(&cut) + draw.text_width("…") > max {
        cut.pop();
    }
    format!("{}…", cut.trim_end())
}

pub fn render(host: &dyn Host, tr: &dyn Fn(&str) -> String, draw: &mut dyn DrawContext, mouse: [f32; 2], v: &View<'_>) {
    let size = draw.size();
    let o = origin(size);
    let [x, y] = o;
    let accent = ACCENT[usize::from(v.chapter.min(CHAPTERS - 1))];
    draw.fill([0.0, 0.0, size[0], size[1]], 0xA0_06_0A_0E);

    // As duas páginas: a rachadura entre elas é a mesma linha quebrada dos dois lados.
    let crack: [[f32; 2]; 7] = [[172.0, 0.0], [165.0, 34.0], [177.0, 62.0], [167.0, 97.0], [174.0, 131.0], [163.0, 168.0], [170.0, H]];
    for pair in crack.windows(2) {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        draw.quad([[x, y + ay], [x, y + by], [x + bx, y + by], [x + ax, y + ay]], INK);
        let shade = if ay < H / 2.0 { PALE } else { PALE_LOW };
        draw.quad([[x + ax + 3.0, y + ay], [x + bx + 3.0, y + by], [x + W, y + by], [x + W, y + ay]], shade);
        draw.quad([[x + ax, y + ay], [x + bx, y + by], [x + bx + 1.5, y + by], [x + ax + 1.5, y + ay]], accent);
    }
    draw.fill([x, y, W, 1.0], accent);
    draw.fill([x, y + H - 1.0, W, 1.0], accent);

    for i in 0..CHAPTERS {
        let r = tab(o, i);
        let on = i == v.chapter;
        let color = ACCENT[usize::from(i)];
        draw.fill(r, if on { color } else if inside(r, mouse) { 0xFF_33_40_4A } else { INK_SOFT });
        let label = fit(draw, &tr(&format!("the_reflexs.journal.chapter.{i}")), r[2] - 6.0);
        draw.text(&label, [r[0] + 4.0, r[1] + 4.0], if on { DARK } else { BONE }, false);
        let waiting = quests_of(i).any(|q| v.progress.status(q) == Status::Ready);
        if waiting {
            draw.fill([r[0] + r[2] - 5.0, r[1] + 2.0, 3.0, 3.0], if on { DARK } else { color });
        }
    }

    if !v.known {
        draw.text(&tr("the_reflexs.journal.syncing"), [x + 12.0, y + TAB_H + 20.0], MUTED, false);
        return;
    }

    for (i, q) in quests_of(v.chapter).enumerate() {
        let r = row(o, i);
        let status = v.progress.status(q);
        if i == v.selected {
            draw.fill(r, 0xFF_2A_36_40);
            draw.fill([r[0], r[1], 2.0, r[3]], accent);
        } else if inside(r, mouse) {
            draw.fill(r, INK_SOFT);
        }
        let title = if status == Status::Locked { tr("the_reflexs.journal.unknown") } else { tr(&format!("the_reflexs.q.{}", q.id)) };
        if status != Status::Locked {
            item(host, draw, q.icon, [r[0] + 5.0, r[1] + 2.0]);
        }
        let color = match status {
            Status::Locked | Status::Claimed => MUTED,
            Status::Active => BONE,
            Status::Ready => accent,
        };
        let title = fit(draw, &title, r[2] - 40.0);
        draw.text(&title, [r[0] + 25.0, r[1] + 6.0], color, false);
        let mark = [r[0] + r[2] - 11.0, r[1] + 8.0];
        match status {
            Status::Claimed => {
                // Visto em dois traços.
                draw.quad([[mark[0], mark[1] + 2.0], [mark[0] + 2.0, mark[1] + 5.0], [mark[0] + 3.0, mark[1] + 4.0], [mark[0] + 1.0, mark[1] + 1.0]], MUTED);
                draw.quad([[mark[0] + 2.0, mark[1] + 5.0], [mark[0] + 3.0, mark[1] + 5.0], [mark[0] + 7.0, mark[1] - 1.0], [mark[0] + 6.0, mark[1] - 1.0]], MUTED);
            }
            Status::Ready => draw.fill([mark[0] + 1.0, mark[1], 4.0, 4.0], accent),
            _ => {}
        }
    }

    let Some(q) = quests_of(v.chapter).nth(v.selected) else { return };
    let status = v.progress.status(q);
    let (px, pw) = (x + W - 176.0, 164.0);
    let mut py = y + TAB_H + 16.0;
    if status == Status::Locked {
        let text = tr("the_reflexs.journal.locked");
        for line in wrap(&text, pw, &|s| draw.text_width(s)) {
            draw.text(&line, [px, py], DARK_SOFT, false);
            py += 10.0;
        }
    } else {
        let title = fit(draw, &tr(&format!("the_reflexs.q.{}", q.id)), pw);
        draw.text(&title, [px, py], DARK, false);
        draw.fill([px, py + 11.0, 28.0, 1.5], accent);
        py += 18.0;
        let text = tr(&format!("the_reflexs.q.{}.d", q.id));
        for line in wrap(&text, pw / SMALL, &|s| draw.text_width(s)) {
            draw.text_scaled(&line, [px, py], DARK_SOFT, false, SMALL);
            py += 8.5;
        }
        let (have, need) = v.progress.amount(q);
        let bar = y + H - 75.0;
        draw.text_scaled(&tr("the_reflexs.journal.progress"), [px, bar], DARK_SOFT, false, SMALL);
        let count = format!("{have}/{need}");
        let count_w = draw.text_width(&count) * SMALL;
        draw.text_scaled(&count, [px + pw - count_w, bar], DARK, false, SMALL);
        draw.fill([px, bar + 9.0, pw, 4.0], 0x60_1A_2A_30);
        draw.fill([px, bar + 9.0, pw * have as f32 / need.max(1) as f32, 4.0], accent);

        let ry = bar + 18.0;
        draw.text_scaled(&tr("the_reflexs.journal.reward"), [px, ry + 5.0], DARK_SOFT, false, SMALL);
        let mut rx = px + 62.0;
        for (id, n) in q.reward {
            draw.fill([rx - 1.0, ry - 1.0, 18.0, 18.0], 0x50_1A_2A_30);
            item(host, draw, id, [rx, ry]);
            if *n > 1 {
                let n = n.to_string();
                let nw = draw.text_width(&n);
                draw.text(&n, [rx + 17.0 - nw, ry + 9.0], 0xFF_FF_FF_FF, true);
            }
            rx += 22.0;
        }
        draw.text_scaled(&format!("+{} XP", q.xp), [rx + 2.0, ry + 5.0], DARK, false, SMALL);

        let b = claim(o);
        let (fill, label, color) = match status {
            Status::Ready => (if inside(b, mouse) { DARK } else { accent }, "claim", if inside(b, mouse) { BONE } else { DARK }),
            Status::Claimed => (0x30_1A_2A_30, "claimed", DARK_SOFT),
            _ => (0x30_1A_2A_30, if q.chapter == CONTRACTS { "repeat" } else { "claim" }, 0x90_3F_58_60),
        };
        draw.fill(b, fill);
        let label = tr(&format!("the_reflexs.journal.{label}"));
        let lw = draw.text_width(&label);
        draw.text(&label, [(b[0] + (b[2] - lw) / 2.0).floor(), b[1] + 5.0], color, false);
    }

    let compass = match v.arena {
        Some(([ax, az], d)) => format!("{}: {ax}, {az} ({d} m)", tr("the_reflexs.journal.compass")),
        None => tr("the_reflexs.journal.compass.none"),
    };
    for (i, line) in wrap(&compass, 148.0 / SMALL, &|s| draw.text_width(s)).iter().enumerate() {
        draw.text_scaled(line, [x + 10.0, y + H - 20.0 + i as f32 * 8.0], MUTED, false, SMALL);
    }
}

/// Escala do texto corrido.
const SMALL: f32 = 0.75;

/// Lembrete da missão atual no canto da tela.
pub fn hud(tr: &dyn Fn(&str) -> String, draw: &mut dyn DrawContext, p: &Progress) {
    let Some(q) = p.tracked() else { return };
    let (have, need) = p.amount(q);
    let accent = ACCENT[usize::from(q.chapter.min(CHAPTERS - 1))];
    let title = tr(&format!("the_reflexs.q.{}", q.id));
    let count = match q.goal {
        _ if have >= need => tr("the_reflexs.journal.claim"),
        Goal::Event(..) | Goal::Item(..) => format!("{have}/{need}"),
    };
    let w = (draw.text_width(&title)).max(draw.text_width(&count) * SMALL) + 14.0;
    draw.quad([[6.0, 6.0], [2.0, 30.0], [w - 4.0, 30.0], [w, 6.0]], 0x90_12_16_1C);
    draw.quad([[4.0, 6.0], [0.0, 30.0], [2.0, 30.0], [6.0, 6.0]], accent);
    draw.text(&title, [9.0, 9.0], BONE, false);
    draw.text_scaled(&count, [8.0, 20.0], accent, false, SMALL);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_fits_the_smallest_screen() {
        let o = origin([427.0, 240.0]);
        assert!(o[0] >= 0.0 && o[1] >= 0.0);
        for c in 0..CHAPTERS {
            let n = quests_of(c).count();
            let last = row(o, n - 1);
            assert!(last[1] + last[3] <= o[1] + H - 22.0, "capítulo {c} passa da página");
        }
        let t = tab(o, CHAPTERS - 1);
        assert!(t[0] + t[2] <= o[0] + W);
    }

    #[test]
    fn clicks_find_their_targets() {
        let size = [640.0, 360.0];
        let o = origin(size);
        let mid = |r: [f32; 4]| [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
        assert_eq!(click(size, mid(tab(o, 2)), 0), Click::Chapter(2));
        assert_eq!(click(size, mid(row(o, 3)), 0), Click::Quest(3));
        assert_eq!(click(size, mid(claim(o)), 0), Click::Claim);
        assert_eq!(click(size, [1.0, 1.0], 0), Click::None);
        assert_eq!(click(size, mid(row(o, 5)), CONTRACTS), Click::None);
    }

    /// Toda descrição cabe entre o título e a barra de progresso, nos dois idiomas.
    #[test]
    fn descriptions_fit_the_page() {
        for lang in ["pt_br", "en_us"] {
            let path = format!("{}/assets/the_reflexs/lang/{lang}.json", env!("CARGO_MANIFEST_DIR"));
            let texts: mod_api::serde_json::Value = mod_api::serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            for q in QUESTS {
                let text = texts[format!("the_reflexs.q.{}.d", q.id)].as_str().unwrap();
                // 6 por letra é a largura média folgada da fonte do jogo.
                let lines = wrap(text, 164.0 / SMALL, &|s| s.chars().count() as f32 * 5.6).len();
                assert!(lines <= 8, "{lang} {}: {lines} linhas", q.id);
            }
        }
    }
}
