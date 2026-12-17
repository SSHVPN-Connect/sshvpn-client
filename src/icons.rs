// Phosphor 2.1.1, MIT (assets/phosphor/LICENSE). White masks inherit the UI tint.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Icon {
    pub name: &'static str,
    svg: &'static [u8],
}

macro_rules! glyph {
    ($name:literal) => {
        Icon {
            name: $name,
            svg: include_bytes!(concat!("../assets/phosphor/", $name, "-fill.svg")),
        }
    };
}

pub(super) fn action_icon(label: &str) -> Icon {
    match label {
        "Новый профиль" => glyph!("plus-circle"),
        "Редактировать" | "Переименовать" | "Редактировать профиль" =>
        {
            glyph!("pencil-simple")
        }
        "Добавить" => glyph!("user-plus"),
        "Щит плюс" | "Восстановить доступ" => glyph!("shield-plus"),
        "Щит минус" | "Отозвать" | "Подтвердить отзыв" => {
            glyph!("shield-slash")
        }
        "Поделиться" => glyph!("share-network"),
        "Удалить Zapret"
        | "Remove Zapret"
        | "Подтвердить удаление"
        | "Confirm removal"
        | "Удалить"
        | "Удалить профиль"
        | "Забыть пароль" => glyph!("trash"),
        "Отмена" | "Закрыть" | "Close" | "×" => glyph!("x-circle"),
        "Информация" => glyph!("info"),
        "Назад" | "Back" | "Отменить изменения" => glyph!("arrow-left"),
        "Подключить" | "Подключение" | "Подключение к серверу" =>
        {
            glyph!("plugs-connected")
        }
        "Zapret" => glyph!("lightning"),
        "Установить Zapret" => glyph!("download-simple"),
        "Отключить" => glyph!("stop-circle"),
        "Подождите…" => glyph!("hourglass"),
        "Пересоздать"
        | "Обновить"
        | "Обновить список"
        | "Обновить все"
        | "Обновить сервер"
        | "Проверить обновления Zapret"
        | "Проверить обновления"
        | "Проверяю обновления…" => glyph!("arrows-clockwise"),
        "Копировать" | "Копировать .conf" | "Copy" => glyph!("copy"),
        "Создать приглашение" | "Активировать" => {
            glyph!("envelope-simple")
        }
        "По приглашению" => glyph!("envelope"),
        "Открыть .conf" | "Выбрать файл (.exe)" | "Выбрать файл" => {
            glyph!("folder-open")
        }
        "Пользователи" => glyph!("users"),
        "Пересоздать конфигурацию" | "Пароль SSH" | "SSH-ключ" => {
            glyph!("key")
        }
        "Маршрутизация" => glyph!("path"),
        "Весь IPv4-трафик" | "Сайты" | "Sites" | "RKN Block Checker" => {
            glyph!("globe")
        }
        "Список CIDR" | "AllowedIPs" => glyph!("tree-structure"),
        "Запущенные приложения" | "По приложениям" => {
            glyph!("squares-four")
        }
        "SSH (VPN)" | "AmneziaVPN" => glyph!("shield-check"),
        "SOCKS5" => glyph!("arrows-left-right"),
        "SSH" | "Ввести IP" | "Enter IP" => glyph!("terminal-window"),
        "AWG" | "AmneziaWG" => glyph!("lock-key"),
        "VLESS" => glyph!("link"),
        "Сервер" | "Server" | "Мои серверы" | "My servers" => {
            glyph!("hard-drives")
        }
        "Моя сеть" | "Network" | "Сеть на сервере" | "Server network" => {
            glyph!("wifi-high")
        }
        "Доступность" | "Reachability" => glyph!("plugs-connected"),
        "QR-код" | "QR code" => glyph!("qr-code"),
        "Владелец" => glyph!("crown-simple"),
        "Светлая тема" => glyph!("sun"),
        "Тёмная тема" => glyph!("moon"),
        "Настроить" | "Настройки" => glyph!("gear-six"),
        s if s.starts_with("Скачать") || s.starts_with("Save .") => {
            glyph!("download-simple")
        }
        s if s.starts_with("Проверить") || s.starts_with("Check ") => glyph!("gauge"),
        _ => glyph!("check-circle"),
    }
}

// One high-resolution alpha mask per glyph. Tab emphasis animates tint and size.
const SIDE: usize = 40;
fn mask(svg: &[u8]) -> Vec<u8> {
    let tree =
        resvg::usvg::Tree::from_data(svg, &Default::default()).expect("bundled Phosphor SVG");
    let mut image = resvg::tiny_skia::Pixmap::new(SIDE as u32, SIDE as u32).unwrap();
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(2., 2.),
        &mut image.as_mut(),
    );
    image.pixels().iter().map(|p| p.alpha()).collect()
}

fn white_mask(size: [usize; 2], alpha: &[u8]) -> egui::ColorImage {
    egui::ColorImage {
        size,
        pixels: alpha
            .iter()
            .copied()
            .map(Color32::from_white_alpha)
            .collect(),
    }
}

pub(super) fn paint(ui: &Ui, center: egui::Pos2, label: &str, tint: Color32, weight: f32) {
    let icon = action_icon(label);
    let id = egui::Id::new(("phosphor", icon.name));
    let texture = ui
        .ctx()
        .data(|d| d.get_temp::<egui::TextureHandle>(id))
        .unwrap_or_else(|| {
            let handle = ui.ctx().load_texture(
                icon.name,
                white_mask([SIDE, SIDE], &mask(icon.svg)),
                egui::TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(id, handle.clone()));
            handle
        });
    let side = 20. + weight.clamp(0., 1.);
    ui.painter().image(
        texture.id(),
        Rect::from_center_size(center, vec2(side, side)),
        Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
        tint,
    );
}

#[test]
fn filled_icons_render_with_clear_margins() {
    for icon in [
        glyph!("arrow-left"),
        glyph!("arrows-clockwise"),
        glyph!("arrows-left-right"),
        glyph!("check-circle"),
        glyph!("copy"),
        glyph!("crown-simple"),
        glyph!("download-simple"),
        glyph!("envelope"),
        glyph!("envelope-simple"),
        glyph!("folder-open"),
        glyph!("gauge"),
        glyph!("gear-six"),
        glyph!("globe"),
        glyph!("hard-drives"),
        glyph!("hourglass"),
        glyph!("info"),
        glyph!("key"),
        glyph!("lightning"),
        glyph!("link"),
        glyph!("lock-key"),
        glyph!("moon"),
        glyph!("path"),
        glyph!("pencil-simple"),
        glyph!("plugs-connected"),
        glyph!("plus-circle"),
        glyph!("qr-code"),
        glyph!("share-network"),
        glyph!("shield-check"),
        glyph!("shield-plus"),
        glyph!("shield-slash"),
        glyph!("squares-four"),
        glyph!("stop-circle"),
        glyph!("sun"),
        glyph!("terminal-window"),
        glyph!("trash"),
        glyph!("tree-structure"),
        glyph!("user-plus"),
        glyph!("users"),
        glyph!("wifi-high"),
        glyph!("x-circle"),
    ] {
        let pixels = mask(icon.svg);
        assert!(pixels.contains(&255), "empty icon: {}", icon.name);
        assert_eq!(pixels[0], 0, "unexpected background: {}", icon.name);
    }
}
