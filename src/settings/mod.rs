pub mod display_settings;
pub mod visual_toml_parser;

use std::any::{Any, TypeId};
use crate::debugging::{run_every, run_once};
use lazy_static::lazy_static;
use std::fs::{read_to_string, write};
use std::marker::PhantomData;
use std::sync::{Arc, RwLock, RwLockReadGuard};
use std::time::Duration;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use crate::paths;
use crate::settings::visual_toml_parser::{ErrorType, SettingsError};

macro_rules! settings {
    ($($name:ident: $t:ty, ($ui_name:expr; $ui_type:expr)),*$(,)?) => {
        pub const KEYS: &[&str] = &[
            $(stringify!($name),)*
        ];

        pub fn get_ui_fields() -> Vec<(&'static str, Option<&'static str>, UIType)> {
            vec![
                $((stringify!($name), $ui_name, $ui_type)),*
            ]
        }

        #[derive(Clone)]
        pub struct Settings {
            $(
                pub $name: $t
            ),*
        }

        #[derive(Clone, Default)]
        pub struct SettingsParse {
            pub settings: Settings,
            pub warnings: Vec<SettingsError>,
            pub errors: Vec<SettingsError>,
        }

        impl<'de> serde::Deserialize<'de> for SettingsParse {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                use serde::de::{MapAccess, Visitor, Error};
                use std::fmt;

                struct SettingsVisitor;

                impl<'de> Visitor<'de> for SettingsVisitor {
                    type Value = SettingsParse;

                    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                        write!(f, "a settings map")
                    }

                    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<SettingsParse, A::Error> {
                        let mut this = SettingsParse::default();

                        while let Some(key) = map.next_key::<toml::Spanned<String>>()? {
                            match key.get_ref().as_str() {
                                $(stringify!($name) => {
                                    this.settings.$name = map.next_value()?;
                                })*
                                other => {
                                    let warn = SettingsError::from(
                                        &toml::de::Error::custom(&format!("Unknown field `{other}`")),
                                        Some(key.span()),
                                        ErrorType::Warn
                                    );
                                    this.warnings.push(warn);
                                    map.next_value::<serde::de::IgnoredAny>()?;
                                }
                            }
                        }

                        Ok(this)
                    }
                }

                deserializer.deserialize_map(SettingsVisitor)
            }
        }

        impl Default for Settings {
            fn default() -> Self {
                Self {
                    $(
                        $name: $name()
                    ),*
                }
            }
        }
    };
}

settings!(
    spell_wheel_enabled: bool, (Some("Spell wheel enabled: "); UIType::Checkbox),
    item_wheel_enabled: bool, (Some("Item wheel enabled: "); UIType::Checkbox),
    spells_key: String, (Some("Spell wheel input: "); UIType::Keys),
    quick_items_key: String, (Some("Item wheel input: "); UIType::Keys),
    spell_wheel_input_type: String, (Some("Spell wheel input type: "); unsafe { enum_ui_type::<InputType, _>(Settings::spell_wheel_input_type) }),
    item_wheel_input_type: String, (Some("Item wheel input type: "); unsafe { enum_ui_type::<InputType, _>(Settings::item_wheel_input_type) }),
    scrolling_toggles_wheel: bool, (Some("Scrolling toggles wheel: "); UIType::Checkbox),
    use_item_on_release: bool, (Some("Use item on release: "); UIType::Checkbox),
    style: String, (Some("Style "); unsafe { enum_ui_type::<Style, _>(Settings::style) }),
    highlight_time: f32, (Some("Highlight time: "); UIType::Slider(0.0, 5.0)),
    highlight_expansion: f32, (Some("Highlight expansion: "); UIType::Slider(0.0, 5.0)),
    controller_wheel_open_delay: f32, (Some("Controller wheel open delay: "); UIType::Slider(0.0, 5.0)),
    center_on_close: bool, (Some("Center on close: "); UIType::Checkbox),
    switch_instantly: bool, (Some("Switch instantly: "); UIType::Checkbox),
    item_names: String, (Some("Name display: "); unsafe { enum_ui_type::<ItemNames, _>(Settings::item_names) }),
    text_shadows: bool, (Some("Text shadows: "); UIType::Checkbox),
    icon_tint: [f32; 4], (Some("Icon tint: "); UIType::Color),
    icon_background_tint: [f32; 4], (Some("Icon background tint: "); UIType::Color),
    name_tint: [f32; 4], (Some("Name tint: "); UIType::Color),
    font_scale_multiplier: f32, (Some("Font size: "); UIType::Slider(0.0, 5.0)),
    icon_scale_multiplier: f32, (Some("Icon size: "); UIType::Slider(0.0, 5.0)),
    radius_multiplier: f32, (Some("Wheel radius: "); UIType::Slider(0.0, 5.0)),
    mouse_min_radius: f32, (Some("Mouse minimum radius: "); UIType::Slider(0.0, 1.0)),
    controller_min_radius: f32, (Some("Controller minimum radius: "); UIType::Slider(0.0, 1.0)),
    mods: Vec<String>, (Some("Mods: "); UIType::Files),
    modded_spells: Vec<String>, (None; UIType::Files),
    await_xinput_hook: bool, (Some("Await XInput hook: "); UIType::Checkbox),
    debugging: bool, (Some("Debugging: "); UIType::Checkbox),
    timing_offset: f32, (Some("Timing offset: "); UIType::Slider(0.0, 20.0)),
    force_rgba: bool, (Some("Force RGBA: "); UIType::Checkbox),
);

pub fn spell_wheel_enabled() -> bool {
    true
}

pub fn item_wheel_enabled() -> bool {
    true
}

pub fn spells_key() -> String {
    "INGAME".to_string()
}

pub fn quick_items_key() -> String {
    "INGAME".to_string()
}

pub const fn center_on_close() -> bool {
    true
}

pub fn style() -> String {
    "pretty".to_string()
}

pub fn spell_wheel_input_type() -> String {
    "HOLD".to_string()
}

pub fn item_wheel_input_type() -> String {
    "HOLD".to_string()
}

pub fn scrolling_toggles_wheel() -> bool {
    false
}

pub fn use_item_on_release() -> bool {
    false
}

pub const fn highlight_time() -> f32 {
    0.15
}

pub const fn highlight_expansion() -> f32 {
    0.15
}

pub const fn controller_wheel_open_delay() -> f32 {
    0.5
}

pub const fn switch_instantly() -> bool {
    true
}

pub fn item_names() -> String {
    "show".to_string()
}

pub const fn text_shadows() -> bool {
    true
}

pub const fn icon_tint() -> [f32; 4] {
    [1.0; 4]
}

pub const fn icon_background_tint() -> [f32; 4] {
    [1.0; 4]
}

pub const fn name_tint() -> [f32; 4] {
    [1.0; 4]
}

pub const fn debugging() -> bool {
    false
}

pub const fn font_scale_multiplier() -> f32 {
    1.0
}

pub const fn icon_scale_multiplier() -> f32 {
    0.15
}

pub const fn radius_multiplier() -> f32 {
    0.3
}

pub fn mods() -> Vec<String> {
    Vec::new()
}

pub fn modded_spells() -> Vec<String> {
    Vec::new()
}

pub const fn await_xinput_hook() -> bool {
    false
}

pub const fn mouse_min_radius() -> f32 {
    0.3
}

pub const fn controller_min_radius() -> f32 {
    0.9
}

pub const fn timing_offset() -> f32 {
    0.0
}

pub const fn force_rgba() -> bool {
    false
}

pub enum UIType {
    Checkbox,
    Slider(f32, f32),
    Color,
    Keys,
    Enum {
        variants: Vec<Box<dyn Any>>,
        default: usize,
        str_to_t: FromStrFn,
        t_to_str: IntoStrFn,
    },
    Files,
}

pub type FromStrFn = fn(&dyn Any) -> Box<dyn Any>;
pub type IntoStrFn = fn(&dyn Any) -> &'static str;

fn from_adapter<T, S>(value: &dyn Any) -> Box<dyn Any> where T: From<S> + 'static, S: AsRef<str> + Clone + 'static {
    Box::new(T::from(
        value.downcast_ref::<S>().unwrap().clone()
    ))
}

fn into_adapter<T>(value: &dyn Any) -> &'static str where T: Into<&'static str> + Clone + 'static {
    value.downcast_ref::<T>().unwrap().clone().into()
}

unsafe fn enum_ui_type<
    T: for<'a> From<&'a str> + Into<&'static str> + IntoEnumIterator + Default + PartialEq + Clone + 'static,
    F: FnOnce(&Settings) -> T
>(f: F) -> UIType {
    let default = f(&Settings::read_or_default());
    UIType::Enum {
        variants: T::iter().map(|t| Box::new(t) as Box<dyn Any>).collect(),
        default: T::iter().position(|t| t == default).unwrap_or(0),
        str_to_t: from_adapter::<T, &str>,
        t_to_str: into_adapter::<T>,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumIter)]
pub enum ItemNames {
    Show,
    Center,
    Hide
}

impl Default for ItemNames {
    fn default() -> Self {
        Self::Show
    }
}

impl<S: AsRef<str>> From<S> for ItemNames {
    fn from(value: S) -> Self {
        match value.as_ref().to_lowercase().as_str() {
            "show" => Self::Show,
            "center" => Self::Center,
            "hide" => Self::Hide,
            _ => Self::Show,
        }
    }
}

impl Into<&'static str> for ItemNames {
    fn into(self) -> &'static str {
        match self {
            ItemNames::Show => "show",
            ItemNames::Center => "center",
            ItemNames::Hide => "hide",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumIter)]
pub enum Style {
    Simple,
    Pretty
}

impl Default for Style {
    fn default() -> Self {
        Self::Pretty
    }
}

impl<S: AsRef<str>> From<S> for Style {
    fn from(value: S) -> Self {
        match value.as_ref().to_lowercase().as_str() {
            "simple" => Self::Simple,
            "pretty" => Self::Pretty,
            _ => Self::Pretty,
        }
    }
}

impl Into<&'static str> for Style {
    fn into(self) -> &'static str {
        match self {
            Style::Simple => "simple",
            Style::Pretty => "pretty",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumIter)]
pub enum InputType {
    Hold,
    Toggle
}

impl Default for InputType {
    fn default() -> Self {
        InputType::Hold
    }
}

impl<S: AsRef<str>> From<S> for InputType {
    fn from(value: S) -> Self {
        match value.as_ref().to_lowercase().as_str() {
            "hold" => Self::Hold,
            "toggle" => Self::Toggle,
            _ => Self::Hold,
        }
    }
}

impl Into<&'static str> for InputType {
    fn into(self) -> &'static str {
        match self {
            Self::Hold => "hold",
            Self::Toggle => "toggle",
        }
    }
}

pub struct SettingsContext {
    src: Arc<str>,
    settings: Settings,
}

impl Default for SettingsContext {
    fn default() -> Self {
        Self {
            src: "".into(),
            settings: Default::default(),
        }
    }
}

pub enum SCRes {
    Ok(SettingsContext),
    ParseErr(SettingsContext, anyhow::Error),
    Err(anyhow::Error)
}

impl SCRes {
    pub fn into_sc(self) -> Option<SettingsContext> {
        match self {
            SCRes::Ok(sc) => Some(sc),
            SCRes::ParseErr(sc, _) => Some(sc),
            SCRes::Err(_) => None,
        }
    }

    pub fn into_sc_or(self, sc: SettingsContext) -> SettingsContext {
        self.into_sc().unwrap_or(sc)
    }

    pub fn into_sc_or_else<F: FnOnce() -> SettingsContext>(self, f: F) -> SettingsContext {
        self.into_sc().unwrap_or_else(f)
    }

    pub fn get_err(&self) -> Option<&anyhow::Error> {
        match self {
            SCRes::Ok(_) => None,
            SCRes::ParseErr(_, err) => Some(err),
            SCRes::Err(err) => Some(err),
        }
    }
}

impl SettingsContext {
    pub fn open_toml() -> SCRes {
        let settings_path = paths::settings();
        let src = match read_to_string(&settings_path) {
            Ok(src) => src,
            Err(err) => {
                tracing::error!("Tried to look for settings in {settings_path:?}, but encountered an error");
                return SCRes::Err(err.into());
            }
        };

        match toml::from_str::<SettingsParse>(&src) {
            Ok(parse) => {
                SCRes::Ok(Self {
                    src: src.into(),
                    settings: parse.settings,
                })
            }
            Err(err) => {
                SCRes::ParseErr(
                    Self {
                        src: src.into(),
                        settings: Settings::default(),
                    },
                    err.into()
                )
            }
        }
    }

    pub fn read_or_default() -> RwLockReadGuard<'static, Self> {
        run_every!("SettingsContext::read_or_default" every Duration::from_secs(1) => {
            Self::load();
        });

        SETTINGS_CACHE.read().expect("Could not acquire settings cache")
    }

    fn load() {
        let sc = SettingsContext::open_toml();
        if let Some(err) = sc.get_err() {
            tracing::error!("Could not open settings TOML, using default settings instead: {err}");
        }
        let ctx = sc.into_sc_or_else(SettingsContext::default);
        *SETTINGS_CACHE.write().expect("Could not acquire settings cache") = ctx;
    }

    pub fn save(text: &str) {
        let path = paths::settings();
        if let Err(err) = write(path, text) {
            tracing::error!("Error saving settings: {err}");
        }
        Self::load();
    }
}

lazy_static!(
    static ref SETTINGS_CACHE: Arc<RwLock<SettingsContext>> = Arc::new(RwLock::new(SettingsContext::default()));
);
impl Settings {
    pub fn read_or_default() -> Self {
        run_every!("Settings::read_or_default" every Duration::from_secs(1) => {
            let sc = SettingsContext::open_toml();
            if let Some(err) = sc.get_err() {
                tracing::error!("Could not open settings TOML, using default settings instead: {err}");
            }
            let ctx = sc.into_sc_or_else(SettingsContext::default);
            let out = ctx.settings.clone();
            *SETTINGS_CACHE.write().expect("Could not acquire settings cache") = ctx;
            return out;
        });

        SETTINGS_CACHE.read().expect("Could not acquire settings cache").settings.clone()
    }
    
    pub fn mods(&self) -> &[String] {
        match (self.mods.is_empty(), self.modded_spells.is_empty()) {
            (true, true) => &[],
            (true, false) => &self.modded_spells,
            (false, true) => &self.mods,
            (false, false) => {
                run_once!("Settings::mods" => {
                    tracing::warn!(
                        "Both 'mods' and 'modded_spells' aren't empty. Defaulting to 'mods'.\n\
                        'modded_spells' is old and 'mods' should be used instead"
                    );
                });
                &self.mods
            }
        }
    }

    pub fn item_names(&self) -> ItemNames {
        self.item_names.as_str().into()
    }

    pub fn style(&self) -> Style {
        self.style.as_str().into()
    }

    pub fn spell_wheel_input_type(&self) -> InputType {
        self.spell_wheel_input_type.as_str().into()
    }

    pub fn item_wheel_input_type(&self) -> InputType {
        self.item_wheel_input_type.as_str().into()
    }
    
    // Returns the highlight time t normalized. Takes into account self.highlight_time = 0.
    pub fn normalized_highlight_time(&self, t: f32) -> f32 {
        if self.highlight_time == 0.0 {
            if t > 0.0 {
                1.0
            } else {
                0.0
            }
        } else {
            t / self.highlight_time
        }
    }
}