use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Ru,
    En,
}

impl Language {
    pub fn pick<'a>(self, ru: &'a str, en: &'a str) -> &'a str {
        match self {
            Language::Ru => ru,
            Language::En => en,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Language::Ru => "Русский",
            Language::En => "English",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Language::Ru => Language::En,
            Language::En => Language::Ru,
        }
    }

    pub fn on_off(self, on: bool) -> &'static str {
        match (self, on) {
            (Language::Ru, true) => "ВКЛ",
            (Language::Ru, false) => "ВЫКЛ",
            (Language::En, true) => "ON",
            (Language::En, false) => "OFF",
        }
    }
}

pub const STEP_TITLES_RU: &[&str] = &[
    "Проверка colab CLI и авторизации Google",
    "Поднятие GPU-сессии в Colab",
    "Доставка llama-server и проверка CUDA",
    "Скачивание шардов модели (HF)",
    "Запуск llama-server + API-ключа",
    "Cloudflare-туннель и тест защиты 401",
    "Интеграция с pi",
];

pub const STEP_TITLES_EN: &[&str] = &[
    "Check colab CLI and Google auth",
    "Start GPU session on Colab",
    "Deliver llama-server and verify CUDA",
    "Download model shards (HF)",
    "Start llama-server + API key",
    "Cloudflare tunnel and 401 auth test",
    "Integrate with pi",
];

pub const IMAGE_STEP_TITLES_RU: &[&str] = &[
    "Проверка colab CLI и авторизации Google",
    "Поднятие GPU-сессии в Colab",
    "Установка diffusers + FastAPI",
    "Загрузка интерфейса и бэкенда студии",
    "Загрузка модели изображений на T4",
    "Cloudflare-туннель и автоссылка",
    "Готово к генерации (TUI + Web)",
];

pub const IMAGE_STEP_TITLES_EN: &[&str] = &[
    "Check colab CLI and Google auth",
    "Start GPU session on Colab",
    "Install diffusers + FastAPI",
    "Upload Image Studio UI and backend",
    "Load image model onto T4",
    "Cloudflare tunnel and web link",
    "Ready to generate (TUI + Web)",
];

pub fn step_titles(lang: Language, is_image: bool) -> &'static [&'static str] {
    match (lang, is_image) {
        (Language::Ru, false) => STEP_TITLES_RU,
        (Language::En, false) => STEP_TITLES_EN,
        (Language::Ru, true) => IMAGE_STEP_TITLES_RU,
        (Language::En, true) => IMAGE_STEP_TITLES_EN,
    }
}

pub fn preset_badge(lang: Language, id: &str, fallback: &str) -> String {
    match (lang, id) {
        (Language::Ru, "t4-fast") => "РЕКОМЕНДУЕМ".into(),
        (Language::Ru, "t4-quality") => "ТОЧНЕЕ".into(),
        (Language::Ru, "t4-maxctx") => "64K СОЛО".into(),
        (Language::Ru, "muse-glimmer-30b") => "RCO+DFLASH".into(),
        (Language::Ru, "wai-illustrious-sdxl") => "АНИМЕ".into(),
        (Language::Ru, "realvisxl-v5-photo") => "ФОТО".into(),
        (Language::En, "t4-fast") => "RECOMMENDED".into(),
        (Language::En, "t4-quality") => "ACCURATE".into(),
        (Language::En, "t4-maxctx") => "64K SOLO".into(),
        (Language::En, "muse-glimmer-30b") => "RCO+DFLASH".into(),
        (Language::En, "wai-illustrious-sdxl") => "ANIME".into(),
        (Language::En, "realvisxl-v5-photo") => "PHOTO".into(),
        _ => fallback.to_string(),
    }
}

pub fn preset_description(lang: Language, id: &str, fallback: &str) -> String {
    match (lang, id) {
        (Language::Ru, "t4-fast") => {
            "Макс. скорость для чата и агентов. Быстрый ngram-IQ4_NL целиком помещается в RAM-кэш Colab.".into()
        }
        (Language::En, "t4-fast") => {
            "Max speed for chat and agents. Fast ngram-IQ4_NL fits entirely in Colab RAM cache.".into()
        }
        (Language::Ru, "t4-quality") => {
            "Чуть точнее фактологическая память за счёт ngram-Q8_0 (21.8 ГБ). Скорость ниже из-за подкачки с SSD.".into()
        }
        (Language::En, "t4-quality") => {
            "Slightly better factual recall via ngram-Q8_0 (21.8 GB). Lower speed due to SSD paging.".into()
        }
        (Language::Ru, "t4-maxctx") => {
            "Максимум контекста под один большой диалог или одного агента (-np 1) без падения скорости.".into()
        }
        (Language::En, "t4-maxctx") => {
            "Maximum context for one large conversation or single agent (-np 1) without slowdown.".into()
        }
        (Language::Ru, "muse-glimmer-30b") => {
            "Meta Muse Glimmer 1.5 30B Uncensored (RCO 10.65 ГБ) + lossless dflash-Q4_0 драфтер. В 3.8× быстрее старого IQ3_S (11.4 vs 3.0 ток/с, −2.1% Top-1).".into()
        }
        (Language::En, "muse-glimmer-30b") => {
            "Meta Muse Glimmer 1.5 30B Uncensored (RCO 10.65 GB) + lossless dflash-Q4_0 drafter. 3.8× faster than legacy IQ3_S (11.4 vs 3.0 tok/s, -2.1% Top-1).".into()
        }
        (Language::Ru, "wai-illustrious-sdxl") => {
            "WAI-NSFW-Illustrious SDXL (аниме/иллюстрации по тегам) + встроенная TUI-студия. 0% цензуры.".into()
        }
        (Language::En, "wai-illustrious-sdxl") => {
            "WAI-NSFW-Illustrious SDXL (anime/illustrations by tags) + Native TUI Studio. Uncensored.".into()
        }
        (Language::Ru, "realvisxl-v5-photo") => {
            "SG161222/RealVisXL_V5.0 — лучший фотореализм на SDXL (люди, свет, сцены, обычный текст). 0% цензуры.".into()
        }
        (Language::En, "realvisxl-v5-photo") => {
            "SG161222/RealVisXL_V5.0 — top photorealism on SDXL (people, lighting, natural language). Uncensored.".into()
        }
        _ => fallback.to_string(),
    }
}

pub fn preset_speed(lang: Language, id: &str, fallback: &str) -> String {
    match (lang, id) {
        (Language::Ru, "t4-fast") => "~30–33 ток/с | префилл ~360 ток/с".into(),
        (Language::Ru, "t4-quality") => "~16–20 ток/с | префилл ~360 ток/с".into(),
        (Language::Ru, "t4-maxctx") => "~30 ток/с | 1 активный слот".into(),
        (Language::Ru, "muse-glimmer-30b") => "~11.4 ток/с (dflash2 3.8×)".into(),
        (Language::Ru, "wai-illustrious-sdxl") | (Language::Ru, "realvisxl-v5-photo") => {
            "~22с / 1024×1024".into()
        }
        _ => fallback.to_string(),
    }
}
