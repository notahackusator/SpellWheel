use imgui::{DrawListMut, Ui};
use crate::ui::container::Container;
use crate::ui::draw_later::DrawLater;
use crate::ui::element::{UIElement, UIElementConstructor, UIElementRef};

pub struct Checkbox {
    id: String,
    bg_color: [f32; 4],
    check_color: [f32; 4],
    border: f32,
    padding: f32,
    pressed: bool,
    priority: bool,
}

impl Checkbox {
    pub const fn pressed(&self) -> bool {
        self.pressed
    }
}

pub struct CheckboxParams {
    pub id: String,
    pub bg_color: [f32; 4],
    pub check_color: [f32; 4],
    pub border: f32,
    pub padding: Option<f32>,
    pub priority: bool,
}

impl CheckboxParams {
    pub fn new(id: String, bg_color: [f32; 4], check_color: [f32; 4], border: f32, padding: Option<f32>, priority: bool) -> Self {
        Self {
            id,
            bg_color,
            check_color,
            border,
            padding,
            priority,
        }
    }
}

impl UIElementConstructor for Checkbox {
    type ConstructorParams = CheckboxParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let this = Self {
            id: params.id,
            bg_color: params.bg_color,
            check_color: params.check_color,
            border: params.border,
            padding: params.padding.unwrap_or(container.element_padding),
            pressed: false,
            priority: params.priority,
        };

        let this = UIElementRef::from(this);

        container.add_element(this.clone());

        this
    }
}

impl UIElement for Checkbox {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        let [w, h] = ui.calc_text_size("V");
        [w.max(h) + self.padding * 2.0; 2]
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], _draw_later: &mut DrawLater) {
        ui.set_cursor_screen_pos(at);
        let size = self.total_size(ui);

        let rect = draw_list.add_rect(at, [at[0] + size[0], at[1] + size[1]], self.bg_color).rounding(10.0);
        rect.thickness(self.border).build();

        if self.pressed {
            let rect = draw_list.add_rect(at, [at[0] + size[0], at[1] + size[1]], self.bg_color).rounding(10.0);
            rect.filled(true).build();
            let [tw, th] = ui.calc_text_size("V");
            draw_list.add_text([at[0] + (size[0] - tw) / 2.0, at[1] + (size[1] - th) / 2.0], self.check_color, "V");
        } else {
            let [tw, th] = ui.calc_text_size(" ");
            draw_list.add_text([at[0] + (size[0] - tw) / 2.0, at[1] + (size[1] - th) / 2.0], self.check_color, " ");
        }

        if ui.invisible_button(&self.id, size) {
            self.pressed = !self.pressed;
        }
        if !self.priority {
            ui.set_item_allow_overlap();
        }
    }
}