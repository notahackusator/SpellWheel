use imgui::{DrawListMut, Ui};
use crate::ui::container::{Container, ContainerAlignment, ContainerLayout};
use crate::ui::draw_later::DrawLater;
use crate::ui::element::{element, UIElement, UIElementConstructor, UIElementRef};
use crate::ui::input::{InputParams, InputType};
use crate::ui::input_slider::{InputSlider, InputSliderParams};
use crate::ui::slider::{SliderParams, TrackColor};

pub struct Color {
    id: String,
    container: Container,
}

impl Color {
    pub fn rgba(&self) -> [f32; 4] {
        let Some(r) = self.container.get_element(0) else { return [0.0; 4] };
        let Some(g) = self.container.get_element(1) else { return [0.0; 4] };
        let Some(b) = self.container.get_element(2) else { return [0.0; 4] };
        let Some(a) = self.container.get_element(3) else { return [0.0; 4] };
        element!(r: InputSlider; else [0.0; 4]);
        element!(g: InputSlider; else [0.0; 4]);
        element!(b: InputSlider; else [0.0; 4]);
        element!(a: InputSlider; else [0.0; 4]);
        [r.normalized_position(), g.normalized_position(), b.normalized_position(), a.normalized_position()]
    }
}

pub struct ColorParams {
    pub id: String,
}

impl ColorParams {
    pub fn new(id: String) -> Self {
        Self {
            id,
        }
    }
}

impl UIElementConstructor for Color {
    type ConstructorParams = ColorParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let mut this = Container::new(
            ContainerLayout::Horizontal, ContainerAlignment::Middle, 10.0, 10.0, [0.0; 4], 0.0
        );
        for i in 0..4 {
            this.with::<InputSlider, _>(InputSliderParams::new(
                SliderParams::new(
                    format!("##{}_{i}_slider", params.id), TrackColor::Single([0.0; 4]), [0.8, 0.8, 0.8, 1.0],
                    100.0, 5.0, 10.0, 0.0, 255.0, 0.0, None
                ),
                InputParams::new(
                    format!("##{}_{i}_input", params.id), [0.2, 0.2, 0.2, 1.0], [1.0; 4],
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
            ));
        }

        let ptr = UIElementRef::from(Color {
            id: params.id,
            container: this,
        });

        container.add_element(ptr.clone());
        ptr
    }
}

impl UIElement for Color {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        self.container.total_size(ui)
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], draw_later: &mut DrawLater) {
        self.container.draw(ui, draw_list, at, draw_later);
        self.update();
    }
}

impl Color {
    fn update(&mut self) {
        let [r, g, b, a] = self.rgba();
        let Some(er) = self.container.get_element(0) else { return () };
        let Some(eg) = self.container.get_element(1) else { return () };
        let Some(eb) = self.container.get_element(2) else { return () };
        let Some(ea) = self.container.get_element(3) else { return () };
        element!(er: InputSlider; else ());
        element!(eg: InputSlider; else ());
        element!(eb: InputSlider; else ());
        element!(ea: InputSlider; else ());
        er.set_track_color(TrackColor::Gradient([
            [0.0, g, b, a],
            [1.0, g, b, a],
        ]));
        eg.set_track_color(TrackColor::Gradient([
            [r, 0.0, b, a],
            [r, 1.0, b, a],
        ]));
        eb.set_track_color(TrackColor::Gradient([
            [r, g, 0.0, a],
            [r, g, 1.0, a],
        ]));
        ea.set_track_color(TrackColor::Gradient([
            [r, g, b, 0.0],
            [r, g, b, 1.0],
        ]));
    }
}