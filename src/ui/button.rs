use imgui::{DrawListMut, Ui};
use crate::ui::container::Container;
use crate::ui::draw_later::DrawLater;
use crate::ui::element::{UIElement, UIElementConstructor, UIElementRef};

pub struct Button {
    pub id: String,
    pub text: String,
    pub bg_color: [f32; 4],
    pub text_color: [f32; 4],
    pub padding: f32,
    pub pressed: bool,
    pub priority: bool,
}

impl Button {
    pub const fn pressed(&self) -> bool {
        self.pressed
    }
}

pub struct ButtonParams {
    pub id: String,
    pub text: String,
    pub bg_color: [f32; 4],
    pub text_color: [f32; 4],
    pub padding: Option<f32>,
    pub priority: bool,
}

impl ButtonParams {
    pub fn new(id: String, text: String, bg_color: [f32; 4], text_color: [f32; 4], padding: Option<f32>, priority: bool) -> Self {
        Self {
            id,
            text,
            bg_color,
            text_color,
            padding,
            priority,
        }
    }
}

impl UIElementConstructor for Button {
    type ConstructorParams = ButtonParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let this = Self {
            id: params.id,
            text: params.text,
            bg_color: params.bg_color,
            text_color: params.text_color,
            padding: params.padding.unwrap_or(container.element_padding),
            pressed: false,
            priority: params.priority,
        };

        let this = UIElementRef::from(this);
        
        container.add_element(this.clone());
        
        this
    }
}

impl UIElement for Button {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        let text_size = ui.calc_text_size(&self.text);
        text_size.map(|dim| dim + self.padding * 2.0)
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], _draw_later: &mut DrawLater) {
        ui.set_cursor_screen_pos(at);
        let size = self.total_size(ui);
        draw_list.add_rect(at, [at[0] + size[0], at[1] + size[1]], self.bg_color).filled(true).build();
        draw_list.add_text([at[0] + self.padding, at[1] + self.padding], self.text_color, &self.text);
        self.pressed = ui.invisible_button(&self.id, size);
        if !self.priority {
            ui.set_item_allow_overlap();
        }
    }
}