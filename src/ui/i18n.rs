use super::*;
pub(super) fn localized_notice(message: String) -> String {
    if message.contains("UNPROTECTED PRIVATE KEY FILE!") {
        return if ENGLISH.get() {
            "SSH rejected the key. Restrict access to the private key file to your account."
        }else{
            "SSH отклонил ключ. Оставьте доступ к файлу приватного ключа только для своей учётной записи."
        }.to_owned();
    }
    if message.contains("Permission denied (publickey)") {
        return if ENGLISH.get() {
            "The server rejected the SSH key. Check your username and key."
        } else {
            "Сервер отклонил SSH-ключ. Проверьте имя пользователя и выбранный ключ."
        }
        .to_owned();
    }
    if message.contains("os error 10048") && message.contains("127.0.0.1:") {
        let port = message
            .split_once("127.0.0.1:")
            .unwrap()
            .1
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap_or("");
        return if ENGLISH.get() {
            format!("Local port {port} is in use. Close the other proxy and try again.")
        } else {
            format!("Порт {port} занят. Закройте другой прокси и повторите подключение.")
        };
    }

    if ENGLISH.get() {
        if let Some((route, _)) = message
            .strip_prefix("В списке есть IP из РФ (")
            .and_then(|s| s.split_once("). "))
        {
            return format!("The range {route} overlaps a Russian IP range. Turn off “Bypass Russian IPs” to add it.");
        }
        if let Some(details) = message.strip_prefix("Не удалось загрузить список IPv4 РФ. ")
        {
            return format!("Could not download Russian IPv4 ranges. {details}");
        }
        return tr(&message).to_owned();
    }
    // Preserve OS and SSH diagnostics following the client's own message.
    for (english, russian) in [
        ("Enter a profile name.", "Введите имя профиля."),
        (
            "Enter a local port between 1 and 65535.",
            "Введите локальный порт от 1 до 65535.",
        ),
        (
            "Enter a server hostname or IP address.",
            "Введите доменное имя или IP-адрес сервера.",
        ),
        (
            "Enter a valid SSH username.",
            "Введите корректное имя пользователя SSH.",
        ),
        (
            "Select an existing private key file.",
            "Выберите существующий файл приватного ключа.",
        ),
        (
            "Save or discard your changes before switching profiles.",
            "Сохраните или отмените изменения перед сменой профиля.",
        ),
        (
            "Enter the SSH password and save the profile before connecting.",
            "Перед подключением введите пароль SSH и сохраните профиль.",
        ),
        (
            "Invalid characters in SSH password or passphrase.",
            "Недопустимые символы в пароле SSH или пароле приватного ключа.",
        ),
        (
            "Windows could not unlock this credential. Enter it again in Edit.",
            "Windows не удалось расшифровать пароль. Введите его заново в настройках профиля.",
        ),
        (
            "Windows could not protect the SSH credential:",
            "Не удалось зашифровать пароль SSH:",
        ),
        (
            "Could not load saved profiles:",
            "Не удалось загрузить профили:",
        ),
        ("Could not save profiles:", "Не удалось сохранить профили:"),
        ("Cannot use local address", "Недоступен локальный адрес"),
        (
            "Install the Windows OpenSSH Client optional feature.",
            "Установите компонент Windows «Клиент OpenSSH».",
        ),
        ("Could not launch OpenSSH:", "Не удалось запустить OpenSSH:"),
        (
            "Could not check SOCKS5 listener",
            "Не удалось проверить порт SOCKS5",
        ),
        ("SSH session ended", "Сеанс SSH завершён"),
        ("SSH VPN stream ended", "Поток SSH (VPN) прерван"),
        ("VPN session ended.", "Сеанс VPN завершён."),
        ("VPN worker stopped.", "Обработка VPN прервана."),
        ("VPN worker failed.", "Сбой обработки VPN."),
        (
            "VPN cleanup worker stopped unexpectedly.",
            "Отключение VPN неожиданно прервано.",
        ),
        ("VPN service worker failed", "Ошибка связи со службой VPN"),
        ("VPN handshake:", "Установление соединения VPN:"),
        (
            "Place the official x64 wintun.dll next to ssh-tunnel.exe.",
            "Отсутствует wintun.dll x64. Переустановите SSH Tunnel.",
        ),
        (
            "Invalid IPv4 address assigned by the VPN server.",
            "VPN-сервер назначил неверный адрес IPv4.",
        ),
        (
            "Unexpected VPN server handshake.",
            "Неожиданный ответ VPN-сервера.",
        ),
    ] {
        if let Some(detail) = message.strip_prefix(english) {
            return format!("{russian}{detail}");
        }
    }
    message
}

pub(crate) fn tr(label: &str) -> &str {
    if !ENGLISH.get() {
        return match label {
            "Invalid IP" => "Некорректный IP-адрес.",
            "Invalid port" => "Порт должен быть от 1 до 65535.",
            "Invalid URL" => "Укажите домен или HTTP(S)-адрес без параметров и порта.",
            "Enter 1–24 sites." => "Введите от 1 до 24 сайтов.",
            "RKN Block Checker failed." => "Не удалось выполнить проверку.",
            "RKN Block Checker timeout." => "Время ожидания проверки истекло.",
            "Invalid report." | "Empty report." => "Не удалось получить результаты.",
            "Zapret already running outside SSH Tunnel." => "Уже запущен другой экземпляр Zapret.",
            "Stop Zapret before updating." => "Перед обновлением отключите Zapret.",
            "Zapret is busy." => "Дождитесь завершения операции Zapret.",
            "UAC cancelled." => "Запрос прав администратора отменён.",
            "Failed to request elevation." => "Не удалось запросить права администратора.",
            "Invalid installation directory." => {
                "Установите SSH Tunnel в стандартную папку Program Files."
            }
            _ => label,
        };
    }
    match label {
        "0.4.21 · Макет" => "0.4.21 · Preview",
        "Другое" => "Other",
        "SSH: проверьте доступ и Python 3.10+ на сервере." => "SSH: check access and Python 3.10+ on the server.",
        "Профили" => "Profiles",
        "Управление сервером" => "Server management",
        "Владелец сервера" => "Server owner",
        "Выбранный профиль" => "Selected profile",
        "Активный профиль" => "Active profile",
        "Подключается профиль" => "Connecting profile",
        "Переключение профиля…" => "Switching profiles…",
        "Выполнено переподключение к другому профилю." => "Switched to another profile.",
        "Туннель подключён." => "Tunnel connected.",
        "Туннель отключён." => "Tunnel disconnected.",
        "Сохраните или отмените изменения маршрутизации." => "Save or discard routing changes first.",
        "Новый профиль" => "New profile",
        "Поделиться" => "Share",
        "Туннель" => "Tunnel",
        "Светлая тема" => "Light theme",
        "Тёмная тема" => "Dark theme",
        "Перед установкой VPN отключится." => "VPN will disconnect before installation.",
        "Проверить обновления" => "Check for updates",
        "Проверить обновления Zapret" => "Check Zapret updates",
        "Управление подключением" => "Connection controls",
        "Режим подключения" => "Connection mode",
        "Настройки профиля" => "Profile settings",
        "Закрыть уведомление" => "Dismiss notification",
        "Состояние подключения" => "Connection status",
        "Адрес прокси" => "Proxy address",
        "Маршруты не выбраны" => "No routes selected",
        "Не подключено" => "Disconnected",
        "Подключение…" => "Connecting…",
        "Подключено" => "Connected",
        "Туннель активен" => "Tunnel active",
        "Подключить" => "Connect",
        "Отключить" => "Disconnect",
        "Установить Zapret" => "Install Zapret",
        "Отключение…" => "Disconnecting…",
        "Подключение" => "Connection",
        "Пользователи" => "Users",
        "Маршрутизация" => "Routing",
        "IPv4 · IP из РФ напрямую" => "IPv4 · Bypass Russian IPs",
        "Весь IPv4" => "All IPv4",
        "Список CIDR" => "CIDR list",
        "По приложениям" => "Per app",
        "Приглашение" => "Invitation",
        "Профиль" => "Profile",
        "Сервер" => "Server",
        "Сервер SSH" => "SSH server",
        "Вход" => "Sign-in",
        "По приглашению" => "By invitation",
        "Параметры профиля" => "Profile details",
        "Редактировать" => "Edit",
        "Переименовать" => "Rename",
        "Выданные приглашения" => "Issued invitations",
        "Обновить список" => "Refresh list",
        "Обновить все" => "Refresh all",
        "Пригласить" => "Invite",
        "Последнее подключение" => "Last connected",
        "Отозвать доступ" => "Revoke access",
        "Восстановить доступ" => "Restore access",
        "Добавить" => "Add",
        "Удалить запись" => "Delete entry",
        "Активировано" => "Activated",
        "Ожидает активации" => "Awaiting activation",
        "Доступ отозван" => "Access revoked",
        "Срок истёк" => "Expired",
        "Приглашений пока нет." => "No invitations yet.",
        "Доступно обновление сервера" => "Server update available",
        "Обновить сервер" => "Update server",
        "Доступно в режиме SSH (VPN)." => {
            "Available in SSH (VPN) mode."
        }
        "IPv4-диапазоны" => "IPv4 ranges",
        "Запущенные" => "Running apps",
        "Выбрать .exe" => "Select an .exe",
        "Убрать приложение" => "Remove app",
        "TCP через SSH · UDP блокируется" => "TCP over SSH · UDP blocked",
        "IP из РФ напрямую" => "Bypass Russian IPs",
        "Исключить российские IPv4 из VPN" => {
            "Route Russian IPv4 addresses outside the VPN"
        }
        "Маршрутизация IPv4" => "IPv4 routing",
        "Диапазон пересекается с демосписком исключений." => {
            "This range overlaps a demo exclusion."
        }
        "Отключите VPN для изменения маршрутов." => {
            "Disconnect the VPN to change routes."
        }
        "Отмена" => "Cancel",
        "Сохранить и настроить" => "Save and set up",
        "При сохранении установим компоненты VPN и приглашений на сервер." => "Saving installs VPN and invitation components on the server.",
        "Закрыть пользователю доступ к серверу" => "Revoke this user’s server access",
        "Заменить ключи. Старая конфигурация перестанет работать." => "Replace keys. The old configuration will stop working.",
        "Снова разрешить подключение к серверу" => "Allow this user to connect again",
        "Сохранить" => "Save",
        "Закрыть" => "Close",
        "Редактировать профиль" => "Edit profile",
        "Способ добавления" => "Add profile method",
        "Подключение к серверу" => "Server connection",
        "Имя профиля" => "Profile name",
        "Строка приглашения" => "Invitation code",
        "Код расшифровки" => "Decryption code",
        "Адрес SSH" => "SSH address",
        "Имя пользователя" => "Username",
        "Способ входа" => "Sign-in method",
        "Пароль SSH" => "SSH password",
        "SSH-ключ" => "Private key",
        "Файл приватного ключа" => "Private key file",
        "Файл не выбран" => "No file selected",
        "Выбрать" => "Choose",
        "Выбрать файл приватного ключа" => "Choose a private key file",
        "Пароль приватного ключа" => "Private key passphrase",
        "Активировать" => "Activate",
        "Поделиться доступом" => "Share access",
        "Одноразовое приглашение действует 30 минут." => "This single-use invitation expires in 30 minutes.",
        "Ввести данные SSH вручную" => "Enter SSH credentials manually",
        "Отправьте приглашение только получателю." => "Share this invitation only with the intended recipient.",
        "Приглашение создано." => "Invitation created.",
        "Приглашение скопировано." => "Invitation copied.",
        "Код от владельца" => "Code from the owner",
        "Продолжить" => "Continue",
        "Загружаем приглашения…" => "Loading invitations…",
        "Нажмите «Обновить список», чтобы загрузить приглашения." => "Click “Refresh list” to load invitations.",
        "Приглашение активировано. Режим можно выбрать рядом с кнопкой подключения." => "Invitation activated. Choose a mode next to the connection button.",
        "Ключ не сохранился. Создайте новое приглашение." => "The key was not saved. Create a new invitation.",
        "Закрыть доступ этому пользователю?" => "Revoke access for this user?",
        "Удалить просроченное приглашение?" => "Delete the expired invitation?",
        "Удалить запись пользователя без возможности восстановления?" => "Permanently delete this user record?",
        "Восстановить доступ этому пользователю?" => "Restore access for this user?",
        "Сервер обновлён." => "Server updated.",
        "Доступ отозван." => "Access revoked.",
        "Просроченное приглашение удалено." => "Expired invitation deleted.",
        "Запись пользователя удалена." => "User record deleted.",
        "Доступ восстановлен." => "Access restored.",
        "Выберите сохранённый профиль владельца." => "Select a saved owner profile.",
        "Папка профилей недоступна." => "The profiles folder is unavailable.",
        "Операция с приглашением прервана." => "The invitation operation was interrupted.",
        "Для выдачи приглашений нужен профиль SSH с пользователем root." => "Select a root SSH profile to create invitations.",
        "Название профиля слишком длинное для приглашения." => "The profile name is too long for an invitation.",
        "Сервер вернул неверную учётную запись или ключ." => "The server returned an invalid account or key.",
        "Доступно в режимах «Весь IPv4-трафик» и «Список CIDR»." => "Available in All IPv4 traffic and CIDR list modes.",
        "IP из списка РФ идут напрямую. Большой список маршрутов может влиять на производительность и увеличить время подключения." =>
            "Traffic to Russian IP addresses bypasses the VPN. A large routing table may affect performance and increase connection time.",
        "Настройки маршрутизации сохранены." => "Routing settings saved.",
        "Адреса обновлены и сохранены." => "Addresses updated and saved.",
        "Адреса обновлены. Сохраните изменения." => "Addresses refreshed. Save your changes.",
        "Список очищен. Перед подключением добавьте маршруты." => "List cleared. Add routes before connecting.",
        "Не удалось прочитать список IPv4 РФ." => "Could not read the Russian IPv4 list.",
        "Для сохранения дождитесь загрузки списка IPv4 РФ." => "Wait for the Russian IPv4 list to load before saving.",
        "Список IPv4 РФ слишком большой." => "The Russian IPv4 list is too large.",
        "Список IPv4 РФ должен быть в UTF-8." => "The Russian IPv4 list must use UTF-8.",
        "Получен некорректный список IPv4." => "Invalid IPv4 list received.",
        "Не найдена папка списка IPv4 РФ." => "Russian IPv4 list folder not found.",
        "Копировать" => "Copy",
        "Свой сервер" => "Self-hosted",
        "Транспорт VLESS" => "VLESS transport",
        "Домен сертификата" => "Certificate domain",
        "Домен REALITY (SNI)" => "REALITY domain (SNI)",
        "Порт TCP" => "TCP port",
        "Настроить VLESS" => "Set up VLESS",
        "SSH · root · установка Docker и Xray" => "SSH · root · Docker and Xray setup",
        "Настраиваем Xray по SSH…" => "Setting up Xray over SSH…",
        "Нужны fullchain.pem и privkey.pem в /etc/letsencrypt/live/<домен>/." => "Requires fullchain.pem and privkey.pem in /etc/letsencrypt/live/<domain>/.",
        "Укажите адрес отдельного сайта с TLS 1.3 и HTTP/2 на порту 443." => "Use a separate site supporting TLS 1.3 and HTTP/2 on port 443.",
        "Укажите домен без протокола и порта." => "Enter a domain without protocol or port.",
        "Для установки VLESS нужен root." => "VLESS setup requires root.",
        "Для REALITY укажите отдельный сайт." => "Use a separate site for REALITY.",
        "Укажите свободный порт TCP от 1 до 65535, кроме 22." => "Enter a free TCP port from 1 to 65535 except 22.",
        "Пересоздать конфигурацию" => "Regenerate configuration",
        "Пересоздать" => "Regenerate",
        "Создать профиль" => "Create profile",
        "Настроить сервер" => "Set up server",
        "Конфигурация обновлена." => "Configuration updated.",
        "Импорт конфигурации" => "Import configuration",
        "Настроить AWG" => "Set up AWG",
        "Копировать .conf" => "Copy .conf",
        "Конфигурация AWG скопирована." => "AWG configuration copied.",
        "Для настройки нужен root. При необходимости установим Docker и AmneziaWG." =>
            "Root access is required. Docker and AmneziaWG will be installed if needed.",
        "Проверяем Docker и настраиваем AmneziaWG…" => "Checking Docker and configuring AmneziaWG…",
        "Одноразовое · 30 минут" => "Single-use · 30 minutes",
        "Готово" => "Done",
        "Подтвердите доступ к серверу" => "Confirm server access",
        "Добавить пользователя" => "Add user",
        "Имя устройства" => "Device name",
        "Имя получателя" => "Recipient name",
        "Создать приглашение" => "Create invitation",
        "Попытка" => "Attempt",
        "Проверяем SHA-256…" => "Verifying SHA-256…",
        "Проверяем релиз…" => "Checking release…",
        "Доступно обновление" => "Update available",
        "Скачиваем обновление…" => "Downloading update…",
        "Отключите туннель перед обновлением." => {
            "Disconnect the tunnel before updating."
        }
        "Текущая версия" => "Current version",
        "Новая версия" => "New version",
        "Позже" => "Later",
        "Обновить" => "Update",
        "Запущенные приложения" => "Running apps",
        "Поиск" => "Search",
        "Имя приложения" => "App name",
        "Добавить выбранные" => "Add selected",
        "Отозвать" => "Revoke",
        "Восстановить" => "Restore",
        "Удалить" => "Delete",
        "Отозвать доступ?" => "Revoke access?",
        "Восстановить доступ?" => "Restore access?",
        "Удалить доступ?" => "Delete access?",
        "Приглашение скопировано" => "Invitation copied",
        "Копирование недоступно" => "Clipboard unavailable",
        "Список обновлён" => "List refreshed",
        "Сервер обновлён" => "Server updated",
        "Запись удалена" => "Entry deleted",
        "Доступ восстановлен" => "Access restored",
        "Маршрутизация сохранена" => "Routing saved",
        "Обновление готово к установке" => "Update ready to install",
        "Введите имя профиля" => "Enter a profile name",
        "Профиль сохранён" => "Profile saved",
        "Заполните имя, адрес и пользователя" => {
            "Enter the name, address and username"
        }
        "Приглашение активировано" => "Invitation activated",
        "Приглашение активировано. После сохранения выберите SOCKS5 или SSH (VPN)." => {
            "Invitation activated. After saving, select SOCKS5 or SSH (VPN)."
        }
        "AWG: некорректная ссылка vpn://." => "AWG: invalid vpn:// link.",
        "AWG: нужна ссылка с одной готовой конфигурацией AmneziaWG." => "AWG: a link with one complete AmneziaWG configuration is required.",
        "Конфигурация AWG" => "AWG configuration",
        "Открыть .conf" => "Open .conf",
        "Сервер AWG" => "AWG endpoint",
        "Вставьте ссылку vpn:// или конфигурацию с одним [Peer]." => "Paste a vpn:// link or a configuration with one [Peer].",
        "Оставьте поле пустым, чтобы сохранить текущие ключи." => "Leave this field empty to keep the saved configuration.",
        "Можно выбрать только адреса, разрешённые в профиле AWG." => "Only addresses allowed by the AWG profile can be selected.",
        "AWG: выберите .conf или вставьте конфигурацию либо ссылку vpn://." => "AWG: choose a .conf file or paste a configuration or vpn:// link.",
        "AWG: проверьте файл .conf, один раздел [Peer], ключи и AllowedIPs." => "AWG: check the .conf file, a single [Peer], keys and AllowedIPs.",
        "AWG: сервер не подтвердил соединение за 22 секунды." => "AWG: no handshake from the server within 22 seconds.",
        "AWG: не удалось определить маршрут к серверу." => "AWG: no route to the server.",
        "AWG: не удалось создать адаптер Wintun." => "AWG: could not create the Wintun adapter.",
        "AWG: ошибка запуска UDP-туннеля." => "AWG: could not start the UDP tunnel.",
        "AWG: не удалось настроить адреса, маршруты или DNS." => "AWG: could not configure addresses, routes or DNS.",
        "AWG: недопустимый размер или запрещённая директива конфигурации." => "AWG: unsupported file size or configuration directive.",
        "Не удалось запустить Xray." => "Could not start Xray.",
        "Xray завершил работу." => "Xray stopped.",
        "Xray не смог запустить профиль VLESS." => "Xray could not start this VLESS profile.",
        "VLESS: серверы группы не найдены в DNS." => "VLESS: DNS lookup failed for all group servers.",
        "Некорректная ссылка VLESS." => "Invalid VLESS link.",
        "VLESS: неподдерживаемый транспорт или параметры защиты." => "VLESS: unsupported transport or security settings.",
        "Не удалось загрузить подписку VLESS по HTTPS." => "Could not download the VLESS subscription over HTTPS.",
        "В подписке нет поддерживаемых узлов VLESS." => "No supported VLESS servers in this subscription.",
        "В подписке больше 1024 узлов." => "The subscription contains more than 1024 servers.",
        "Пинг всех" => "Ping all",
        "Проверить VLESS" => "Check VLESS",
        "Из профиля" => "From profile",
        "Проверка" => "Testing",
        "Сервер VLESS" => "VLESS server",
        "Обновить подписку" => "Refresh subscription",
        "Время до ответа HTTPS через VLESS · cp.cloudflare.com" => "HTTPS response via VLESS · cp.cloudflare.com",
        "Узлы подписки" => "Subscription servers",
        "Двойной щелчок подключает к узлу" => "Double-click a server to connect",
        "Не удалось открыть подписку." => "Could not unlock this subscription.",
        "Загрузка подписки…" => "Loading subscription…",
        "Подписка" => "Subscription",
        "Ссылка на подписку" => "Subscription URL",
        "Из подписки" => "From subscription",
        "Вставить" => "Paste",
        "Добавить подписку" => "Add subscription",
        "Вставьте HTTPS-ссылку на подписку." => "Paste an HTTPS subscription URL.",
        "Загрузим узлы VLESS. Выберите сервер после добавления." => "VLESS nodes will be imported. Choose a server after adding the subscription.",
        "Подписка добавлена." => "Subscription added.",
        "Подписка обновлена." => "Subscription updated.",
        "Нет ответа" => "No reply",
        "мс" => "ms",
        "Ссылка VLESS или подписка" => "VLESS link or subscription",
        "Оставьте поле пустым, чтобы сохранить текущую ссылку." => "Leave blank to keep the current link.",
        "Вставьте vless:// (включая XHTTP) или HTTPS-ссылку на подписку. Поддерживаются JSON-группы Xray." => "Paste a vless:// link (including XHTTP) or an HTTPS subscription URL. Xray JSON groups are supported.",
        "VLESS: ошибка запуска sing-box." => "VLESS: sing-box failed to start.",
        "Проверить все" => "Test all",
        "Настройка сервера" => "Server setup",
        "Подготавливаем VPN и приглашения…" => {
            "Preparing VPN and invitations…"
        }
        "Сегодня, 14:32 МСК" => "Today, 14:32 MSK",
        "Вчера, 19:08 МСК" => "Yesterday, 19:08 MSK",
        "Настройка адаптера" => "Setting up adapter",
        "Выберите профиль или создайте новый." => {
            "Choose a profile or add one."
        }
        "Управление приглашениями доступно в профиле владельца сервера." => {
            "Invitation management is available to server owners."
        }
        "Маршрутизация доступна в режиме SSH (VPN)." => {
            "Routing is available in SSH (VPN) mode."
        }
        "Весь IPv4-трафик" => "All IPv4 traffic",
        "IPv4 без IP из РФ" => "IPv4 excluding Russian IPs",
        "Выбранные приложения" => "Selected apps",
        "Локальный прокси" => "Local proxy",
        "Нет сохранённых профилей" => "No saved profiles",
        "Пароль SSH сохранён" => "SSH password saved",
        "Отменить изменения" => "Discard changes",
        "Приватный ключ" => "Private key",
        "Вы уверены, что хотите удалить профиль?" => "Are you sure you want to delete this profile?",
        "Ошибка подключения" => "Connection failed",
        "Последний вход" => "Last connected",
        "Удалить профиль" => "Delete profile",
        "Российские IP напрямую" => "Bypass VPN for Russian IPs",
        "Скачиваю обновление…" => "Downloading update…",
        "Проверяю обновления…" => "Checking for updates…",
        "Выбрать файл (.exe)" => "Select an .exe",
        "Выбрано не было" => "No profile selected",
        "Выполняется запрос по SSH…" => "Sending SSH request…",
        "Импортировать приглашение" => "Import invitation",
        "Введите пароль" => "Enter password",
        "Введите парольную фразу" => "Enter passphrase",
        "Укажите путь к ключу" => "Enter the key path",
        "Выбрать файл" => "Choose file",
        "Копировать адрес прокси" => "Copy proxy address",
        "Адрес прокси скопирован." => "Proxy address copied.",
        "Необязательно" => "Optional",
        "Если требуется" => "If required",
        "Забыть пароль" => "Forget password",
        "Пароль сохранён. Для замены введите новый." => {
            "A password is saved. Enter a new one to replace it."
        }
        "Локальный порт SOCKS5" => "Local SOCKS5 port",
        "Редактирование профиля" => "Edit profile",
        "Подготавливаем VPN и приглашения по SSH…" => {
            "Setting up VPN and invitations over SSH…"
        }
        "Через туннель пойдёт TCP-трафик выбранных программ. UDP блокируется." => {
            "Selected apps use SSH for TCP. UDP is blocked."
        }
        "Приложения пока не выбраны" => "No apps selected",
        "Через VPN идут только указанные диапазоны IPv4." => {
            "Only the listed IPv4 ranges use the VPN."
        }
        "Через VPN пойдёт весь IPv4-трафик устройства." => {
            "All IPv4 traffic uses the VPN."
        }
        "Весь IPv4-трафик, кроме исключений, идёт через VPN." => {
            "All IPv4 traffic outside the exclusions uses the VPN."
        }
        "Загрузка списка IPv4 РФ…" => "Loading Russian IPv4 ranges…",
        "Используется резервный список IPv4 от IPdeny." => {
            "Using the IPdeny fallback list."
        }
        "Повторить" => "Retry",
        "Нет данных" => "No data",
        "Поиск профилей" => "Find profiles",
        "Профили не найдены" => "No matching profiles",
        "Свернуть" => "Minimize",
        "Скопировать ошибку" => "Copy error",
        "Ещё не подключался" => "Never connected",
        "Убрать выбранные приложения" => "Remove selected apps",
        "Пароль SSH или фраза ключа" => "SSH password or private key passphrase",
        "Профиль сохранён." => "Profile saved.",
        "Установлена последняя версия." => "You are up to date.",
        _ => label,
    }
}
