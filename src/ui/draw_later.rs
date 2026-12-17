use std::mem;
use imgui::{DrawListMut, Ui};

pub type DrawLaterFn = Box<dyn FnOnce(&Ui, &DrawListMut, &mut DrawLater)>;

pub struct DrawLater {
    layers: Vec<Vec<DrawLaterFn>>,
}

impl DrawLater {
    pub fn new() -> Self {
        Self {
            layers: vec![],
        }
    }

    pub fn draw_later(&mut self, layer: usize, f: DrawLaterFn) {
        while self.layers.len() < layer + 1 {
            self.layers.push(vec![]);
        }
        self.layers[layer].push(f);
    }

    pub fn draw_now(&mut self, ui: &Ui, draw_list: &DrawListMut) {
        for layer in mem::take(&mut self.layers) {
            let mut draw_later = DrawLater::new();
            for f in layer {
                f(ui, draw_list, &mut draw_later);
            }
            draw_later.draw_now(ui, draw_list);
        }
    }
}