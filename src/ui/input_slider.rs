use crate::ui::container::{Container, ContainerAlignment, ContainerLayout};
use crate::ui::element::{element, UIElement, UIElementConstructor, UIElementRef};
use crate::ui::input::{Input, InputParams, InputType};
use crate::ui::slider::{Slider, SliderParams, TrackColor};
use imgui::{DrawListMut, Ui};
use crate::ui::draw_later::DrawLater;

struct PrevStates(InputType, f32);

pub struct InputSlider {
    container: Container,
    slider_to_input: Box<dyn Fn(f32) -> InputType + Send + Sync>,
    input_to_slider: Box<dyn Fn(&InputType) -> f32 + Send + Sync>,
    prev_states: PrevStates,
}

pub struct InputSliderParams {
    pub slider_params: SliderParams,
    pub input_params: InputParams,
    pub slider_to_input: Box<dyn Fn(f32) -> InputType + Send + Sync>,
    pub input_to_slider: Box<dyn Fn(&InputType) -> f32 + Send + Sync>,
}

impl InputSliderParams {
    pub fn new(slider_params: SliderParams, input_params: InputParams,
               slider_to_input: Box<dyn Fn(f32) -> InputType + Send + Sync>,
               input_to_slider: Box<dyn Fn(&InputType) -> f32 + Send + Sync>) -> Self {
        Self {
            slider_params,
            input_params,
            slider_to_input,
            input_to_slider,
        }
    }
}

impl UIElementConstructor for InputSlider {
    type ConstructorParams = InputSliderParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let mut this = Container::new(
            ContainerLayout::Horizontal, ContainerAlignment::Middle, 10.0, 10.0, [0.0; 4], 0.0
        );
        let prev_states = PrevStates(params.input_params.ty.clone(), params.slider_params.position.clone());
        this.with::<Slider, _>(params.slider_params);
        this.with::<Input, _>(params.input_params);

        let ptr = UIElementRef::from(InputSlider {
            container: this,
            slider_to_input: params.slider_to_input,
            input_to_slider: params.input_to_slider,
            prev_states,
        });
        container.add_element(ptr.clone());
        ptr
    }
}

impl UIElement for InputSlider {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        self.container.total_size(ui)
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], draw_later: &mut DrawLater) {
        self.container.draw(ui, draw_list, at, draw_later);
        self.update();
    }
}

impl InputSlider {
    fn update(&mut self) -> Option<()> {
        let slider = self.container.get_element(0)?;
        let input = self.container.get_element(1)?;

        element!(slider: Slider; else None);
        element!(input: Input; else None);

        let diff1 = slider.normalized_position() != self.prev_states.1;
        let diff2 = input.ty() != self.prev_states.0;
        if diff1 {
            self.prev_states.1 = slider.normalized_position();
            input.set_ty((self.slider_to_input)(slider.normalized_position()));
        }
        if diff2 {
            self.prev_states.0 = input.ty();
            slider.set_normalized_position((self.input_to_slider)(&input.ty()));
        }

        Some(())
    }

    pub fn set_track_color(&mut self, track_color: TrackColor) {
        let Some(slider) = self.container.get_element(0) else { return; };
        element!(slider: Slider; else ());
        slider.set_track_color(track_color);
    }

    pub fn set_normalized_position(&mut self, pos: f32) {
        let Some(slider) = self.container.get_element(0) else { return; };
        element!(slider: Slider; else ());
        slider.set_normalized_position(pos);
        drop(slider);
        self.update();
    }

    pub fn set_position(&mut self, pos: f32) {
        let Some(slider) = self.container.get_element(0) else { return; };
        element!(slider: Slider; else ());
        slider.set_position(pos);
        drop(slider);
        self.update();
    }

    pub fn normalized_position(&self) -> f32 {
        let Some(slider) = self.container.get_element(0) else { return 0.0; };
        element!(slider: Slider; else 0.0);
        slider.normalized_position()
    }

    pub fn position(&self) -> f32 {
        let Some(slider) = self.container.get_element(0) else { return 0.0; };
        element!(slider: Slider; else 0.0);
        slider.position()
    }
}