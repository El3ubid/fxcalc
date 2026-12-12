#![windows_subsystem = "windows"]

use std::time::{Duration, Instant};

use gpui::prelude::FluentBuilder;
use gpui::*;

mod flags;
mod i18n;

mod flag_colors {
    include!(concat!(env!("OUT_DIR"), "/flag_colors.rs"));
}

/// Dominant color of a currency's flag (build-time computed), falling back
/// to a per-region color when no flag color is available (e.g. XDR).
fn flag_color(code: &str) -> Rgba {
    let (r, g, b) = flag_colors::flag_color(code);
    if (r, g, b) != (0, 0, 0) {
        return rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32);
    }
    match region_for(code) {
        "Middle East" => rgb(0xe3b34e),
        "Europe" => rgb(0x3b82f6),
        "Americas" => rgb(0x27a35f),
        "Asia" => rgb(0xd94f4f),
        "Africa" => rgb(0x7c5cd6),
        "Oceania" => rgb(0x2aa8b5),
        _ => rgb(0x71717a),
    }
}
use fxcalc_core::{
    convert_all_with, currency_symbol, eval_expression, eval_expression_with_table_degrees,
    format_currency, format_result, region_for,
    RATE_DATE, RATES_PER_EUR,
};

const PINNED: &[&str] = &[
    "USD", "EUR", "GBP", "EGP", "AED", "SAR", "QAR", "KWD", "OMR", "BHD", "JOD", "JPY",
    "CHF", "CAD", "AUD", "CNY", "INR", "KRW", "TRY",
];

#[derive(Clone)]
enum KeyAction {
    Push(&'static str),
    Back,
    Clear,
    Equals,
    Negate,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RegionFilter {
    All,
    MiddleEast,
    Europe,
    Americas,
    Asia,
    Africa,
    Oceania,
}

impl RegionFilter {
    fn as_str(&self) -> &'static str {
        match self {
            Self::All => "All",
            Self::MiddleEast => "Middle East",
            Self::Europe => "Europe",
            Self::Americas => "Americas",
            Self::Asia => "Asia",
            Self::Africa => "Africa",
            Self::Oceania => "Oceania",
        }
    }

    const ALL: [Self; 7] = [
        Self::All,
        Self::MiddleEast,
        Self::Europe,
        Self::Americas,
        Self::Asia,
        Self::Africa,
        Self::Oceania,
    ];
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Tabs,
    Settings,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Lang {
    #[default]
    En,
    Ar,
    Fr,
    Es,
    De,
    It,
    Pt,
    Fa,
    Ur,
    Hi,
    Zh,
    Ja,
    Ko,
    Tr,
}

impl Lang {
    fn as_str(&self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ar => "ar",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::De => "de",
            Self::It => "it",
            Self::Pt => "pt",
            Self::Fa => "fa",
            Self::Ur => "ur",
            Self::Hi => "hi",
            Self::Zh => "zh",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::Tr => "tr",
        }
    }

    fn endonym(&self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ar => "العربية",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::De => "Deutsch",
            Self::It => "Italiano",
            Self::Pt => "Português",
            Self::Fa => "فارسی",
            Self::Ur => "اردو",
            Self::Hi => "हिन्दी",
            Self::Zh => "中文",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::Tr => "Türkçe",
        }
    }

    fn is_rtl(&self) -> bool {
        matches!(self, Self::Ar | Self::Fa | Self::Ur)
    }

    const ALL: [Self; 14] = [
        Self::En, Self::Ar, Self::Fr, Self::Es, Self::De, Self::It, Self::Pt, Self::Fa,
        Self::Ur, Self::Hi, Self::Zh, Self::Ja, Self::Ko, Self::Tr,
    ];
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemeMode {
    System,
    Dark,
    Light,
}

impl ThemeMode {
    fn as_str(&self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    const ALL: [Self; 3] = [Self::System, Self::Dark, Self::Light];
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Accent {
    Blue,
    Rust,
    Green,
    Violet,
}

impl Accent {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Rust => "rust",
            Self::Green => "green",
            Self::Violet => "violet",
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Blue => "Blue",
            Self::Rust => "Rust",
            Self::Green => "Green",
            Self::Violet => "Violet",
        }
    }

    const ALL: [Self; 4] = [Self::Blue, Self::Rust, Self::Green, Self::Violet];
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Converter,
    Calculator,
    Scientific,
    Settings,
}

struct State {
    conv_expr: String,
    calc_expr: String,
    sci_expr: String,
    conv_gen: u32,
    calc_gen: u32,
    sci_gen: u32,
    sci_degrees: bool,
    rate_history: Vec<(String, std::collections::HashMap<String, f64>)>,
    from: String,
    scroll: ScrollHandle,
    tab: Tab,
    page: Page,
    animations: bool,
    show_all: bool,
    trim_zeros: bool,
    show_picker: bool,
    picker_mounted: bool,
    picker_gen: u32,
    picker_closed_at: Option<Instant>,
    picker_scroll: ScrollHandle,
    settings_scroll: ScrollHandle,
    about_scroll: ScrollHandle,
    picker_query: String,
    picker_region: RegionFilter,
    remember_window: bool,
    win_bounds: Option<(f32, f32, f32, f32)>,
    theme: ThemeMode,
    accent: Accent,
    system_dark: bool,
    board_drag: Option<(f32, f32)>,
    picker_drag: Option<(f32, f32)>,
    update_status: String,
    update_tag: Option<String>,
    update_started: bool,
    auto_update: bool,
    lang: Lang,
    live_rates: bool,
    rates_date: String,
    live_rate_values: Option<std::collections::HashMap<String, f64>>,
    custom_titlebar: bool,
    /// Code of the value just copied, with the time, for the "Copied" flash.
    copy_flash: Option<(String, Instant)>,
    /// Settings reset needs a second click within a few seconds.
    reset_armed: bool,
}

fn read_settings_text() -> Option<String> {
    if let Some(p) = settings_path() {
        if let Ok(t) = std::fs::read_to_string(&p) {
            return Some(t);
        }
    }
    // Fallback: pre-rename settings folder, so saved settings survive the rename.
    let old_path = std::env::var_os("APPDATA").map(|p| {
        let mut d = std::path::PathBuf::from(p);
        d.push("RateCalc");
        d.push("settings.txt");
        d
    })?;
    std::fs::read_to_string(old_path).ok()
}

/// An ISO date ("2026-12-10") shown as "10 Dec 2026" in the converter header.
fn rate_date_label(iso: &str, lang: Lang) -> String {
    let mut parts = iso.split('-');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return iso.to_string();
    };
    const MONTHS_EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const MONTHS_AR: [&str; 12] = [
        "يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر",
    ];
    const MONTHS_FR: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
    ];
    const MONTHS_ES: [&str; 12] = [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
    ];
    const MONTHS_DE: [&str; 12] = [
        "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
    ];
    const MONTHS_IT: [&str; 12] = [
        "gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic",
    ];
    const MONTHS_PT: [&str; 12] = [
        "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
    ];
    const MONTHS_FA: [&str; 12] = [
        "ژانویه", "فوریه", "مارس", "آوریل", "مه", "ژوئن", "ژوئیه", "اوت", "سپتامبر",
        "اکتبر", "نوامبر", "دسامبر",
    ];
    const MONTHS_UR: [&str; 12] = [
        "جنوری", "فروری", "مارچ", "اپریل", "مئی", "جون", "جولائی", "اگست", "ستمبر",
        "اکتوبر", "نومبر", "دسمبر",
    ];
    const MONTHS_HI: [&str; 12] = [
        "जनवरी", "फ़रवरी", "मार्च", "अप्रैल", "मई", "जून", "जुलाई", "अगस्त", "सितंबर",
        "अक्टूबर", "नवंबर", "दिसंबर",
    ];
    const MONTHS_ZH: [&str; 12] = [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ];
    const MONTHS_JA: [&str; 12] = [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ];
    const MONTHS_KO: [&str; 12] = [
        "1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월", "12월",
    ];
    const MONTHS_TR: [&str; 12] = [
        "Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara",
    ];
    let months = match lang {
        Lang::En => MONTHS_EN,
        Lang::Ar => MONTHS_AR,
        Lang::Fr => MONTHS_FR,
        Lang::Es => MONTHS_ES,
        Lang::De => MONTHS_DE,
        Lang::It => MONTHS_IT,
        Lang::Pt => MONTHS_PT,
        Lang::Fa => MONTHS_FA,
        Lang::Ur => MONTHS_UR,
        Lang::Hi => MONTHS_HI,
        Lang::Zh => MONTHS_ZH,
        Lang::Ja => MONTHS_JA,
        Lang::Ko => MONTHS_KO,
        Lang::Tr => MONTHS_TR,
    };
    let name = month
        .parse::<usize>()
        .ok()
        .and_then(|i| months.get(i.wrapping_sub(1)))
        .copied()
        .unwrap_or("?");
    let day = day.trim_start_matches('0');
    let label = format!(
        "{} {} {}",
        if day.is_empty() { "0" } else { day },
        name,
        year
    );
    label
}

/// Short user-facing release notes shown on the About page, newest first.
const CHANGELOG: &[(&str, &str, &str)] = &[
    (
        "v0.1.10",
        "Live rates refresh on launch; bundled snapshot works offline",
        "تحديث الأسعار مباشرة عند التشغيل؛ النسخة المدمجة تعمل دون اتصال",
    ),
    (
        "v0.1.9",
        "Linux: resizable window and scrollable Settings; AppImage delta updates",
        "لينكس: نافذة قابلة لتغيير الحجم وإعدادات قابلة للتمرير؛ تحديثات AppImage التفاضلية",
    ),
    (
        "v0.1.8",
        "Fix: brief console flash on startup",
        "إصلاح: وميض وحدة تحكم قصير عند بدء التشغيل",
    ),
    (
        "v0.1.7",
        "Click a converted rate to copy it; rates date in the header; reset to defaults",
        "انقر على سعر محوّل لنسخه؛ تاريخ الأسعار في الترويسة؛ إعادة تعيين الإعدادات",
    ),
    (
        "v0.1.6",
        "Linux window controls when the desktop gives no titlebar",
        "أزرار نافذة لينكس عندما لا يوفر سطح المكتب شريط عنوان",
    ),
    (
        "v0.1.5",
        "Linux build fixes; AppImage added",
        "إصلاحات بناء لينكس؛ إضافة AppImage",
    ),
    (
        "v0.1.2",
        "Linux support, themes, optional auto-update",
        "دعم لينكس والسمات وتحديث تلقائي اختياري",
    ),
    (
        "v0.1.1",
        "Window remembering and settings fixes",
        "تذكر النافذة وإصلاحات الإعدادات",
    ),
    (
        "v0.1.0",
        "First release: calculator + currency converter",
        "أول إصدار: آلة حاسبة + محوّل عملات",
    ),
];

fn settings_path() -> Option<std::path::PathBuf> {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let mut d = std::path::PathBuf::from(appdata);
        d.push("FXCalc");
        d.push("settings.txt");
        return Some(d);
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| {
                let mut d = std::path::PathBuf::from(h);
                d.push(".config");
                d
            })
        })?;
    Some(config.join("fxcalc").join("settings.txt"))
}

impl State {
    fn new() -> Self {
        let mut state = Self {
            conv_expr: String::new(),
            calc_expr: String::new(),
            sci_expr: String::new(),
            conv_gen: 0,
            calc_gen: 0,
            sci_gen: 0,
            sci_degrees: true,
            rate_history: Vec::new(),
            from: "USD".to_string(),
            scroll: ScrollHandle::new(),
            tab: Tab::Converter,
            page: Page::Tabs,
            animations: true,
            show_all: true,
            trim_zeros: false,
            show_picker: false,
            picker_mounted: false,
            picker_gen: 0,
            picker_closed_at: None,
            picker_scroll: ScrollHandle::new(),
            settings_scroll: ScrollHandle::new(),
            about_scroll: ScrollHandle::new(),
            picker_query: String::new(),
            picker_region: RegionFilter::All,
            remember_window: true,
            win_bounds: None,
            theme: ThemeMode::System,
            accent: Accent::Blue,
            system_dark: system_is_dark(),
            board_drag: None,
            picker_drag: None,
            update_status: "Not checked yet".to_string(),
            update_tag: None,
            update_started: false,
            auto_update: false,
            lang: Lang::En,
            live_rates: true,
            rates_date: RATE_DATE.to_string(),
            live_rate_values: None,
            custom_titlebar: cfg!(target_os = "linux"),
            copy_flash: None,
            reset_armed: false,
        };
        state.load_settings();
        state.load_cached_rates();
        state.load_rate_history();
        if state.lang != Lang::En {
            state.update_status = i18n::localize(state.lang.as_str(), "Not checked yet").to_string();
        }
        state
    }

    fn load_settings(&mut self) {
        let Some(text) = read_settings_text() else { return };
        let mut remember = true;
        let mut tab_name: Option<String> = None;
        let mut theme_str: Option<String> = None;
        let mut accent_str: Option<String> = None;
        let (mut wx, mut wy, mut ww, mut wh) = (None, None, None, None);
        for line in text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "base"
                        if !value.is_empty()
                            && RATES_PER_EUR.iter().any(|(c, _)| *c == value) =>
                    {
                        self.from = value.to_string()
                    }
                    "animations" => self.animations = value == "true",
                    "show_all" => self.show_all = value == "true",
                    "trim_zeros" => self.trim_zeros = value == "true",
                    "remember" => remember = value == "true",
                    "tab" => tab_name = Some(value.to_string()),
                    "win_x" => wx = value.parse().ok(),
                    "win_y" => wy = value.parse().ok(),
                    "win_w" => ww = value.parse().ok(),
                    "win_h" => wh = value.parse().ok(),
                    "theme" => theme_str = Some(value.to_string()),
                    "accent" => accent_str = Some(value.to_string()),
                    "auto_update" => self.auto_update = value == "true",
                    "live_rates" => self.live_rates = value == "true",
                    "lang" => {
                        self.lang = match value {
                            "ar" => Lang::Ar,
                            "fr" => Lang::Fr,
                            "es" => Lang::Es,
                            "de" => Lang::De,
                            "it" => Lang::It,
                            "pt" => Lang::Pt,
                            "fa" => Lang::Fa,
                            "ur" => Lang::Ur,
                            "hi" => Lang::Hi,
                            "zh" => Lang::Zh,
                            "ja" => Lang::Ja,
                            "ko" => Lang::Ko,
                            "tr" => Lang::Tr,
                            _ => Lang::En,
                        };
                    }
                    "titlebar" => self.custom_titlebar = value == "true",
                    _ => {}
                }
            }
        }
        self.remember_window = remember;
        if let Some(t) = theme_str.as_deref() {
            self.theme = match t {
                "dark" => ThemeMode::Dark,
                "light" => ThemeMode::Light,
                _ => ThemeMode::System,
            };
        }
        if let Some(a) = accent_str.as_deref() {
            self.accent = match a {
                "rust" => Accent::Rust,
                "green" => Accent::Green,
                "violet" => Accent::Violet,
                _ => Accent::Blue,
            };
        }
        if remember {
            if let Some(t) = tab_name.as_deref() {
                self.tab = match t {
                    "calculator" => Tab::Calculator,
                    "scientific" => Tab::Scientific,
                    "settings" => Tab::Settings,
                    _ => Tab::Converter,
                };
            }
            if let (Some(x), Some(y), Some(w), Some(h)) = (wx, wy, ww, wh) {
                if w > 0.0 && h > 0.0 {
                    self.win_bounds = Some((x, y, w, h));
                }
            }
        }
    }

    fn save_settings(&self) {
        let Some(path) = settings_path() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let (wx, wy, ww, wh) = self.win_bounds.unwrap_or((0.0, 0.0, 480.0, 720.0));
        let tab_name = match self.tab {
            Tab::Converter => "converter",
            Tab::Calculator => "calculator",
            Tab::Scientific => "scientific",
            Tab::Settings => "settings",
        };
        let text = format!(
            "base={}\nanimations={}\nshow_all={}\ntrim_zeros={}\ntheme={}\naccent={}\nauto_update={}\nlive_rates={}\nlang={}\ntitlebar={}\nremember={}\ntab={}\nwin_x={}\nwin_y={}\nwin_w={}\nwin_h={}\n",
            self.from,
            self.animations,
            self.show_all,
            self.trim_zeros,
            self.theme.as_str(),
            self.accent.as_str(),
            self.auto_update,
            self.live_rates,
            self.lang.as_str(),
            self.custom_titlebar,
            self.remember_window,
            tab_name,
            wx as i32,
            wy as i32,
            ww as i32,
            wh as i32
        );
        let _ = std::fs::write(path, text);
    }

    fn effective_rates(&self) -> Vec<(&'static str, f64)> {
        RATES_PER_EUR
            .iter()
            .map(|(code, bundled)| {
                let value = self
                    .live_rate_values
                    .as_ref()
                    .and_then(|m| m.get(*code))
                    .copied()
                    .unwrap_or(*bundled);
                (*code, value)
            })
            .collect()
    }

    fn t(&self, key: &'static str) -> &'static str {
        i18n::localize(self.lang.as_str(), key)
    }

    fn load_cached_rates(&mut self) {
        if let Some((date, map)) = load_rates_cache() {
            if date > self.rates_date {
                self.rates_date = date;
                self.live_rate_values = Some(map);
            }
        }
    }

    fn load_rate_history(&mut self) {
        let mut history = load_rate_history_file();
        let bundled: std::collections::HashMap<String, f64> = RATES_PER_EUR
            .iter()
            .map(|(c, r)| (c.to_string(), *r))
            .collect();
        if !history.iter().any(|(d, _)| d == RATE_DATE) {
            history.push((RATE_DATE.to_string(), bundled));
        }
        if let Some((date, map)) = load_rates_cache() {
            if !history.iter().any(|(d, _)| d == &date) {
                history.push((date, map));
            }
        }
        history.sort_by(|a, b| a.0.cmp(&b.0));
        history.dedup_by(|a, b| a.0 == b.0);
        if history.len() > 30 {
            let excess = history.len() - 30;
            history.drain(..excess);
        }
        self.rate_history = history;
    }

    fn eval_app_expr(&self, expr: &str, degrees: bool) -> Result<f64, String> {
        let table = self.effective_rates();
        eval_expression_with_table_degrees(expr, &table, degrees)
    }

    fn amount(&self) -> Option<f64> {
        if self.conv_expr.trim().is_empty() {
            return Some(0.0);
        }
        eval_expression(&self.conv_expr)
            .ok()
            .filter(|v| v.is_finite())
    }

    fn open_picker(&mut self) {
        self.picker_closed_at = None;
        self.show_picker = true;
        self.picker_mounted = true;
        self.picker_gen = self.picker_gen.wrapping_add(1);
    }

    fn close_picker(&mut self, cx: &mut Context<Self>) {
        if !self.show_picker {
            return;
        }
        self.show_picker = false;
        self.picker_closed_at = Some(Instant::now());
        if self.animations {
            cx.spawn(|entity: WeakEntity<State>, cx: &mut AsyncApp| {
                let mut cx = (*cx).clone();
                async move {
                cx.background_executor().timer(Duration::from_millis(180)).await;
                let _ = entity.update(&mut cx, |this, cx| {
                    if !this.show_picker {
                        this.picker_mounted = false;
                    }
                    cx.notify();
                });
                }
            })
            .detach();
        } else {
            self.picker_mounted = false;
        }
    }

    fn spawn_update_check(&mut self, cx: &mut Context<Self>) {
        let lang = self.lang;
        cx.spawn(move |entity: WeakEntity<State>, cx: &mut AsyncApp| {
            let mut cx = (*cx).clone();
            async move {
                let (status, tag) = cx
                    .background_executor()
                    .spawn(async move { check_latest_release(lang) })
                    .await;
                let _ = entity.update(&mut cx, |this, cx| {
                    this.update_status = status;
                    this.update_tag = tag;
                    if this.auto_update && this.update_tag.is_some() {
                        this.spawn_download(cx);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn spawn_rates_refresh(&mut self, cx: &mut Context<Self>) {
        if !self.live_rates {
            return;
        }
        cx.spawn(|entity: WeakEntity<State>, cx: &mut AsyncApp| {
            let mut cx = (*cx).clone();
            async move {
                let fetched = cx
                    .background_executor()
                    .spawn(async move { fetch_live_rates() })
                    .await;
                let _ = entity.update(&mut cx, |this, cx| {
                    if let Some((date, map)) = fetched {
                        if date > this.rates_date {
                            this.rate_history.retain(|(d, _)| d != &date);
                            this.rate_history.push((date.clone(), map.clone()));
                            this.rate_history.sort_by(|a, b| a.0.cmp(&b.0));
                            if this.rate_history.len() > 30 {
                                let excess = this.rate_history.len() - 30;
                                this.rate_history.drain(..excess);
                            }
                            this.rates_date = date;
                            this.live_rate_values = Some(map);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn spawn_download(&mut self, cx: &mut Context<Self>) {
        let Some(tag) = self.update_tag.clone() else {
            return;
        };
        self.update_status = self.t("Downloading update…").to_string();
        cx.spawn(|entity: WeakEntity<State>, cx: &mut AsyncApp| {
            let mut cx = (*cx).clone();
            async move {
                let result = cx
                    .background_executor()
                    .spawn(async move { download_update(&tag) })
                    .await;
                let _ = entity.update(&mut cx, |this, cx| {
                    match result {
                        Ok(path) => {
                            install_update_and_restart(&path);
                            cx.quit();
                        }
                        Err(msg) => {
                            this.update_status = msg;
                            cx.notify();
                        }
                    }
                });
            }
        })
        .detach();
    }

    /// Put a converted value on the clipboard and flash the row briefly.
    fn copy_value(&mut self, code: &'static str, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.copy_flash = Some((code.to_string(), Instant::now()));
        cx.notify();
        cx.spawn(|entity: WeakEntity<State>, cx: &mut AsyncApp| {
            let mut cx = (*cx).clone();
            async move {
                cx.background_executor()
                    .timer(Duration::from_millis(1300))
                    .await;
                let _ = entity.update(&mut cx, |this, cx| {
                    this.copy_flash = None;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Restore every preference to its factory value (window size is kept).
    fn reset_settings(&mut self, cx: &mut Context<Self>) {
        self.from = "USD".to_string();
        self.animations = true;
        self.show_all = true;
        self.trim_zeros = false;
        self.remember_window = true;
        self.theme = ThemeMode::System;
        self.accent = Accent::Blue;
        self.auto_update = false;
        self.live_rates = true;
        self.lang = Lang::En;
        self.live_rate_values = None;
        self.rates_date = RATE_DATE.to_string();
        if let Some(p) = rates_cache_path() {
            let _ = std::fs::remove_file(p);
        }
        if let Some(p) = rates_history_path() {
            let _ = std::fs::remove_file(p);
        }
        self.sci_degrees = true;
        self.rate_history = vec![(
            RATE_DATE.to_string(),
            RATES_PER_EUR
                .iter()
                .map(|(c, r)| (c.to_string(), *r))
                .collect(),
        )];
        self.custom_titlebar = cfg!(target_os = "linux");
        self.tab = Tab::Converter;
        self.page = Page::Tabs;
        self.reset_armed = false;
        self.save_settings();
        self.spawn_rates_refresh(cx);
        cx.notify();
    }

    fn apply_conv(&mut self, action: &KeyAction) {
        match action {
            KeyAction::Push(s) => self.conv_expr.push_str(s),
            KeyAction::Back => {
                self.conv_expr.pop();
            }
            KeyAction::Clear => self.conv_expr.clear(),
            KeyAction::Negate => {}
            KeyAction::Equals => {
                if let Ok(v) = eval_expression(&self.conv_expr) {
                    self.conv_expr = format_result(v);
                    self.conv_gen = self.conv_gen.wrapping_add(1);
                }
            }
        }
    }

    fn apply(&mut self, action: &KeyAction) {
        // The shared keypad targets the calculator, or the scientific
        // expression while the Scientific tab is showing.
        let sci = self.tab == Tab::Scientific;
        match action {
            KeyAction::Push(s) => {
                if sci {
                    self.sci_expr.push_str(s);
                } else {
                    self.calc_expr.push_str(s);
                }
            }
            KeyAction::Back => {
                if sci {
                    self.sci_expr.pop();
                } else {
                    self.calc_expr.pop();
                }
            }
            KeyAction::Clear => {
                if sci {
                    self.sci_expr.clear();
                } else {
                    self.calc_expr.clear();
                }
            }
            KeyAction::Negate => {
                let target = if sci {
                    &mut self.sci_expr
                } else {
                    &mut self.calc_expr
                };
                if let Some(rest) = target.strip_prefix('-') {
                    *target = rest.to_string();
                } else if !target.is_empty() {
                    target.insert(0, '-');
                }
            }
            KeyAction::Equals => {
                let (expr, degrees) = if sci {
                    (self.sci_expr.clone(), self.sci_degrees)
                } else {
                    (self.calc_expr.clone(), true)
                };
                if let Ok(v) = self.eval_app_expr(&expr, degrees) {
                    let text = format_result(v);
                    if sci {
                        self.sci_expr = text;
                        self.sci_gen = self.sci_gen.wrapping_add(1);
                    } else {
                        self.calc_expr = text;
                        self.calc_gen = self.calc_gen.wrapping_add(1);
                    }
                }
            }
        }
    }
}

impl Render for State {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wb = window.bounds();
        let wb_tuple = (
            f32::from(wb.origin.x),
            f32::from(wb.origin.y),
            f32::from(wb.size.width),
            f32::from(wb.size.height),
        );
        if self.win_bounds != Some(wb_tuple) {
            self.win_bounds = Some(wb_tuple);
            if self.remember_window {
                self.save_settings();
            }
        }

        let dark = match self.theme {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => self.system_dark,
        };
        let (c_bg, c_panel, c_panel2, c_btn, c_row_sel, c_hover, c_text, c_sub, c_border) =
            if dark {
                (
                    rgb(0x111113),
                    rgb(0x1c1c1f),
                    rgb(0x141416),
                    rgb(0x212124),
                    rgb(0x232326),
                    rgb(0x26262a),
                    rgb(0xf4f4f5),
                    rgb(0xa1a1aa),
                    hsla(0.0, 0.0, 1.0, 0.08),
                )
            } else {
                (
                    rgb(0xf4f4f5),
                    rgb(0xffffff),
                    rgb(0xe9e9ec),
                    rgb(0xe4e4e7),
                    rgb(0xe9e9ec),
                    rgb(0xdedee2),
                    rgb(0x18181b),
                    rgb(0x52525b),
                    hsla(0.0, 0.0, 0.0, 0.10),
                )
            };
        let (c_accent, c_accent_text, c_accent_hover) = match (self.accent, dark) {
            (Accent::Blue, true) => (rgb(0x2f6fd6), rgb(0x8ab8ff), rgb(0x3a7de8)),
            (Accent::Blue, false) => (rgb(0x2b62c4), rgb(0x2b62c4), rgb(0x2563c9)),
            (Accent::Rust, true) => (rgb(0xd95f26), rgb(0xf0a06a), rgb(0xe56f33)),
            (Accent::Rust, false) => (rgb(0xc2521c), rgb(0xc2521c), rgb(0xa8481a)),
            (Accent::Green, true) => (rgb(0x1f9d63), rgb(0x5fce97), rgb(0x28b874)),
            (Accent::Green, false) => (rgb(0x178a52), rgb(0x178a52), rgb(0x147449)),
            (Accent::Violet, true) => (rgb(0x7c5cd6), rgb(0xa78bfa), rgb(0x8a6fe0)),
            (Accent::Violet, false) => (rgb(0x6d4fc4), rgb(0x6d4fc4), rgb(0x5d41ad)),
        };
        let c_accent_hsla: Hsla = c_accent.into();

        // Linux: rely on our own window controls. Some sessions (Wayland
        // compositors that skip decorations, or a bare X session with no window
        // manager) give the window no titlebar at all, so the app draws one.
        let csd = cfg!(target_os = "linux") && self.custom_titlebar;
        let titlebar = csd.then(|| {
            let control = |id: &'static str, label: &'static str| {
                div()
                    .id(id)
                    .px_3()
                    .h_full()
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_color(c_text)
                    .hover(move |s| s.bg(c_hover))
                    .child(label)
            };
            div()
                .id("csd-titlebar")
                .flex()
                .flex_row()
                .items_center()
                .h(px(34.0))
                .ml(px(-16.0))
                .mr(px(-16.0))
                .bg(c_panel)
                .border_b_1()
                .border_color(c_border)
                .child(
                    div()
                        .id("csd-drag")
                        .flex()
                        .flex_1()
                        .h_full()
                        .items_center()
                        .px_3()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_move();
                        })
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c_sub)
                                .child("FXCalc"),
                        ),
                )
                .child(
                    control("csd-min", "—")
                        .on_click(|_, window, _cx| window.minimize_window()),
                )
                .child(control("csd-max", "▢").on_click(|_, window, _cx| window.zoom_window()))
                .child(
                    control("csd-close", "✕")
                        .hover(|s| s.bg(rgb(0xe81123)).text_color(rgb(0xffffff)))
                        .on_click(|_, window, _cx| window.remove_window()),
                )
        });

        if !self.update_started {
            self.update_started = true;
            self.update_status = self.t("Checking…").to_string();
            self.spawn_update_check(cx);
            self.spawn_rates_refresh(cx);
        }

        let amount = self.amount();
        let converted = amount.and_then(|a| convert_all_with(a, &self.from, &self.effective_rates()).ok());

        // --- currency board rows (click a row to make it the base currency) ---
        let codes: Vec<&'static str> = if self.picker_region != RegionFilter::All {
            RATES_PER_EUR
                .iter()
                .filter(|(c, _)| region_for(c) == self.picker_region.as_str())
                .map(|(c, _)| *c)
                .collect()
        } else if self.show_all {
            RATES_PER_EUR.iter().map(|(c, _)| *c).collect()
        } else {
            PINNED
                .iter()
                .copied()
                .filter(|c| RATES_PER_EUR.iter().any(|(rc, _)| rc == c))
                .collect()
        };
        let board_count = codes.len() as f32;
        let mut rows: Vec<AnimationElement<Stateful<Div>>> = Vec::with_capacity(codes.len());
        for code in codes {
            let value_text = converted
                .as_ref()
                .and_then(|all| all.iter().find(|(c, _)| *c == code).map(|(_, v)| *v))
                .map(|v| {
                    let s = format_currency(v, code);
                    if self.trim_zeros {
                        s.trim_end_matches('0').trim_end_matches('.').to_string()
                    } else {
                        s
                    }
                })
                .unwrap_or_else(|| "—".to_string());
            let is_from = self.from == code;
            let copied = self
                .copy_flash
                .as_ref()
                .map(|(c, t)| c == code && t.elapsed() < Duration::from_millis(1300))
                .unwrap_or(false);
            let spark_values: Vec<f64> = self
                .rate_history
                .iter()
                .filter_map(|(_, m)| m.get(code).copied())
                .collect();
            let spark_text = sparkline(&spark_values);
            let fc_hsla: Hsla = flag_color(code).into();
            let row = div()
                .id(SharedString::from(format!("row-{code}")))
                .flex()
                 
                .w_full()
                .items_center()
                .justify_between()
                .px_3()
                .py(px(8.0))
                .rounded_md()
                .cursor_pointer()
                .bg(if is_from {
                    c_row_sel
                } else {
                    c_panel
                })
                .border_1()
                .border_color(c_border)
                .border_l_2()
                .border_color(if is_from {
                    c_accent_hsla
                } else {
                    c_border
                })
                .hover(move |s| {
                    s.bg(c_hover).border_color(fc_hsla)
                })
                .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                    this.from = code.to_string();
                    this.conv_gen = this.conv_gen.wrapping_add(1);
                    this.save_settings();
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(26.0))
                        .h(px(19.0))
                        .rounded_sm()
                        .overflow_hidden()
                        .bg(c_panel2)
                        .border_1()
                        .border_color(c_border)
                        .child(
                            img(SharedString::from(format!("flags/{code}.png")))
                                .w_full()
                                .h_full()
                                .object_fit(ObjectFit::Cover),
                        ),
                )
                .child(
                    div()
                        .ml_2()
                        .font_weight(if is_from {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(c_text)
                        .child(code.to_string()),
                )
                .child(
                    div()
                        .ml_2()
                        .text_sm()
                        .text_color(c_sub)
                        .child(currency_symbol(code)),
                )
                .child(div().flex_1())
                .when(!spark_text.is_empty(), |this| {
                    this.child(
                        div()
                            .text_sm()
                            .text_color(c_sub)
                            .mr_2()
                            .child(spark_text.clone()),
                    )
                })
                .child({
                    // Clicking just the number copies it; clicking anywhere
                    // else on the row switches the base currency.
                    let copy_text = value_text.clone();
                    div()
                        .id(SharedString::from(format!("copy-{code}")))
                        .px_2()
                        .py(px(2.0))
                        .mr(px(-6.0))
                        .rounded_sm()
                        .cursor_pointer()
                        .text_color(if copied { c_accent_text } else { c_text })
                        .hover(move |s| s.bg(c_hover).text_color(c_accent_text))
                        .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                            cx.stop_propagation();
                            this.copy_value(code, copy_text.clone(), cx);
                        }))
                        .child(if copied {
                            format!("✓ {value_text}")
                        } else {
                            value_text
                        })
                });
            let anim = self.animations;
            let row = row.with_animation(
                SharedString::from(format!("row-in-{code}")),
                Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
                move |div, progress| div.opacity(if anim { progress } else { 1.0 }),
            );
            rows.push(row);
        }

        let board_viewport = (f32::from(window.bounds().size.height)
            - 420.0
            - if csd { 46.0 } else { 0.0 })
        .max(80.0);
        let board_content_h = board_count * 39.0;
        let board_thumb_h = if board_content_h <= board_viewport {
            board_viewport
        } else {
            (board_viewport * board_viewport / board_content_h).clamp(24.0, board_viewport)
        };
        let board_max_off = (board_content_h - board_viewport).max(1.0);
        let board_off = -f32::from(self.scroll.offset().y).clamp(0.0, board_max_off);
        let board_thumb_top = board_off / board_max_off * (board_viewport - board_thumb_h);

        let board = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("board")
                    .flex()
                    .flex_col()
                    .gap_1()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .on_scroll_wheel(cx.listener(|_this, _ev: &ScrollWheelEvent, _w, cx| {
                        cx.notify();
                    }))
                    .children(rows),
            )
;

        // --- keypad ---
        let layout: Vec<Vec<(&'static str, KeyAction, bool)>> = vec![
            vec![
                ("C", KeyAction::Clear, false),
                ("←", KeyAction::Back, false),
                ("(", KeyAction::Push("("), false),
                (")", KeyAction::Push(")"), false),
            ],
            vec![
                ("7", KeyAction::Push("7"), false),
                ("8", KeyAction::Push("8"), false),
                ("9", KeyAction::Push("9"), false),
                ("÷", KeyAction::Push("÷"), false),
            ],
            vec![
                ("4", KeyAction::Push("4"), false),
                ("5", KeyAction::Push("5"), false),
                ("6", KeyAction::Push("6"), false),
                ("×", KeyAction::Push("×"), false),
            ],
            vec![
                ("1", KeyAction::Push("1"), false),
                ("2", KeyAction::Push("2"), false),
                ("3", KeyAction::Push("3"), false),
                ("-", KeyAction::Push("-"), false),
            ],
            vec![
                ("0", KeyAction::Push("0"), false),
                (".", KeyAction::Push("."), false),
                ("%", KeyAction::Push("%"), false),
                ("+", KeyAction::Push("+"), false),
            ],
            vec![("=", KeyAction::Equals, true)],
        ];

        let mut keypad_rows: Vec<Div> = Vec::new();
        for (ri, row) in layout.iter().enumerate() {
            let mut buttons: Vec<Stateful<Div>> = Vec::new();
            for (label, action, accent) in row {
                let action = action.clone();
                let btn = div()
                    .id(SharedString::from(format!("key-{ri}-{label}")))
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .text_lg()
                    .bg(if *accent {
                        c_accent
                    } else {
                        c_btn
                    })
                    .text_color(if *accent {
                        rgb(0xffffff)
                    } else {
                        c_text
                    })
                    .border_1()
                    .border_color(c_border)
                    .hover(|s| {
                        s.border_color(c_accent_hsla)
                    })
                    .active(|s| s.bg(c_accent_hover))
                    .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                        this.apply(&action);
                        cx.notify();
                    }))
                    .child(*label);
                buttons.push(btn);
            }
            keypad_rows.push(div().flex().flex_1().w_full().gap_2().children(buttons));
        }

        let keypad = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap_2()
            .children(keypad_rows);

        // --- scientific function rows (Scientific tab) ---
        let sci_layout: Vec<Vec<(&'static str, KeyAction)>> = vec![
            vec![
                ("sin", KeyAction::Push("sin(")),
                ("cos", KeyAction::Push("cos(")),
                ("tan", KeyAction::Push("tan(")),
                ("ln", KeyAction::Push("ln(")),
                ("log", KeyAction::Push("log(")),
            ],
            vec![
                ("asin", KeyAction::Push("asin(")),
                ("acos", KeyAction::Push("acos(")),
                ("atan", KeyAction::Push("atan(")),
                ("\u{221a}", KeyAction::Push("sqrt(")),
                ("\u{3c0}", KeyAction::Push("\u{3c0}")),
            ],
            vec![
                ("^", KeyAction::Push("^")),
                ("x\u{00b2}", KeyAction::Push("^2")),
                ("!", KeyAction::Push("!")),
                ("1/x", KeyAction::Push("1/(")),
                ("\u{00b1}", KeyAction::Negate),
            ],
        ];
        let mut sci_func_rows: Vec<Div> = Vec::new();
        for (ri, row) in sci_layout.iter().enumerate() {
            let mut buttons: Vec<Stateful<Div>> = Vec::new();
            for (label, action) in row {
                let action = action.clone();
                buttons.push(
                    div()
                        .id(SharedString::from(format!("scikey-{ri}-{label}")))
                        .flex_1()
                        .h(px(36.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .cursor_pointer()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(c_btn)
                        .text_color(c_text)
                        .border_1()
                        .border_color(c_border)
                        .hover(|s| s.bg(c_hover).border_color(c_accent_hsla))
                        .active(|s| s.bg(c_accent_hover))
                        .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                            this.apply(&action);
                            cx.notify();
                        }))
                        .child(*label),
                );
            }
            sci_func_rows.push(div().flex().w_full().gap_1().children(buttons));
        }
        let sci_funcs = div()
            .flex()
            .flex_col()
            .w_full()
            .gap_1()
            .children(sci_func_rows);

        // --- converter mini keypad (mouse entry for the amount) ---
        let conv_layout: Vec<Vec<(&'static str, KeyAction)>> = vec![
            vec![
                ("7", KeyAction::Push("7")),
                ("8", KeyAction::Push("8")),
                ("9", KeyAction::Push("9")),
            ],
            vec![
                ("4", KeyAction::Push("4")),
                ("5", KeyAction::Push("5")),
                ("6", KeyAction::Push("6")),
            ],
            vec![
                ("1", KeyAction::Push("1")),
                ("2", KeyAction::Push("2")),
                ("3", KeyAction::Push("3")),
            ],
            vec![
                (".", KeyAction::Push(".")),
                ("0", KeyAction::Push("0")),
                ("←", KeyAction::Back),
            ],
            vec![("C", KeyAction::Clear), ("%", KeyAction::Push("%"))],
        ];
        let mut conv_keypad_rows: Vec<Div> = Vec::new();
        for (ri, row) in conv_layout.iter().enumerate() {
            let mut buttons: Vec<Stateful<Div>> = Vec::new();
            for (label, action) in row {
                let action = action.clone();
                let is_action = matches!(action, KeyAction::Back | KeyAction::Clear);
                buttons.push(
                    div()
                        .id(SharedString::from(format!("convkey-{ri}-{label}")))
                        .flex_1()
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .cursor_pointer()
                        .text_color(if is_action {
                            c_sub
                        } else {
                            c_text
                        })
                        .bg(c_btn)
                        .border_1()
                        .border_color(c_border)
                        .hover(|s| {
                            s.border_color(c_accent_hsla)
                        })
                        .active(|s| s.bg(c_accent_hover))
                        .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                            this.apply_conv(&action);
                            cx.notify();
                        }))
                        .child(*label),
                );
            }
            conv_keypad_rows.push(div().flex().w_full().gap_1().children(buttons));
        }
        let conv_keypad = div()
            .flex()
            .flex_col()
            .w_full()
            .gap_1()
            .h(px(184.0))
            .children(conv_keypad_rows);

        let conv_display = if self.conv_expr.is_empty() {
            "0".to_string()
        } else {
            self.conv_expr.clone()
        };
        let calc_display = if self.calc_expr.is_empty() {
            "0".to_string()
        } else {
            self.calc_expr.clone()
        };
        let calc_copy_text = self.eval_app_expr(&self.calc_expr, true)
            .map(format_result)
            .unwrap_or_else(|_| calc_display.clone());
        let calc_copied = self
            .copy_flash
            .as_ref()
            .map(|(c, t)| c == "CALC" && t.elapsed() < Duration::from_millis(1300))
            .unwrap_or(false);
        let conv_copy_text = self
            .amount()
            .map(format_result)
            .unwrap_or_else(|| conv_display.clone());
        let conv_copied = self
            .copy_flash
            .as_ref()
            .map(|(c, t)| c == "CONV" && t.elapsed() < Duration::from_millis(1300))
            .unwrap_or(false);
        let sci_display = if self.sci_expr.is_empty() {
            "0".to_string()
        } else {
            self.sci_expr.clone()
        };
        let sci_copy_text = self
            .eval_app_expr(&self.sci_expr, self.sci_degrees)
            .map(format_result)
            .unwrap_or_else(|_| sci_display.clone());
        let sci_copied = self
            .copy_flash
            .as_ref()
            .map(|(c, t)| c == "SCI" && t.elapsed() < Duration::from_millis(1300))
            .unwrap_or(false);


        // --- tab bar ---
        let mut tab_buttons: Vec<Stateful<Div>> = Vec::new();
        for (label, tab) in [
            (self.t("Converter"), Tab::Converter),
            (self.t("Calculator"), Tab::Calculator),
            (self.t("Scientific"), Tab::Scientific),
        ] {
            let active = self.page == Page::Tabs && self.tab == tab;
            let btn = div()
                .id(SharedString::from(format!("tab-{label}")))
                .px_3()
                .py(px(6.0))
                .rounded_md()
                .cursor_pointer()
                .font_weight(FontWeight::SEMIBOLD)
                .bg(if active {
                    c_accent
                } else {
                    c_btn
                })
                .text_color(if active { rgb(0xffffff) } else { c_text })
                .border_1()
                .border_color(c_border)
                .hover(move |s| {
                    s.bg(if active { c_accent_hover } else { c_hover })
                        .border_color(c_accent_hsla)
                        
                })
                .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                    this.tab = tab;
                    this.page = Page::Tabs;
                    this.close_picker(cx);
                    this.picker_mounted = false;
                    this.save_settings();
                    cx.notify();
                }))
                .child(label);
            tab_buttons.push(btn);
        }

        let info_active = self.page == Page::About || self.update_tag.is_some();
        let gear_active = self.page == Page::Settings;

        let info_btn = div()
            .id("btn-about")
            .w(px(34.0))
            .h(px(34.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(if self.page == Page::About || self.update_tag.is_some() {
                rgb(0xffffff)
            } else {
                c_text
            })
            .bg(if info_active {
                c_accent
            } else {
                c_btn
            })
            .border_1()
            .border_color(c_border)
            .hover(move |s| {
                s.bg(if info_active {
                    c_accent_hover
                } else {
                    c_hover
                })
                .border_color(c_accent_hsla)
                
            })
            .on_click(cx.listener(|this, _ev: &ClickEvent, _w, cx| {
                this.page = Page::About;
                this.show_picker = false;
                this.picker_mounted = false;
                cx.notify();
            }))
            .child("i");

        let gear_btn = div()
            .id("btn-settings")
            .w(px(34.0))
            .h(px(34.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .text_color(if self.page == Page::Settings {
                rgb(0xffffff)
            } else {
                c_text
            })
            .bg(if gear_active {
                c_accent
            } else {
                c_btn
            })
            .border_1()
            .border_color(c_border)
            .hover(move |s| {
                s.bg(if gear_active {
                    c_accent_hover
                } else {
                    c_hover
                })
                .border_color(c_accent_hsla)
                
            })
            .on_click(cx.listener(|this, _ev: &ClickEvent, _w, cx| {
                this.page = Page::Settings;
                this.show_picker = false;
                this.picker_mounted = false;
                cx.notify();
            }))
            .child(div().child("⚙︎"));

        let tabbar = div()
            .flex()
             
            .w_full()
            .items_center()
            .gap_2()
            .child(div().flex_1())
            .child(div().flex().gap_2().children(tab_buttons))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .justify_end()
                    .gap_2()
                    .child(info_btn)
                    .child(gear_btn),
            );

        // --- settings rows ---
        let mut settings_rows: Vec<Div> = Vec::new();
        {
            let row = div()
                .flex()
                .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .rounded_md()
                .bg(c_panel)
                .p_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .when(self.lang.is_rtl(), |this| this.text_right())
                        .child(div().child(self.t("Theme")))
                        .child(
                            div()
                                .text_sm()
                                .text_color(c_sub)
                                .when(self.lang.is_rtl(), |this| this.text_base())
                                .child(self.t("System follows the Windows appearance")),
                        ),
                )
                .child(
                    div()
                        .id("set-theme")
                        .px_3()
                        .py(px(6.0))
                        .rounded_md()
                        .cursor_pointer()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(c_btn)
                        .text_color(c_text)
                        .hover(|s| s.bg(c_hover))
                        .on_click(cx.listener(|this, _ev: &ClickEvent, w, cx| {
                            let idx = ThemeMode::ALL
                                .iter()
                                .position(|t| *t == this.theme)
                                .unwrap_or(0);
                            this.theme = ThemeMode::ALL[(idx + 1) % ThemeMode::ALL.len()];
                            let d = match this.theme {
                                ThemeMode::Dark => true,
                                ThemeMode::Light => false,
                                ThemeMode::System => this.system_dark,
                            };
                            set_dark_titlebar(w, d);
                            this.save_settings();
                            cx.notify();
                        }))
                        .child(match self.theme {
                            ThemeMode::System => self.t("System"),
                            ThemeMode::Dark => self.t("Dark"),
                            ThemeMode::Light => self.t("Light"),
                        }),
                );
            settings_rows.push(row);
        }
        {
            let row = div()
                .flex()
                .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .rounded_md()
                .bg(c_panel)
                .p_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .when(self.lang.is_rtl(), |this| this.text_right())
                        .child(div().child(self.t("Accent color")))
                        .child(
                            div()
                                .text_sm()
                                .text_color(c_sub)
                                .when(self.lang.is_rtl(), |this| this.text_base())
                                .child(self.t("Selection and primary buttons")),
                        ),
                )
                .child(
                    div()
                        .id("set-accent")
                        .px_3()
                        .py(px(6.0))
                        .rounded_md()
                        .cursor_pointer()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(c_btn)
                        .text_color(c_text)
                        .hover(|s| s.bg(c_hover))
                        .on_click(cx.listener(|this, _ev: &ClickEvent, _w, cx| {
                            let idx = Accent::ALL
                                .iter()
                                .position(|a| *a == this.accent)
                                .unwrap_or(0);
                            this.accent = Accent::ALL[(idx + 1) % Accent::ALL.len()];
                            this.save_settings();
                            cx.notify();
                        }))
                        .child(match self.accent {
                            Accent::Blue => self.t("Blue"),
                            Accent::Rust => self.t("Rust"),
                            Accent::Green => self.t("Green"),
                            Accent::Violet => self.t("Violet"),
                        }),
                );
            settings_rows.push(row);
        }
        {
            let row = div()
                .flex()
                 
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .rounded_md()
                .bg(c_panel)
                .p_3()
                .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .when(self.lang.is_rtl(), |this| this.text_right())
                        .child(
                            div()
                                 
                                .child(self.t("Default base currency")),
                        )
                        .child(
                            div()
                                 
                                .text_sm()
                                .text_color(c_sub)
                                .when(self.lang.is_rtl(), |this| this.text_base())
                                .child(self.t("Or click a row on the Converter tab")),
                        ),
                )
                .child(
                    div()
                        .id("set-base")
                        .px_3()
                        .py(px(6.0))
                        .rounded_md()
                        .cursor_pointer()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(c_btn)
                        .text_color(c_text)
                        .hover(|s| s.bg(c_hover))
                        .on_click(cx.listener(|this, _ev: &ClickEvent, _w, cx| {
                                                    if this.show_picker {
                            this.close_picker(cx);
                        } else if !matches!(this.picker_closed_at, Some(t) if t.elapsed() < Duration::from_millis(300)) {
                            this.open_picker();
                        }
                            cx.notify();
                        }))
                        .child(format!("{} ▾", self.from)),
                );
            settings_rows.push(row);
        }
        {
            let row = div()
                .flex()
                .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .rounded_md()
                .bg(c_panel)
                .p_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .when(self.lang.is_rtl(), |this| this.text_right())
                        .child(div().child(self.t("Language")))
                        .child(
                            div()
                                .text_sm()
                                .text_color(c_sub)
                                .when(self.lang.is_rtl(), |this| this.text_right())
                                .child(self.t("Interface language")),
                        ),
                )
                .child(
                    div()
                        .id("set-language")
                        .px_3()
                        .py(px(6.0))
                        .rounded_md()
                        .cursor_pointer()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(c_btn)
                        .text_color(c_text)
                        .hover(|s| s.bg(c_hover))
                        .on_click(cx.listener(|this, _ev: &ClickEvent, _w, cx| {
                            let idx = Lang::ALL
                                .iter()
                                .position(|l| *l == this.lang)
                                .unwrap_or(0);
                            this.lang = Lang::ALL[(idx + 1) % Lang::ALL.len()];
                            this.save_settings();
                            cx.notify();
                        }))
                        .child(self.lang.endonym()),
                );
            settings_rows.push(row);
        }
        let mut toggles: Vec<(&str, &str, &str, bool)> = vec![
            (
                "animations",
                self.t("Animations"),
                "",
                self.animations,
            ),
            (
                "all",
                self.t("All currencies"),
                self.t("Off shows only the pinned shortlist (majors + Middle East)"),
                self.show_all,
            ),
            (
                "trim",
                self.t("Trim trailing zeros"),
                self.t("Show 12.5 instead of 12.50"),
                self.trim_zeros,
            ),
            (
                "window",
                self.t("Remember window"),
                self.t("Reopen on the same tab and window position"),
                self.remember_window,
            ),
            (
                "autoupdate",
                self.t("Auto update"),
                self.t("Download and install new versions automatically"),
                self.auto_update,
            ),
            (
                "liverates",
                self.t("Live rates"),
                self.t("Refresh exchange rates online on launch; bundled snapshot when offline"),
                self.live_rates,
            ),
        ];
        if cfg!(target_os = "linux") {
            toggles.push((
                "titlebar",
                self.t("Window controls"),
                self.t("Draw minimize and close buttons in the app"),
                self.custom_titlebar,
            ));
        }
        for (key, label, sub, on) in toggles {
            let row = div()
                .flex()
                .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                 
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .rounded_md()
                .bg(c_panel)
                .p_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(div().when(self.lang.is_rtl(), |this| this.text_right()).child(label))
                        .when(!sub.is_empty(), |this| this.child(div()
                                 
                                .text_sm()
                                .text_color(c_sub)
                                .when(self.lang.is_rtl(), |this| this.text_base())
                                .when(self.lang.is_rtl(), |this| this.text_right())
                                .child(sub),
                        )),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("toggle-{key}")))
                        .px_3()
                        .py(px(6.0))
                        .rounded_md()
                        .cursor_pointer()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(if on { c_accent } else { c_btn })
                        .text_color(if on { rgb(0xffffff) } else { c_text })
                        .hover(|s| s.bg(c_accent_hover))
                        .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                            match key {
                                "animations" => this.animations = !this.animations,
                                "all" => this.show_all = !this.show_all,
                                "window" => this.remember_window = !this.remember_window,
                                "autoupdate" => this.auto_update = !this.auto_update,
                                "liverates" => {
                                    this.live_rates = !this.live_rates;
                                    if this.live_rates {
                                        this.spawn_rates_refresh(cx);
                                    }
                                }
                                "titlebar" => this.custom_titlebar = !this.custom_titlebar,
                                _ => this.trim_zeros = !this.trim_zeros,
                            }
                            if key == "autoupdate"
                                && this.auto_update
                                && this.update_tag.is_some()
                            {
                                this.spawn_download(cx);
                            }
                            this.save_settings();
                            cx.notify();
                        }))
                        .child(if on { self.t("ON") } else { self.t("OFF") }),
                );
            settings_rows.push(row);
        }

        // --- currency picker rows (built per tab, anchored in that tab) ---
        let make_picker_rows = |cx: &mut Context<Self>| -> Vec<Stateful<Div>> {
            let mut picker_rows: Vec<Stateful<Div>> = Vec::with_capacity(RATES_PER_EUR.len());
            let effective_rates = self.effective_rates();
            for (code, rate) in &effective_rates {
                let code: &'static str = code;
                let is_base = self.from == code;
                let region = region_for(code);
                if self.picker_region != RegionFilter::All
                    && region != self.picker_region.as_str()
                {
                    continue;
                }
                if !self.picker_query.is_empty()
                    && !code.contains(&self.picker_query.to_ascii_uppercase())
                    && !region
                        .to_lowercase()
                        .contains(&self.picker_query.to_lowercase())
                {
                    continue;
                }
                let fc_hsla: Hsla = flag_color(code).into();
                let row = div()
                    .id(SharedString::from(format!("picker-{code}")))
                    .flex()
                     
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py(px(8.0))
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if is_base {
                        c_row_sel
                    } else {
                        c_panel
                    })
                    .border_1()
                    .border_color(c_border)
                    .border_l_2()
                    .border_color(if is_base {
                        c_accent_hsla
                    } else {
                        c_border
                    })
                    .hover(move |s| {
                        s.bg(c_hover).border_color(fc_hsla)
                    })
                    .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                        this.from = code.to_string();
                        this.conv_gen = this.conv_gen.wrapping_add(1);
                        this.close_picker(cx);
                        this.save_settings();
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w(px(26.0))
                            .h(px(19.0))
                            .rounded_sm()
                            .overflow_hidden()
                            .bg(c_panel2)
                            .border_1()
                            .border_color(c_border)
                            .child(
                                img(SharedString::from(format!("flags/{code}.png")))
                                    .w_full()
                                    .h_full()
                                    .object_fit(ObjectFit::Cover),
                            ),
                    )
                    .child(
                        div()
                            .ml_2()
                            .font_weight(if is_base {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(c_text)
                            .child(code.to_string()),
                    )
                    .child(
                        div()
                            .ml_1()
                            .text_sm()
                            .text_color(c_sub)
                            .child(currency_symbol(code)),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_sm()
                            .text_color(c_sub)
                            .child(format_result(*rate)),
                    );
                picker_rows.push(row);
            }
            picker_rows
        };

        let anim = self.animations;

        let picker_opening = self.show_picker;

        // --- picker region chips ---
        let mut chips: Vec<Stateful<Div>> = Vec::new();
        for region in RegionFilter::ALL {
            let active = self.picker_region == region;
            chips.push(
                div()
                    .id(SharedString::from(format!(
                        "picker-region-{}",
                        region.as_str()
                    )))
                    .px_2()
                    .py(px(4.0))
                    .rounded_full()
                    .cursor_pointer()
                    .text_sm()
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .bg(if active {
                        c_accent
                    } else {
                        c_btn
                    })
                    .hover(|s| s.bg(c_hover))
                    .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                        this.picker_region = region;
                        cx.notify();
                    }))
                    .child(self.t(region.as_str())),
            );
        }

        let effective_tab = if self.page == Page::Settings {
            Tab::Settings
        } else {
            self.tab
        };

        let about_content = {
            let mut about_rows: Vec<Div> = Vec::new();
            for (k, v) in [
                (self.t("Version").to_string(), env!("CARGO_PKG_VERSION").to_string()),
                (
                    self.t("Rates snapshot").to_string(),
                    format!(
                        "{} · {} {}",
                        self.rates_date,
                        RATES_PER_EUR.len(),
                        self.t("currencies")
                    ),
                ),
            ] {
                about_rows.push(
                    div()
                        .flex()
                        .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .rounded_md()
                        .bg(c_panel)
                        .p_3()
                        .child(div().child(k))
                        .child(div().text_color(c_sub).child(v)),
                );
            }
            div()
                .id("about-page")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .gap_2()
                .overflow_y_scroll()
                .track_scroll(&self.about_scroll)
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.t("About")),
                )
                .child(
                    div()
                        .rounded_md()
                        .bg(c_panel)
                        .p_3()
                        .child(
                            div()
                                .text_sm()
                                .text_color(c_sub)
                                .when(self.lang.is_rtl(), |this| this.text_right())
                                .child(
                                    self.t("Offline calculator and currency converter for Windows and Linux. No account and no internet needed."),
                                ),
                        ),
                )
                .children(about_rows)
                .child(
                    div()
                        .flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .rounded_md()
                        .bg(c_panel)
                        .p_3()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(div().child(self.t("Updates")))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(c_sub)
                                        .child(self.update_status.clone()),
                                ),
                        )
                        .child(
                            div()
                                .id("about-update")
                                .px_3()
                                .py(px(6.0))
                                .rounded_md()
                                .cursor_pointer()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0xffffff))
                                .bg(c_accent)
                                .hover(|s| s.bg(c_accent_hover))
                                .on_click(cx.listener(|this, _ev: &ClickEvent, _w, cx| {
                                    if this.update_tag.is_some() {
                                        if this.auto_update {
                                            this.spawn_download(cx);
                                        } else {
                                            cx.open_url(
                                                "https://github.com/El3ubid/fxcalc/releases/latest",
                                            );
                                        }
                                        return;
                                    }
                                    if this.update_status == this.t("Checking…")
                                        || this.update_status == this.t("Downloading update…")
                                    {
                                        return;
                                    }
                                    this.update_status = this.t("Checking…").to_string();
                                    cx.notify();
                                    this.spawn_update_check(cx);
                                }))
                                .child(
                                    if self.update_status == self.t("Checking…") {
                                        self.t("Checking…")
                                    } else if self.update_tag.is_some() && self.auto_update {
                                        self.t("Update")
                                    } else if self.update_tag.is_some() {
                                        self.t("Download")
                                    } else {
                                        self.t("Check")
                                    },
                                ),
                        ),
                )
                .child(
                    div()
                        .id("about-github")
                        .flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .rounded_md()
                        .bg(c_panel)
                        .p_3()
                        .cursor_pointer()
                        .hover(|s| s.bg(c_hover))
                        .on_click(cx.listener(|_this, _ev: &ClickEvent, _w, cx| {
                            cx.open_url("https://github.com/El3ubid/fxcalc");
                        }))
                        .child(div().child("GitHub"))
                        .child(
                            div()
                                .text_color(c_accent_text)
                                .child("github.com/El3ubid/fxcalc ↗"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .w_full()
                        .rounded_md()
                        .bg(c_panel)
                        .p_3()
                        .child(div().child(self.t("What's new")))
                        .children(
                            CHANGELOG
                                .iter()
                                .map(|(ver, en, _ar)| {
                                    let text = self.t(en);
                                    div()
                                        .text_sm()
                                        .text_color(c_sub)
                                .when(self.lang.is_rtl(), |this| this.text_right())
                                        .child(format!("{ver} — {text}"))
                                })
                                .collect::<Vec<_>>(),
                        ),
                )
                
        };

        let content = match effective_tab {
            Tab::Converter => {
                let picker_rows = make_picker_rows(cx);
                let picker_count = picker_rows.len() as f32;
                let picker_viewport = 198.0;
                let picker_content_h = picker_count * 39.0;
                let picker_thumb_h = if picker_content_h <= picker_viewport {
                    picker_viewport
                } else {
                    (picker_viewport * picker_viewport / picker_content_h)
                        .clamp(24.0, picker_viewport)
                };
                let picker_max_off = (picker_content_h - picker_viewport).max(1.0);
                let picker_off =
                    -f32::from(self.picker_scroll.offset().y).clamp(0.0, picker_max_off);
                let picker_thumb_top =
                    picker_off / picker_max_off * (picker_viewport - picker_thumb_h);
                div()
                    .id("converter-tab")
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .w_full()
                            .gap_1()
                            .rounded_lg()
                            .bg(c_panel)
                            .p_3()
                            .child(
                                div()
                                    .flex()
                                     
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                                    .child(
                                        div()
                                            .id("from-btn")
                                            .px_2()
                                            .py(px(2.0))
                                            .rounded_md()
                                            .cursor_pointer()
                                            .hover(|s| s.bg(c_hover))
                                            .on_click(cx.listener(
                                                |this, _ev: &ClickEvent, _w, cx| {
                                                                            if this.show_picker {
                            this.close_picker(cx);
                        } else if !matches!(this.picker_closed_at, Some(t) if t.elapsed() < Duration::from_millis(300)) {
                            this.open_picker();
                        }
                                                    cx.notify();
                                                },
                                            ))
                                            .child(
                                                div()
                                                    .text_lg()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(c_accent_text)
                                                    .child(format!("{} ▾", self.from)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .pr_1()
                                            .text_sm()
                                            .text_color(c_sub)
                                            .child(format!(
                                    "{} · {}",
                                    self.t("Rates"),
                                    rate_date_label(&self.rates_date, self.lang)
                                )),
                                    )
                             )
                            .child(
                                div()
                                    .id("conv-display-copy")
                                    .w_full()
                                    .cursor_pointer()
                                    .hover(|s| s.text_color(c_accent_text))
                                    .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                                        cx.stop_propagation();
                                        this.copy_value("CONV", conv_copy_text.clone(), cx);
                                    }))
                                    .text_3xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(if conv_copied {
                                        format!("✓ {conv_display}")
                                    } else {
                                        conv_display
                                    })
                                    .with_animation(
                                        SharedString::from(format!(
                                            "conv-eq-{}",
                                            self.conv_gen
                                        )),
                                        Animation::new(Duration::from_millis(180))
                                            .with_easing(ease_out_quint()),
                                        move |div, progress| {
                                            div.opacity(if anim { progress } else { 1.0 })
                                        },
                                    ),
                            ),
                    )
                    .child(conv_keypad)
                    .child(board)
                    .when(self.picker_mounted, |this| {
                        this.child(
                            div()
                                .id("picker-catcher-converter")
                                .absolute()
                                .top(px(104.0))
                                .left_0()
                                .right_0()
                                .bottom_0()
                                .bg(hsla(0.0, 0.0, 0.0, 0.0))
                                .on_mouse_down(MouseButton::Left, cx.listener(
                                    |this, _ev: &MouseDownEvent, _w, cx| {
                                        this.close_picker(cx);
                                        cx.notify();
                                    },
                                )),
                        )
                    })
                    .when(self.picker_mounted, |this| {
                        this.child(
                            div()
                                .absolute()
                                .occlude()
                                .top(px(12.0))
                                .when(!self.lang.is_rtl(), |this| this.left(px(88.0)))
                                .when(self.lang.is_rtl(), |this| this.right(px(88.0)))
                                .w(px(240.0))
                                .h(px(320.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .rounded_md()
                                .bg(c_panel2)
                                .border_1()
                                .border_color(c_border)
                                .shadow_lg()
                                .p_2()
                                /* menu is only the scrolling list */
                                .child(
                                    div()
                                        .id("picker-scroll-converter")
                                        .flex()
                                        .flex_col()
                                        .flex_1()
                                        .min_h_0()
                                        .gap_1()
                                        .overflow_y_scroll()
                                        .track_scroll(&self.picker_scroll)
                                        .on_scroll_wheel(cx.listener(
                                            |_this, _ev: &ScrollWheelEvent, _w, cx| {
                                                cx.notify();
                                            },
                                        ))
                                        .child(
                                            div()
                                                .id("picker-search")
                                                .w_full()
                                                .rounded_md()
                                                .bg(c_panel)
                                                .border_1()
                                                .border_color(c_accent_hsla)
                                                .cursor_pointer()
                                                .on_click(cx.listener(
                                                    |_this, _ev: &ClickEvent, _w, cx| {
                                                        cx.notify();
                                                    },
                                                ))
                                                .px_3()
                                                .py(px(7.0))
                                                .text_sm()
                                                .text_color(if self.picker_query.is_empty() {
                                                    c_sub
                                                } else {
                                                    c_text
                                                })
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_1()
                                                        .child(
                                                            div().child(
                                                                if self.picker_query.is_empty() {
                                                                    self.t("Search")
                                                                        .to_string()
                                                                } else {
                                                                    self.picker_query.clone()
                                                                },
                                                            ),
                                                        )
                                                        .child(
                                                            div()
                                                                .w(px(3.0))
                                                                .h(px(18.0))
                                                                .bg(c_accent_text)
                                                                .with_animation(
                                                                    "picker-cursor-blink",
                                                                    Animation::new(
                                                                        Duration::from_millis(530),
                                                                    )
                                                                    .repeat(),
                                                                    move |div, progress| {
                                                                        div.opacity(
                                                                            if anim
                                                                                && progress >= 0.5
                                                                            {
                                                                                0.0
                                                                            } else {
                                                                                1.0
                                                                            },
                                                                        )
                                                                    },
                                                                ),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                                                .gap_1()
                                                .w_full()
                                                .children(chips),
                                        )
                                        .children(picker_rows),
                                )
 
 
                                .with_animation(
                                    SharedString::from(format!(
                                        "picker-converter-{}-{}",
                                        if picker_opening { "in" } else { "out" },
                                        self.picker_gen
                                    )),
                                    Animation::new(Duration::from_millis(180))
                                        .with_easing(ease_out_quint()),
                                    move |div, progress| {
                                        let t = if !anim {
                                            1.0
                                        } else if picker_opening {
                                            progress
                                        } else {
                                            1.0 - progress
                                        };
                                        div.opacity(t)
                                    },
                                ),
                        )
                    })
            }
            Tab::Calculator => div()
                .id("calculator-tab")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .gap_2()
                .child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .bg(c_panel)
                        .p_3()
                        .child(
                            div()
                                .id("calc-display-copy")
                                .w_full()
                                .cursor_pointer()
                                .rounded_sm()
                                .hover(|s| s.text_color(c_accent_text))
                                .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                                    cx.stop_propagation();
                                    this.copy_value("CALC", calc_copy_text.clone(), cx);
                                }))
                                .text_3xl()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(if calc_copied {
                                    format!("✓ {calc_display}")
                                } else {
                                    calc_display
                                })
                                .with_animation(
                                    SharedString::from(format!(
                                        "calc-eq-{}",
                                        self.calc_gen
                                    )),
                                    Animation::new(Duration::from_millis(180))
                                        .with_easing(ease_out_quint()),
                                    move |div, progress| {
                                        div.opacity(if anim { progress } else { 1.0 })
                                    },
                                ),
                        ),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(c_sub)
                        .child("100 USD in EUR"),
                )
                .child(keypad),
            Tab::Scientific => div()
                .id("scientific-tab")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .gap_2()
                .child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .bg(c_panel)
                        .p_3()
                        .child(
                            div()
                                .id("sci-display-copy")
                                .w_full()
                                .cursor_pointer()
                                .rounded_sm()
                                .hover(|s| s.text_color(c_accent_text))
                                .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                                    cx.stop_propagation();
                                    this.copy_value("SCI", sci_copy_text.clone(), cx);
                                }))
                                .text_3xl()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(if sci_copied {
                                    format!("\u{2713} {sci_display}")
                                } else {
                                    sci_display
                                })
                                .with_animation(
                                    SharedString::from(format!("sci-eq-{}", self.sci_gen)),
                                    Animation::new(Duration::from_millis(180))
                                        .with_easing(ease_out_quint()),
                                    move |div, progress| {
                                        div.opacity(if anim { progress } else { 1.0 })
                                    },
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .id("sci-mode")
                                .px_3()
                                .py(px(4.0))
                                .rounded_md()
                                .cursor_pointer()
                                .font_weight(FontWeight::SEMIBOLD)
                                .bg(c_btn)
                                .text_color(c_text)
                                .border_1()
                                .border_color(c_border)
                                .hover(|s| s.bg(c_hover))
                                .on_click(cx.listener(|this, _ev: &ClickEvent, _w, cx| {
                                    this.sci_degrees = !this.sci_degrees;
                                    cx.notify();
                                }))
                                .child(if self.sci_degrees { "Deg" } else { "Rad" }),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(c_sub)
                                .child("100 USD in EUR"),
                        ),
                )
                .child(sci_funcs)
                .child(keypad),
            Tab::Settings => {
                let picker_rows = make_picker_rows(cx);
                let picker_count = picker_rows.len() as f32;
                let picker_viewport = 198.0;
                let picker_content_h = picker_count * 39.0;
                let picker_thumb_h = if picker_content_h <= picker_viewport {
                    picker_viewport
                } else {
                    (picker_viewport * picker_viewport / picker_content_h)
                        .clamp(24.0, picker_viewport)
                };
                let picker_max_off = (picker_content_h - picker_viewport).max(1.0);
                let picker_off =
                    -f32::from(self.picker_scroll.offset().y).clamp(0.0, picker_max_off);
                let picker_thumb_top =
                    picker_off / picker_max_off * (picker_viewport - picker_thumb_h);
                div()
                    .id("settings-tab")
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap_2()
                    .child(
                        div()
                             
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .when(self.lang.is_rtl(), |this| this.text_right())
                            .child(self.t("Settings")),
                    )
                    .child(
                        div()
                            .id("settings-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .gap_2()
                            .overflow_y_scroll()
                            .track_scroll(&self.settings_scroll)
                            .children(settings_rows),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pt_1()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(c_sub)
                                    .when(self.lang.is_rtl(), |this| this.text_right())
                                    .child(self.t("Ctrl+Tab tabs · Esc clear · click a rate to copy")),
                            )
                            .child({
                                let armed = self.reset_armed;
                                div()
                                    .id("reset-settings")
                                    .px_2()
                                    .py(px(4.0))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_sm()
                                    .text_color(if armed { c_accent_text } else { c_sub })
                                    .hover(move |s| s.bg(c_hover))
                                    .on_click(cx.listener(
                                        |this, _ev: &ClickEvent, _w, cx| {
                                            if this.reset_armed {
                                                this.reset_settings(cx);
                                                return;
                                            }
                                            this.reset_armed = true;
                                            cx.notify();
                                            cx.spawn(
                                                |entity: WeakEntity<State>,
                                                 cx: &mut AsyncApp| {
                                                    let mut cx = (*cx).clone();
                                                    async move {
                                                        cx.background_executor()
                                                            .timer(Duration::from_millis(
                                                                4000,
                                                            ))
                                                            .await;
                                                        let _ = entity.update(
                                                            &mut cx,
                                                            |this, cx| {
                                                                if this.reset_armed {
                                                                    this.reset_armed = false;
                                                                    cx.notify();
                                                                }
                                                            },
                                                        );
                                                    }
                                                },
                                            )
                                            .detach();
                                        },
                                    ))
                                    .child(if armed {
                                        self.t("Click again to reset")
                                    } else {
                                        self.t("Reset to defaults")
                                    })
                            }),
                    )
                    .when(self.picker_mounted, |this| {
                        this.child(
                            div()
                                .id("picker-catcher-settings")
                                .absolute()
                                .top(px(248.0))
                                .left_0()
                                .right_0()
                                .bottom_0()
                                .bg(hsla(0.0, 0.0, 0.0, 0.0))
                                .on_mouse_down(MouseButton::Left, cx.listener(
                                    |this, _ev: &MouseDownEvent, _w, cx| {
                                        this.close_picker(cx);
                                        cx.notify();
                                    },
                                )),
                        )
                    })
                    .when(self.picker_mounted, |this| {
                        this.child(
                            div()
                                .absolute()
                                .occlude()
                                .top(px(248.0))
                                .when(!self.lang.is_rtl(), |this| this.right_0())
                                .when(self.lang.is_rtl(), |this| this.left_0())
                                .w(px(240.0))
                                .h(px(320.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .rounded_md()
                                .bg(c_panel2)
                                .border_1()
                                .border_color(c_border)
                                .shadow_lg()
                                .p_2()
                                /* menu is only the scrolling list */
                                .child(
                                    div()
                                        .id("picker-scroll-settings")
                                        .flex()
                                        .flex_col()
                                        .flex_1()
                                        .min_h_0()
                                        .gap_1()
                                        .overflow_y_scroll()
                                        .track_scroll(&self.picker_scroll)
                                        .on_scroll_wheel(cx.listener(
                                            |_this, _ev: &ScrollWheelEvent, _w, cx| {
                                                cx.notify();
                                            },
                                        ))
                                        .child(
                                            div()
                                                .id("picker-search")
                                                .w_full()
                                                .rounded_md()
                                                .bg(c_panel)
                                                .border_1()
                                                .border_color(c_accent_hsla)
                                                .cursor_pointer()
                                                .on_click(cx.listener(
                                                    |_this, _ev: &ClickEvent, _w, cx| {
                                                        cx.notify();
                                                    },
                                                ))
                                                .px_3()
                                                .py(px(7.0))
                                                .text_sm()
                                                .text_color(if self.picker_query.is_empty() {
                                                    c_sub
                                                } else {
                                                    c_text
                                                })
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_1()
                                                        .child(
                                                            div().child(
                                                                if self.picker_query.is_empty() {
                                                                    self.t("Search")
                                                                        .to_string()
                                                                } else {
                                                                    self.picker_query.clone()
                                                                },
                                                            ),
                                                        )
                                                        .child(
                                                            div()
                                                                .w(px(3.0))
                                                                .h(px(18.0))
                                                                .bg(c_accent_text)
                                                                .with_animation(
                                                                    "picker-cursor-blink",
                                                                    Animation::new(
                                                                        Duration::from_millis(530),
                                                                    )
                                                                    .repeat(),
                                                                    move |div, progress| {
                                                                        div.opacity(
                                                                            if anim
                                                                                && progress >= 0.5
                                                                            {
                                                                                0.0
                                                                            } else {
                                                                                1.0
                                                                            },
                                                                        )
                                                                    },
                                                                ),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .when(self.lang.is_rtl(), |this| this.flex_row_reverse())
                                                .gap_1()
                                                .w_full()
                                                .children(chips),
                                        )
                                        .children(picker_rows),
                                )
 
 
                                .with_animation(
                                    SharedString::from(format!(
                                        "picker-settings-{}-{}",
                                        if picker_opening { "in" } else { "out" },
                                        self.picker_gen
                                    )),
                                    Animation::new(Duration::from_millis(180))
                                        .with_easing(ease_out_quint()),
                                    move |div, progress| {
                                        let t = if !anim {
                                            1.0
                                        } else if picker_opening {
                                            progress
                                        } else {
                                            1.0 - progress
                                        };
                                        div.opacity(t)
                                    },
                                ),
                        )
                    })
                    
            }
        };

        let content = if self.page == Page::About {
            about_content
        } else {
            content
        };

        let content = {
            let tab_name = match self.page {
                Page::About => "about",
                _ => match effective_tab {
                    Tab::Converter => "converter",
                    Tab::Calculator => "calculator",
                    Tab::Scientific => "scientific",
                    Tab::Settings => "settings",
                },
            };
            let anim = self.animations;
            content.with_animation(
                SharedString::from(format!("tab-content-{tab_name}")),
                Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()),
                move |div, progress| {
                    let t = if anim { progress } else { 1.0 };
                    div.opacity(t).mt(px((1.0 - t) * 3.0))
                },
            )
        };

        div()
            .id("root")
            .tab_index(0)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _w, cx| {
                let key = event.keystroke.key.as_str();
                match key {
                    "tab" if event.keystroke.modifiers.control => {
                        this.tab = match this.tab {
                            Tab::Converter => Tab::Calculator,
                            Tab::Calculator => Tab::Scientific,
                            Tab::Scientific => Tab::Settings,
                            Tab::Settings => Tab::Converter,
                        };
                        this.page = Page::Tabs;
                        this.save_settings();
                    }
                    _ if this.show_picker => {
                        match key {
                            "escape" => this.close_picker(cx),
                            "backspace" => {
                                this.picker_query.pop();
                            }
                            "enter" | "kp_enter" => {
                                if let Some((code, _)) =
                                    RATES_PER_EUR.iter().find(|(code, _)| {
                                        let region = region_for(code);
                                        (this.picker_region == RegionFilter::All
                                            || region == this.picker_region.as_str())
                                            && (this.picker_query.is_empty()
                                                || code.contains(
                                                    &this.picker_query.to_ascii_uppercase(),
                                                )
                                                || region.to_lowercase().contains(
                                                    &this.picker_query.to_lowercase(),
                                                ))
                                    })
                                {
                                    this.from = code.to_string();
                                    this.save_settings();
                                    this.close_picker(cx);
                                }
                            }
                            _ => {
                                let c = key.chars().next().unwrap_or('\0');
                                if key.len() == 1 && c.is_ascii_alphanumeric() {
                                    this.picker_query.push(c.to_ascii_uppercase());
                                } else {
                                    return;
                                }
                            }
                        }
                    }
                    _ => {
                        // Each tab has its own input: keys go to the active
                        // tab only. Calculator and Scientific also accept
                        // letters and space for unit expressions.
                        match key {
                            "backspace" => match this.tab {
                                Tab::Converter => {
                                    this.conv_expr.pop();
                                }
                                Tab::Calculator => {
                                    this.calc_expr.pop();
                                }
                                Tab::Scientific => {
                                    this.sci_expr.pop();
                                }
                                Tab::Settings => return,
                            },
                            "enter" | "kp_enter" | "=" => {
                                let (tab, expr, degrees) = match this.tab {
                                    Tab::Converter => {
                                        (this.tab, this.conv_expr.clone(), true)
                                    }
                                    Tab::Calculator => {
                                        (this.tab, this.calc_expr.clone(), true)
                                    }
                                    Tab::Scientific => (
                                        this.tab,
                                        this.sci_expr.clone(),
                                        this.sci_degrees,
                                    ),
                                    Tab::Settings => return,
                                };
                                let evaluated = if tab == Tab::Converter {
                                    eval_expression(&expr)
                                } else {
                                    this.eval_app_expr(&expr, degrees)
                                };
                                if let Ok(v) = evaluated {
                                    let text = format_result(v);
                                    match tab {
                                        Tab::Converter => {
                                            this.conv_expr = text;
                                            this.conv_gen =
                                                this.conv_gen.wrapping_add(1);
                                        }
                                        Tab::Calculator => {
                                            this.calc_expr = text;
                                            this.calc_gen =
                                                this.calc_gen.wrapping_add(1);
                                        }
                                        Tab::Scientific => {
                                            this.sci_expr = text;
                                            this.sci_gen =
                                                this.sci_gen.wrapping_add(1);
                                        }
                                        Tab::Settings => {}
                                    }
                                }
                            }
                            "escape" => match this.tab {
                                Tab::Converter => this.conv_expr.clear(),
                                Tab::Calculator => this.calc_expr.clear(),
                                Tab::Scientific => this.sci_expr.clear(),
                                Tab::Settings => return,
                            },
                            "space"
                                if matches!(
                                    this.tab,
                                    Tab::Calculator | Tab::Scientific
                                ) =>
                            {
                                match this.tab {
                                    Tab::Calculator => this.calc_expr.push(' '),
                                    Tab::Scientific => this.sci_expr.push(' '),
                                    _ => {}
                                }
                            }
                            _ => {
                                let c = key.chars().next().unwrap_or('\0');
                                let letters_ok = matches!(
                                    this.tab,
                                    Tab::Calculator | Tab::Scientific
                                );
                                if key.len() == 1
                                    && (c.is_ascii_digit()
                                        || (c.is_ascii_alphabetic() && letters_ok)
                                        || matches!(
                                            c,
                                            '.' | '+' | '-' | '*' | '/' | '%' | '('
                                                | ')' | '^' | '!'
                                        ))
                                {
                                    match this.tab {
                                        Tab::Converter => {
                                            State::push_key(&mut this.conv_expr, key)
                                        }
                                        Tab::Calculator => {
                                            State::push_key(&mut this.calc_expr, key)
                                        }
                                        Tab::Scientific => {
                                            State::push_key(&mut this.sci_expr, key)
                                        }
                                        Tab::Settings => return,
                                    }
                                } else {
                                    return;
                                }
                            }
                        }
                    }
                }
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if !this.show_picker {
                        return;
                    }
                    let x = f32::from(event.position.x);
                    let y = f32::from(event.position.y);
                    let win_w = f32::from(window.bounds().size.width);
                    let (px0, py0, px1, py1, bx0, by0, bx1, by1) = match this.page {
                        Page::Settings => (
                            win_w - 256.0,
                            308.0,
                            win_w - 4.0,
                            628.0,
                            win_w - 112.0,
                            240.0,
                            win_w - 28.0,
                            304.0,
                        ),
                        _ => (104.0, 72.0, 348.0, 392.0, 28.0, 72.0, 104.0, 104.0),
                    };
                    let inside = |x0: f32, y0: f32, x1: f32, y1: f32| {
                        x >= x0 && x <= x1 && y >= y0 && y <= y1
                    };
                    if inside(px0, py0, px1, py1) || inside(bx0, by0, bx1, by1) {
                        return;
                    }
                    this.close_picker(cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _w, cx| {
                    this.board_drag = None;
                    this.picker_drag = None;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(
                move |this, event: &MouseMoveEvent, _w, cx| {
                    if let Some((start_y, start_off)) = this.board_drag {
                        let dy = f32::from(event.position.y) - start_y;
                        let ratio = if board_viewport > board_thumb_h {
                            board_max_off / (board_viewport - board_thumb_h)
                        } else {
                            0.0
                        };
                        let new_off = (start_off + dy * ratio).clamp(0.0, board_max_off);
                        this.scroll.set_offset(point(px(0.0), px(-new_off)));
                        cx.notify();
                    } else if let Some((start_y, start_off)) = this.picker_drag {
                        let picker_viewport = 198.0;
                        let picker_count = RATES_PER_EUR
                            .iter()
                            .filter(|(code, _)| {
                                let region = region_for(code);
                                (this.picker_region == RegionFilter::All
                                    || region == this.picker_region.as_str())
                                    && (this.picker_query.is_empty()
                                        || code.contains(
                                            &this.picker_query.to_ascii_uppercase(),
                                        )
                                        || region
                                            .to_lowercase()
                                            .contains(&this.picker_query.to_lowercase()))
                            })
                            .count() as f32;
                        let picker_content_h = picker_count * 39.0;
                        let picker_thumb_h = if picker_content_h <= picker_viewport {
                            picker_viewport
                        } else {
                            (picker_viewport * picker_viewport / picker_content_h)
                                .clamp(24.0, picker_viewport)
                        };
                        let picker_max_off = (picker_content_h - picker_viewport).max(1.0);
                        let dy = f32::from(event.position.y) - start_y;
                        let ratio = if picker_viewport > picker_thumb_h {
                            picker_max_off / (picker_viewport - picker_thumb_h)
                        } else {
                            0.0
                        };
                        let new_off = (start_off + dy * ratio).clamp(0.0, picker_max_off);
                        this.picker_scroll.set_offset(point(px(0.0), px(-new_off)));
                        cx.notify();
                    }
                },
            ))
            .flex()
            .flex_col()
            .relative()
            .size_full()
            .bg(c_bg)
            .text_color(c_text)
            .font_family(match self.lang {
                Lang::Ar | Lang::Fa | Lang::Ur => "Noto Sans Arabic",
                _ => "Segoe UI Variable",
            })
            .pl_4()
            .pr_4()
            .pb_4()
            .pt(if csd { px(0.0) } else { px(16.0) })
            .gap_3()
            .children(titlebar)
            .child(tabbar)
            .child(content)
            .when(csd, |this| {
                // Client-side decorations: the compositor draws no frame to
                // grab, so invisible edge/corner strips handle resizing.
                this.child(
                    div()
                        .id("rz-left")
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(px(7.0))
                        .cursor_ew_resize()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_resize(ResizeEdge::Left);
                        }),
                )
                .child(
                    div()
                        .id("rz-right")
                        .absolute()
                        .right_0()
                        .top_0()
                        .bottom_0()
                        .w(px(7.0))
                        .cursor_ew_resize()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_resize(ResizeEdge::Right);
                        }),
                )
                .child(
                    div()
                        .id("rz-top")
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(7.0))
                        .cursor_ns_resize()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_resize(ResizeEdge::Top);
                        }),
                )
                .child(
                    div()
                        .id("rz-bottom")
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(7.0))
                        .cursor_ns_resize()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_resize(ResizeEdge::Bottom);
                        }),
                )
                .child(
                    div()
                        .id("rz-tl")
                        .absolute()
                        .top_0()
                        .left_0()
                        .w(px(14.0))
                        .h(px(14.0))
                        .cursor_nwse_resize()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_resize(ResizeEdge::TopLeft);
                        }),
                )
                .child(
                    div()
                        .id("rz-tr")
                        .absolute()
                        .top_0()
                        .right_0()
                        .w(px(14.0))
                        .h(px(14.0))
                        .cursor_nesw_resize()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_resize(ResizeEdge::TopRight);
                        }),
                )
                .child(
                    div()
                        .id("rz-bl")
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .w(px(14.0))
                        .h(px(14.0))
                        .cursor_nesw_resize()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_resize(ResizeEdge::BottomLeft);
                        }),
                )
                .child(
                    div()
                        .id("rz-br")
                        .absolute()
                        .bottom_0()
                        .right_0()
                        .w(px(14.0))
                        .h(px(14.0))
                        .cursor_nwse_resize()
                        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                            window.start_window_resize(ResizeEdge::BottomRight);
                        }),
                )
            })
    }
}

impl State {
    fn push_key(expr: &mut String, key: &str) {
        match key {
            "*" => expr.push('×'),
            "/" => expr.push('÷'),
            other => expr.push_str(other),
        }
    }
}

/// Ask DWM to render the native title bar in dark mode (attribute 20 =
/// DWMWA_USE_IMMERSIVE_DARK_MODE), keeping the standard caption buttons.
/// GPUI 0.2.2 does not expose its HWND, so find our own window by PID.
#[cfg(windows)]
fn set_dark_titlebar(_window: &mut Window, dark: bool) {
    use std::ffi::c_void;

    #[link(name = "dwmapi")]
    unsafe extern "C" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            attr: u32,
            pv_attr_value: *const c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    type EnumProc = unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32;

    #[link(name = "user32")]
    unsafe extern "C" {
        fn EnumWindows(callback: Option<EnumProc>, lparam: *mut c_void) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn GetCurrentProcessId() -> u32;
    }

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct CbParam {
        pid: u32,
        dark: i32,
    }

    unsafe extern "C" fn enum_cb(hwnd: *mut c_void, lparam: *mut c_void) -> i32 {
        let param = unsafe { *(lparam as *const CbParam) };
        let mut pid: u32 = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        if pid == param.pid {
            let dark: i32 = param.dark;
            unsafe {
                DwmSetWindowAttribute(
                    hwnd,
                    20,
                    &dark as *const i32 as *const c_void,
                    std::mem::size_of::<i32>() as u32,
                );
            }
            return 0; // stop enumerating
        }
        1
    }

    let param = CbParam {
        pid: unsafe { GetCurrentProcessId() },
        dark: if dark { 1 } else { 0 },
    };
    unsafe {
        EnumWindows(Some(enum_cb), &param as *const CbParam as *mut c_void);
    }
}

#[cfg(not(windows))]
fn set_dark_titlebar(_window: &mut Window, _dark: bool) {}

fn system_is_dark() -> bool {
    #[cfg(not(windows))]
    return true; // no registry on Linux; System theme defaults to dark
    #[allow(unreachable_code)]
    let mut cmd = std::process::Command::new("reg");
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: never flash a console
    let out = cmd
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .stdin(std::process::Stdio::null())
        .output();
    match out {
        Ok(o) => !String::from_utf8_lossy(&o.stdout).contains("0x1"),
        Err(_) => true,
    }
}

fn initial_dark() -> bool {
    if let Some(path) = settings_path() {
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    if k == "theme" {
                        return match v.trim() {
                            "light" => false,
                            "dark" => true,
                            _ => system_is_dark(),
                        };
                    }
                }
            }
        }
    }
    system_is_dark()
}

fn persisted_bounds() -> Option<Bounds<Pixels>> {
    let text = read_settings_text()?;
    let get = |k: &str| -> Option<String> {
        text.lines().find_map(|l| {
            let (kk, vv) = l.split_once('=')?;
            (kk == k).then(|| vv.trim().to_string())
        })
    };
    if get("remember").as_deref() == Some("false") {
        return None;
    }
    let parse = |k: &str| get(k).and_then(|v| v.parse::<f32>().ok());
    let (x, y, w, h) = (parse("win_x")?, parse("win_y")?, parse("win_w")?, parse("win_h")?);
    let w = w.max(420.0);
    let h = h.max(560.0);
    Some(Bounds {
        origin: point(px(x), px(y)),
        size: size(px(w), px(h)),
    })
}

struct EmbeddedAssets;

impl gpui::AssetSource for EmbeddedAssets {
    fn load(
        &self,
        path: &str,
    ) -> anyhow::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let code = path
            .strip_prefix("flags/")
            .and_then(|p| p.strip_suffix(".png"));
        let bytes = code.and_then(flags::embedded_flag);
        Ok(bytes.map(std::borrow::Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

fn latest_tag(json: &str) -> Option<String> {
    let idx = json.find("\"tag_name\"")?;
    let rest = &json[idx..];
    let start = rest.find(':')? + 1;
    let rest = rest[start..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn version_tuple(v: &str) -> (u64, u64, u64) {
    let v = v.trim().trim_start_matches('v');
    let mut parts = v.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}


fn rates_history_path() -> Option<std::path::PathBuf> {
    settings_path()?.parent().map(|dir| dir.join("rates-history.jsonl"))
}

/// One dated rates snapshot per line (JSONL), oldest first, capped at 30.
fn load_rate_history_file() -> Vec<(String, std::collections::HashMap<String, f64>)> {
    let Ok(text) = std::fs::read_to_string(rates_history_path().unwrap_or_default()) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let date = json_string_field(line, "date_iso")?;
            let map = parse_rates_map(line);
            if map.len() < 100 {
                return None;
            }
            Some((date, map))
        })
        .collect()
}

fn rates_line(date: &str, map: &std::collections::HashMap<String, f64>) -> String {
    let mut out = format!("{{\"date_iso\":\"{date}\",\"rates\":{{");
    let mut first = true;
    for (code, _) in RATES_PER_EUR {
        if let Some(v) = map.get(*code) {
            if !first {
                out.push(',');
            }
            first = false;
            out.push_str(&format!("\"{code}\":{v}"));
        }
    }
    out.push_str("}}");
    out
}

fn append_rate_history(date: &str, map: &std::collections::HashMap<String, f64>) {
    let Some(path) = rates_history_path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut lines: Vec<String> = std::fs::read_to_string(&path)
        .map(|t| t.lines().map(|l| l.to_string()).collect())
        .unwrap_or_default();
    let marker = format!("\"date_iso\":\"{date}\"");
    if lines.iter().any(|l| l.contains(&marker)) {
        return;
    }
    lines.push(rates_line(date, map));
    if lines.len() > 30 {
        let excess = lines.len() - 30;
        lines.drain(..excess);
    }
    let mut out = lines.join("\n");
    out.push('\n');
    let _ = std::fs::write(path, out);
}

/// Tiny block-character trend for one currency across the recorded history.
fn sparkline(values: &[f64]) -> String {
    if values.len() < 2 {
        return String::new();
    }
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    if !min.is_finite() || !max.is_finite() || max <= min {
        return String::new();
    }
    const BLOCKS: [char; 8] = ['\u{2581}', '\u{2582}', '\u{2583}', '\u{2584}', '\u{2585}', '\u{2586}', '\u{2587}', '\u{2588}'];
    values
        .iter()
        .map(|v| {
            let t = ((v - min) / (max - min) * 7.0).round() as usize;
            BLOCKS[t.min(7)]
        })
        .collect()
}

fn rates_cache_path() -> Option<std::path::PathBuf> {
    settings_path()?.parent().map(|dir| dir.join("rates.json"))
}

fn json_string_field(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = text.find(&needle)?;
    let rest = &text[start + needle.len()..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            break;
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

fn parse_rates_map(text: &str) -> std::collections::HashMap<String, f64> {
    let mut map = std::collections::HashMap::new();
    let Some(rates_at) = text.find("\"rates\"") else {
        return map;
    };
    let Some(open_rel) = text[rates_at..].find('{') else {
        return map;
    };
    let start = rates_at + open_rel + 1;
    let Some(close_rel) = text[start..].find('}') else {
        return map;
    };
    let body = &text[start..start + close_rel];
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }
        let code_start = i + 1;
        let Some(end_rel) = body[code_start..].find('"') else {
            break;
        };
        let code = &body[code_start..code_start + end_rel];
        let after = code_start + end_rel + 1;
        let Some(colon_rel) = body[after..].find(':') else {
            break;
        };
        let value_at = after + colon_rel + 1;
        let tail = body[value_at..].trim_start();
        let skipped = body[value_at..].len() - tail.len();
        let num_end = tail
            .find(|c: char| {
                !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'))
            })
            .unwrap_or(tail.len());
        if let Ok(v) = tail[..num_end].parse::<f64>() {
            if v.is_finite() && v > 0.0 {
                map.insert(code.to_string(), v);
            }
        }
        i = value_at + skipped + num_end;
    }
    map
}

fn iso_date_from_api_time(s: &str) -> Option<String> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() < 4 {
        return None;
    }
    let day: u32 = parts[1].parse().ok()?;
    let month = match parts[2] {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    };
    let year: u32 = parts[3].parse().ok()?;
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

fn load_rates_cache() -> Option<(String, std::collections::HashMap<String, f64>)> {
    let text = std::fs::read_to_string(rates_cache_path()?).ok()?;
    let date = json_string_field(&text, "date_iso")?;
    if date.as_str() <= RATE_DATE {
        return None;
    }
    let map = parse_rates_map(&text);
    if map.len() < 100 {
        return None;
    }
    Some((date, map))
}

fn save_rates_cache(date: &str, map: &std::collections::HashMap<String, f64>) {
    let Some(path) = rates_cache_path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut out = format!("{{\"date_iso\":\"{date}\",\"rates\":{{");
    let mut first = true;
    for (code, _) in RATES_PER_EUR {
        if let Some(v) = map.get(*code) {
            if !first {
                out.push(',');
            }
            first = false;
            out.push_str(&format!("\"{code}\":{v}"));
        }
    }
    out.push_str("}}");
    let _ = std::fs::write(path, out);
    append_rate_history(date, map);
}

fn fetch_live_rates() -> Option<(String, std::collections::HashMap<String, f64>)> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(curl_bin());
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: never flash a console
    let out = cmd
        .args([
            "-sf",
            "-A",
            "FXCalc",
            "--max-time",
            "10",
            "https://open.er-api.com/v6/latest/EUR",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let date = json_string_field(&text, "time_last_update_utc")
        .and_then(|s| iso_date_from_api_time(&s))?;
    if date.as_str() <= RATE_DATE {
        return None;
    }
    let map = parse_rates_map(&text);
    if map.len() < 100 || !map.contains_key("USD") {
        return None;
    }
    save_rates_cache(&date, &map);
    Some((date, map))
}

fn curl_bin() -> &'static str {
    #[cfg(windows)]
    {
        "curl.exe"
    }
    #[cfg(not(windows))]
    {
        "curl"
    }
}

fn check_latest_release(lang: Lang) -> (String, Option<String>) {
    let failed = || {
        (
            i18n::localize(lang.as_str(), "Couldn't check for updates").to_string(),
            None,
        )
    };
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(curl_bin());
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: never flash a console
    let out = cmd
        .args([
            "-sf",
            "-A",
            "FXCalc",
            "--max-time",
            "10",
            "https://api.github.com/repos/El3ubid/fxcalc/releases/latest",
        ])
        .output();
    let Ok(out) = out else { return failed() };
    if !out.status.success() {
        return failed();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let Some(tag) = latest_tag(&text) else {
        return failed();
    };
    if version_tuple(&tag) > version_tuple(env!("CARGO_PKG_VERSION")) {
        (
            format!("{} {}", tag, i18n::localize(lang.as_str(), "available")),
            Some(tag),
        )
    } else {
        (
            format!(
                "{} ({})",
                i18n::localize(lang.as_str(), "You're on the latest"),
                env!("CARGO_PKG_VERSION")
            ),
            None,
        )
    }
}

fn run_curl(args: &[&str]) -> bool {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(curl_bin());
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    cmd.args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Path of the running AppImage file when launched from one ($APPIMAGE is
/// set by the AppImage runtime); None for tarball/portable installs.
fn running_appimage() -> Option<std::path::PathBuf> {
    if cfg!(windows) {
        None
    } else {
        std::env::var_os("APPIMAGE").map(std::path::PathBuf::from)
    }
}

fn download_update(tag: &str) -> Result<String, String> {
    use sha2::{Digest, Sha256};

    let appimage = running_appimage().is_some();
    #[cfg(windows)]
    let asset = "fxcalc.exe";
    #[cfg(not(windows))]
    let asset = if appimage {
        "fxcalc-x86_64.AppImage"
    } else {
        "fxcalc-linux-x64.tar.gz"
    };

    let dest_name = if cfg!(windows) {
        "fxcalc-update.exe"
    } else if appimage {
        "fxcalc-update.AppImage"
    } else {
        "fxcalc-update.tar.gz"
    };
    let dest = std::env::temp_dir().join(dest_name);
    let exe_url = format!(
        "https://github.com/El3ubid/fxcalc/releases/download/{tag}/{asset}"
    );
    if !run_curl(&[
        "-sfL",
        "--max-time",
        "300",
        "-o",
        &dest.to_string_lossy(),
        &exe_url,
    ]) {
        return Err("Download failed".to_string());
    }

    let sums_path = std::env::temp_dir().join("fxcalc-SHA256SUMS.txt");
    let sums_url = format!(
        "https://github.com/El3ubid/fxcalc/releases/download/{tag}/SHA256SUMS.txt"
    );
    if !run_curl(&[
        "-sfL",
        "--max-time",
        "30",
        "-o",
        &sums_path.to_string_lossy(),
        &sums_url,
    ]) {
        return Err("Checksum download failed".to_string());
    }
    let sums = std::fs::read_to_string(&sums_path)
        .map_err(|_| "Checksum download failed".to_string())?;
    let expected = sums
        .lines()
        .find_map(|l| {
            let mut parts = l.split_whitespace();
            let hash = parts.next()?;
            let name = parts.next()?;
            (name == asset).then(|| hash.to_ascii_lowercase())
        })
        .ok_or_else(|| "Checksum entry missing".to_string())?;

    let bytes = std::fs::read(&dest).map_err(|_| "Download failed".to_string())?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if actual != expected {
        return Err("Checksum mismatch — update aborted".to_string());
    }

    if cfg!(windows) || appimage {
        Ok(dest.to_string_lossy().into_owned())
    } else {
        let out_dir = std::env::temp_dir().join("fxcalc-update-unpack");
        let _ = std::fs::remove_dir_all(&out_dir);
        std::fs::create_dir_all(&out_dir)
            .map_err(|_| "Update unpack failed".to_string())?;
        let ok = std::process::Command::new("tar")
            .args([
                "-xzf",
                &dest.to_string_lossy(),
                "-C",
                &out_dir.to_string_lossy(),
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return Err("Update unpack failed".to_string());
        }
        Ok(out_dir.join("fxcalc").to_string_lossy().into_owned())
    }
}

fn install_update_and_restart(downloaded: &str) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if cfg!(windows) {
        let bat = std::env::temp_dir().join("fxcalc-update.bat");
        let content = format!(
            "@echo off\r\nping 127.0.0.1 -n 3 >nul\r\nmove /y \"{downloaded}\" \"{}\"\r\nstart \"\" \"{}\"\r\ndel \"%~f0\"\r\n",
            exe.display(),
            exe.display()
        );
        if std::fs::write(&bat, content).is_err() {
            return;
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new("cmd.exe")
                .args(["/c", &bat.to_string_lossy()])
                .creation_flags(0x0800_0000)
                .spawn();
        }
    } else {
        // Inside an AppImage, current_exe() points into the mount; the file
        // to replace is the AppImage itself ($APPIMAGE).
        let target = running_appimage().unwrap_or_else(|| exe.clone());
        let sh = std::env::temp_dir().join("fxcalc-update.sh");
        let content = format!(
            "#!/bin/sh\nsleep 2\nmv -f \"{downloaded}\" \"{}\"\nchmod +x \"{}\"\nnohup \"{}\" >/dev/null 2>&1 &\n",
            target.display(),
            target.display(),
            target.display()
        );
        if std::fs::write(&sh, content).is_err() {
            return;
        }
        let _ = std::process::Command::new("sh").arg(&sh).spawn();
    }
}

fn main() {
    gpui_platform::application().with_assets(EmbeddedAssets).run(|cx: &mut App| {
        let _ = cx.text_system().add_fonts(vec![
            std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/NotoSansArabic-Regular.ttf") as &[u8]),
            std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/NotoSansArabic-Bold.ttf") as &[u8]),
        ]);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(
                persisted_bounds()
                    .unwrap_or_else(|| Bounds::centered(None, size(px(480.0), px(720.0)), cx)),
            )),
            window_min_size: Some(size(px(420.0), px(560.0))),
            titlebar: Some(TitlebarOptions {
                title: Some(SharedString::from("FXCalc")),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            // The app draws its own titlebar on Linux, so don't ask the
            // compositor for a second one.
            #[cfg(target_os = "linux")]
            window_decorations: Some(WindowDecorations::Client),
            ..Default::default()
        };
        let window_task = cx.open_window(options, |window, cx| {
            #[cfg(windows)]
            set_dark_titlebar(window, initial_dark());
            cx.new(|_cx| State::new())
        });
        cx.foreground_executor()
            .spawn(async move {
                window_task.await.expect("failed to open main window");
            })
            .detach();
    });
}
