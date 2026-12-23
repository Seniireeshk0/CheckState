//! Hardware-independent scoring model. Unknown values are never treated as zero.
use crate::i18n::t;
use std::fmt::Display;
pub fn titles() -> [&'static str; 6] {
    [
        t("Батарея", "Батарея", "Battery"),
        t("Накопичувач", "Накопитель", "Storage"),
        t("Комплектація", "Комплектация", "Hardware"),
        t(
            "Корпоративні прив’язки",
            "Корпоративные привязки",
            "Enterprise locks",
        ),
        t("Пристрої", "Устройства", "Devices"),
        t("Система й захист", "Система и защита", "System & security"),
    ]
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    Detachable,
    Tablet,
    Convertible,
    Laptop,
    AllInOne,
    Desktop,
    #[default]
    WindowsDevice,
}
#[derive(Clone, Default, Debug)]
pub struct Device {
    pub name: String,
    pub kind_id: DeviceKind,
    pub dell: bool,
    pub desktop: bool,
}
impl Device {
    pub fn kind(&self) -> &'static str {
        match self.kind_id {
            DeviceKind::Detachable => t(
                "Планшет зі знімною клавіатурою",
                "Планшет со съёмной клавиатурой",
                "Detachable tablet",
            ),
            DeviceKind::Tablet => t("Планшет", "Планшет", "Tablet"),
            DeviceKind::Convertible => t("Трансформер", "Трансформер", "2-in-1 convertible"),
            DeviceKind::Laptop => t("Ноутбук", "Ноутбук", "Laptop"),
            DeviceKind::AllInOne => t("Моноблок", "Моноблок", "All-in-One"),
            DeviceKind::Desktop => t("Настільний ПК", "Настольный ПК", "Desktop PC"),
            DeviceKind::WindowsDevice => {
                t("Пристрій Windows", "Устройство Windows", "Windows device")
            }
        }
    }
    pub fn detect(vendor: &str, model: &str, chassis: u64, system_type: u64) -> Self {
        let lower = model.to_ascii_lowercase();
        let dell = vendor.to_ascii_lowercase().starts_with("dell")
            && lower.contains("latitude 7320 detachable");
        let kind_id = match chassis {
            _ if dell => DeviceKind::Detachable,
            30 => DeviceKind::Tablet,
            31 => DeviceKind::Convertible,
            32 => DeviceKind::Detachable,
            8..=11 | 14 => DeviceKind::Laptop,
            13 => DeviceKind::AllInOne,
            3..=7 | 15 | 16 | 24 | 35 | 36 => DeviceKind::Desktop,
            _ if system_type == 2 => DeviceKind::Laptop,
            _ if system_type == 1 => DeviceKind::Desktop,
            _ => DeviceKind::WindowsDevice,
        };
        let name = if lower.starts_with(&vendor.to_ascii_lowercase()) {
            model.to_owned()
        } else {
            format!("{vendor} {model}").trim().to_owned()
        };
        Self {
            name,
            kind_id,
            dell,
            desktop: matches!(kind_id, DeviceKind::Desktop | DeviceKind::AllInOne),
        }
    }
    pub fn profile(&self) -> &'static str {
        if self.dell {
            "Dell Latitude 7320 Detachable"
        } else {
            t("Загальна перевірка", "Общая проверка", "General check")
        }
    }
    pub fn checks(&self) -> [&'static str; 4] {
        let screen = t(
            "На однотонному екрані немає битих пікселів",
            "На однотонном экране нет битых пикселей",
            "No dead pixels on solid-color screen test",
        );
        if self.dell {
            [
                screen,
                t(
                    "Сенсор реагує по всіх краях і в кутах",
                    "Сенсор реагирует по всем краям и в углах",
                    "Touch responds along all edges and corners",
                ),
                t(
                    "Обидва Type-C заряджають і передають дані",
                    "Оба Type-C заряжают и передают данные",
                    "Both Type-C ports charge and transfer data",
                ),
                t(
                    "Клавіатура працює під час згинання чохла",
                    "Клавиатура работает при сгибании чехла",
                    "Keyboard works when flexing the cover",
                ),
            ]
        } else {
            [
                screen,
                t(
                    "Клавіатура та вказівник або сенсор працюють",
                    "Клавиатура и тачпад или сенсор работают",
                    "Keyboard and touchpad or touch work",
                ),
                t(
                    "Порти та живлення працюють",
                    "Порты и питание работают",
                    "Ports and charging work properly",
                ),
                t(
                    "Звук, мережа й камера перевірені",
                    "Звук, сеть и камера проверены",
                    "Audio, network, and camera checked",
                ),
            ]
        }
    }
}
pub fn alert() -> &'static str {
    t(
        "НЕ БРАТИ / КОРПОРАТИВНЕ БЛОКУВАННЯ",
        "НЕ БРАТЬ / КОРПОРАТИВНАЯ БЛОКИРОВКА",
        "DO NOT BUY / ENTERPRISE LOCK DETECTED",
    )
}
pub fn limit() -> &'static str {
    t(
        "Офлайн неможливо виключити реєстрацію в Windows Autopilot. До оплати перевірте з продавцем початкове налаштування з інтернетом.",
        "Офлайн невозможно исключить регистрацию в Windows Autopilot. До оплаты проверьте с продавцом первоначальную настройку с интернетом.",
        "Windows Autopilot enrollment cannot be ruled out offline. Before paying, verify initial OOBE setup with internet access.",
    )
}
pub fn unknown() -> &'static str {
    t("немає даних", "нет данных", "no data")
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Level {
    #[default]
    Ok,
    Warn,
    Bad,
}
impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ok => t("Ок", "Ок", "OK"),
            Self::Warn => t("Нюанс", "Нюанс", "Note"),
            Self::Bad => t("Критично", "Критично", "Critical"),
        }
    }
}
#[derive(Default, Debug, Clone)]
pub struct Card {
    pub summary: String,
    pub details: Vec<String>,
    pub notes: Vec<String>,
    pub level: Level,
    pub penalty: u32,
    pub blocked: bool,
    pub incomplete: bool,
    pub stop: bool,
    pub needs_admin: bool,
}
impl Card {
    pub fn line(&mut self, key: &str, val: impl Display) {
        self.details.push(format!("{key} · {val}"));
    }
    pub fn warn(&mut self, msg: impl Into<String>) {
        self.level = self.level.max(Level::Warn);
        self.notes.push(msg.into());
    }
    pub fn missing(&mut self, msg: impl Into<String>) {
        self.incomplete = true;
        self.warn(msg);
    }
    pub fn deduct(&mut self, pts: u32, msg: &str) {
        self.penalty += pts;
        self.warn(format!("−{pts}  {msg}"));
    }
    pub fn failed(msg: impl Into<String>) -> Self {
        let mut c = Self {
            summary: t(
                "Не вдалося перевірити",
                "Не удалось проверить",
                "Check failed",
            )
            .into(),
            ..Self::default()
        };
        c.missing(msg);
        c
    }
}
pub struct Verdict {
    pub score: u32,
    pub title: &'static str,
    pub blocked: bool,
    pub incomplete: bool,
    pub count: usize,
    pub level: Level,
}
pub fn evaluate(cards: &[Card]) -> Verdict {
    let score = 100u32
        .saturating_sub(cards.iter().map(|c| c.penalty).sum())
        .max(1);
    let blocked = cards.iter().any(|c| c.blocked);
    let incomplete = cards.iter().any(|c| c.incomplete);
    let count = cards.iter().map(|c| c.notes.len()).sum::<usize>();
    let (title, level) = if blocked || score < 70 || cards.iter().any(|c| c.stop) {
        (
            t("Краще відмовитися", "Лучше отказаться", "Better skip this one"),
            Level::Bad,
        )
    } else if incomplete {
        (
            t(
                "Відкладіть рішення",
                "Отложите решение",
                "Hold off before buying",
            ),
            Level::Warn,
        )
    } else if count > 0 || score < 90 {
        (
            t(
                "Брати, але просити знижку",
                "Брать, но просить скидку",
                "Buy, but ask for a discount",
            ),
            Level::Warn,
        )
    } else {
        (
            t("Можна сміливо брати", "Можно смело брать", "Safe to buy"),
            Level::Ok,
        )
    };
    Verdict {
        score,
        title,
        blocked,
        incomplete,
        count,
        level,
    }
}
pub fn unit<T: Display>(value: Option<T>, suffix: &str) -> String {
    value
        .map(|n| format!("{n}{suffix}"))
        .unwrap_or_else(|| unknown().into())
}
fn yes(v: Option<bool>) -> &'static str {
    match v {
        Some(true) => t("так", "да", "yes"),
        Some(false) => t("ні", "нет", "no"),
        None => unknown(),
    }
}
pub fn battery(design: Option<u64>, full: Option<u64>, cycles: Option<u64>) -> Card {
    let mut c = Card::default();
    let valid = |n: &u64| *n > 0 && *n < u32::MAX as u64;
    let (design, full) = (design.filter(valid), full.filter(valid));
    c.line(
        t("Проєктна ємність", "Проектная ёмкость", "Design capacity"),
        unit(design, t(" мВт·год", " мВт·ч", " mWh")),
    );
    c.line(
        t(
            "Ємність повного заряду",
            "Ёмкость полного заряда",
            "Full charge capacity",
        ),
        unit(full, t(" мВт·год", " мВт·ч", " mWh")),
    );
    c.line(
        t("Цикли заряджання", "Циклы зарядки", "Charge cycles"),
        unit(cycles, ""),
    );
    if let Some((d, f)) = design.zip(full) {
        let loss = d.saturating_sub(f) * 100;
        let wear = loss as f64 / d as f64;
        c.summary = format!(
            "{} {wear:.1}%  ·  {:.1} {} {:.1} {}",
            t("Знос", "Износ", "Wear"),
            f as f64 / 1000.,
            t("із", "из", "of"),
            d as f64 / 1000.,
            t("Вт·год", "Вт·ч", "Wh"),
        );
        if loss > d * 30 {
            c.deduct(
                25,
                t(
                    "Знос батареї понад 30%. Оцініть вартість заміни.",
                    "Износ батареи свыше 30%. Учтите стоимость замены.",
                    "Battery wear exceeds 30%. Factor in replacement cost.",
                ),
            );
        } else if loss >= d * 20 {
            c.deduct(
                10,
                t(
                    "Батарея втратила від 20 до 30% ємності.",
                    "Батарея потеряла от 20 до 30% ёмкости.",
                    "Battery has lost 20–30% of its capacity.",
                ),
            );
        }
        if f > d {
            c.warn(t(
                "Повна ємність перевищує проєктну. Знос показано як 0%.",
                "Полная ёмкость превышает проектную. Износ показан как 0%.",
                "Full charge exceeds design capacity. Wear shown as 0%.",
            ));
        }
    } else {
        c.summary = t("Знос невідомий", "Износ неизвестен", "Wear unknown").into();
        c.missing(t(
            "Даних про ємність недостатньо. Перевірте батарею в BIOS.",
            "Данных о ёмкости недостаточно. Проверьте батарею в BIOS.",
            "Insufficient capacity data. Check battery health in BIOS.",
        ));
    }
    c
}
#[derive(Default)]
pub struct Disk {
    pub model: Option<String>,
    pub bytes: Option<u64>,
    pub ssd: Option<bool>,
    pub health: Option<u64>,
    pub wear: Option<u64>,
    pub temp: Option<u64>,
    pub read: Option<u64>,
    pub write: Option<u64>,
    pub media: Option<u128>,
    pub critical: Option<u8>,
    pub sata: Option<crate::smart::Ata>,
    pub dell: bool,
    pub hours: Option<u64>,
    pub cycles: Option<u64>,
}
pub fn disk(d: Disk) -> Card {
    let mut c = Card::default();
    let gb = d.bytes.map(|v| v as f64 / 1e9);
    let gb_unit = t("ГБ", "ГБ", "GB");
    let size = gb
        .map(|v| format!("{v:.0} {gb_unit}"))
        .unwrap_or_else(|| unknown().into());
    let status = match d.health {
        Some(0) => t("справний (Healthy)", "исправен (Healthy)", "Healthy"),
        Some(1) => t("увага (Warning)", "внимание (Warning)", "Warning"),
        Some(2) => t("несправний (Unhealthy)", "неисправен (Unhealthy)", "Unhealthy"),
        _ => unknown(),
    };
    let mut summary = vec![size];
    if let Some(wear) = d.wear {
        summary.push(format!("{} {wear}%", t("Знос", "Износ", "Wear")))
    } else if let Some(name) = d.model.as_ref() {
        summary.push(name.clone())
    }
    if let Some(temp) = d.temp {
        summary.push(format!("{temp} °C"))
    }
    c.summary = summary.join("  ·  ");
    c.line(
        t("Системний диск", "Системный диск", "System drive"),
        d.model.as_deref().unwrap_or(unknown()),
    );
    c.line(
        t("Обсяг", "Объём", "Capacity"),
        gb.map(|v| format!("{v:.2} {gb_unit}"))
            .unwrap_or_else(|| unknown().into()),
    );
    c.line("SSD", yes(d.ssd));
    c.line(t("Стан", "Состояние", "Health"), status);
    if d.ssd != Some(false) {
        c.line(t("Знос", "Износ", "Wear"), unit(d.wear, "%"));
    }
    c.line(t("Температура", "Температура", "Temperature"), unit(d.temp, " °C"));
    if let Some(n) = d.hours {
        c.line(t("Напрацювання, год", "Наработка, ч", "Power-on hours"), n)
    }
    if let Some(n) = d.cycles {
        c.line(t("Кількість увімкнень", "Количество включений", "Power cycles"), n)
    }
    if let Some(n) = d.read {
        c.line(
            t(
                "Невиправлені помилки читання",
                "Неисправленные ошибки чтения",
                "Uncorrected read errors",
            ),
            n,
        )
    }
    if let Some(n) = d.write {
        c.line(
            t(
                "Невиправлені помилки запису",
                "Неисправленные ошибки записи",
                "Uncorrected write errors",
            ),
            n,
        )
    }
    if let Some(ata) = &d.sata {
        ata.describe(&mut c);
    }
    if d.dell && d.ssd == Some(false) {
        c.warn(t(
            "Windows визначила інший тип накопичувача замість SSD.",
            "Windows определила другой тип накопителя вместо SSD.",
            "Windows reported a non-SSD drive type.",
        ));
    }
    if d.ssd.is_none() || d.model.is_none() {
        c.missing(t(
            "Уточніть модель і тип накопичувача.",
            "Уточните модель и тип накопителя.",
            "Verify drive model and media type.",
        ));
    }
    if d.dell && gb.is_some_and(|n| n < 256.) {
        c.warn(t(
            "Обсяг системного диска менший за 256 ГБ.",
            "Объём системного диска меньше 256 ГБ.",
            "System drive capacity is below 256 GB.",
        ));
    }
    if gb.is_none() {
        c.missing(t(
            "Обсяг диска невідомий.",
            "Объём диска неизвестен.",
            "Drive capacity is unknown.",
        ));
    }
    if let Some(n) = d.media {
        c.line(
            t("Помилки носія NVMe", "Ошибки носителя NVMe", "NVMe media errors"),
            n,
        );
    }
    if let Some(n) = d.critical {
        c.line(
            t(
                "Критичні прапорці NVMe",
                "Критические флаги NVMe",
                "NVMe critical warning flags",
            ),
            format!("0x{n:02X}"),
        );
    }
    let errors = d.sata.as_ref().is_some_and(|a| a.errors())
        || d.media.unwrap_or(0) > 0
        || d.critical.unwrap_or(0) > 0
        || d.read.unwrap_or(0) > 0
        || d.write.unwrap_or(0) > 0;
    let worn = d.wear.is_some_and(|n| n > 30);
    let warning = d.health == Some(1);
    if d.health == Some(2) || errors || (warning && worn) || d.wear.is_some_and(|n| n >= 100) {
        c.deduct(
            30,
            t(
                "Серйозний ризик відмови диска. Перегляньте стан, знос і помилки.",
                "Серьёзный риск отказа диска. Проверьте состояние, износ и ошибки.",
                "High risk of drive failure. Inspect health, wear, and errors.",
            ),
        );
        c.level = Level::Bad;
        c.stop = true;
    } else if warning || worn {
        c.deduct(
            15,
            if warning {
                t(
                    "Диск повідомляє про проблеми зі станом.",
                    "Диск сообщает о проблемах с состоянием.",
                    "Drive reports health warnings.",
                )
            } else {
                t(
                    "Знос SSD перевищив 30%.",
                    "Износ SSD превысил 30%.",
                    "SSD wear exceeds 30%.",
                )
            },
        );
    }
    if status == unknown() {
        c.missing(t(
            "Стан диска невідомий.",
            "Состояние диска неизвестно.",
            "Drive health status is unknown.",
        ));
    }
    if d.ssd != Some(false) && d.wear.is_none() {
        c.missing(t(
            "Відсоток зносу недоступний. Перевірте SMART у CrystalDiskInfo.",
            "Процент износа недоступен. Проверьте SMART в CrystalDiskInfo.",
            "Wear percentage unavailable. Check SMART in CrystalDiskInfo.",
        ));
    }
    if d.temp.is_none()
        || (d.media.is_none()
            && !d.sata.as_ref().is_some_and(|a| a.has_errors_data())
            && (d.read.is_none() || d.write.is_none()))
    {
        c.warn(t(
            "Частина показників температури або помилок недоступна.",
            "Часть показателей температуры или ошибок недоступна.",
            "Some temperature or error counters are unavailable.",
        ));
    }
    if d.temp.is_some_and(|t_val| t_val >= 70) {
        c.warn(t(
            "Температура диска досягла 70 °C. Повторіть перевірку в простої.",
            "Температура диска достигла 70 °C. Повторите проверку в простое.",
            "Drive temperature reached 70 °C. Recheck at idle.",
        ));
    }
    c
}
pub fn hardware(device: &Device, cpu: Option<String>, ram: Option<u64>) -> Card {
    let mut c = Card::default();
    let name = cpu.as_deref().unwrap_or(unknown());
    let short = name
        .split_whitespace()
        .find(|s| s.starts_with("i5-") || s.starts_with("i7-"))
        .unwrap_or(name);
    let size = ram
        .map(|b| format!("{:.1} {}", b as f64 / 1073741824., t("ГБ", "ГБ", "GB")))
        .unwrap_or_else(|| unknown().into());
    c.summary = format!("{short}  ·  {} {size}", t("ОЗП", "ОЗУ", "RAM"));
    c.line(t("Модель", "Модель", "Model"), &device.name);
    c.line(t("Тип пристрою", "Тип устройства", "Device type"), device.kind());
    c.line(t("Профіль", "Профиль", "Profile"), device.profile());
    c.line(t("Процесор", "Процессор", "Processor"), name);
    c.line(
        t("Установлена ОЗП", "Установленная ОЗУ", "Installed RAM"),
        size,
    );
    if device.name.is_empty() {
        c.missing(t(
            "Модель пристрою невідома.",
            "Модель устройства неизвестна.",
            "Device model is unknown.",
        ));
    }
    if device.dell
        && ![
            "i5-1140G7",
            "i5-1145G7",
            "i5-1155G7",
            "i7-1160G7",
            "i7-1165G7",
            "i7-1180G7",
            "i7-1185G7",
            "i7-1195G7",
        ]
        .iter()
        .any(|s| name.contains(s))
    {
        c.warn(t(
            "Процесор поза переліком перевірених моделей. Звірте з Core i5-1140G7.",
            "Процессор вне списка проверенных моделей. Сверьте с Core i5-1140G7.",
            "CPU is outside the verified list. Compare against Core i5-1140G7.",
        ));
    }
    if cpu.is_none() {
        c.incomplete = true;
    }
    match ram {
        Some(n) if device.dell && n < 16 * 1024 * 1024 * 1024 => {
            c.deduct(
                40,
                t(
                    "Менше 16 ГБ оперативної пам’яті.",
                    "Меньше 16 ГБ оперативной памяти.",
                    "Less than 16 GB of RAM.",
                ),
            );
            c.level = Level::Bad;
        }
        None => c.missing(t(
            "Обсяг ОЗП невідомий.",
            "Объём ОЗУ неизвестен.",
            "RAM size is unknown.",
        )),
        _ => {}
    }
    c
}
pub fn corporate(raw: &str, mdm: Option<bool>, domain_wmi: Option<bool>) -> Card {
    let field = |key: &str| {
        raw.lines()
            .filter_map(|s| s.split_once(':'))
            .find(|(k, _)| k.trim().eq_ignore_ascii_case(key))
            .map(|(_, v)| v.trim())
    };
    let flag = |key| match field(key)?.to_ascii_uppercase().as_str() {
        "YES" => Some(true),
        "NO" => Some(false),
        _ => None,
    };
    let mut c = Card::default();
    let azure = flag("AzureAdJoined");
    let enterprise = flag("EnterpriseJoined");
    let domain = match (flag("DomainJoined"), domain_wmi) {
        (Some(true), _) | (_, Some(true)) => Some(true),
        (a, b) => a.or(b),
    };
    let workplace = flag("WorkplaceJoined");
    for (label, v) in [
        (t("Керування MDM", "Управление MDM", "MDM management"), mdm),
        ("Microsoft Entra ID (Azure AD)", azure),
        (t("Домен", "Домен", "Domain joined"), domain),
        (
            t(
                "Локальна реєстрація організації",
                "Локальная регистрация организации",
                "Enterprise joined",
            ),
            enterprise,
        ),
        (
            t(
                "Робочий обліковий запис",
                "Рабочая учётная запись",
                "Workplace account",
            ),
            workplace,
        ),
    ] {
        c.line(label, yes(v));
    }
    if field("MdmUrl").is_some_and(|v| !v.is_empty()) {
        c.line(
            "URL MDM",
            t(
                "наявний, сам по собі не доводить керування",
                "присутствует, сам по себе не доказывает управление",
                "present, does not by itself prove enrollment",
            ),
        );
    }
    c.blocked = [mdm, azure, enterprise, domain].contains(&Some(true));
    if c.blocked {
        c.deduct(
            50,
            t(
                "Виявлено корпоративну прив’язку. Власник має зняти її до продажу.",
                "Обнаружена корпоративная привязка. Владелец должен снять её до продажи.",
                "Enterprise lock detected. The owner must unenroll it before sale.",
            ),
        );
        c.level = Level::Bad;
    }
    if [mdm, azure, domain, enterprise].contains(&None) {
        c.missing(t(
            "Не вдалося виключити всі види корпоративної прив’язки.",
            "Не удалось исключить все виды корпоративной привязки.",
            "Could not rule out all forms of enterprise enrollment.",
        ));
    }
    if workplace == Some(true) {
        c.warn(t(
            "Є робочий обліковий запис. Попросіть продавця від’єднати його.",
            "Есть рабочая учётная запись. Попросите продавца отвязать её.",
            "Workplace account linked. Ask the seller to disconnect it.",
        ));
    }
    c.summary = if c.blocked {
        t("Пристрій прив’язаний", "Устройство привязано", "Device is enrolled")
    } else if c.incomplete {
        t(
            "Потрібна додаткова перевірка",
            "Нужна дополнительная проверка",
            "Manual verification needed",
        )
    } else if workplace == Some(true) {
        t(
            "Є робочий обліковий запис",
            "Есть рабочая учётная запись",
            "Workplace account present",
        )
    } else {
        t(
            "MDM, Entra ID і домен не виявлено",
            "MDM, Entra ID и домен не обнаружены",
            "No MDM, Entra ID, or domain",
        )
    }
    .into();
    c
}
pub fn devices(list: Vec<(String, u64)>, unknown_count: usize) -> Card {
    let mut c = Card::default();
    c.summary = if list.is_empty() && unknown_count == 0 {
        t(
            "Помилок не виявлено",
            "Ошибок не обнаружено",
            "No device errors",
        )
        .into()
    } else {
        format!(
            "{} — {}  ·  {} — {unknown_count}",
            t("Помилок", "Ошибок", "Errors"),
            list.len(),
            t("Без статусу", "Без статуса", "No status"),
        )
    };
    for (name, code) in list {
        c.deduct(
            10,
            &format!("{name} · {} {code}", t("код", "код", "code")),
        );
    }
    if unknown_count > 0 {
        c.missing(t(
            "Windows не повідомила коди стану частини пристроїв.",
            "Windows не сообщила коды состояния части устройств.",
            "Windows did not report status codes for some devices.",
        ));
    }
    if c.penalty >= 30 {
        c.level = Level::Bad;
    }
    c.line(
        t("Джерело", "Источник", "Source"),
        t(
            "Диспетчер пристроїв, наявні пристрої",
            "Диспетчер устройств, присутствующие устройства",
            "Device Manager, present devices",
        ),
    );
    c.details.push(
        t(
            "Окремо протестуйте камери, Wi-Fi, Bluetooth, звук і сенсор. Відсутній пристрій може не мати коду помилки.",
            "Отдельно протестируйте камеры, Wi-Fi, Bluetooth, звук и сенсор. Отсутствующее устройство может не иметь кода ошибки.",
            "Manually test cameras, Wi-Fi, Bluetooth, audio, and touch. Missing hardware may not report an error code.",
        )
        .into(),
    );
    c
}
pub fn system(
    build: Option<u64>,
    active: Option<bool>,
    tpm: Option<String>,
    protection: Option<u64>,
    conversion: Option<u64>,
) -> Card {
    let mut c = Card::default();
    let os = match build {
        Some(22000..) => "Windows 11",
        Some(10240..) => "Windows 10",
        _ => t("Версію не визначено", "Версия не определена", "Unknown version"),
    };
    let has_tpm = tpm
        .as_deref()
        .map(|s| s.split(',').next().unwrap_or("").trim() == "2.0");
    c.summary = format!("{os}  ·  TPM 2.0 — {}", yes(has_tpm));
    c.line(t("Збірка", "Сборка", "Build"), unit(build, ""));
    c.line(
        t("Активація Windows", "Активация Windows", "Windows activation"),
        yes(active),
    );
    c.line(
        t("Специфікація TPM", "Спецификация TPM", "TPM specification"),
        tpm.as_deref().unwrap_or(unknown()),
    );
    c.line(
        t("Захист BitLocker", "Защита BitLocker", "BitLocker protection"),
        match protection {
            Some(0) => t("вимкнений", "выключена", "off"),
            Some(1) => t("увімкнений", "включена", "on"),
            _ => unknown(),
        },
    );
    c.line(
        t("Системний том", "Системный том", "System volume"),
        match conversion {
            Some(0) => t("розшифрований", "расшифрован", "fully decrypted"),
            Some(1) => t("зашифрований", "зашифрован", "fully encrypted"),
            Some(2) => t("шифрується", "шифруется", "encrypting"),
            Some(3) => t("розшифровується", "расшифровывается", "decrypting"),
            Some(4 | 5) => t(
                "перетворення призупинено",
                "преобразование приостановлено",
                "conversion suspended",
            ),
            _ => unknown(),
        },
    );
    if build.is_none_or(|b| b < 10240) || active.is_none() || has_tpm.is_none() {
        c.missing(t(
            "Уточніть версію Windows, активацію і TPM у системних параметрах.",
            "Уточните версию Windows, активацию и TPM в параметрах системы.",
            "Verify Windows version, activation, and TPM in Settings.",
        ));
    }
    if active == Some(false) {
        c.warn(t(
            "Активацію Windows не підтверджено.",
            "Активация Windows не подтверждена.",
            "Windows activation is not confirmed.",
        ));
    }
    if has_tpm == Some(false) {
        c.warn(t(
            "TPM 2.0 не виявлено. Перевірте параметри BIOS.",
            "TPM 2.0 не обнаружен. Проверьте параметры BIOS.",
            "TPM 2.0 not detected. Check BIOS settings.",
        ));
    }
    if protection == Some(1) || conversion.is_some_and(|v| v > 0) {
        c.warn(t(
            "BitLocker або шифрування активні. Узгодьте з власником розшифрування до передачі.",
            "BitLocker или шифрование активны. Согласуйте с владельцем расшифровку до передачи.",
            "BitLocker or encryption is active. Have the owner decrypt before handover.",
        ));
    } else if protection != Some(0) || conversion != Some(0) {
        c.missing(t(
            "Стан BitLocker невідомий. Повторіть із правами адміністратора.",
            "Состояние BitLocker неизвестно. Повторите с правами администратора.",
            "BitLocker status unknown. Retry as administrator.",
        ));
    }
    c
}

/// SMART/Health log 02h, формат NVMe. Зміни вносяться лише після перевірки буфера.
pub fn apply_nvme(words: &[u32], d: &mut Disk) -> std::io::Result<()> {
    use std::io;
    if words.len() != 128 {
        return Err(io::Error::other(t(
            "Невірна довжина журналу SMART",
            "Неверная длина журнала SMART",
            "Invalid SMART log length",
        )));
    }
    let log: Vec<u8> = words.iter().flat_map(|v| v.to_le_bytes()).collect();
    if log.iter().all(|&n| n == 0) || log.iter().all(|&n| n == 255) {
        return Err(io::Error::other(t(
            "Порожній журнал SMART",
            "Пустой журнал SMART",
            "Empty SMART log",
        )));
    }
    d.ssd.get_or_insert(true);
    d.critical = Some(log[0]);
    let kelvin = u16::from_le_bytes([log[1], log[2]]);
    if (274..=450).contains(&kelvin) {
        d.temp = Some((kelvin - 273) as u64);
    }
    d.wear = Some(log[5] as u64);
    let mut count = [0; 16];
    count.copy_from_slice(&log[160..176]);
    d.media = Some(u128::from_le_bytes(count));
    count.copy_from_slice(&log[112..128]);
    d.cycles = u64::try_from(u128::from_le_bytes(count)).ok();
    count.copy_from_slice(&log[128..144]);
    d.hours = u64::try_from(u128::from_le_bytes(count)).ok();
    if log[0] != 0 {
        d.health = Some(2)
    } else if d.health.is_none() {
        d.health = Some(0)
    }
    Ok(())
}
