use crate::ui::container::Container;
use imgui::{DrawListMut, Ui};
use parking_lot::{MappedRwLockReadGuard, MappedRwLockWriteGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::any::TypeId;
use std::sync::{Arc, Weak};

pub trait UIElementConstructor {
    type ConstructorParams;

    fn create_in_container(container: &mut Container, params: Self::ConstructorParams) -> UIElementRef;
}

pub trait UIElement: Send + Sync {
    fn total_size(&self, ui: &Ui) -> [f32; 2];
    
    fn draw(&mut self, ui: &Ui, draw_list: &DrawListMut, at: [f32; 2], _draw_later: &mut DrawLater);
}

#[derive(Clone)]
pub struct UIElementRef {
    id: TypeId,
    ptr: Arc<RwLock<dyn UIElement>>,
}

impl UIElementRef {
    pub fn get_generic(&self) -> Option<RwLockReadGuard<dyn UIElement>> {
        self.ptr.try_read()
    }

    pub fn get_generic_mut(&self) -> Option<RwLockWriteGuard<dyn UIElement>> {
        self.ptr.try_write()
    }

    pub fn get<T: 'static>(&self) -> Option<MappedRwLockReadGuard<T>> {
        if TypeId::of::<T>() != self.id {
            return None;
        }
        self.ptr.try_read()
            .map(
                |t| RwLockReadGuard::map(
                    t, |r| unsafe { &*(r as *const dyn UIElement as *const T) }
                )
            )
    }

    pub fn get_mut<T: 'static>(&self) -> Option<MappedRwLockWriteGuard<T>> {
        if TypeId::of::<T>() != self.id {
            return None;
        }
        self.ptr.try_write()
            .map(
                |t| RwLockWriteGuard::map(
                    t, |r| unsafe { &mut *(r as *const dyn UIElement as *mut T) }
                )
            )
    }
}

#[derive(Clone)]
pub struct WeakUIElementRef {
    id: TypeId,
    ptr: Weak<RwLock<dyn UIElement>>,
}

impl<T> From<T> for UIElementRef where T: UIElement + 'static {
    fn from(value: T) -> Self {
        Self {
            id: TypeId::of::<T>(),
            ptr: Arc::new(RwLock::from(value)),
        }
    }
}

impl WeakUIElementRef {
    pub fn upgrade(&self) -> Option<UIElementRef> {
        self.ptr.upgrade().map(|ptr| UIElementRef { id: self.id, ptr })
    }
}

impl UIElementRef {
    pub fn downgrade(&self) -> WeakUIElementRef {
        WeakUIElementRef { id: self.id, ptr: Arc::downgrade(&self.ptr) }
    }
}

macro_rules! element {
    ($name:ident: $t:ty; else $ret:expr) => {
        let Some(mut $name) = $name.get_mut::<$t>() else {
            tracing::warn!("Couldn't get {}", stringify!($name));
            return $ret;
        };
    };
    ($name:ident: $t:ty = $x:expr; else $ret:expr) => {
        let Some(mut $name) = $x.get_mut::<$t>() else {
            tracing::warn!("Couldn't get {}", stringify!($name));
            return $ret;
        };
    };
}

use crate::ui::draw_later::DrawLater;
pub(crate) use element;