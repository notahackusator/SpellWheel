use imgui::{DrawListMut, MouseButton, Ui};
use crate::mouse::get_mouse_state;
use crate::ui::container::Container;
use crate::ui::draw_later::DrawLater;
use crate::ui::element::{UIElement, UIElementConstructor, UIElementRef};
use crate::util::Interpolate;

pub enum TrackColor {
    Single([f32; 4]),
    Gradient([[f32; 4]; 2])
}

pub struct Slider {
    id: String,
    track_color: TrackColor,
    slider_color: [f32; 4],
    track_width: f32,
    track_radius: f32,
    slider_radius: f32,
    position: f32,
    padding: f32,
    min: f32,
    max: f32,
    dragging: bool,
}

impl Slider {
    pub const fn set_track_color(&mut self, track_color: TrackColor) {
        self.track_color = track_color;
    }

    pub const fn set_normalized_position(&mut self, pos: f32) {
        self.position = pos;
    }

    pub const fn set_position(&mut self, pos: f32) {
        self.position = (pos - self.min) / (self.max - self.min);
    }

    pub const fn normalized_position(&self) -> f32 {
        self.position
    }

    pub const fn position(&self) -> f32 {
        self.min + self.position * (self.max - self.min)
    }
}

pub struct SliderParams {
    pub id: String,
    pub track_color: TrackColor,
    pub slider_color: [f32; 4],
    pub track_width: f32,
    pub track_radius: f32,
    pub slider_radius: f32,
    pub min: f32,
    pub max: f32,
    pub position: f32,
    pub padding: Option<f32>,
}

impl SliderParams {
    pub fn new(id: String, track_color: TrackColor, slider_color: [f32; 4], track_width: f32,
               track_radius: f32, slider_radius: f32, min: f32, max: f32, position: f32, padding: Option<f32>) -> Self {
        Self {
            id,
            track_color,
            slider_color,
            track_width,
            track_radius,
            slider_radius,
            min,
            max,
            position,
            padding,
        }
    }
}

impl UIElementConstructor for Slider {
    type ConstructorParams = SliderParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let this = Self {
            id: params.id,
            track_color: params.track_color,
            slider_color: params.slider_color,
            track_width: params.track_width,
            track_radius: params.track_radius,
            slider_radius: params.slider_radius,
            position: params.position,
            padding: params.padding.unwrap_or(container.element_padding),
            min: params.min,
            max: params.max,
            dragging: false,
        };

        let this = UIElementRef::from(this);

        container.add_element(this.clone());

        this
    }
}

impl UIElement for Slider {
    fn total_size(&self, _ui: &Ui) -> [f32; 2] {
        [
            self.track_width + self.track_radius.max(self.slider_radius) * 2.0 + self.padding * 2.0,
            self.track_radius.max(self.slider_radius) * 2.0 + self.padding * 2.0,
        ]
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], _draw_later: &mut DrawLater) {
        ui.set_cursor_screen_pos(at);
        let size = self.total_size(ui);
        let pos0 = [at[0] + self.padding + self.track_radius.max(self.slider_radius), at[1] + size[1] / 2.0];
        let pos1 = [at[0] + size[0] - self.padding - self.track_radius.max(self.slider_radius), at[1] + size[1] / 2.0];
        let c1 = [pos0[0], pos0[1] - self.track_radius];
        let c2 = [pos1[0], pos1[1] + self.track_radius];

        let [track_color_left, track_color_right] = match self.track_color {
            TrackColor::Single(color) => [color, color],
            TrackColor::Gradient(gradient) => gradient,
        };
        draw_list.add_circle(pos0, self.track_radius, track_color_left).filled(true).build();
        draw_list.add_circle(pos1, self.track_radius, track_color_right).filled(true).build();
        draw_list.add_rect_filled_multicolor(
            c1, c2, track_color_left, track_color_right, track_color_right, track_color_left
        );
        let pos = [
            self.position.interpolate(0.0, 1.0, pos0[0], pos1[0]),
            pos0[1],
        ];
        draw_list.add_circle(pos, self.slider_radius, self.slider_color).filled(true).build();

        if ui.is_mouse_clicked(MouseButton::Left) {
            self.dragging = ui.is_mouse_hovering_rect(
                [at[0] + self.padding, at[1] + self.padding],
                [at[0] + size[0] - self.padding, at[1] + size[1] - self.padding],
            );
        }

        if self.dragging && ui.is_mouse_down(MouseButton::Left) {
            let pos = get_mouse_state().mouse_pos();
            self.position = pos[0].interpolate(pos0[0], pos1[0], 0.0, 1.0).clamp(0.0, 1.0);
        }

        if ui.is_mouse_released(MouseButton::Left) {
            self.dragging = false;
        }
    }
}