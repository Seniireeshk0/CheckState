use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Uk = 0,
    Ru = 1,
    En = 2,
}

static LANG: AtomicU8 = AtomicU8::new(Lang::Uk as u8);

pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::Ru,
        2 => Lang::En,
        _ => Lang::Uk,
    }
}

pub fn set_lang(l: Lang) {
    LANG.store(l as u8, Ordering::Relaxed);
}

pub fn init_from_args() {
    let mut args = std::env::args();
    while let Some(arg) = args.next() {
        if let Some(val) = arg.strip_prefix("--lang=") {
            if let Some(l) = parse(val) {
                set_lang(l);
                return;
            }
        } else if arg == "--lang" {
            if let Some(val) = args.next() {
                if let Some(l) = parse(&val) {
                    set_lang(l);
                    return;
                }
            }
        }
    }
    if let Ok(val) = std::env::var("CHECKSTATE_LANG") {
        if let Some(l) = parse(&val) {
            set_lang(l);
        }
    }
}

fn parse(s: &str) -> Option<Lang> {
    match s.trim().to_ascii_lowercase().as_str() {
        "uk" | "ua" => Some(Lang::Uk),
        "ru" => Some(Lang::Ru),
        "en" => Some(Lang::En),
        _ => None,
    }
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::Uk => "UK",
            Self::Ru => "RU",
            Self::En => "EN",
        }
    }

    pub fn arg(self) -> &'static str {
        match self {
            Self::Uk => "uk",
            Self::Ru => "ru",
            Self::En => "en",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Uk => Self::Ru,
            Self::Ru => Self::En,
            Self::En => Self::Uk,
        }
    }
}

pub fn t(uk: &'static str, ru: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::Uk => uk,
        Lang::Ru => ru,
        Lang::En => en,
    }
}
