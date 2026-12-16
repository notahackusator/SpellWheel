use crate::settings::{FromStrFn, IntoStrFn};
use crate::ui::button::{Button, ButtonParams};
use crate::ui::container::{Container, ContainerAlignment, ContainerLayout};
use crate::ui::element::{UIElement, UIElementConstructor, UIElementRef};
use imgui::{DrawListMut, Ui};
use std::any::Any;

pub struct Enum {
    id: String,
    choice_button: Button,
    prev_pressed: bool,
    variants: Container,
    str_to_t: FromStrFn,
    selection_open: bool,
    selection: usize,
}

pub struct EnumParams {
    pub id: String,
    pub variants: Vec<Box<dyn Any>>,
    pub t_to_str: IntoStrFn,
    pub str_to_t: FromStrFn,
    pub bg_color: [f32; 4],
    pub text_color: [f32; 4],
    pub padding: Option<f32>,
    pub selection: usize,
}

impl EnumParams {
    pub fn new(id: String, variants: Vec<Box<dyn Any>>, t_to_str: IntoStrFn, str_to_t: FromStrFn, bg_color: [f32; 4],
               text_color: [f32; 4], padding: Option<f32>, selection: usize) -> Self {
        Self {
            id,
            variants,
            t_to_str,
            str_to_t,
            bg_color,
            text_color,
            padding,
            selection,
        }
    }
}

impl UIElementConstructor for Enum {
    type ConstructorParams = EnumParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let mut variants = Container::new(
            ContainerLayout::Vertical, ContainerAlignment::Middle, 5.0, 10.0, 0.0
        );
        let mut variant_vec = Vec::new();
        for (i, variant) in params.variants.into_iter().enumerate() {
            let variant = (params.t_to_str)(&*variant);
            variants.with::<Button, _>(ButtonParams::new(
                format!("##{}_{i}", params.id),
                variant.to_string(),
                params.bg_color,
                params.text_color,
                None
            ));
            variant_vec.push(variant);
        }

        let choice_button = Button {
            id: format!("{}_button", params.id),
            text: variant_vec.get(params.selection).unwrap_or(&"").to_string(),
            bg_color: params.bg_color,
            text_color: params.text_color,
            padding: params.padding.unwrap_or(container.element_padding),
            pressed: false,
        };

        let ptr = UIElementRef::from(Enum {
            id: params.id,
            choice_button,
            prev_pressed: false,
            variants,
            str_to_t: params.str_to_t,
            selection_open: false,
            selection: params.selection,
        });
        container.add_element(ptr.clone());
        ptr
    }
}

impl UIElement for Enum {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        self.choice_button.total_size(ui)
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2]) {
        self.choice_button.draw(ui, draw_list, at);
        let just_pressed = self.choice_button.pressed() && !self.prev_pressed;
        self.prev_pressed = self.choice_button.pressed();
        if just_pressed {
            self.selection_open = !self.selection_open;
        }
        if self.selection_open {
            self.variants.draw(ui, draw_list, [at[0], at[1] + self.choice_button.total_size(ui)[1]]);
        }
    }
}