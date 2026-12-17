use std::marker::PhantomData;
use imgui::{DrawListMut, Ui};
use crate::ui::container::{Container, ContainerAlignment, ContainerLayout};
use crate::ui::draw_later::DrawLater;
use crate::ui::element::{UIElement, UIElementConstructor, UIElementRef};
use crate::ui::text::{Text, TextParams};

pub struct Setting<TElement: Send + Sync> {
    container: Container,
    _marker: PhantomData<TElement>,
}

pub struct SettingParams<TParam> {
    pub text_id: String,
    pub text: String,
    pub text_color: [f32; 4],
    pub value_param: TParam,
}

impl<TParam> SettingParams<TParam> {
    pub fn new(text_id: String, text: String, text_color: [f32; 4], value_param: TParam) -> Self {
        Self {
            text_id,
            text,
            text_color,
            value_param,
        }
    }
}

impl<TElement: UIElement + UIElementConstructor<ConstructorParams = TParam> + 'static, TParam> UIElementConstructor for Setting<TElement> {
    type ConstructorParams = SettingParams<TParam>;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let mut this = Container::new(
            ContainerLayout::Horizontal, ContainerAlignment::Middle, 10.0, 10.0, [0.0; 4], 0.0
        );
        this.with::<Text, TextParams>(TextParams::new(params.text_id, params.text, params.text_color));
        this.with::<TElement, TParam>(params.value_param);

        let ptr = UIElementRef::from(Setting::<TElement> {
            container: this,
            _marker: Default::default(),
        });
        container.add_element(ptr.clone());
        ptr
    }
}

impl<TElement: Send + Sync> UIElement for Setting<TElement> {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        self.container.total_size(ui)
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], draw_later: &mut DrawLater) {
        self.container.draw(ui, draw_list, at, draw_later)
    }
}