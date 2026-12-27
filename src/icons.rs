// Lucide 0.468.0, ISC/MIT (assets/lucide/LICENSE). White masks inherit the UI tint.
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
            svg: include_bytes!(concat!("../assets/lucide/", $name, ".svg")),
        }
    };
}

pub(super) fn action_icon(label: &str) -> Option<Icon> {
    Some(match label {
        "Этот сервер" | "This server" | "Сервер" | "Server" | "Свой сервер" =>
        {
            glyph!("server")
        }
        "Мои серверы" | "My servers" => glyph!("server-cog"),
        "Добавить сервер" | "Add server" | "Новый профиль" => {
            glyph!("plus")
        }
        "Редактировать" | "Редактировать профиль" => {
            glyph!("pencil")
        }
        "Переименовать" => glyph!("text-cursor-input"),
        "Добавить" => glyph!("user-plus"),
        "Щит плюс" | "Восстановить доступ" => glyph!("shield-plus"),
        "Щит минус" | "Отозвать" | "Подтвердить отзыв" => {
            glyph!("shield-off")
        }
        "Поделиться" => glyph!("share-2"),
        "Удалить Zapret"
        | "Remove Zapret"
        | "Подтвердить удаление"
        | "Confirm removal"
        | "Удалить"
        | "Удалить профиль"
        | "Забыть пароль" => glyph!("trash-2"),
        "Забыть подключение" | "Forget connection" => glyph!("list-minus"),
        "Отмена" | "Закрыть" | "Close" | "×" => glyph!("x"),
        "Информация" => glyph!("info"),
        "Ошибка" => glyph!("circle-alert"),
        "Назад" | "Back" | "Назад · Esc" | "Back · Esc" => glyph!("arrow-left"),
        "Импортировать профиль" | "Import profile" => glyph!("download"),
        "My server" => glyph!("server-cog"),
        "Отменить изменения" => glyph!("undo-2"),
        "Подключить" | "Отключить" => glyph!("power"),
        "Подключение" | "Подключение к серверу" => glyph!("plug"),
        "Zapret" => glyph!("zap"),
        "Установить" | "Install" | "Установить Zapret" | "Загрузить обновление" =>
        {
            glyph!("download")
        }
        "Остановить узел" | "Stop node" => glyph!("circle-stop"),
        "Запустить узел" | "Start node" | "Resume" | "Продолжить" => {
            glyph!("play")
        }
        "Пауза" | "Pause" => glyph!("pause"),
        "Подождите…" => glyph!("hourglass"),
        "Позже" => glyph!("clock"),
        "Пересоздать" | "Повторить" => glyph!("rotate-cw"),
        "Обновить"
        | "Обновить список"
        | "Обновить все"
        | "Обновить сервер"
        | "Обновить подписку"
        | "Проверить обновления Zapret"
        | "Проверить обновления"
        | "Проверяю обновления…" => glyph!("refresh-cw"),
        "Копировать ссылку" | "Copy link" => glyph!("link-2"),
        "Копировать" | "Копировать .conf" | "Copy" => glyph!("copy"),
        "Создать приглашение" => glyph!("send"),
        "Активировать" => glyph!("ticket-check"),
        "По приглашению" => glyph!("mail"),
        "Открыть .conf" | "Выбрать файл (.exe)" | "Выбрать файл" => {
            glyph!("folder-open")
        }
        "Импорт конфигурации" => glyph!("file-input"),
        "Пользователи" => glyph!("users"),
        "Пересоздать конфигурацию" => glyph!("key-round"),
        "Пароль SSH" => glyph!("lock-keyhole"),
        "Управление сервером" => glyph!("server-cog"),
        "SSH-ключ" | "Приватный ключ" => glyph!("key-round"),
        "Маршрутизация" => glyph!("route"),
        "Каскад" | "Cascade" => glyph!("network"),
        "OpenFlux" => glyph!("waves"),
        "Весь IPv4-трафик" | "Сайты" | "Sites" => glyph!("globe"),
        "RKN Block Checker" => glyph!("scan-search"),
        "Список CIDR" => glyph!("network"),
        "Из профиля" => glyph!("file-check-2"),
        "Запущенные приложения" => glyph!("monitor"),
        "По приложениям" => glyph!("layout-grid"),
        "SSH (VPN)" | "System VPN" | "AmneziaVPN" => glyph!("shield-check"),
        "SOCKS5" => glyph!("arrow-left-right"),
        "SSH" => glyph!("terminal"),
        "Ввести IP" | "Enter IP" => glyph!("square-pen"),
        "AWG" | "AmneziaWG" => glyph!("shield"),
        "VLESS" => glyph!("link"),
        "Моя сеть" | "Network" | "Сеть на сервере" | "Server network" => {
            glyph!("wifi")
        }
        "Доступность" | "Reachability" => glyph!("activity"),
        "QR-код" | "QR code" => glyph!("qr-code"),
        "Владелец" => glyph!("crown"),
        "Светлая тема" => glyph!("sun"),
        "Тёмная тема" => glyph!("moon"),
        "Настроить" | "Настройки" => glyph!("settings"),
        "Готово" | "Применить" => glyph!("check"),
        s if s.starts_with("Сохранить") => glyph!("save"),
        s if s.starts_with("Скачать") || s.starts_with("Save .") => glyph!("download"),
        "Пинг всех" | "Ping all" => glyph!("gauge"),
        s if s.starts_with("Проверить") || s.starts_with("Check ") => glyph!("gauge"),
        s if s.starts_with("Настроить ") || s.starts_with("Set up ") => glyph!("settings"),
        s if s.starts_with("Добавить") || s.starts_with("Add ") => glyph!("plus"),
        _ => return None,
    })
}

// One high-resolution alpha mask per glyph. Tab emphasis animates tint and size.
const SIDE: usize = 40;
pub(super) const ICON_SIZE: f32 = 18.;
fn mask(svg: &[u8]) -> Vec<u8> {
    let tree = resvg::usvg::Tree::from_data(svg, &Default::default()).expect("bundled Lucide SVG");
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
    rotated(ui, center, label, tint, weight, 0.);
}

pub(super) fn rotated(
    ui: &Ui,
    center: egui::Pos2,
    label: &str,
    tint: Color32,
    weight: f32,
    angle: f32,
) {
    let Some(icon) = action_icon(label) else {
        return;
    };
    let id = egui::Id::new(("lucide", icon.name));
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
    let side = ICON_SIZE + weight.clamp(0., 1.);
    let mut mesh = egui::Mesh::with_texture(texture.id());
    mesh.add_rect_with_uv(
        Rect::from_center_size(center, vec2(side, side)),
        Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
        tint,
    );
    if angle != 0. {
        mesh.rotate(egui::emath::Rot2::from_angle(angle), center);
    }
    ui.painter().add(mesh);
}

#[test]
fn bundled_icons_render_with_clear_margins() {
    for icon in [
        glyph!("activity"),
        glyph!("arrow-left"),
        glyph!("arrow-left-right"),
        glyph!("check"),
        glyph!("circle-alert"),
        glyph!("circle-stop"),
        glyph!("clock"),
        glyph!("copy"),
        glyph!("crown"),
        glyph!("download"),
        glyph!("eye"),
        glyph!("eye-off"),
        glyph!("file-check-2"),
        glyph!("file-input"),
        glyph!("folder-open"),
        glyph!("gauge"),
        glyph!("globe"),
        glyph!("hourglass"),
        glyph!("info"),
        glyph!("key-round"),
        glyph!("layout-grid"),
        glyph!("link"),
        glyph!("link-2"),
        glyph!("list"),
        glyph!("list-minus"),
        glyph!("lock-keyhole"),
        glyph!("mail"),
        glyph!("monitor"),
        glyph!("moon"),
        glyph!("network"),
        glyph!("pause"),
        glyph!("pencil"),
        glyph!("play"),
        glyph!("plug"),
        glyph!("plus"),
        glyph!("power"),
        glyph!("qr-code"),
        glyph!("refresh-cw"),
        glyph!("rotate-cw"),
        glyph!("route"),
        glyph!("save"),
        glyph!("scan-search"),
        glyph!("send"),
        glyph!("server"),
        glyph!("server-cog"),
        glyph!("settings"),
        glyph!("share-2"),
        glyph!("shield"),
        glyph!("shield-check"),
        glyph!("shield-off"),
        glyph!("shield-plus"),
        glyph!("square-pen"),
        glyph!("sun"),
        glyph!("terminal"),
        glyph!("text-cursor-input"),
        glyph!("ticket-check"),
        glyph!("trash-2"),
        glyph!("undo-2"),
        glyph!("user-plus"),
        glyph!("users"),
        glyph!("waves"),
        glyph!("wifi"),
        glyph!("x"),
        glyph!("zap"),
    ] {
        let pixels = mask(icon.svg);
        assert!(pixels.contains(&255), "empty icon: {}", icon.name);
        assert_eq!(pixels[0], 0, "unexpected background: {}", icon.name);
    }
}
