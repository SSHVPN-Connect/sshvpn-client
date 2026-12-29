use super::*;
// A font glyph is not enough for flags, variation selectors and ZWJ sequences.
pub(super) fn emoji_svg(cluster: &str) -> Option<&'static [u8]> {
    use std::{collections::HashMap, sync::OnceLock};
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    if cluster.is_ascii() || cluster.ends_with('\u{fe0e}') {
        return None;
    }
    let map = MAP.get_or_init(|| {
        include_str!("../../assets/twemoji.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect()
    });
    map.get(cluster)
        .or_else(|| cluster.strip_suffix('\u{fe0f}').and_then(|s| map.get(s)))
        .copied()
        .map(str::as_bytes)
}

pub(super) fn name_text(
    painter: &egui::Painter,
    mut pos: egui::Pos2,
    label: &str,
    size: f32,
    color: Color32,
) {
    use unicode_segmentation::UnicodeSegmentation;
    if !painter.clip_rect().expand(size).contains(pos) {
        return;
    }
    let font = FontId::proportional(size);
    let mut start = 0;
    for (offset, cluster) in label.grapheme_indices(true) {
        let Some(svg) = emoji_svg(cluster) else {
            continue;
        };
        if offset > start {
            pos.x = painter
                .text(
                    pos,
                    Align2::LEFT_CENTER,
                    &label[start..offset],
                    font.clone(),
                    color,
                )
                .right();
        }
        if pos.x >= painter.clip_rect().right() {
            return;
        }
        let ctx = painter.ctx();
        let key = egui::Id::new(("name-emoji", cluster));
        let cached = ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(key));
        let texture = cached.or_else(|| {
            let image = Artwork::load(ctx, cluster, svg).ok()?.texture;
            ctx.data_mut(|d| d.insert_temp(key, image.clone()));
            Some(image)
        });
        if let Some(texture) = texture {
            let side = size + 2.0;
            let rect = Rect::from_min_size(pos - vec2(0., side * 0.5), vec2(side, side));
            painter.image(
                texture.id(),
                rect,
                Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                Color32::WHITE,
            );
            pos.x += side + 1.;
        }
        start = offset + cluster.len();
    }
    if start < label.len() {
        painter.text(pos, Align2::LEFT_CENTER, &label[start..], font, color);
    }
}

pub(super) fn short_name(painter: &egui::Painter, name: &str, width: f32) -> String {
    compact_name(painter, name, width, 14.)
}

// Device names often differ only by a suffix. Keep both ends and never split an emoji.
pub(super) fn compact_name(painter: &egui::Painter, name: &str, width: f32, size: f32) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    let measure = |s: &str| {
        painter
            .layout_no_wrap(s.to_owned(), FontId::proportional(size), text_color())
            .size()
            .x
    };
    let glyph_width = |g: &str| {
        if emoji_svg(g).is_some() {
            size + 3.
        } else {
            measure(g)
        }
    };
    let parts: Vec<_> = name.graphemes(true).map(|g| (g, glyph_width(g))).collect();
    if parts.iter().map(|(_, w)| w).sum::<f32>() <= width {
        return name.to_owned();
    }
    let mut budget = width - measure("…") - 2.;
    let (mut front, mut back) = (0, parts.len());
    while front < back {
        let left = front <= (parts.len() - back) * 2;
        let next = if left { front } else { back - 1 };
        budget -= parts[next].1;
        if budget < 0. {
            break;
        }
        if left {
            front += 1;
        } else {
            back -= 1;
        }
    }
    let join = |slice: &[(&str, f32)]| slice.iter().map(|p| p.0).collect::<String>();
    format!(
        "{}…{}",
        join(&parts[..front]).trim_end(),
        join(&parts[back..]).trim_start()
    )
}

pub(super) fn name_tip(ui: &mut Ui, label: &str) {
    ui.set_max_width(360.);
    ui.add(egui::Label::new(RichText::new(label).size(13.)).wrap());
}

pub(super) fn latency_color(delay: Option<crate::vless::Measurement>) -> Color32 {
    match delay.map(|m| m.estimated_ms()) {
        Some(0..=99) => mint(),
        Some(100..=199) => palette(0xffd175, 0x885500),
        Some(_) => error_color(),
        None => muted(),
    }
}

pub(super) fn latency_label(delay: Option<crate::vless::Measurement>) -> String {
    match delay {
        Some(crate::vless::Measurement::Tcp(ms)) => format!("TCP {ms} {}", tr("мс")),
        Some(m) => format!("≈{} {}", m.estimated_ms(), tr("мс")),
        None => tr("Нет ответа").to_owned(),
    }
}

pub(super) fn node_hint(
    node: &crate::vless::Node,
    delay: Option<Option<crate::vless::Measurement>>,
) -> String {
    let mut hint = format!("{}\n{}", node.name, node.endpoint);
    if delay == Some(None) {
        hint.push('\n');
        hint.push_str(home::local(
            "Не удалось получить HTTP 204 через VLESS ни от Cloudflare, ни от Google.",
            "Neither Cloudflare nor Google returned HTTP 204 through VLESS.",
        ));
    }
    if let Some(Some(crate::vless::Measurement::Tcp(_))) = delay {
        hint.push('\n');
        hint.push_str(home::local(
            "Ответил порт сервера. Работа VLESS не подтверждена.",
            "Server port responded. VLESS is unverified.",
        ));
    }
    if let Some(Some(crate::vless::Measurement::Https(ms))) = delay {
        let label = home::local("Полное время HTTPS-запроса", "Full HTTPS request time");
        hint.push_str(&format!("\n{label}: {} {}", ms, tr("мс")));
    }
    hint
}
