use imgui::{DrawListMut, Ui};
use crate::ui::container::Container;
use crate::ui::draw_later::DrawLater;
use crate::ui::element::{UIElement, UIElementConstructor, UIElementRef};

pub struct Text {
    id: String,
    text: String,
    text_color: [f32; 4],
}

pub struct TextParams {
    pub id: String,
    pub text: String,
    pub text_color: [f32; 4],
}

impl TextParams {
    pub fn new(id: String, text: String, text_color: [f32; 4]) -> Self {
        Self {
            id,
            text,
            text_color,
        }
    }
}

impl UIElementConstructor for Text {
    type ConstructorParams = TextParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let this = Self {
            id: params.id,
            text: params.text,
            text_color: params.text_color,
        };

        let this = UIElementRef::from(this);

        container.add_element(this.clone());

        this
    }
}

impl UIElement for Text {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        ui.calc_text_size(&self.text)
    }

    fn draw(&mut self, _ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], _draw_later: &mut DrawLater) {
        draw_list.add_text(at, self.text_color, &self.text);
    }
}