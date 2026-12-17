use imgui::{DrawListMut, StyleColor, Ui};
use crate::ui::container::Container;
use crate::ui::draw_later::DrawLater;
use crate::ui::element::{UIElement, UIElementConstructor, UIElementRef};

#[derive(Clone, Debug, PartialEq)]
pub enum InputType {
    Float(f32),
    Text(String),
}

pub struct Input {
    id: String,
    bg_color: [f32; 4],
    text_color: [f32; 4],
    inner_width: f32,
    padding: f32,
    ty: InputType,
}

impl Input {
    pub fn set_ty(&mut self, ty: InputType) {
        self.ty = ty;
    }

    pub fn ty(&self) -> InputType {
        self.ty.clone()
    }
}

pub struct InputParams {
    pub id: String,
    pub bg_color: [f32; 4],
    pub text_color: [f32; 4],
    pub inner_width: f32,
    pub ty: InputType,
    pub padding: Option<f32>,
}

impl InputParams {
    pub fn new(id: String, bg_color: [f32; 4], text_color: [f32; 4], inner_width: f32,
               ty: InputType, padding: Option<f32>) -> Self {
        Self {
            id,
            bg_color,
            text_color,
            inner_width,
            ty,
            padding,
        }
    }
}

impl UIElementConstructor for Input {
    type ConstructorParams = InputParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let this = Self {
            id: params.id,
            bg_color: params.bg_color,
            text_color: params.text_color,
            inner_width: params.inner_width,
            padding: params.padding.unwrap_or(container.element_padding),
            ty: params.ty,
        };

        let this = UIElementRef::from(this);

        container.add_element(this.clone());

        this
    }
}

impl UIElement for Input {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        let h = ui.calc_text_size("")[1];
        [self.inner_width + self.padding * 2.0, h + self.padding * 2.0]
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], _draw_later: &mut DrawLater) {
        ui.set_cursor_screen_pos([at[0] + self.padding, at[1] + self.padding]);
        let size = self.total_size(ui);

        draw_list.add_rect(at, [at[0] + size[0], at[1] + size[1]], self.bg_color).rounding(5.0).filled(true).build();

        ui.set_next_item_width(self.inner_width);
        let sc = [
            ui.push_style_color(StyleColor::FrameBg, [0.0; 4]),
            ui.push_style_color(StyleColor::Text, self.text_color),
        ];
        let _ = match &mut self.ty {
            InputType::Text(text) => ui.input_text(&self.id, text).build(),
            InputType::Float(float) => ui.input_float(&self.id, float).build(),
        };
        for sc in sc {
            sc.pop();
        }
    }
}