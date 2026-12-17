use imgui::{DrawListMut, Ui};
use ordered_float::OrderedFloat;
use crate::ui::draw_later::DrawLater;
use crate::ui::element::{element, UIElement, UIElementConstructor, UIElementRef};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContainerLayout {
    Vertical,
    Horizontal,
}

impl ContainerLayout {
    pub const fn vertical(&self) -> bool {
        matches!(self, Self::Vertical)
    }

    pub const fn horizontal(&self) -> bool {
        matches!(self, Self::Horizontal)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContainerAlignment {
    Start, // left or up
    Middle, // middle
    End, // right or down
}

impl ContainerAlignment {
    pub const fn start(&self) -> bool {
        matches!(self, Self::Start)
    }

    pub const fn middle(&self) -> bool {
        matches!(self, Self::Middle)
    }

    pub const fn end(&self) -> bool {
        matches!(self, Self::End)
    }
}

pub struct Container {
    pub layout: ContainerLayout,
    pub alignment: ContainerAlignment,
    pub elements: Vec<UIElementRef>,
    pub element_margin: f32,
    pub element_padding: f32,
    pub bg_color: [f32; 4],
    pub padding: f32,
}

impl Container {
    pub fn new(layout: ContainerLayout, alignment: ContainerAlignment, element_margin: f32,
               element_padding: f32, bg_color: [f32; 4], padding: f32) -> Self {
        Self {
            layout,
            alignment,
            elements: vec![],
            element_margin,
            element_padding,
            bg_color,
            padding,
        }
    }

    pub fn get_elements(&self) -> &[UIElementRef] {
        &self.elements
    }

    pub fn get_element(&self, i: usize) -> Option<UIElementRef> {
        self.elements.get(i).cloned()
    }

    pub fn add_element(&mut self, element: UIElementRef) {
        self.elements.push(element);
    }

    pub fn with_container<F: FnOnce(&mut Container) -> &mut Container>(&mut self, params: ContainerParams, f: F) -> &mut Self {
        let c = Self::create_in_container(self, params);
        element!(c: Container; else self);
        f(&mut *c);
        self
    }

    pub fn with<TElement: UIElement + UIElementConstructor<ConstructorParams = TParam>, TParam>(
        &mut self, p: TParam) -> &mut Self {

        TElement::create_in_container(self, p);
        self
    }
}

pub struct ContainerParams {
    pub layout: ContainerLayout,
    pub alignment: ContainerAlignment,
    pub element_margin: f32,
    pub element_padding: f32,
    pub bg_color: [f32; 4],
    pub padding: f32,
}

impl ContainerParams {
    pub fn new(layout: ContainerLayout, alignment: ContainerAlignment, element_margin: f32,
               element_padding: f32, bg_color: [f32; 4], padding: f32) -> Self {
        Self {
            layout,
            alignment,
            element_margin,
            element_padding,
            bg_color,
            padding,
        }
    }
}

impl UIElementConstructor for Container {
    type ConstructorParams = ContainerParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef {
        let this = Self {
            layout: params.layout,
            alignment: params.alignment,
            elements: vec![],
            element_margin: params.element_margin,
            element_padding: params.element_padding,
            bg_color: params.bg_color,
            padding: params.padding,
        };

        let this = UIElementRef::from(this);

        container.add_element(this.clone());

        this
    }
}

impl UIElement for Container {
    fn total_size(&self, ui: &Ui) -> [f32; 2] {
        let mut base = [self.padding; 2];
        let mut total_size = [OrderedFloat(0.0); 2];

        for element in &self.elements {
            let Some(element) = element.get_generic() else {
                tracing::warn!("Couldn't access UI element to calculate size");
                continue;
            };

            let size = element.total_size(ui);
            total_size[0] = total_size[0].max(OrderedFloat(size[0] + base[0]));
            total_size[1] = total_size[1].max(OrderedFloat(size[1] + base[1]));

            if self.layout.horizontal() {
                base[0] += size[0] + self.element_margin;
            } else {
                base[1] += size[1] + self.element_margin;
            }
        }

        [*total_size[0] + self.padding, *total_size[1] + self.padding]
    }

    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], draw_later: &mut DrawLater) {
        let total_size = self.total_size(ui);
        draw_list.add_rect(at, [at[0] + total_size[0], at[1] + total_size[1]], self.bg_color).filled(true).build();

        let inner_size = [total_size[0] - self.padding * 2.0, total_size[1] - self.padding * 2.0];
        let mut base = [at[0] + self.padding, at[1] + self.padding];

        for element in &self.elements {
            let Some(mut element) = element.get_generic_mut() else {
                tracing::warn!("Couldn't access UI element to draw");
                continue;
            };

            let element_size = element.total_size(ui);

            let aligned_base = if self.alignment.start() {
                base
            } else if self.alignment.middle() {
                if self.layout.vertical() {
                    [
                        base[0] + (inner_size[0] - element_size[0]) / 2.0,
                        base[1],
                    ]
                } else {
                    [
                        base[0],
                        base[1] + (inner_size[1] - element_size[1]) / 2.0,
                    ]
                }
            } else {
                if self.layout.vertical() {
                    [
                        base[0] + (inner_size[0] - element_size[0]),
                        base[1],
                    ]
                } else {
                    [
                        base[0],
                        base[1] + (inner_size[1] - element_size[1]),
                    ]
                }
            };
            element.draw(ui, draw_list, aligned_base, draw_later);

            if self.layout.horizontal() {
                base[0] += element_size[0] + self.element_margin;
            } else {
                base[1] += element_size[1] + self.element_margin;
            }
        }
    }
}