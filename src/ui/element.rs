use crate::ui::container::Container;
use imgui::{DrawListMut, Ui};
use std::any::TypeId;
use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;

pub trait UIElementConstructor {
    type ConstructorParams;

    fn create_in_container(container: &mut Container, ui: &Ui, params: Self::ConstructorParams) -> UIElementRef;
}

pub trait UIElement {
    fn total_size(&self, ui: &Ui) -> [f32; 2];
    
    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2]);
}

#[derive(Clone)]
pub struct UIElementRef {
    id: TypeId,
    ptr: Rc<RefCell<dyn UIElement>>,
}

impl UIElementRef {
    pub fn get_generic(&self) -> Option<Ref<dyn UIElement>> {
        self.ptr.try_borrow().ok()
    }

    pub fn get_generic_mut(&self) -> Option<RefMut<dyn UIElement + 'static>> {
        self.ptr.try_borrow_mut().ok()
    }

    pub fn get<T: 'static>(&self) -> Option<Ref<T>> {
        if TypeId::of::<T>() != self.id {
            return None;
        }
        self.ptr.try_borrow().ok()
            .map(|t| Ref::map(t, |r| unsafe { &*(r as *const dyn UIElement as *const T) }))
    }

    pub fn get_mut<T: 'static>(&self) -> Option<RefMut<T>> {
        if TypeId::of::<T>() != self.id {
            return None;
        }
        self.ptr.try_borrow_mut().ok()
            .map(|t| RefMut::map(t, |r| unsafe { &mut *(r as *const dyn UIElement as *mut T) }))
    }
}

impl<T> From<T> for UIElementRef where T: UIElement + 'static {
    fn from(value: T) -> Self {
        Self {
            id: TypeId::of::<T>(),
            ptr: Rc::new(RefCell::from(value)),
        }
    }
}