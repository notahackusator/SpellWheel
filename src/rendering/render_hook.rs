use crate::debugging::{add_to_screen_debug, is_debugging};
use crate::font::FontId;
use crate::glyphs::font_manager::FontManager;
use crate::hwindow::get_window_size;
use crate::icons::icon_manager::IconManager;
use crate::items::Item;
use crate::mouse::reset_cursor_pos;
use crate::rendering::ITEM_WHEEL_DATA;
use crate::rendering::display_item::DisplayItem;
use crate::rendering::wheel_renderer::{WheelType, render_wheel};
use crate::settings::Settings;
use crate::{guard, set_hwnd};
use hudhook::{ImguiRenderLoop, RenderContext};
use imgui::{Context, Ui, WindowFlags};
use ordered_float::OrderedFloat;
use crate::game_interface::{queue_use_quick_item, set_selected_quick_item_index, set_selected_spell_index};
use crate::gamepad::using_controller;
use crate::icons::texture_manager::TextureManager;
use crate::rendering::popup_renderer::{add_popup, draw_popups};
use crate::settings::display_settings::DisplaySettings;

pub struct RenderHook {
    text_font: FontId,
    tech_font: FontId,
    display_spells: Vec<DisplayItem>,
    display_quick_items: Vec<DisplayItem>,
    display_settings: DisplaySettings,
    prev_type: WheelType,
    prev_spells: Vec<Item>,
    prev_quick_items: Vec<Item>,
}

impl RenderHook {
    pub fn new() -> Self {
        Self {
            text_font: FontId::none(),
            tech_font: FontId::none(),
            display_spells: vec![],
            display_quick_items: vec![],
            display_settings: DisplaySettings::new(),
            prev_type: WheelType::None,
            prev_spells: vec![],
            prev_quick_items: vec![],
        }
    }

    fn switch_item(&self) {
        match self.prev_type {
            WheelType::Spells => {
                if let Some(item) = self.display_spells.iter()
                    .find(|item| item.is_highlighted) {

                    set_selected_spell_index(item.index);
                }
            }
            WheelType::QuickItems => {
                if let Some(item) = self.display_quick_items.iter()
                    .find(|item| item.is_highlighted) {

                    set_selected_quick_item_index(item.index);
                }
            }
            WheelType::None => {}
        }
    }
}

impl RenderHook {
    fn try_resize_font(&mut self, ctx: &mut Context) {
        let [ww, wh] = get_window_size();
        ctx.io_mut().font_global_scale = ww.min(wh) / DEFAULT_SCREEN_MIN;
    }
}

impl ImguiRenderLoop for RenderHook {
    fn initialize<'a>(&'a mut self, ctx: &mut Context, render_context: &'a mut dyn RenderContext) {
        guard!(
            tracing::info!("Initializing item wheel UI");

            tracing::info!("Setting HWND...");
            set_hwnd();
            tracing::info!("Set HWND");

            tracing::info!("Loading font...");

            self.text_font = ctx.fonts().add_font(FontManager::generate_sources_text_font().as_ref()).into();
            self.tech_font = ctx.fonts().add_font(FontManager::generate_sources_tech_font().as_ref()).into();
            tracing::info!("Font loaded");
            IconManager::load(render_context);
        );
    }

    fn before_render<'a>(&'a mut self, ctx: &mut Context, render_context: &'a mut dyn RenderContext) {
        guard!(
            self.try_resize_font(ctx);
            if self.display_settings.reload_stage == 1 {
                self.display_settings.reload_stage += 1;
            } else if self.display_settings.reload_stage == 2 {
                self.display_settings.reload_stage += 1;
                IconManager::reinit();
                tracing::info!("IconManager reinitialized");
                add_popup("IconManager reinitialized (1/2)".to_string());
            } else if self.display_settings.reload_stage == 3 {
                self.display_settings.reload_stage = 0;
                self.prev_spells = vec![];
                self.prev_quick_items = vec![];
                TextureManager::unload_all();
                IconManager::load(render_context);
                tracing::info!("IconManager reloaded");
                add_popup("IconManager reloaded (2/2)".to_string());
            }
        );
    }

    fn render(&mut self, ui: &mut Ui) {
        guard!(
            let font = ui.push_font(self.text_font.into());
            let (wheel_type, quick_items, spells) = ItemWheelData::get(|data|
                (data.wheel_type, data.quick_items.clone(), data.spells.clone())
            );

            let settings = Settings::read_or_default();

            let switch_items = settings.switch_instantly || (self.prev_type != wheel_type);
            if switch_items {
                self.switch_item();
            }

            if (self.prev_type != WheelType::None) && (wheel_type == WheelType::None) {
                let item_highlighted = self.display_quick_items.iter().any(|di| di.is_highlighted);
                if self.prev_type == WheelType::QuickItems && settings.use_item_on_release && item_highlighted {
                    queue_use_quick_item();
                }
                if !using_controller() && settings.center_on_close {
                    reset_cursor_pos();
                }
            }

            let [sw, sh] = ui.io().display_size;
            ui.window("Item Wheel")
                .position([0.0, 0.0], imgui::Condition::Always)
                .size([sw, sh], imgui::Condition::Always)
                .flags(
                    WindowFlags::NO_TITLE_BAR |
                    WindowFlags::NO_RESIZE |
                    WindowFlags::NO_SCROLLBAR |
                    WindowFlags::NO_SCROLL_WITH_MOUSE |
                    WindowFlags::NO_BACKGROUND
                )
                .bg_alpha(0.0)
                .no_decoration()
                .no_inputs()
                .movable(false)
                .build(|| {
                    tracing::debug!("ImGui Display size: {:?}", ui.io().display_size);
                    tracing::debug!("ImGui window size: {:?}", ui.window_size());
                    tracing::debug!("Process window size: {:?}", get_window_size());

                    if self.prev_spells != spells || self.prev_type != wheel_type {
                        tracing::debug!("Remaking display spells");
                        self.display_spells = DisplayItem::from_items(ui, &spells);
                    }
                    self.display_spells.sort_by_key(|di| OrderedFloat(di.highlight_time));
                    if self.prev_quick_items != quick_items || self.prev_type != wheel_type {
                        tracing::debug!("Remaking display quick items");
                        self.display_quick_items = DisplayItem::from_items(ui, &quick_items);
                    }
                    self.display_quick_items.sort_by_key(|di| OrderedFloat(di.highlight_time));

                    if is_debugging() {
                        add_to_screen_debug(format!("Spells: {:?}", spells));
                        add_to_screen_debug(format!("Quick items: {:?}", quick_items));
                        add_to_screen_debug(format!("Display spells: {:?}", self.display_spells));
                        add_to_screen_debug(format!("Display quick items: {:?}", self.display_quick_items));
                    }

                    let display_items = match wheel_type {
                        WheelType::Spells => &mut self.display_spells,
                        WheelType::QuickItems => &mut self.display_quick_items,
                        WheelType::None => &mut vec![],
                    };

                    if is_debugging() {
                        add_to_screen_debug(format!("Display items: {display_items:?}"));
                    }

                    self.prev_spells = spells;
                    self.prev_quick_items = quick_items;

                    let draw_list = ui.get_window_draw_list();
                    render_wheel(display_items, ui, &draw_list);
                });

            font.pop();
            let font = ui.push_font(self.tech_font.into());

            ui.window("Settings")
                .position([0.0, 0.0], imgui::Condition::Always)
                .size([sw, sh], imgui::Condition::Always)
                .flags(
                    WindowFlags::NO_TITLE_BAR |
                    WindowFlags::NO_RESIZE |
                    WindowFlags::NO_SCROLLBAR |
                    WindowFlags::NO_SCROLL_WITH_MOUSE |
                    WindowFlags::NO_BACKGROUND
                )
                .bg_alpha(0.0)
                .movable(false)
                .build(|| {
                    self.display_settings.update();

                    let draw_list = ui.get_window_draw_list();
                    self.display_settings.draw(ui, &draw_list);
                    draw_popups(ui, &draw_list);
                });

            self.prev_type = wheel_type;
            font.pop();
        );
    }
}

const DEFAULT_SCREEN_MIN: f32 = 2160.0;

pub struct ItemWheelData {
    pub spells: Vec<Item>,
    pub quick_items: Vec<Item>,
    pub wheel_type: WheelType,
}

impl ItemWheelData {
    pub fn new() -> Self {
        Self {
            spells: vec![],
            quick_items: vec![],
            wheel_type: WheelType::None,
        }
    }

    pub fn mutate<F: FnOnce(&mut Self)>(f: F) {
        f(&mut ITEM_WHEEL_DATA.write().expect("Couldn't write to ITEM_WHEEL_DATA"))
    }

    pub fn get<F: FnOnce(&Self) -> T, T>(f: F) -> T {
        f(&ITEM_WHEEL_DATA.read().expect("Couldn't read from ITEM_WHEEL_DATA"))
    }
}