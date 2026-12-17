use crate::keyboard::listener::setup_listener;
use crate::keyboard::listener::{Listener, ListenerStatus};
use crate::settings::{get_ui_fields, SettingsContext, UIType};
use crate::settings::visual_toml_parser::{check_errors, parse_toml, ErrorType, SettingsError, Span};
use imgui::{ColorStackToken, DrawListMut, ImColor32, InputTextCallbackHandler, InputTextMultilineCallback, StyleColor, StyleStackToken, StyleVar, TextCallbackData, Ui};
use lazy_static::lazy_static;
use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_F10, VK_LSHIFT};
use crate::rendering::popup_renderer::add_popup;
use crate::ui::checkbox::{Checkbox, CheckboxParams};
use crate::ui::color::{Color, ColorParams};
use crate::ui::container::{Container, ContainerAlignment, ContainerLayout};
use crate::ui::draw_later::DrawLater;
use crate::ui::element::UIElement;
use crate::ui::enum_element::{Enum, EnumParams};
use crate::ui::input::{InputParams, InputType};
use crate::ui::input_slider::{InputSlider, InputSliderParams};
use crate::ui::setting::{Setting, SettingParams};
use crate::ui::slider::{Slider, SliderParams, TrackColor};

lazy_static!(
    static ref IS_OPEN: AtomicBool = AtomicBool::new(false);
);

pub fn display_settings_open() -> bool {
    IS_OPEN.load(Ordering::Relaxed)
}

#[derive(Clone, Debug)]
pub struct EditCallback {
    cursor: Rc<RefCell<usize>>,
    selection: Rc<RefCell<Range<usize>>>,
    scroll: Rc<RefCell<f32>>,
}

impl EditCallback {
    pub fn new() -> Self {
        Self {
            cursor: Rc::new(RefCell::new(0)),
            selection: Rc::new(RefCell::new(0..0)),
            scroll: Rc::new(RefCell::new(0.0)),
        }
    }
}

impl InputTextCallbackHandler for EditCallback {
    fn on_always(&mut self, data: TextCallbackData) {
        self.cursor.replace(data.cursor_pos());
        self.selection.replace(data.selection());
    }
}

pub trait GenericPop {
    fn generic_pop(self: Box<Self>);
}

impl GenericPop for StyleStackToken<'_> {
    fn generic_pop(self: Box<Self>) {
        self.pop()
    }
}

impl GenericPop for ColorStackToken<'_> {
    fn generic_pop(self: Box<Self>) {
        self.pop()
    }
}

pub struct DisplaySettings {
    pub text: String,
    pub errors: Vec<SettingsError>,
    pub toml_parse: Vec<Vec<Span>>,
    pub reload_stage: u8,
    pub listener: ListenerStatus,
    pub shown: bool,
    pub visual_editor_container: Container,
    // element states
    pub visual_editor_toggle: bool,
}

impl DisplaySettings {
    pub fn new() -> Self {
        let text = SettingsContext::read_or_default().src.replace("\r", "");
        let errors = vec![];
        let toml_parse = parse_toml(&text);
        let reload_stage = 0;
        let listener = setup_listener(
            Listener::Released {
                keys: Box::new([VK_LSHIFT.0 as i32, VK_F10.0 as i32]),
            }
        );
        let shown = false;
        let visual_editor_container = Self::build_visual_editor_container();
        // element states
        let visual_editor_toggle = false;
        let mut this = Self {
            text,
            errors,
            toml_parse,
            reload_stage,
            listener,
            shown,
            visual_editor_container,
            visual_editor_toggle,
        };
        this.update_toml();
        this
    }

    pub fn update(&mut self) {
        if self.listener.is_active() {
            self.shown = !self.shown;
        }
        IS_OPEN.store(self.shown, Ordering::Relaxed);
    }

    pub fn update_toml(&mut self) {
        self.toml_parse = parse_toml(&self.text);
        self.errors = check_errors(&self.text);
        for error in &mut self.errors {
            error.line = self.text[..error.span.start].matches('\n').count();
        }
    }

    pub fn edit(&mut self, ui: &Ui, pos: [f32; 2], size: [f32; 2]) -> EditCallback {
        let callback = EditCallback::new();
        let lh = ui.text_line_height();

        let (mut n_lines, mut max_w) = (0, 0.0f32);
        for l in self.text.split('\n') {
            n_lines += 1;
            max_w = max_w.max(ui.calc_text_size(l)[0]);
        }

        let _wp = ui.push_style_var(StyleVar::WindowPadding([0.0; 2]));
        ui.set_cursor_pos(pos);

        ui.child_window("settings scroll")
            .size(size)
            .build(|| {
                let size = [
                    (max_w + lh * 4.0).max(size[0]),
                    ((n_lines as f32 + 4.0) * lh).max(size[1]),
                ];

                let styles: [Box<dyn GenericPop>; _] = [
                    Box::new(ui.push_style_var(StyleVar::FramePadding([0.0; 2]))),
                    Box::new(ui.push_style_color(StyleColor::Text, [0.; 4])),
                    Box::new(ui.push_style_color(StyleColor::FrameBg, [0.; 4])),
                ];

                let changed = ui
                    .input_text_multiline("settings editor", &mut self.text, size)
                    .callback(InputTextMultilineCallback::ALWAYS, callback.clone())
                    .build();
                if changed {
                    self.update_toml();
                }
                callback.scroll.replace(ui.scroll_y());
                for style in styles {
                    style.generic_pop();
                }
            });

        callback
    }
    pub fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut) {
        if !self.shown {
            return;
        }
        let lh = ui.text_line_height();
        let padding_x = 20.0;
        let padding_y = 20.0;
        let element_margin = 20.0;
        let element_padding = 5.0;

        let origin = ui.window_pos();
        let screen_size = ui.window_size();

        let [save_button_min, save_button_max, save_button_text_pos] = Self::calc_button_sizes(
            ui, [origin[0] + padding_x, origin[1] + padding_y], "Save", element_padding
        );
        let [reload_button_min, reload_button_max, reload_button_text_pos] = Self::calc_button_sizes(
            ui, [save_button_max[0] + element_margin, save_button_min[1]], "Reload icons", element_padding
        );
        let [visual_editor_min, visual_editor_max, _] = Self::calc_button_sizes(
            ui, [reload_button_max[0] + element_margin, save_button_min[1]], "MMMMM", element_padding
        );
        let screen_min = [origin[0] + padding_x, save_button_max[1] + element_margin];
        let screen_max = [screen_size[0] - padding_x, screen_size[1] - padding_y];

        // Buttons
        if Self::button(ui, draw_list, "##save", save_button_min,
                     save_button_max, save_button_text_pos, "Save") {
            tracing::info!("Saving settings...");
            add_popup("Saving settings...".to_string());
            SettingsContext::save(&self.text);
            tracing::info!("Settings saved");
            add_popup("Settings saved".to_string());
        }
        if Self::button(ui, draw_list, "##reload", reload_button_min,
                     reload_button_max, reload_button_text_pos, "Reload icons") {
            tracing::info!("Reloading icons...");
            add_popup("Reloading icons, this could take a while...".to_string());
            self.reload_stage = 1;
        }
        Self::toggle(ui, draw_list, "##visual_editor", visual_editor_min, visual_editor_max,
                     (visual_editor_max[1] - visual_editor_min[1]) * 0.125,
                     (visual_editor_max[1] - visual_editor_min[1]) * 0.4,
                     [0.5, 0.5, 0.5, 1.0],
                     [1.0; 4], &mut self.visual_editor_toggle
        );

        if self.visual_editor_toggle {
            let inner_min = [
                origin[0] + padding_x,
                origin[1] + save_button_max[1] + element_margin
            ];

            self.draw_visual_editor(ui, draw_list, inner_min);
        } else {
            let cb = self.edit(
                ui,
                [origin[0] + padding_x, save_button_max[1] + element_margin],
                [screen_size[0] - padding_x * 2.0, screen_size[1] - padding_y * 2.0]
            );

            let mut scroll_origin = origin;
            scroll_origin[1] -= cb.scroll.take();
            let caret_index = cb.cursor.take() as isize;

            let lines: Vec<&str> = self.text.split('\n').collect();

            // Overall text dimensions
            let mut text_width = 0.0f32;
            for (i, line) in lines.iter().enumerate() {
                let mut lw = ui.calc_text_size(line)[0];

                for error in &self.errors {
                    if error.line == i {
                        lw += ui.calc_text_size(&error.msg)[0];
                    }
                }

                text_width = text_width.max(lw);
            }
            let text_height = lines.len() as f32 * lh;

            let inner_min = [
                scroll_origin[0] + padding_x,
                scroll_origin[1] + save_button_max[1] + element_margin
            ];
            let inner_max = [
                inner_min[0] + text_width,
                inner_min[1] + text_height
            ];
            let outer_min = [
                origin[0],
                origin[1]
            ];
            let outer_max = [
                outer_min[0] + text_width + padding_x * 2.0,
                outer_min[1] + text_height + padding_y * 2.0
            ];

            // Background
            draw_list.add_rect(outer_min, outer_max, [0.2, 0.2, 0.2, 0.5]).filled(true).build();

            self.draw_text_editor(ui, draw_list, lh, screen_min, screen_max, caret_index, lines, inner_min, inner_max);
        }
    }

    fn build_visual_editor_container() -> Container {
        let mut visual_editor_container = Container::new(
            ContainerLayout::Vertical, ContainerAlignment::Start, 20.0, 10.0, [0.1, 0.1, 0.1, 1.0], 20.0
        );
        for (key, name, ui_type) in get_ui_fields() {
            let Some(name) = name else {
                continue;
            };
            match ui_type {
                UIType::Checkbox => {
                    visual_editor_container.with::<Setting<Checkbox>, _>(SettingParams::new(
                        format!("##{key}_label"), name.to_string(), [1.0; 4], CheckboxParams::new(
                            format!("##{key}_checkbox"), [0.8, 0.8, 0.8, 1.0], [0.3, 0.3, 0.3, 1.0], 5.0, None, false
                        )
                    ));
                }
                UIType::Slider(a, b) => {
                    visual_editor_container.with::<Setting<InputSlider>, _>(SettingParams::new(
                        format!("##{key}_label"), name.to_string(), [1.0; 4], InputSliderParams::new(
                            SliderParams::new(
                                format!("##{key}_slider"), TrackColor::Single([0.3, 0.3, 0.3, 1.0]), [0.8, 0.8, 0.8, 1.0],
                                100.0, 5.0, 10.0, a, b, 0.0, None
                            ),
                            InputParams::new(
                                format!("##{key}_input"), [0.2, 0.2, 0.2, 1.0], [1.0; 4],
                                50.0, InputType::Float(0.0), None
                            ),
                            Box::new(
                                |x| InputType::Float(x)
                            ),
                            Box::new(
                                |x| {
                                    match x {
                                        InputType::Float(x) => *x,
                                        InputType::Text(text) => {
                                            tracing::warn!("Unexpected input type with text: '{text}', expected float");
                                            0.0
                                        }
                                    }
                                }
                            )
                        )
                    ));
                }
                UIType::Color => {
                    visual_editor_container.with::<Setting<Color>, _>(SettingParams::new(
                        format!("##{key}_label"),
                        name.to_string(),
                        [1.0; 4],
                        ColorParams::new(
                            format!("##{key}_color")
                        ))
                    );
                }
                UIType::Keys => {}
                UIType::Enum { variants, default, t_to_str, str_to_t } => {
                    visual_editor_container.with::<Setting<Enum>, _>(SettingParams::new(
                        format!("##{key}_label"),
                        name.to_string(),
                        [1.0; 4],
                        EnumParams::new(
                            format!("##{key}_enum"),
                            variants,
                            t_to_str,
                            str_to_t,
                            [0.3, 0.3, 0.3, 1.0],
                            [1.0; 4],
                            None,
                            default
                        )
                    ));
                }
                UIType::Files => {}
            }
        }

        visual_editor_container
    }

    fn draw_visual_editor(&mut self, ui: &Ui, draw_list: &DrawListMut, inner_min: [f32; 2]) {
        let mut draw_later = DrawLater::new();
        self.visual_editor_container.draw(ui, draw_list, inner_min, &mut draw_later);
        draw_later.draw_now(ui, draw_list);
    }
    fn draw_text_editor(&self, ui: &Ui, draw_list: &DrawListMut, lh: f32, screen_min: [f32; 2],
                        screen_max: [f32; 2], mut caret_index: isize, lines: Vec<&str>,
                        inner_min: [f32; 2], inner_max: [f32; 2]) {
        draw_list.with_clip_rect(screen_min, screen_max, || {
            draw_list.add_rect(inner_min, inner_max, [0.1, 0.1, 0.1, 0.5]).filled(true).build();
            for (line_num, line) in lines.iter().enumerate() {
                let pos = [inner_min[0], inner_min[1] + line_num as f32 * lh];

                // Render line text
                if let Some(spans) = self.toml_parse.get(line_num) {
                    for span in spans {
                        let (Some(prefix), Some(text)) = (line.get(..span.start), line.get(span.start..span.end)) else {
                            continue;
                        };
                        let x = pos[0] + ui.calc_text_size(prefix)[0];
                        draw_list.add_text([x, pos[1]], span.kind.color(), text);
                    }
                }

                // Render line error
                for error in &self.errors {
                    if error.line == line_num {
                        let lw = ui.calc_text_size(line)[0];
                        let [ew, eh] = ui.calc_text_size(&error.msg);
                        let c1 = [pos[0] + lw, pos[1]];
                        let col = match error.ty {
                            ErrorType::Error => [1.0, 0.0, 0.0, 1.0],
                            ErrorType::Warn => [1.0, 0.75, 0.0, 1.0],
                        };
                        draw_list
                            .add_rect(c1, [c1[0] + ew, c1[1] + eh], col)
                            .filled(true)
                            .build();
                        draw_list.add_text(c1, [1.0; 4], &error.msg);
                    }
                }

                // Render caret
                let line_len_with_newline = line.len() as isize + 1;
                if 0 <= caret_index && caret_index < line_len_with_newline {
                    let caret_pos = ui.calc_text_size(&line[..caret_index as usize]);
                    let c1 = [pos[0] + caret_pos[0], pos[1]];
                    let c2 = [c1[0] + 4.0, pos[1] + caret_pos[1]];
                    draw_list.add_rect(c1, c2, [1.0; 4])
                        .filled(true)
                        .build();
                }

                caret_index -= line_len_with_newline;
            }
        });
    }

    fn toggle(ui: &Ui, draw_list: &DrawListMut, id: &str, c1: [f32; 2], c2: [f32; 2], slider_radius: f32, toggle_radius: f32,
              slider_color: impl Into<ImColor32> + Clone, toggle_color: impl Into<ImColor32>, toggle_state: &mut bool) {
        let off_pos = [c1[0] + toggle_radius, (c1[1] + c2[1]) / 2.0];
        let on_pos = [c2[0] - toggle_radius, (c1[1] + c2[1]) / 2.0];

        draw_list.add_circle(off_pos, slider_radius, slider_color.clone()).filled(true).build();
        draw_list.add_circle(on_pos, slider_radius, slider_color.clone()).filled(true).build();
        draw_list.add_line(off_pos, on_pos, slider_color).thickness(slider_radius * 2.0).build();
        if *toggle_state {
            draw_list.add_circle(on_pos, toggle_radius, toggle_color).filled(true).build();
        } else {
            draw_list.add_circle(off_pos, toggle_radius, toggle_color).filled(true).build();
        }

        ui.set_cursor_screen_pos(c1);
        if ui.invisible_button(id, [c2[0] - c1[0], c2[1] - c1[1]]) {
            *toggle_state = !*toggle_state;
        }
    }

    fn button(ui: &Ui, draw_list: &DrawListMut, id: &str, c1: [f32; 2], c2: [f32; 2], text_pos: [f32; 2], text: &str) -> bool {
        ui.set_cursor_screen_pos(c1);
        draw_list.add_rect(c1, c2, [0.3, 0.3, 0.3, 1.0]).filled(true).build();
        draw_list.add_text(text_pos, 0xFF_FF_FF_FF, text);
        ui.invisible_button(id, [c2[0] - c1[0], c2[1] - c1[1]])
    }

    fn calc_button_sizes(ui: &Ui, start_pos: [f32; 2], text: &str, element_padding: f32) -> [[f32; 2]; 3] {
        let text_size = ui.calc_text_size(text);
        let button_max = [
            start_pos[0] + text_size[0] + element_padding * 2.0,
            start_pos[1] + text_size[1] + element_padding * 2.0
        ];
        let button_text_pos = [
            start_pos[0] + element_padding,
            start_pos[1] + element_padding
        ];
        [start_pos, button_max, button_text_pos]
    }
}