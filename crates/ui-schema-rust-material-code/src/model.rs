// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host-cm@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_kit_codemirror::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// the library's own record useEditorThemeuseEditorTheme_FontSizeColorCaretColor (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useEditorThemeuseEditorTheme_FontSizeColorCaretColor {
    pub f_fontSize: Option<V>,
    pub f_color: Option<V>,
    pub f_caretColor: Option<V>,
    pub f_backgroundColor: Option<V>,
    pub f_width: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useEditorThemeuseEditorTheme_FontSizeColorCaretColor {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useEditorThemeuseEditorTheme_FontSizeColorCaretColor { f_fontSize: None, f_color: None, f_caretColor: None, f_backgroundColor: None, f_width: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useEditorThemeuseEditorTheme_FontSizeColorCaretColor {
    pub const KEYS: [&'static str; 5] = ["fontSize", "color", "caretColor", "backgroundColor", "width"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_fontSize.as_ref().map(|x| (*x).clone()),
            1 => self.f_color.as_ref().map(|x| (*x).clone()),
            2 => self.f_caretColor.as_ref().map(|x| (*x).clone()),
            3 => self.f_backgroundColor.as_ref().map(|x| (*x).clone()),
            4 => self.f_width.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(5 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 5 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 5) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_fontSize = Some(x.clone()); }
                    1 => { r.f_color = Some(x.clone()); }
                    2 => { r.f_caretColor = Some(x.clone()); }
                    3 => { r.f_backgroundColor = Some(x.clone()); }
                    4 => { r.f_width = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_fontSize = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_color = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_caretColor = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_backgroundColor = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_width = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record useEditorThemeuseEditorTheme_OutlineBorderRadius (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useEditorThemeuseEditorTheme_OutlineBorderRadius {
    pub f_outline: Option<V>,
    pub f_borderRadius: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useEditorThemeuseEditorTheme_OutlineBorderRadius {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useEditorThemeuseEditorTheme_OutlineBorderRadius { f_outline: None, f_borderRadius: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useEditorThemeuseEditorTheme_OutlineBorderRadius {
    pub const KEYS: [&'static str; 2] = ["outline", "borderRadius"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_outline.as_ref().map(|x| (*x).clone()),
            1 => self.f_borderRadius.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(2 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 2 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 2) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_outline = Some(x.clone()); }
                    1 => { r.f_borderRadius = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_outline = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_borderRadius = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record useEditorThemeuseEditorTheme_CaretColorLineHeightPaddingTop (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useEditorThemeuseEditorTheme_CaretColorLineHeightPaddingTop {
    pub f_caretColor: Option<V>,
    pub f_lineHeight: Option<V>,
    pub f_paddingTop: Option<V>,
    pub f_paddingBottom: Option<V>,
    pub f_padding: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useEditorThemeuseEditorTheme_CaretColorLineHeightPaddingTop {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useEditorThemeuseEditorTheme_CaretColorLineHeightPaddingTop { f_caretColor: None, f_lineHeight: None, f_paddingTop: None, f_paddingBottom: None, f_padding: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useEditorThemeuseEditorTheme_CaretColorLineHeightPaddingTop {
    pub const KEYS: [&'static str; 5] = ["caretColor", "lineHeight", "paddingTop", "paddingBottom", "padding"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_caretColor.as_ref().map(|x| (*x).clone()),
            1 => self.f_lineHeight.as_ref().map(|x| (*x).clone()),
            2 => self.f_paddingTop.as_ref().map(|x| (*x).clone()),
            3 => self.f_paddingBottom.as_ref().map(|x| (*x).clone()),
            4 => self.f_padding.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(5 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 5 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 5) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_caretColor = Some(x.clone()); }
                    1 => { r.f_lineHeight = Some(x.clone()); }
                    2 => { r.f_paddingTop = Some(x.clone()); }
                    3 => { r.f_paddingBottom = Some(x.clone()); }
                    4 => { r.f_padding = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_caretColor = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_lineHeight = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_paddingTop = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_paddingBottom = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_padding = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record useEditorThemeuseEditorTheme_BackgroundColorColorBorder (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useEditorThemeuseEditorTheme_BackgroundColorColorBorder {
    pub f_backgroundColor: Option<V>,
    pub f_color: Option<V>,
    pub f_border: Option<V>,
    pub f_borderTopLeftRadius: Option<V>,
    pub f_borderBottomLeftRadius: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useEditorThemeuseEditorTheme_BackgroundColorColorBorder {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useEditorThemeuseEditorTheme_BackgroundColorColorBorder { f_backgroundColor: None, f_color: None, f_border: None, f_borderTopLeftRadius: None, f_borderBottomLeftRadius: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useEditorThemeuseEditorTheme_BackgroundColorColorBorder {
    pub const KEYS: [&'static str; 5] = ["backgroundColor", "color", "border", "borderTopLeftRadius", "borderBottomLeftRadius"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_backgroundColor.as_ref().map(|x| (*x).clone()),
            1 => self.f_color.as_ref().map(|x| (*x).clone()),
            2 => self.f_border.as_ref().map(|x| (*x).clone()),
            3 => self.f_borderTopLeftRadius.as_ref().map(|x| (*x).clone()),
            4 => self.f_borderBottomLeftRadius.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(5 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 5 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 5) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_backgroundColor = Some(x.clone()); }
                    1 => { r.f_color = Some(x.clone()); }
                    2 => { r.f_border = Some(x.clone()); }
                    3 => { r.f_borderTopLeftRadius = Some(x.clone()); }
                    4 => { r.f_borderBottomLeftRadius = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_backgroundColor = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_color = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_border = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_borderTopLeftRadius = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_borderBottomLeftRadius = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record useEditorThemeuseEditorTheme_PaddingBackgroundColorBorderColor (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useEditorThemeuseEditorTheme_PaddingBackgroundColorBorderColor {
    pub f_padding: Option<V>,
    pub f_backgroundColor: Option<V>,
    pub f_borderColor: Option<V>,
    pub f_color: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useEditorThemeuseEditorTheme_PaddingBackgroundColorBorderColor {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useEditorThemeuseEditorTheme_PaddingBackgroundColorBorderColor { f_padding: None, f_backgroundColor: None, f_borderColor: None, f_color: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useEditorThemeuseEditorTheme_PaddingBackgroundColorBorderColor {
    pub const KEYS: [&'static str; 4] = ["padding", "backgroundColor", "borderColor", "color"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_padding.as_ref().map(|x| (*x).clone()),
            1 => self.f_backgroundColor.as_ref().map(|x| (*x).clone()),
            2 => self.f_borderColor.as_ref().map(|x| (*x).clone()),
            3 => self.f_color.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(4 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 4 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 4) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_padding = Some(x.clone()); }
                    1 => { r.f_backgroundColor = Some(x.clone()); }
                    2 => { r.f_borderColor = Some(x.clone()); }
                    3 => { r.f_color = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_padding = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_backgroundColor = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_borderColor = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_color = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight {
    pub f_tag: Option<V>,
    pub f_textDecoration: Option<V>,
    pub f_fontWeight: Option<V>,
    pub f_color: Option<V>,
    pub f_fontStyle: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: None, f_textDecoration: None, f_fontWeight: None, f_color: None, f_fontStyle: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight {
    pub const KEYS: [&'static str; 5] = ["tag", "textDecoration", "fontWeight", "color", "fontStyle"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_tag.as_ref().map(|x| (*x).clone()),
            1 => self.f_textDecoration.as_ref().map(|x| (*x).clone()),
            2 => self.f_fontWeight.as_ref().map(|x| (*x).clone()),
            3 => self.f_color.as_ref().map(|x| (*x).clone()),
            4 => self.f_fontStyle.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(5 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 5 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 5) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_tag = Some(x.clone()); }
                    1 => { r.f_textDecoration = Some(x.clone()); }
                    2 => { r.f_fontWeight = Some(x.clone()); }
                    3 => { r.f_color = Some(x.clone()); }
                    4 => { r.f_fontStyle = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_tag = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_textDecoration = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_fontWeight = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_color = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_fontStyle = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}

/// typed entry of useHighlightStyle_useHighlightStyle (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useHighlightStyle_useHighlightStyle(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useHighlightStyle_useHighlightStyle(bound, a_0)); }
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_arg_0 = arg(args, 0);
    if matches!(v_arg_0, V::Undef) {
        crate::rt::put_v(&mut v_arg_0, obj(vec![]));
    }
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("headlineUnderline"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "headlineUnderline")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, V::Bool(true));
    }
    let mut v_headlineUnderline = crate::rt::Lv::of(v_part_2.clone());
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_4 = crate::rt::Lv::of(destructure(&*v_port_3, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_3, "palette")?));
    return Ok((adapters::derived(&[crate::rt::with_typed(proc_value(p_useHighlightStyle_useHighlightStyle_lambda_15, vec![v_headlineUnderline.clone(), v_palette.clone()], ""), 2876370679, t_useHighlightStyle_useHighlightStyle_lambda_15 as usize), arr(vec![v_headlineUnderline.clone(), member_lit(&*v_palette, "mode")?, member_lit(&member_lit(&*v_palette, "text")?, "secondary")?, member_lit(&member_lit(&*v_palette, "error")?, "main")?])]) /* state.derived */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useHighlightStyle (packages/material-code/src/useHighlightStyle/useHighlightStyle.ts)
/// @origin @ui-schema/material-code@0.0.0/useHighlightStyle/useHighlightStyle.ts:6#useHighlightStyle
pub fn p_useHighlightStyle_useHighlightStyle(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    if matches!(v_arg_0, V::Undef) {
        crate::rt::put_v(&mut v_arg_0, obj(vec![]));
    }
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("headlineUnderline"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "headlineUnderline")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, V::Bool(true));
    }
    let mut v_headlineUnderline = crate::rt::Lv::of(v_part_2.clone());
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_4 = crate::rt::Lv::of(destructure(&*v_port_3, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_3, "palette")?));
    return Ok((adapters::derived(&[crate::rt::with_typed(proc_value(p_useHighlightStyle_useHighlightStyle_lambda_15, vec![v_headlineUnderline.clone(), v_palette.clone()], ""), 2876370679, t_useHighlightStyle_useHighlightStyle_lambda_15 as usize), arr(vec![v_headlineUnderline.clone(), member_lit(&*v_palette, "mode")?, member_lit(&member_lit(&*v_palette, "text")?, "secondary")?, member_lit(&member_lit(&*v_palette, "error")?, "main")?])]) /* state.derived */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useEditorTheme_useEditorTheme (bool, &V, &V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useEditorTheme_useEditorTheme(bound: &[V], a_0: bool, a_1: &V, a_2: &V, a_3: &V, a_4: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useEditorTheme_useEditorTheme(bound, a_0, a_1, a_2, a_3, a_4)); }
    let ao_typed_args = [V::Bool(a_0), V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_readOnly = args.get(0).unwrap_or(&V::Undef);
    let v_dense = args.get(1).unwrap_or(&V::Undef);
    let v_customVariant = args.get(2).unwrap_or(&V::Undef);
    let v_customStyles = args.get(3).unwrap_or(&V::Undef);
    let mut v_styleOverride = arg(args, 4);
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_opt_10 = crate::rt::Lv::undef();
    let mut v_opt_11 = crate::rt::Lv::undef();
    let mut v_opt_12 = crate::rt::Lv::undef();
    if matches!(v_styleOverride, V::Undef) {
        crate::rt::put_v(&mut v_styleOverride, obj(vec![]));
    }
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_spacing = crate::rt::Lv::of((member_lit(&*v_port_1, "spacing")?));
    let mut v_shape = crate::rt::Lv::of((member_lit(&*v_port_1, "shape")?));
    let mut v_components = crate::rt::Lv::of((member_lit(&*v_port_1, "components")?));
    let mut v_t_9 = crate::rt::Lv::of((*v_customVariant).clone());
    if !(truthy(&*v_t_9)) {
        if ((strict_eq(&*v_components, &V::Null)) || matches!(*v_components, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, member_lit(&*v_components, "MuiTextField")?);
        }
        if ((strict_eq(&*v_opt_7, &V::Null)) || matches!(*v_opt_7, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_8, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_8, member_lit(&*v_opt_7, "defaultProps")?);
        }
        crate::rt::put_v(&mut *v_t_9, (if ((strict_eq(&*v_opt_8, &V::Null)) || matches!(*v_opt_8, V::Undef)) { V::Undef } else { member_lit(&*v_opt_8, "variant")? }));
    }
    let mut v_variant = crate::rt::Lv::of((if (truthy(&*v_t_9)) { v_t_9.clone() } else { crate::lit!("standard") }));
    if ((strict_eq(&*v_components, &V::Null)) || matches!(*v_components, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_10, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_10, member_lit(&*v_components, "MuiOutlinedInput")?);
    }
    if ((strict_eq(&*v_opt_10, &V::Null)) || matches!(*v_opt_10, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_11, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_11, member_lit(&*v_opt_10, "styleOverrides")?);
    }
    if ((strict_eq(&*v_opt_11, &V::Null)) || matches!(*v_opt_11, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_12, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_12, member_lit(&*v_opt_11, "root")?);
    }
    let mut v_styleBorderRadius = crate::rt::Lv::of((if ((strict_eq(&*v_opt_12, &V::Null)) || matches!(*v_opt_12, V::Undef)) { V::Undef } else { member_lit(&*v_opt_12, "borderRadius")? }));
    let mut v_borderRadiusTmp = crate::rt::Lv::of((if truthy(&not(&is_undefined(&*v_styleBorderRadius))) { v_styleBorderRadius.clone() } else { member_lit(&*v_shape, "borderRadius")? }));
    let mut v_borderRadius = crate::rt::Lv::of((if (strict_eq(&*v_variant, &crate::lit!("standard"))) { (if (type_is(&*v_borderRadiusTmp, "number")) { add(&*v_borderRadiusTmp, &crate::lit!("px"))? } else { v_borderRadiusTmp.clone() }) } else { n(0.0_f64) }));
    let mut v_check_13 = crate::rt::Lv::of(destructure(&v_styleOverride, &crate::lit!("cmEditor"), &crate::lit!("styleOverride"))?);
    let mut v_cmEditor = crate::rt::Lv::of((member_lit(&v_styleOverride, "cmEditor")?));
    let mut v_cmScroller = crate::rt::Lv::of((member_lit(&v_styleOverride, "cmScroller")?));
    let mut v_cmContent = crate::rt::Lv::of((member_lit(&v_styleOverride, "cmContent")?));
    let mut v_styleMap = crate::rt::Lv::of((adapters::derived(&[proc_value(p_useEditorTheme_useEditorTheme_lambda_16, vec![(*v_customStyles).clone(), v_palette.clone(), (*v_dense).clone(), v_spacing.clone()], ""), arr(vec![(*v_customStyles).clone(), (*v_dense).clone(), v_palette.clone(), v_spacing.clone()])]) /* state.derived */?));
    return Ok((adapters::derived(&[crate::rt::with_typed(proc_value(p_useEditorTheme_useEditorTheme_lambda_17, vec![v_styleMap.clone(), v_variant.clone(), v_borderRadius.clone(), v_cmEditor.clone(), (*v_readOnly).clone(), v_cmContent.clone(), v_cmScroller.clone(), v_palette.clone(), v_spacing.clone()], ""), 2876370679, t_useEditorTheme_useEditorTheme_lambda_17 as usize), arr(vec![v_palette.clone(), v_spacing.clone(), (*v_readOnly).clone(), v_styleMap.clone(), v_borderRadius.clone(), v_variant.clone(), v_cmEditor.clone(), v_cmScroller.clone(), v_cmContent.clone()])]) /* state.derived */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useEditorTheme (packages/material-code/src/useEditorTheme/useEditorTheme.ts)
/// @origin @ui-schema/material-code@0.0.0/useEditorTheme/useEditorTheme.ts:28#useEditorTheme
pub fn p_useEditorTheme_useEditorTheme(bound: &[V], args: &[V]) -> R {
    let v_readOnly = args.get(0).unwrap_or(&V::Undef);
    let v_dense = args.get(1).unwrap_or(&V::Undef);
    let v_customVariant = args.get(2).unwrap_or(&V::Undef);
    let v_customStyles = args.get(3).unwrap_or(&V::Undef);
    let mut v_styleOverride = arg(args, 4);
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_opt_10 = crate::rt::Lv::undef();
    let mut v_opt_11 = crate::rt::Lv::undef();
    let mut v_opt_12 = crate::rt::Lv::undef();
    if matches!(v_styleOverride, V::Undef) {
        crate::rt::put_v(&mut v_styleOverride, obj(vec![]));
    }
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_spacing = crate::rt::Lv::of((member_lit(&*v_port_1, "spacing")?));
    let mut v_shape = crate::rt::Lv::of((member_lit(&*v_port_1, "shape")?));
    let mut v_components = crate::rt::Lv::of((member_lit(&*v_port_1, "components")?));
    let mut v_t_9 = crate::rt::Lv::of((*v_customVariant).clone());
    if !(truthy(&*v_t_9)) {
        if ((strict_eq(&*v_components, &V::Null)) || matches!(*v_components, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, member_lit(&*v_components, "MuiTextField")?);
        }
        if ((strict_eq(&*v_opt_7, &V::Null)) || matches!(*v_opt_7, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_8, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_8, member_lit(&*v_opt_7, "defaultProps")?);
        }
        crate::rt::put_v(&mut *v_t_9, (if ((strict_eq(&*v_opt_8, &V::Null)) || matches!(*v_opt_8, V::Undef)) { V::Undef } else { member_lit(&*v_opt_8, "variant")? }));
    }
    let mut v_variant = crate::rt::Lv::of((if (truthy(&*v_t_9)) { v_t_9.clone() } else { crate::lit!("standard") }));
    if ((strict_eq(&*v_components, &V::Null)) || matches!(*v_components, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_10, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_10, member_lit(&*v_components, "MuiOutlinedInput")?);
    }
    if ((strict_eq(&*v_opt_10, &V::Null)) || matches!(*v_opt_10, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_11, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_11, member_lit(&*v_opt_10, "styleOverrides")?);
    }
    if ((strict_eq(&*v_opt_11, &V::Null)) || matches!(*v_opt_11, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_12, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_12, member_lit(&*v_opt_11, "root")?);
    }
    let mut v_styleBorderRadius = crate::rt::Lv::of((if ((strict_eq(&*v_opt_12, &V::Null)) || matches!(*v_opt_12, V::Undef)) { V::Undef } else { member_lit(&*v_opt_12, "borderRadius")? }));
    let mut v_borderRadiusTmp = crate::rt::Lv::of((if truthy(&not(&is_undefined(&*v_styleBorderRadius))) { v_styleBorderRadius.clone() } else { member_lit(&*v_shape, "borderRadius")? }));
    let mut v_borderRadius = crate::rt::Lv::of((if (strict_eq(&*v_variant, &crate::lit!("standard"))) { (if (type_is(&*v_borderRadiusTmp, "number")) { add(&*v_borderRadiusTmp, &crate::lit!("px"))? } else { v_borderRadiusTmp.clone() }) } else { n(0.0_f64) }));
    let mut v_check_13 = crate::rt::Lv::of(destructure(&v_styleOverride, &crate::lit!("cmEditor"), &crate::lit!("styleOverride"))?);
    let mut v_cmEditor = crate::rt::Lv::of((member_lit(&v_styleOverride, "cmEditor")?));
    let mut v_cmScroller = crate::rt::Lv::of((member_lit(&v_styleOverride, "cmScroller")?));
    let mut v_cmContent = crate::rt::Lv::of((member_lit(&v_styleOverride, "cmContent")?));
    let mut v_styleMap = crate::rt::Lv::of((adapters::derived(&[proc_value(p_useEditorTheme_useEditorTheme_lambda_16, vec![(*v_customStyles).clone(), v_palette.clone(), (*v_dense).clone(), v_spacing.clone()], ""), arr(vec![(*v_customStyles).clone(), (*v_dense).clone(), v_palette.clone(), v_spacing.clone()])]) /* state.derived */?));
    return Ok((adapters::derived(&[crate::rt::with_typed(proc_value(p_useEditorTheme_useEditorTheme_lambda_17, vec![v_styleMap.clone(), v_variant.clone(), v_borderRadius.clone(), v_cmEditor.clone(), (*v_readOnly).clone(), v_cmContent.clone(), v_cmScroller.clone(), v_palette.clone(), v_spacing.clone()], ""), 2876370679, t_useEditorTheme_useEditorTheme_lambda_17 as usize), arr(vec![v_palette.clone(), v_spacing.clone(), (*v_readOnly).clone(), v_styleMap.clone(), v_borderRadius.clone(), v_variant.clone(), v_cmEditor.clone(), v_cmScroller.clone(), v_cmContent.clone()])]) /* state.derived */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetCode_WidgetCode (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetCode_WidgetCode(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetCode_WidgetCode(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_20 = crate::rt::Lv::undef();
    let mut v_opt_22 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_t_33 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_31 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_t_37 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_t_40 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_readOnlyProp = crate::rt::Lv::of((member_lit(v_arg_0, "readOnly")?));
    let mut v_CodeMirror = crate::rt::Lv::of((member_lit(v_arg_0, "CodeMirror")?));
    let mut v_extensions = crate::rt::Lv::of((member_lit(v_arg_0, "extensions")?));
    let mut v_barBegin = crate::rt::Lv::of((member_lit(v_arg_0, "barBegin")?));
    let mut v_barContent = crate::rt::Lv::of((member_lit(v_arg_0, "barContent")?));
    let mut v_barEnd = crate::rt::Lv::of((member_lit(v_arg_0, "barEnd")?));
    let mut v_formatValue = crate::rt::Lv::of((member_lit(v_arg_0, "formatValue")?));
    let mut v_CustomCodeBar = crate::rt::Lv::of((member_lit(v_arg_0, "CodeBar")?));
    let mut v_handleOnChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_WidgetCode_WidgetCode_lambda_18, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()])]) /* state.derived-function */?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_20, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_20, (method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], true, false, "schema?.getIn")?));
    }
    let mut v_hideTitle = crate::rt::Lv::of(v_opt_20.clone());
    let mut v_t_23 = crate::rt::Lv::of(v_readOnlyProp.clone());
    if !(truthy(&*v_t_23)) {
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_22, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_22, (method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], true, false, "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_23, v_opt_22.clone());
    }
    let mut v_readOnly = crate::rt::Lv::of(v_t_23.clone());
    let mut v_classNameContent = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetCode_WidgetCode_lambda_19, vec![v_showValidity.clone(), v_valid.clone()], ""), arr(vec![v_valid.clone(), v_showValidity.clone()])]) /* state.derived */?));
    let mut v_CodeBarComp = crate::rt::Lv::of((if (truthy(&*v_CustomCodeBar)) { v_CustomCodeBar.clone() } else { declared_value(crate::rt::with_typed(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), 2209869151, t_CodeBar_CodeBar as usize), p_CodeBar_CodeBar as ProcFn) }));
    let mut v_t_25 = crate::rt::Lv::of((if (truthy(&*v_required)) { v_required.clone() } else { v_formatValue.clone() }));
    let mut v_showTitle = crate::rt::Lv::of((if (truthy(&*v_t_25)) { v_t_25.clone() } else { not(&V::Bool(truthy(&*v_hideTitle))) }));
    let mut v_port_26 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&*v_showTitle)) {
        crate::rt::put_v(&mut *v_port_27, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        crate::rt::put_v(&mut *v_port_28, adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?);
        crate::rt::put_v(&mut *v_t_29, not(&V::Bool(truthy(&*v_valid))));
        if (truthy(&*v_hideTitle)) {
            crate::rt::put_v(&mut *v_t_33, V::Null);
        } else {
            crate::rt::put_v(&mut *v_port_30, adapters::port("framework.fragment", &[], "")?);
            crate::rt::put_v(&mut *v_port_31, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_t_33, (adapters::port("framework.element", &[v_port_30.clone(), V::Null, v_port_31.clone(), (if (truthy(&*v_required)) { crate::lit!(" *") } else { V::Null })], "")?));
        }
        if (truthy(&*v_formatValue)) {
            crate::rt::put_v(&mut *v_port_34, adapters::port("framework.fragment", &[], "")?);
            crate::rt::put_v(&mut *v_port_35, adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", add(&crate::lit!("formats."), &*v_formatValue)?), ("fallback", v_formatValue.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_t_37, (adapters::port("framework.element", &[v_port_34.clone(), V::Null, (if (truthy(&*v_hideTitle)) { V::Null } else { crate::lit!(" (") }), v_port_35.clone(), (if (truthy(&*v_hideTitle)) { V::Null } else { crate::lit!(")") })], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_37, V::Null);
        }
        crate::rt::put_v(&mut *v_port_38, adapters::element(v_port_28.clone(), &[("error", (if truthy(&*v_t_29) { v_showValidity.clone() } else { v_t_29.clone() }))], &[v_t_33.clone(), v_t_37.clone()], "")?);
        crate::rt::put_v(&mut *v_t_40, (adapters::element(v_port_27.clone(), &[("mb", n(0.5_f64))], &[v_port_38.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_40, V::Null);
    }
    let mut v_called_41 = crate::rt::Lv::of(method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?);
    let mut v_port_42 = crate::rt::Lv::of(adapters::element(v_CodeMirror.clone(), &[("value", (if (truthy(&*v_value)) { v_value.clone() } else { crate::lit!("") })), ("onChange", (if (truthy(&*v_readOnly)) { V::Undef } else { v_handleOnChange.clone() })), ("extensions", v_extensions.clone()), ("classNameContent", v_classNameContent.clone()), ("dense", v_called_41.clone())], &[], "")?);
    let mut v_port_43 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    let mut v_port_44 = crate::rt::Lv::of(adapters::element(v_CodeBarComp.clone(), &[("schema", v_schema.clone()), ("barBegin", v_barBegin.clone()), ("barContent", v_barContent.clone()), ("barEnd", v_barEnd.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_26.clone(), V::Null, v_t_40.clone(), v_port_42.clone(), v_port_43.clone(), v_port_44.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetCode (packages/material-code/src/WidgetCode/WidgetCode.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCode/WidgetCode.tsx:31#WidgetCode
pub fn p_WidgetCode_WidgetCode(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetCode_WidgetCode(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_20 = crate::rt::Lv::undef();
    let mut v_opt_22 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_t_33 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_31 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_t_37 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_t_40 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_readOnlyProp = crate::rt::Lv::of((member_lit(v_arg_0, "readOnly")?));
    let mut v_CodeMirror = crate::rt::Lv::of((member_lit(v_arg_0, "CodeMirror")?));
    let mut v_extensions = crate::rt::Lv::of((member_lit(v_arg_0, "extensions")?));
    let mut v_barBegin = crate::rt::Lv::of((member_lit(v_arg_0, "barBegin")?));
    let mut v_barContent = crate::rt::Lv::of((member_lit(v_arg_0, "barContent")?));
    let mut v_barEnd = crate::rt::Lv::of((member_lit(v_arg_0, "barEnd")?));
    let mut v_formatValue = crate::rt::Lv::of((member_lit(v_arg_0, "formatValue")?));
    let mut v_CustomCodeBar = crate::rt::Lv::of((member_lit(v_arg_0, "CodeBar")?));
    let mut v_handleOnChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_WidgetCode_WidgetCode_lambda_18, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()])]) /* state.derived-function */?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_20, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_20, (method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], true, false, "schema?.getIn")?));
    }
    let mut v_hideTitle = crate::rt::Lv::of(v_opt_20.clone());
    let mut v_t_23 = crate::rt::Lv::of(v_readOnlyProp.clone());
    if !(truthy(&*v_t_23)) {
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_22, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_22, (method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], true, false, "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_23, v_opt_22.clone());
    }
    let mut v_readOnly = crate::rt::Lv::of(v_t_23.clone());
    let mut v_classNameContent = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetCode_WidgetCode_lambda_19, vec![v_showValidity.clone(), v_valid.clone()], ""), arr(vec![v_valid.clone(), v_showValidity.clone()])]) /* state.derived */?));
    let mut v_CodeBarComp = crate::rt::Lv::of((if (truthy(&*v_CustomCodeBar)) { v_CustomCodeBar.clone() } else { declared_value(crate::rt::with_typed(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), 2209869151, t_CodeBar_CodeBar as usize), p_CodeBar_CodeBar as ProcFn) }));
    let mut v_t_25 = crate::rt::Lv::of((if (truthy(&*v_required)) { v_required.clone() } else { v_formatValue.clone() }));
    let mut v_showTitle = crate::rt::Lv::of((if (truthy(&*v_t_25)) { v_t_25.clone() } else { not(&V::Bool(truthy(&*v_hideTitle))) }));
    let mut v_port_26 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&*v_showTitle)) {
        crate::rt::put_v(&mut *v_port_27, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        crate::rt::put_v(&mut *v_port_28, adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?);
        crate::rt::put_v(&mut *v_t_29, not(&V::Bool(truthy(&*v_valid))));
        if (truthy(&*v_hideTitle)) {
            crate::rt::put_v(&mut *v_t_33, V::Null);
        } else {
            crate::rt::put_v(&mut *v_port_30, adapters::port("framework.fragment", &[], "")?);
            crate::rt::put_v(&mut *v_port_31, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_t_33, (adapters::port("framework.element", &[v_port_30.clone(), V::Null, v_port_31.clone(), (if (truthy(&*v_required)) { crate::lit!(" *") } else { V::Null })], "")?));
        }
        if (truthy(&*v_formatValue)) {
            crate::rt::put_v(&mut *v_port_34, adapters::port("framework.fragment", &[], "")?);
            crate::rt::put_v(&mut *v_port_35, adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", add(&crate::lit!("formats."), &*v_formatValue)?), ("fallback", v_formatValue.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_t_37, (adapters::port("framework.element", &[v_port_34.clone(), V::Null, (if (truthy(&*v_hideTitle)) { V::Null } else { crate::lit!(" (") }), v_port_35.clone(), (if (truthy(&*v_hideTitle)) { V::Null } else { crate::lit!(")") })], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_37, V::Null);
        }
        crate::rt::put_v(&mut *v_port_38, adapters::element(v_port_28.clone(), &[("error", (if truthy(&*v_t_29) { v_showValidity.clone() } else { v_t_29.clone() }))], &[v_t_33.clone(), v_t_37.clone()], "")?);
        crate::rt::put_v(&mut *v_t_40, (adapters::element(v_port_27.clone(), &[("mb", n(0.5_f64))], &[v_port_38.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_40, V::Null);
    }
    let mut v_called_41 = crate::rt::Lv::of(method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?);
    let mut v_port_42 = crate::rt::Lv::of(adapters::element(v_CodeMirror.clone(), &[("value", (if (truthy(&*v_value)) { v_value.clone() } else { crate::lit!("") })), ("onChange", (if (truthy(&*v_readOnly)) { V::Undef } else { v_handleOnChange.clone() })), ("extensions", v_extensions.clone()), ("classNameContent", v_classNameContent.clone()), ("dense", v_called_41.clone())], &[], "")?);
    let mut v_port_43 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    let mut v_port_44 = crate::rt::Lv::of(adapters::element(v_CodeBarComp.clone(), &[("schema", v_schema.clone()), ("barBegin", v_barBegin.clone()), ("barContent", v_barContent.clone()), ("barEnd", v_barEnd.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_26.clone(), V::Null, v_t_40.clone(), v_port_42.clone(), v_port_43.clone(), v_port_44.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetCodeSelectable_WidgetCodeSelectable (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetCodeSelectable_WidgetCodeSelectable(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetCodeSelectable_WidgetCodeSelectable(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_24 = crate::rt::Lv::undef();
    let mut v_opt_26 = crate::rt::Lv::undef();
    let mut v_t_36 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_31 = crate::rt::Lv::undef();
    let mut v_t_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_opt_42 = crate::rt::Lv::undef();
    let mut v_opt_44 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_readOnlyProp = crate::rt::Lv::of((member_lit(v_arg_0, "readOnly")?));
    let mut v_CodeMirror = crate::rt::Lv::of((member_lit(v_arg_0, "CodeMirror")?));
    let mut v_extensions = crate::rt::Lv::of((member_lit(v_arg_0, "extensions")?));
    let mut v_formatValue = crate::rt::Lv::of((member_lit(v_arg_0, "formatValue")?));
    let mut v_formatKey = crate::rt::Lv::of((member_lit(v_arg_0, "formatKey")?));
    let mut v_valueKey = crate::rt::Lv::of((member_lit(v_arg_0, "valueKey")?));
    let mut v_barContent = crate::rt::Lv::of((member_lit(v_arg_0, "barContent")?));
    let mut v_barEnd = crate::rt::Lv::of((member_lit(v_arg_0, "barEnd")?));
    let mut v_part_18 = crate::rt::Lv::of(member_lit(v_arg_0, "selectSize")?);
    if matches!(*v_part_18, V::Undef) {
        crate::rt::put_v(&mut *v_part_18, crate::lit!("small"));
    }
    let mut v_selectSize = crate::rt::Lv::of(v_part_18.clone());
    let mut v_onChangeFormat = crate::rt::Lv::of((member_lit(v_arg_0, "onChangeFormat")?));
    let mut v_CustomCodeBar = crate::rt::Lv::of((member_lit(v_arg_0, "CodeBar")?));
    let mut v_handleOnChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20, vec![v_onChange.clone(), v_storeKeys.clone(), v_valueKey.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_valueKey.clone()])]) /* state.derived-function */?));
    let mut v_handleOnChangeFormat = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21, vec![v_onChangeFormat.clone(), v_onChange.clone(), v_storeKeys.clone(), v_formatKey.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_onChangeFormat.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_formatKey.clone()])]) /* state.derived-function */?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_24, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_24, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema?.getIn")?));
    }
    let mut v_hideTitle = crate::rt::Lv::of(v_opt_24.clone());
    let mut v_t_27 = crate::rt::Lv::of(v_readOnlyProp.clone());
    if !(truthy(&*v_t_27)) {
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_26, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_26, (adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_27, v_opt_26.clone());
    }
    let mut v_readOnly = crate::rt::Lv::of(v_t_27.clone());
    let mut v_classNameContent = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22, vec![v_showValidity.clone(), v_valid.clone()], ""), arr(vec![v_valid.clone(), v_showValidity.clone()])]) /* state.derived */?));
    let mut v_CodeBarComp = crate::rt::Lv::of((if (truthy(&*v_CustomCodeBar)) { v_CustomCodeBar.clone() } else { declared_value(crate::rt::with_typed(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), 2209869151, t_CodeBar_CodeBar as usize), p_CodeBar_CodeBar as ProcFn) }));
    let mut v_port_29 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&*v_hideTitle)) {
        crate::rt::put_v(&mut *v_t_36, V::Null);
    } else {
        crate::rt::put_v(&mut *v_port_30, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        crate::rt::put_v(&mut *v_port_31, adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?);
        crate::rt::put_v(&mut *v_t_32, not(&V::Bool(truthy(&*v_valid))));
        crate::rt::put_v(&mut *v_port_33, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_34, adapters::element(v_port_31.clone(), &[("error", (if truthy(&*v_t_32) { v_showValidity.clone() } else { v_t_32.clone() }))], &[v_port_33.clone(), (if (truthy(&*v_required)) { crate::lit!(" *") } else { V::Null })], "")?);
        crate::rt::put_v(&mut *v_t_36, (adapters::element(v_port_30.clone(), &[("mb", n(0.5_f64))], &[v_port_34.clone()], "")?));
    }
    let mut v_port_37 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")])], "schema.getIn")?);
    let mut v_port_38 = crate::rt::Lv::of(adapters::element(v_CodeMirror.clone(), &[("value", (if (truthy(&*v_value)) { v_value.clone() } else { crate::lit!("") })), ("onChange", (if (truthy(&*v_readOnly)) { V::Undef } else { v_handleOnChange.clone() })), ("extensions", v_extensions.clone()), ("classNameContent", v_classNameContent.clone()), ("dense", v_port_37.clone())], &[], "")?);
    let mut v_port_39 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    let mut v_port_40 = crate::rt::Lv::of(adapters::port("@mui/material/Select.value.Select", &[], "")?);
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_42, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_42, (adapters::im_get_slot(&*v_schema, crate::slot!("format"), &crate::lit!("format"), "schema?.get")?));
    }
    if ((strict_eq(&*v_opt_42, &V::Null)) || matches!(*v_opt_42, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_44, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_44, (adapters::lib_method("immutable.map", &[v_opt_42.clone(), crate::rt::with_typed(proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23, vec![], ""), 2209869151, t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23 as usize)], "")?));
    }
    let mut v_port_45 = crate::rt::Lv::of(adapters::element(v_port_40.clone(), &[("onChange", v_handleOnChangeFormat.clone()), ("value", (if (truthy(&*v_formatValue)) { v_formatValue.clone() } else { crate::lit!("") })), ("size", v_selectSize.clone()), ("disabled", v_readOnly.clone())], &[v_opt_44.clone()], "")?);
    let mut v_port_46 = crate::rt::Lv::of(adapters::element(v_CodeBarComp.clone(), &[("schema", v_schema.clone()), ("barBegin", v_port_45.clone()), ("barContent", v_barContent.clone()), ("barEnd", v_barEnd.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_29.clone(), V::Null, v_t_36.clone(), v_port_38.clone(), v_port_39.clone(), v_port_46.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetCodeSelectable (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:26#WidgetCodeSelectable
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetCodeSelectable_WidgetCodeSelectable(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_24 = crate::rt::Lv::undef();
    let mut v_opt_26 = crate::rt::Lv::undef();
    let mut v_t_36 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_31 = crate::rt::Lv::undef();
    let mut v_t_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_opt_42 = crate::rt::Lv::undef();
    let mut v_opt_44 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_readOnlyProp = crate::rt::Lv::of((member_lit(v_arg_0, "readOnly")?));
    let mut v_CodeMirror = crate::rt::Lv::of((member_lit(v_arg_0, "CodeMirror")?));
    let mut v_extensions = crate::rt::Lv::of((member_lit(v_arg_0, "extensions")?));
    let mut v_formatValue = crate::rt::Lv::of((member_lit(v_arg_0, "formatValue")?));
    let mut v_formatKey = crate::rt::Lv::of((member_lit(v_arg_0, "formatKey")?));
    let mut v_valueKey = crate::rt::Lv::of((member_lit(v_arg_0, "valueKey")?));
    let mut v_barContent = crate::rt::Lv::of((member_lit(v_arg_0, "barContent")?));
    let mut v_barEnd = crate::rt::Lv::of((member_lit(v_arg_0, "barEnd")?));
    let mut v_part_18 = crate::rt::Lv::of(member_lit(v_arg_0, "selectSize")?);
    if matches!(*v_part_18, V::Undef) {
        crate::rt::put_v(&mut *v_part_18, crate::lit!("small"));
    }
    let mut v_selectSize = crate::rt::Lv::of(v_part_18.clone());
    let mut v_onChangeFormat = crate::rt::Lv::of((member_lit(v_arg_0, "onChangeFormat")?));
    let mut v_CustomCodeBar = crate::rt::Lv::of((member_lit(v_arg_0, "CodeBar")?));
    let mut v_handleOnChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20, vec![v_onChange.clone(), v_storeKeys.clone(), v_valueKey.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_valueKey.clone()])]) /* state.derived-function */?));
    let mut v_handleOnChangeFormat = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21, vec![v_onChangeFormat.clone(), v_onChange.clone(), v_storeKeys.clone(), v_formatKey.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_onChangeFormat.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_formatKey.clone()])]) /* state.derived-function */?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_24, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_24, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema?.getIn")?));
    }
    let mut v_hideTitle = crate::rt::Lv::of(v_opt_24.clone());
    let mut v_t_27 = crate::rt::Lv::of(v_readOnlyProp.clone());
    if !(truthy(&*v_t_27)) {
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_26, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_26, (adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_27, v_opt_26.clone());
    }
    let mut v_readOnly = crate::rt::Lv::of(v_t_27.clone());
    let mut v_classNameContent = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22, vec![v_showValidity.clone(), v_valid.clone()], ""), arr(vec![v_valid.clone(), v_showValidity.clone()])]) /* state.derived */?));
    let mut v_CodeBarComp = crate::rt::Lv::of((if (truthy(&*v_CustomCodeBar)) { v_CustomCodeBar.clone() } else { declared_value(crate::rt::with_typed(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), 2209869151, t_CodeBar_CodeBar as usize), p_CodeBar_CodeBar as ProcFn) }));
    let mut v_port_29 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&*v_hideTitle)) {
        crate::rt::put_v(&mut *v_t_36, V::Null);
    } else {
        crate::rt::put_v(&mut *v_port_30, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        crate::rt::put_v(&mut *v_port_31, adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?);
        crate::rt::put_v(&mut *v_t_32, not(&V::Bool(truthy(&*v_valid))));
        crate::rt::put_v(&mut *v_port_33, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_34, adapters::element(v_port_31.clone(), &[("error", (if truthy(&*v_t_32) { v_showValidity.clone() } else { v_t_32.clone() }))], &[v_port_33.clone(), (if (truthy(&*v_required)) { crate::lit!(" *") } else { V::Null })], "")?);
        crate::rt::put_v(&mut *v_t_36, (adapters::element(v_port_30.clone(), &[("mb", n(0.5_f64))], &[v_port_34.clone()], "")?));
    }
    let mut v_port_37 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")])], "schema.getIn")?);
    let mut v_port_38 = crate::rt::Lv::of(adapters::element(v_CodeMirror.clone(), &[("value", (if (truthy(&*v_value)) { v_value.clone() } else { crate::lit!("") })), ("onChange", (if (truthy(&*v_readOnly)) { V::Undef } else { v_handleOnChange.clone() })), ("extensions", v_extensions.clone()), ("classNameContent", v_classNameContent.clone()), ("dense", v_port_37.clone())], &[], "")?);
    let mut v_port_39 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    let mut v_port_40 = crate::rt::Lv::of(adapters::port("@mui/material/Select.value.Select", &[], "")?);
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_42, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_42, (adapters::im_get_slot(&*v_schema, crate::slot!("format"), &crate::lit!("format"), "schema?.get")?));
    }
    if ((strict_eq(&*v_opt_42, &V::Null)) || matches!(*v_opt_42, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_44, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_44, (adapters::lib_method("immutable.map", &[v_opt_42.clone(), crate::rt::with_typed(proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23, vec![], ""), 2209869151, t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23 as usize)], "")?));
    }
    let mut v_port_45 = crate::rt::Lv::of(adapters::element(v_port_40.clone(), &[("onChange", v_handleOnChangeFormat.clone()), ("value", (if (truthy(&*v_formatValue)) { v_formatValue.clone() } else { crate::lit!("") })), ("size", v_selectSize.clone()), ("disabled", v_readOnly.clone())], &[v_opt_44.clone()], "")?);
    let mut v_port_46 = crate::rt::Lv::of(adapters::element(v_CodeBarComp.clone(), &[("schema", v_schema.clone()), ("barBegin", v_port_45.clone()), ("barContent", v_barContent.clone()), ("barEnd", v_barEnd.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_29.clone(), V::Null, v_t_36.clone(), v_port_38.clone(), v_port_39.clone(), v_port_46.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of CodeBar_CodeBar (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_CodeBar_CodeBar(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_CodeBar_CodeBar(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("barBegin"), &V::Null)?);
    let mut v_barBegin = crate::rt::Lv::of((member_lit(v_arg_0, "barBegin")?));
    let mut v_barContent = crate::rt::Lv::of((member_lit(v_arg_0, "barContent")?));
    let mut v_barEnd = crate::rt::Lv::of((member_lit(v_arg_0, "barEnd")?));
    let mut v_style = crate::rt::Lv::of((member_lit(v_arg_0, "style")?));
    let mut v_part_6 = crate::rt::Lv::of(member_lit(v_arg_0, "spacingTop")?);
    if matches!(*v_part_6, V::Undef) {
        crate::rt::put_v(&mut *v_part_6, n(0.5_f64));
    }
    let mut v_spacingTop = crate::rt::Lv::of(v_part_6.clone());
    let mut v_t_7 = crate::rt::Lv::of((if (truthy(&*v_barBegin)) { v_barBegin.clone() } else { v_barContent.clone() }));
    if (truthy(&(if (truthy(&*v_t_7)) { v_t_7.clone() } else { v_barEnd.clone() }))) {
        crate::rt::put_v(&mut *v_port_8, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        if (truthy(&*v_barContent)) {
            crate::rt::put_v(&mut *v_t_11, (adapters::element((adapters::port("@mui/material/Box.value.Box", &[], "")?), &[("ml", (if (truthy(&(if (truthy(&*v_barBegin)) { v_barContent.clone() } else { v_barBegin.clone() }))) { n(1.0_f64) } else { n(0.0_f64) })), ("mr", (if (truthy(&(if (truthy(&*v_barEnd)) { v_barContent.clone() } else { v_barEnd.clone() }))) { n(1.0_f64) } else { n(0.0_f64) })), ("style", obj_lit(vec![("overflow", crate::lit!("auto"))]))], &[(if (truthy(&*v_barContent)) { v_barContent.clone() } else { V::Null })], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_11, V::Null);
        }
        crate::rt::put_v(&mut *v_t_13, (adapters::element(v_port_8.clone(), &[("mt", v_spacingTop.clone()), ("style", merge_then(&[(if (truthy(&*v_style)) { v_style.clone() } else { obj(vec![]) })], vec![("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("overflow", crate::lit!("auto"))])?)], &[(if (truthy(&*v_barBegin)) { v_barBegin.clone() } else { V::Null }), v_t_11.clone(), (if (truthy(&*v_barEnd)) { v_barEnd.clone() } else { V::Null })], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_13, V::Null);
    }
    return Ok(v_t_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CodeBar (packages/material-code/src/CodeBar/CodeBar.tsx)
/// @origin @ui-schema/material-code@0.0.0/CodeBar/CodeBar.tsx:17#CodeBar
pub fn p_CodeBar_CodeBar(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_CodeBar_CodeBar(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("barBegin"), &V::Null)?);
    let mut v_barBegin = crate::rt::Lv::of((member_lit(v_arg_0, "barBegin")?));
    let mut v_barContent = crate::rt::Lv::of((member_lit(v_arg_0, "barContent")?));
    let mut v_barEnd = crate::rt::Lv::of((member_lit(v_arg_0, "barEnd")?));
    let mut v_style = crate::rt::Lv::of((member_lit(v_arg_0, "style")?));
    let mut v_part_6 = crate::rt::Lv::of(member_lit(v_arg_0, "spacingTop")?);
    if matches!(*v_part_6, V::Undef) {
        crate::rt::put_v(&mut *v_part_6, n(0.5_f64));
    }
    let mut v_spacingTop = crate::rt::Lv::of(v_part_6.clone());
    let mut v_t_7 = crate::rt::Lv::of((if (truthy(&*v_barBegin)) { v_barBegin.clone() } else { v_barContent.clone() }));
    if (truthy(&(if (truthy(&*v_t_7)) { v_t_7.clone() } else { v_barEnd.clone() }))) {
        crate::rt::put_v(&mut *v_port_8, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        if (truthy(&*v_barContent)) {
            crate::rt::put_v(&mut *v_t_11, (adapters::element((adapters::port("@mui/material/Box.value.Box", &[], "")?), &[("ml", (if (truthy(&(if (truthy(&*v_barBegin)) { v_barContent.clone() } else { v_barBegin.clone() }))) { n(1.0_f64) } else { n(0.0_f64) })), ("mr", (if (truthy(&(if (truthy(&*v_barEnd)) { v_barContent.clone() } else { v_barEnd.clone() }))) { n(1.0_f64) } else { n(0.0_f64) })), ("style", obj_lit(vec![("overflow", crate::lit!("auto"))]))], &[(if (truthy(&*v_barContent)) { v_barContent.clone() } else { V::Null })], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_11, V::Null);
        }
        crate::rt::put_v(&mut *v_t_13, (adapters::element(v_port_8.clone(), &[("mt", v_spacingTop.clone()), ("style", merge_then(&[(if (truthy(&*v_style)) { v_style.clone() } else { obj(vec![]) })], vec![("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("overflow", crate::lit!("auto"))])?)], &[(if (truthy(&*v_barBegin)) { v_barBegin.clone() } else { V::Null }), v_t_11.clone(), (if (truthy(&*v_barEnd)) { v_barEnd.clone() } else { V::Null })], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_13, V::Null);
    }
    return Ok(v_t_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useHighlightStyle_useHighlightStyle_lambda_15 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useHighlightStyle_useHighlightStyle_lambda_15(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useHighlightStyle_useHighlightStyle_lambda_15(bound)); }
    let mut ao_h_headlineUnderline = V::Undef;
    let v_headlineUnderline: &V = bound_lent(bound, 0, &mut ao_h_headlineUnderline);
    let mut ao_h_palette = V::Undef;
    let v_palette: &V = bound_lent(bound, 1, &mut ao_h_palette);
    let mut t_item_41: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_41 = crate::rt::Lv::undef();
    let mut t_item_42: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_42 = crate::rt::Lv::undef();
    let mut t_item_43: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_43 = crate::rt::Lv::undef();
    let mut t_item_44: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_44 = crate::rt::Lv::undef();
    let mut t_item_45: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_45 = crate::rt::Lv::undef();
    let mut t_item_46: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_46 = crate::rt::Lv::undef();
    let mut t_item_47: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_47 = crate::rt::Lv::undef();
    let mut t_item_48: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_48 = crate::rt::Lv::undef();
    let mut t_item_49: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_49 = crate::rt::Lv::undef();
    let mut t_item_50: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_50 = crate::rt::Lv::undef();
    let mut t_item_51: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_51 = crate::rt::Lv::undef();
    let mut t_item_52: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_52 = crate::rt::Lv::undef();
    let mut t_item_53: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_53 = crate::rt::Lv::undef();
    let mut t_item_54: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_54 = crate::rt::Lv::undef();
    let mut t_item_55: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_55 = crate::rt::Lv::undef();
    let mut t_item_56: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_56 = crate::rt::Lv::undef();
    let mut t_item_57: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_57 = crate::rt::Lv::undef();
    let mut t_item_58: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_58 = crate::rt::Lv::undef();
    let mut t_item_59: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_59 = crate::rt::Lv::undef();
    let mut t_item_60: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_60 = crate::rt::Lv::undef();
    let mut t_item_61: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_61 = crate::rt::Lv::undef();
    let mut t_item_62: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_62 = crate::rt::Lv::undef();
    let mut t_item_63: Option<std::rc::Rc<R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight>> = None;
    let mut g_item_63 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_10 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_13 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_field_14 = crate::rt::Lv::of(arr(vec![member_lit(&*v_port_8, "atom")?, member_lit(&*v_port_9, "bool")?, member_lit(&*v_port_10, "null")?, member_lit(&*v_port_11, "url")?, member_lit(&*v_port_12, "contentSeparator")?, member_lit(&*v_port_13, "labelName")?]));
    let mut v_port_15 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_16 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_17 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_18 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_20 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_21 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_22 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_24 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.special", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "string")?], "tags.special")?);
    let mut v_port_26 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.definition", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "variableName")?], "tags.definition")?);
    let mut v_port_28 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.special", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "variableName")?], "tags.special")?);
    let mut v_port_29 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_30 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_32 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.local", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "variableName")?], "tags.local")?);
    let mut v_port_33 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_34 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_35 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_36 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_38 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.definition", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "propertyName")?], "tags.definition")?);
    let mut v_port_39 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_40 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    t_item_41 = Some({ let s0 = member_lit(&*v_port_1, "link")?; let s1 = crate::lit!("underline"); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: Some(s1), f_fontWeight: None, f_color: None, f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) });
    { let x = merge_then(&[obj_lit(vec![("tag", member_lit(&*v_port_2, "heading")?)]), (if (truthy(&v_headlineUnderline)) { obj_lit(vec![("textDecoration", crate::lit!("underline"))]) } else { obj(vec![]) })], vec![("fontWeight", crate::lit!("bold"))])?; match R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight::from_v(&x) { Some(r) => { t_item_42 = Some(r); } None => { t_item_42 = None; *g_item_42 = x; } } }
    t_item_43 = Some({ let s0 = member_lit(&*v_port_3, "meta")?; let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#43978b") } else { crate::lit!("#2a719b") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_44 = Some({ let s0 = member_lit(&*v_port_4, "emphasis")?; let s1 = crate::lit!("italic"); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: None, f_fontStyle: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 4]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_45 = Some({ let s0 = member_lit(&*v_port_5, "strong")?; let s1 = crate::lit!("bold"); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: Some(s1), f_color: None, f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 2]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_46 = Some({ let s0 = member_lit(&*v_port_6, "strikethrough")?; let s1 = crate::lit!("line-through"); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: Some(s1), f_fontWeight: None, f_color: None, f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_47 = Some({ let s0 = member_lit(&*v_port_7, "keyword")?; let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#f746ec") } else { crate::lit!("#8e0b99") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_48 = Some({ let s0 = v_field_14.clone(); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#978ed3") } else { crate::lit!("#121cb1") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_49 = Some({ let s0 = arr(vec![member_lit(&*v_port_15, "literal")?]); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#2da273") } else { crate::lit!("#116644") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_50 = Some({ let s0 = arr(vec![member_lit(&*v_port_16, "inserted")?]); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#1a9544") } else { crate::lit!("#068248") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_51 = Some({ let s0 = arr(vec![member_lit(&*v_port_17, "deleted")?]); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#d22c2c") } else { crate::lit!("#aa1111") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_52 = Some({ let s0 = arr(vec![member_lit(&*v_port_18, "brace")?]); let s1 = member_lit(&member_lit(&v_palette, "text")?, "secondary")?; let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_53 = Some({ let s0 = arr(vec![member_lit(&*v_port_19, "bracket")?]); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#4b88d7") } else { crate::lit!("#0d64d5") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_54 = Some({ let s0 = arr(vec![member_lit(&*v_port_20, "string")?]); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#83ca69") } else { crate::lit!("#08822c") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_55 = Some({ let s0 = arr(vec![member_lit(&*v_port_21, "regexp")?, member_lit(&*v_port_22, "escape")?, v_port_24.clone()]); let s1 = crate::lit!("#ee4400"); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_56 = Some({ let s0 = arr(vec![v_port_26.clone(), v_port_28.clone(), member_lit(&*v_port_29, "variableName")?, member_lit(&*v_port_30, "attributeName")?]); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#5279ec") } else { crate::lit!("#255fb9") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_57 = Some({ let s0 = v_port_32.clone(); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#8e6bdf") } else { crate::lit!("#6b38e1") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_58 = Some({ let s0 = arr(vec![member_lit(&*v_port_33, "typeName")?, member_lit(&*v_port_34, "namespace")?]); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#ec4837") } else { crate::lit!("#b7382b") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_59 = Some({ let s0 = member_lit(&*v_port_35, "className")?; let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#3c8b9b") } else { crate::lit!("#116677") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_60 = Some({ let s0 = arr(vec![member_lit(&*v_port_36, "macroName")?]); let s1 = crate::lit!("#225566"); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_61 = Some({ let s0 = v_port_38.clone(); let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#2981df") } else { crate::lit!("#0000cc") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_62 = Some({ let s0 = member_lit(&*v_port_39, "comment")?; let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#738284") } else { crate::lit!("#6b7677") }); let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_item_63 = Some({ let s0 = member_lit(&*v_port_40, "invalid")?; let s1 = member_lit(&member_lit(&v_palette, "error")?, "main")?; let mut r: R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight = R_useHighlightStyleuseHighlightStyle_TagTextDecorationFontWeight { f_tag: Some(s0), f_textDecoration: None, f_fontWeight: None, f_color: Some(s1), f_fontStyle: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    return Ok((adapters::port("@codemirror/language.HighlightStyle.define", &[arr(vec![(match &t_item_41 { Some(r) => r.to_v(), None => g_item_41.clone() }), (match &t_item_42 { Some(r) => r.to_v(), None => g_item_42.clone() }), (match &t_item_43 { Some(r) => r.to_v(), None => g_item_43.clone() }), (match &t_item_44 { Some(r) => r.to_v(), None => g_item_44.clone() }), (match &t_item_45 { Some(r) => r.to_v(), None => g_item_45.clone() }), (match &t_item_46 { Some(r) => r.to_v(), None => g_item_46.clone() }), (match &t_item_47 { Some(r) => r.to_v(), None => g_item_47.clone() }), (match &t_item_48 { Some(r) => r.to_v(), None => g_item_48.clone() }), (match &t_item_49 { Some(r) => r.to_v(), None => g_item_49.clone() }), (match &t_item_50 { Some(r) => r.to_v(), None => g_item_50.clone() }), (match &t_item_51 { Some(r) => r.to_v(), None => g_item_51.clone() }), (match &t_item_52 { Some(r) => r.to_v(), None => g_item_52.clone() }), (match &t_item_53 { Some(r) => r.to_v(), None => g_item_53.clone() }), (match &t_item_54 { Some(r) => r.to_v(), None => g_item_54.clone() }), (match &t_item_55 { Some(r) => r.to_v(), None => g_item_55.clone() }), (match &t_item_56 { Some(r) => r.to_v(), None => g_item_56.clone() }), (match &t_item_57 { Some(r) => r.to_v(), None => g_item_57.clone() }), (match &t_item_58 { Some(r) => r.to_v(), None => g_item_58.clone() }), (match &t_item_59 { Some(r) => r.to_v(), None => g_item_59.clone() }), (match &t_item_60 { Some(r) => r.to_v(), None => g_item_60.clone() }), (match &t_item_61 { Some(r) => r.to_v(), None => g_item_61.clone() }), (match &t_item_62 { Some(r) => r.to_v(), None => g_item_62.clone() }), (match &t_item_63 { Some(r) => r.to_v(), None => g_item_63.clone() })])], "HighlightStyle.define")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useHighlightStyle_useHighlightStyle_lambda_15 (packages/material-code/src/useHighlightStyle/useHighlightStyle.ts)
/// @origin @ui-schema/material-code@0.0.0/useHighlightStyle/useHighlightStyle.ts:14#useHighlightStyle_useHighlightStyle_lambda_15
pub fn p_useHighlightStyle_useHighlightStyle_lambda_15(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_useHighlightStyle_useHighlightStyle_lambda_15(bound);
        }
    }
    let mut ao_h_headlineUnderline = V::Undef;
    let v_headlineUnderline: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_headlineUnderline) };
    let mut ao_h_palette = V::Undef;
    let v_palette: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_palette) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_10 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_13 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_field_14 = crate::rt::Lv::of(arr(vec![member_lit(&*v_port_8, "atom")?, member_lit(&*v_port_9, "bool")?, member_lit(&*v_port_10, "null")?, member_lit(&*v_port_11, "url")?, member_lit(&*v_port_12, "contentSeparator")?, member_lit(&*v_port_13, "labelName")?]));
    let mut v_port_15 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_16 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_17 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_18 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_20 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_21 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_22 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_24 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.special", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "string")?], "tags.special")?);
    let mut v_port_26 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.definition", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "variableName")?], "tags.definition")?);
    let mut v_port_28 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.special", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "variableName")?], "tags.special")?);
    let mut v_port_29 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_30 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_32 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.local", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "variableName")?], "tags.local")?);
    let mut v_port_33 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_34 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_35 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_36 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_38 = crate::rt::Lv::of(adapters::port("@lezer/highlight.tags.definition", &[member_lit(&(adapters::port("@lezer/highlight.value.tags", &[], "")?), "propertyName")?], "tags.definition")?);
    let mut v_port_39 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_port_40 = crate::rt::Lv::of(adapters::port("@lezer/highlight.value.tags", &[], "")?);
    let mut v_item_41 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_1, "link")?), ("textDecoration", crate::lit!("underline"))]));
    let mut v_item_42 = crate::rt::Lv::of(merge_then(&[obj_lit(vec![("tag", member_lit(&*v_port_2, "heading")?)]), (if (truthy(&v_headlineUnderline)) { obj_lit(vec![("textDecoration", crate::lit!("underline"))]) } else { obj(vec![]) })], vec![("fontWeight", crate::lit!("bold"))])?);
    let mut v_item_43 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_3, "meta")?), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#43978b") } else { crate::lit!("#2a719b") }))]));
    let mut v_item_44 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_4, "emphasis")?), ("fontStyle", crate::lit!("italic"))]));
    let mut v_item_45 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_5, "strong")?), ("fontWeight", crate::lit!("bold"))]));
    let mut v_item_46 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_6, "strikethrough")?), ("textDecoration", crate::lit!("line-through"))]));
    let mut v_item_47 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_7, "keyword")?), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#f746ec") } else { crate::lit!("#8e0b99") }))]));
    let mut v_item_48 = crate::rt::Lv::of(obj_lit(vec![("tag", v_field_14.clone()), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#978ed3") } else { crate::lit!("#121cb1") }))]));
    let mut v_item_49 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_15, "literal")?])), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#2da273") } else { crate::lit!("#116644") }))]));
    let mut v_item_50 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_16, "inserted")?])), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#1a9544") } else { crate::lit!("#068248") }))]));
    let mut v_item_51 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_17, "deleted")?])), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#d22c2c") } else { crate::lit!("#aa1111") }))]));
    let mut v_item_52 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_18, "brace")?])), ("color", member_lit(&member_lit(&v_palette, "text")?, "secondary")?)]));
    let mut v_item_53 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_19, "bracket")?])), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#4b88d7") } else { crate::lit!("#0d64d5") }))]));
    let mut v_item_54 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_20, "string")?])), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#83ca69") } else { crate::lit!("#08822c") }))]));
    let mut v_item_55 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_21, "regexp")?, member_lit(&*v_port_22, "escape")?, v_port_24.clone()])), ("color", crate::lit!("#ee4400"))]));
    let mut v_item_56 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![v_port_26.clone(), v_port_28.clone(), member_lit(&*v_port_29, "variableName")?, member_lit(&*v_port_30, "attributeName")?])), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#5279ec") } else { crate::lit!("#255fb9") }))]));
    let mut v_item_57 = crate::rt::Lv::of(obj_lit(vec![("tag", v_port_32.clone()), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#8e6bdf") } else { crate::lit!("#6b38e1") }))]));
    let mut v_item_58 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_33, "typeName")?, member_lit(&*v_port_34, "namespace")?])), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#ec4837") } else { crate::lit!("#b7382b") }))]));
    let mut v_item_59 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_35, "className")?), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#3c8b9b") } else { crate::lit!("#116677") }))]));
    let mut v_item_60 = crate::rt::Lv::of(obj_lit(vec![("tag", arr(vec![member_lit(&*v_port_36, "macroName")?])), ("color", crate::lit!("#225566"))]));
    let mut v_item_61 = crate::rt::Lv::of(obj_lit(vec![("tag", v_port_38.clone()), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#2981df") } else { crate::lit!("#0000cc") }))]));
    let mut v_item_62 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_39, "comment")?), ("color", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))) { crate::lit!("#738284") } else { crate::lit!("#6b7677") }))]));
    let mut v_item_63 = crate::rt::Lv::of(obj_lit(vec![("tag", member_lit(&*v_port_40, "invalid")?), ("color", member_lit(&member_lit(&v_palette, "error")?, "main")?)]));
    return Ok((adapters::port("@codemirror/language.HighlightStyle.define", &[arr(vec![v_item_41.clone(), v_item_42.clone(), v_item_43.clone(), v_item_44.clone(), v_item_45.clone(), v_item_46.clone(), v_item_47.clone(), v_item_48.clone(), v_item_49.clone(), v_item_50.clone(), v_item_51.clone(), v_item_52.clone(), v_item_53.clone(), v_item_54.clone(), v_item_55.clone(), v_item_56.clone(), v_item_57.clone(), v_item_58.clone(), v_item_59.clone(), v_item_60.clone(), v_item_61.clone(), v_item_62.clone(), v_item_63.clone()])], "HighlightStyle.define")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useEditorTheme_useEditorTheme_lambda_16 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useEditorTheme_useEditorTheme_lambda_16(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useEditorTheme_useEditorTheme_lambda_16(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_customStyles = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut ao_h_palette = V::Undef;
    let v_palette: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_palette) };
    let mut ao_h_dense = V::Undef;
    let v_dense: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dense) };
    let mut ao_h_spacing = V::Undef;
    let v_spacing: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_spacing) };
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_t_1 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "textColor")? }));
    let mut v_t_2 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "caretColor")? }));
    let mut v_t_3 = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "textColor")? }) }));
    let mut v_t_4 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "dropInCaretColor")? }));
    let mut v_t_5 = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "caretColor")? }) }));
    let mut v_t_6 = crate::rt::Lv::of((if (truthy(&*v_t_5)) { v_t_5.clone() } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "textColor")? }) }));
    let mut v_t_7 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "headlineColor")? }));
    let mut v_t_8 = crate::rt::Lv::of((if (truthy(&*v_t_7)) { v_t_7.clone() } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "textColor")? }) }));
    let mut v_t_9 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "backgroundColor")? }));
    if (truthy(&v_dense)) {
        crate::rt::put_v(&mut *v_t_10, (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "lineHeightDense")? }));
        crate::rt::put_v(&mut *v_t_12, (if (truthy(&*v_t_10)) { v_t_10.clone() } else { crate::lit!("1.3em") }));
    } else {
        crate::rt::put_v(&mut *v_t_11, (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "lineHeight")? }));
        crate::rt::put_v(&mut *v_t_12, (if (truthy(&*v_t_11)) { v_t_11.clone() } else { crate::lit!("1.43125em") }));
    }
    if (truthy(&v_dense)) {
        crate::rt::put_v(&mut *v_t_14, n(0.0_f64));
    } else {
        crate::rt::put_v(&mut *v_t_14, add(&(call_text(&v_spacing, &[n(0.5_f64)], "spacing")?), &crate::lit!(" 0"))?);
    }
    if (type_is(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }), "number")) {
        crate::rt::put_v(&mut *v_t_18, add(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }), &crate::lit!("px"))?);
    } else {
        if (type_is(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }), "string")) {
            crate::rt::put_v(&mut *v_t_17, add(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }), &crate::lit!("px"))?);
        } else {
            if (truthy(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }))) {
                crate::rt::put_v(&mut *v_t_16, (call_text(&v_spacing, &[n(8.0_f64)], "spacing")?));
            } else {
                crate::rt::put_v(&mut *v_t_16, V::Undef);
            }
            crate::rt::put_v(&mut *v_t_17, v_t_16.clone());
        }
        crate::rt::put_v(&mut *v_t_18, v_t_17.clone());
    }
    let mut v_t_19 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "selectionMatch")? }));
    let mut v_t_20 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "activeLineGutter")? }));
    let mut v_t_21 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "activeLine")? }));
    let mut v_t_22 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "activeSelection")? }));
    let mut v_field_23 = crate::rt::Lv::of((if (truthy(&*v_t_22)) { v_t_22.clone() } else { (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("light"))) { member_lit(&member_lit(&v_palette, "info")?, "light")? } else { member_lit(&member_lit(&v_palette, "info")?, "dark")? }) }));
    let mut v_field_24 = crate::rt::Lv::of((if (strict_eq(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "width")? }), &V::Null)) { V::Null } else { (if matches!((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "width")? }), V::Undef) { crate::lit!("100%") } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "width")? }) }) }));
    return Ok(obj_lit(vec![("fontSize", (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "fontSize")? })), ("textColor", (if (truthy(&*v_t_1)) { v_t_1.clone() } else { member_lit(&member_lit(&v_palette, "text")?, "primary")? })), ("caretColor", (if (truthy(&*v_t_3)) { v_t_3.clone() } else { member_lit(&member_lit(&v_palette, "text")?, "primary")? })), ("dropInCaretColor", (if (truthy(&*v_t_6)) { v_t_6.clone() } else { member_lit(&member_lit(&v_palette, "text")?, "primary")? })), ("headlineColor", (if (truthy(&*v_t_8)) { v_t_8.clone() } else { member_lit(&member_lit(&v_palette, "text")?, "primary")? })), ("backgroundColor", (if (truthy(&*v_t_9)) { v_t_9.clone() } else { member_lit(&member_lit(&v_palette, "background")?, "paper")? })), ("lineHeight", v_t_12.clone()), ("linePadding", (if (truthy(&v_dense)) { crate::lit!("0 2px 0 4px") } else { crate::lit!("0px 3px 0px 4px") })), ("contentPadding", v_t_14.clone()), ("contentPaddingBottom", v_t_18.clone()), ("borderDefault", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("light"))) { crate::lit!("rgba(0, 0, 0, 0.23)") } else { crate::lit!("rgba(255, 255, 255, 0.23)") })), ("borderFocused", member_lit(&member_lit(&v_palette, "primary")?, "main")?), ("borderInvalid", member_lit(&member_lit(&v_palette, "error")?, "main")?), ("selectionMatch", (if (truthy(&*v_t_19)) { v_t_19.clone() } else { crate::lit!("#ae38a782") })), ("activeLineGutter", (if (truthy(&*v_t_20)) { v_t_20.clone() } else { member_lit(&v_palette, "divider")? })), ("activeLine", (if (truthy(&*v_t_21)) { v_t_21.clone() } else { member_lit(&v_palette, "divider")? })), ("activeSelection", v_field_23.clone()), ("width", v_field_24.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useEditorTheme_useEditorTheme_lambda_16 (packages/material-code/src/useEditorTheme/useEditorTheme.ts)
/// @origin @ui-schema/material-code@0.0.0/useEditorTheme/useEditorTheme.ts:54#useEditorTheme_useEditorTheme_lambda_16
pub fn p_useEditorTheme_useEditorTheme_lambda_16(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_customStyles = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut ao_h_palette = V::Undef;
    let v_palette: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_palette) };
    let mut ao_h_dense = V::Undef;
    let v_dense: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dense) };
    let mut ao_h_spacing = V::Undef;
    let v_spacing: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_spacing) };
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_t_1 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "textColor")? }));
    let mut v_t_2 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "caretColor")? }));
    let mut v_t_3 = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "textColor")? }) }));
    let mut v_t_4 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "dropInCaretColor")? }));
    let mut v_t_5 = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "caretColor")? }) }));
    let mut v_t_6 = crate::rt::Lv::of((if (truthy(&*v_t_5)) { v_t_5.clone() } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "textColor")? }) }));
    let mut v_t_7 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "headlineColor")? }));
    let mut v_t_8 = crate::rt::Lv::of((if (truthy(&*v_t_7)) { v_t_7.clone() } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "textColor")? }) }));
    let mut v_t_9 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "backgroundColor")? }));
    if (truthy(&v_dense)) {
        crate::rt::put_v(&mut *v_t_10, (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "lineHeightDense")? }));
        crate::rt::put_v(&mut *v_t_12, (if (truthy(&*v_t_10)) { v_t_10.clone() } else { crate::lit!("1.3em") }));
    } else {
        crate::rt::put_v(&mut *v_t_11, (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "lineHeight")? }));
        crate::rt::put_v(&mut *v_t_12, (if (truthy(&*v_t_11)) { v_t_11.clone() } else { crate::lit!("1.43125em") }));
    }
    if (truthy(&v_dense)) {
        crate::rt::put_v(&mut *v_t_14, n(0.0_f64));
    } else {
        crate::rt::put_v(&mut *v_t_14, add(&(call_text(&v_spacing, &[n(0.5_f64)], "spacing")?), &crate::lit!(" 0"))?);
    }
    if (type_is(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }), "number")) {
        crate::rt::put_v(&mut *v_t_18, add(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }), &crate::lit!("px"))?);
    } else {
        if (type_is(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }), "string")) {
            crate::rt::put_v(&mut *v_t_17, add(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }), &crate::lit!("px"))?);
        } else {
            if (truthy(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "paddingBottom")? }))) {
                crate::rt::put_v(&mut *v_t_16, (call_text(&v_spacing, &[n(8.0_f64)], "spacing")?));
            } else {
                crate::rt::put_v(&mut *v_t_16, V::Undef);
            }
            crate::rt::put_v(&mut *v_t_17, v_t_16.clone());
        }
        crate::rt::put_v(&mut *v_t_18, v_t_17.clone());
    }
    let mut v_t_19 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "selectionMatch")? }));
    let mut v_t_20 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "activeLineGutter")? }));
    let mut v_t_21 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "activeLine")? }));
    let mut v_t_22 = crate::rt::Lv::of((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "activeSelection")? }));
    let mut v_field_23 = crate::rt::Lv::of((if (truthy(&*v_t_22)) { v_t_22.clone() } else { (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("light"))) { member_lit(&member_lit(&v_palette, "info")?, "light")? } else { member_lit(&member_lit(&v_palette, "info")?, "dark")? }) }));
    let mut v_field_24 = crate::rt::Lv::of((if (strict_eq(&(if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "width")? }), &V::Null)) { V::Null } else { (if matches!((if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "width")? }), V::Undef) { crate::lit!("100%") } else { (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "width")? }) }) }));
    return Ok(obj_lit(vec![("fontSize", (if ((strict_eq(&v_customStyles, &V::Null)) || matches!(v_customStyles, V::Undef)) { V::Undef } else { member_lit(&v_customStyles, "fontSize")? })), ("textColor", (if (truthy(&*v_t_1)) { v_t_1.clone() } else { member_lit(&member_lit(&v_palette, "text")?, "primary")? })), ("caretColor", (if (truthy(&*v_t_3)) { v_t_3.clone() } else { member_lit(&member_lit(&v_palette, "text")?, "primary")? })), ("dropInCaretColor", (if (truthy(&*v_t_6)) { v_t_6.clone() } else { member_lit(&member_lit(&v_palette, "text")?, "primary")? })), ("headlineColor", (if (truthy(&*v_t_8)) { v_t_8.clone() } else { member_lit(&member_lit(&v_palette, "text")?, "primary")? })), ("backgroundColor", (if (truthy(&*v_t_9)) { v_t_9.clone() } else { member_lit(&member_lit(&v_palette, "background")?, "paper")? })), ("lineHeight", v_t_12.clone()), ("linePadding", (if (truthy(&v_dense)) { crate::lit!("0 2px 0 4px") } else { crate::lit!("0px 3px 0px 4px") })), ("contentPadding", v_t_14.clone()), ("contentPaddingBottom", v_t_18.clone()), ("borderDefault", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("light"))) { crate::lit!("rgba(0, 0, 0, 0.23)") } else { crate::lit!("rgba(255, 255, 255, 0.23)") })), ("borderFocused", member_lit(&member_lit(&v_palette, "primary")?, "main")?), ("borderInvalid", member_lit(&member_lit(&v_palette, "error")?, "main")?), ("selectionMatch", (if (truthy(&*v_t_19)) { v_t_19.clone() } else { crate::lit!("#ae38a782") })), ("activeLineGutter", (if (truthy(&*v_t_20)) { v_t_20.clone() } else { member_lit(&v_palette, "divider")? })), ("activeLine", (if (truthy(&*v_t_21)) { v_t_21.clone() } else { member_lit(&v_palette, "divider")? })), ("activeSelection", v_field_23.clone()), ("width", v_field_24.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useEditorTheme_useEditorTheme_lambda_17 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useEditorTheme_useEditorTheme_lambda_17(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useEditorTheme_useEditorTheme_lambda_17(bound)); }
    let mut ao_h_styleMap = V::Undef;
    let v_styleMap: &V = bound_lent(bound, 0, &mut ao_h_styleMap);
    let mut ao_h_variant = V::Undef;
    let v_variant: &V = bound_lent(bound, 1, &mut ao_h_variant);
    let mut ao_h_borderRadius = V::Undef;
    let v_borderRadius: &V = bound_lent(bound, 2, &mut ao_h_borderRadius);
    let mut ao_h_cmEditor = V::Undef;
    let v_cmEditor: &V = bound_lent(bound, 3, &mut ao_h_cmEditor);
    let mut ao_h_readOnly = V::Undef;
    let v_readOnly: &V = bound_lent(bound, 4, &mut ao_h_readOnly);
    let mut ao_h_cmContent = V::Undef;
    let v_cmContent: &V = bound_lent(bound, 5, &mut ao_h_cmContent);
    let mut ao_h_cmScroller = V::Undef;
    let v_cmScroller: &V = bound_lent(bound, 6, &mut ao_h_cmScroller);
    let mut ao_h_palette = V::Undef;
    let v_palette: &V = bound_lent(bound, 7, &mut ao_h_palette);
    let mut ao_h_spacing = V::Undef;
    let v_spacing: &V = bound_lent(bound, 8, &mut ao_h_spacing);
    let mut t_field_1: Option<std::rc::Rc<R_useEditorThemeuseEditorTheme_FontSizeColorCaretColor>> = None;
    let mut g_field_1 = crate::rt::Lv::undef();
    let mut t_field_2: Option<std::rc::Rc<R_useEditorThemeuseEditorTheme_OutlineBorderRadius>> = None;
    let mut g_field_2 = crate::rt::Lv::undef();
    let mut t_field_4: Option<std::rc::Rc<R_useEditorThemeuseEditorTheme_CaretColorLineHeightPaddingTop>> = None;
    let mut g_field_4 = crate::rt::Lv::undef();
    let mut t_field_5: Option<std::rc::Rc<R_useEditorThemeuseEditorTheme_BackgroundColorColorBorder>> = None;
    let mut g_field_5 = crate::rt::Lv::undef();
    let mut t_field_8: Option<std::rc::Rc<R_useEditorThemeuseEditorTheme_PaddingBackgroundColorBorderColor>> = None;
    let mut g_field_8 = crate::rt::Lv::undef();
    { let x = merge_list(&[(if (truthy(&member_lit(&v_styleMap, "fontSize")?)) { obj_lit(vec![("fontSize", member_lit(&v_styleMap, "fontSize")?)]) } else { obj(vec![]) }), obj_lit(vec![("color", member_lit(&v_styleMap, "textColor")?), ("caretColor", member_lit(&v_styleMap, "caretColor")?), ("backgroundColor", member_lit(&v_styleMap, "backgroundColor")?)]), (if (matches!(member_lit(&v_styleMap, "width")?, V::Undef) || (strict_eq(&member_lit(&v_styleMap, "width")?, &V::Null))) { obj(vec![]) } else { obj_lit(vec![("width", member_lit(&v_styleMap, "width")?)]) })])?; match R_useEditorThemeuseEditorTheme_FontSizeColorCaretColor::from_v(&x) { Some(r) => { t_field_1 = Some(r); } None => { t_field_1 = None; *g_field_1 = x; } } }
    { let x = merge_list(&[obj_lit(vec![("outline", add(&crate::lit!("1px solid "), &(if (strict_eq(&v_variant, &crate::lit!("standard"))) { member_lit(&v_styleMap, "borderDefault")? } else { crate::lit!("transparent") }))?), ("borderRadius", v_borderRadius.clone())]), (if (truthy(&v_cmEditor)) { v_cmEditor.clone() } else { obj(vec![]) })])?; match R_useEditorThemeuseEditorTheme_OutlineBorderRadius::from_v(&x) { Some(r) => { t_field_2 = Some(r); } None => { t_field_2 = None; *g_field_2 = x; } } }
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(!strict_eq(&v_variant, &crate::lit!("standard"))));
    { let x = merge_list(&[obj_lit(vec![("caretColor", member_lit(&v_styleMap, "caretColor")?), ("lineHeight", member_lit(&v_styleMap, "lineHeight")?)]), (if (truthy(&member_lit(&v_styleMap, "contentPaddingBottom")?)) { obj_lit(vec![("paddingTop", member_lit(&v_styleMap, "contentPadding")?), ("paddingBottom", member_lit(&v_styleMap, "contentPaddingBottom")?)]) } else { obj_lit(vec![("padding", member_lit(&v_styleMap, "contentPadding")?)]) }), (if (truthy(&v_cmContent)) { v_cmContent.clone() } else { obj(vec![]) })])?; match R_useEditorThemeuseEditorTheme_CaretColorLineHeightPaddingTop::from_v(&x) { Some(r) => { t_field_4 = Some(r); } None => { t_field_4 = None; *g_field_4 = x; } } }
    t_field_5 = Some({ let s0 = member_lit(&member_lit(&v_palette, "background")?, "default")?; let s1 = member_lit(&member_lit(&v_palette, "text")?, "secondary")?; let s2 = crate::lit!("none"); let s3 = v_borderRadius.clone(); let s4 = v_borderRadius.clone(); let mut r: R_useEditorThemeuseEditorTheme_BackgroundColorColorBorder = R_useEditorThemeuseEditorTheme_BackgroundColorColorBorder { f_backgroundColor: Some(s0), f_color: Some(s1), f_border: Some(s2), f_borderTopLeftRadius: Some(s3), f_borderBottomLeftRadius: Some(s4), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_called_6 = crate::rt::Lv::of(call_text(&v_spacing, &[n(1.0_f64)], "spacing")?);
    t_field_8 = Some({ let s0 = add(&crate::lit!("0 "), &(call_text(&v_spacing, &[n(0.5_f64)], "spacing")?))?; let s1 = (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("light"))) { member_lit(&member_lit(&v_palette, "background")?, "default")? } else { member_lit(&member_lit(&v_palette, "background")?, "paper")? }); let s2 = member_lit(&v_palette, "divider")?; let s3 = member_lit(&member_lit(&v_palette, "primary")?, "main")?; let mut r: R_useEditorThemeuseEditorTheme_PaddingBackgroundColorBorderColor = R_useEditorThemeuseEditorTheme_PaddingBackgroundColorBorderColor { f_padding: Some(s0), f_backgroundColor: Some(s1), f_borderColor: Some(s2), f_color: Some(s3), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    return Ok((adapters::port("@codemirror/view.EditorView.theme", &[merge_then(&[obj_lit(vec![("&", (match &t_field_1 { Some(r) => r.to_v(), None => g_field_1.clone() })), ("&.cm-editor", (match &t_field_2 { Some(r) => r.to_v(), None => g_field_2.clone() }))]), (if (truthy(&(if truthy(&*v_t_3) { v_t_3.clone() } else { v_readOnly.clone() }))) { obj(vec![]) } else { obj_lit(vec![("&.cm-editor:hover", obj_lit(vec![("outline", add(&crate::lit!("1px solid "), &member_lit(&v_styleMap, "textColor")?)?)]))]) }), (if (strict_eq(&v_variant, &crate::lit!("standard"))) { obj_lit(vec![("&.cm-editor.invalid", obj_lit(vec![("outline", add(&crate::lit!("1px solid "), &member_lit(&v_styleMap, "borderInvalid")?)?)])), ("&.cm-editor.cm-focused", obj_lit(vec![("outline", add(&crate::lit!("2px solid "), &member_lit(&v_styleMap, "borderFocused")?)?)])), ("&.cm-editor.cm-focused.invalid", obj_lit(vec![("outline", add(&crate::lit!("2px solid "), &member_lit(&v_styleMap, "borderInvalid")?)?)]))]) } else { (if (strict_eq(&v_variant, &crate::lit!("embed"))) { obj_lit(vec![("&.cm-editor.invalid", obj_lit(vec![("outline", add(&crate::lit!("1px solid "), &member_lit(&v_styleMap, "borderInvalid")?)?)])), ("&.cm-editor.cm-focused", obj_lit(vec![("outline", n(0.0_f64))])), ("&.cm-editor.cm-focused.invalid", obj_lit(vec![("outline", add(&crate::lit!("2px solid "), &member_lit(&v_styleMap, "borderInvalid")?)?)]))]) } else { obj(vec![]) }) })], vec![("& .cm-content", (match &t_field_4 { Some(r) => r.to_v(), None => g_field_4.clone() })), ("& .cm-cursor, & .cm-dropCursor", obj_lit(vec![("borderLeftColor", member_lit(&v_styleMap, "dropInCaretColor")?)])), ("& .cm-scroller", merge_list(&[obj_lit(vec![("lineHeight", member_lit(&v_styleMap, "lineHeight")?)]), (if (truthy(&v_cmScroller)) { v_cmScroller.clone() } else { obj(vec![]) })])?), ("&.cm-focused .cm-cursor", obj_lit(vec![("borderLeftColor", member_lit(&v_styleMap, "caretColor")?)])), ("&.cm-editor .cm-line", obj_lit(vec![("padding", member_lit(&v_styleMap, "linePadding")?)])), ("&.cm-editor.cm-focused .cm-activeLine", obj_lit(vec![("backgroundColor", member_lit(&v_styleMap, "activeLine")?)])), ("&.cm-editor .cm-activeLine", obj_lit(vec![("backgroundColor", crate::lit!("transparent"))])), ("&.cm-editor .cm-selectionMatch", obj_lit(vec![("backgroundColor", member_lit(&v_styleMap, "selectionMatch")?)])), ("&.cm-editor.cm-focused .cm-gutterElement.cm-activeLineGutter", obj_lit(vec![("backgroundColor", member_lit(&v_styleMap, "activeLineGutter")?)])), ("& .cm-gutterElement.cm-activeLineGutter", obj_lit(vec![("backgroundColor", crate::lit!("transparent"))])), ("&.cm-focused .cm-selectionBackground, & ::selection", obj_lit(vec![("backgroundColor", member_lit(&v_styleMap, "activeSelection")?)])), ("& .cm-gutters", (match &t_field_5 { Some(r) => r.to_v(), None => g_field_5.clone() })), ("& .cm-gutters .cm-lineNumbers .cm-gutterElement", obj_lit(vec![("paddingLeft", v_called_6.clone())])), ("&.cm-editor .cm-foldPlaceholder", (match &t_field_8 { Some(r) => r.to_v(), None => g_field_8.clone() }))])?, obj_lit(vec![("dark", V::Bool(strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))))])], "EditorView.theme")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useEditorTheme_useEditorTheme_lambda_17 (packages/material-code/src/useEditorTheme/useEditorTheme.ts)
/// @origin @ui-schema/material-code@0.0.0/useEditorTheme/useEditorTheme.ts:84#useEditorTheme_useEditorTheme_lambda_17
pub fn p_useEditorTheme_useEditorTheme_lambda_17(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_useEditorTheme_useEditorTheme_lambda_17(bound);
        }
    }
    let mut ao_h_styleMap = V::Undef;
    let v_styleMap: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_styleMap) };
    let mut ao_h_variant = V::Undef;
    let v_variant: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_variant) };
    let mut ao_h_borderRadius = V::Undef;
    let v_borderRadius: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_borderRadius) };
    let mut ao_h_cmEditor = V::Undef;
    let v_cmEditor: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_cmEditor) };
    let mut ao_h_readOnly = V::Undef;
    let v_readOnly: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_readOnly) };
    let mut ao_h_cmContent = V::Undef;
    let v_cmContent: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_cmContent) };
    let mut ao_h_cmScroller = V::Undef;
    let v_cmScroller: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_cmScroller) };
    let mut ao_h_palette = V::Undef;
    let v_palette: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_palette) };
    let mut ao_h_spacing = V::Undef;
    let v_spacing: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_spacing) };
    let mut v_field_1 = crate::rt::Lv::of(merge_list(&[(if (truthy(&member_lit(&v_styleMap, "fontSize")?)) { obj_lit(vec![("fontSize", member_lit(&v_styleMap, "fontSize")?)]) } else { obj(vec![]) }), obj_lit(vec![("color", member_lit(&v_styleMap, "textColor")?), ("caretColor", member_lit(&v_styleMap, "caretColor")?), ("backgroundColor", member_lit(&v_styleMap, "backgroundColor")?)]), (if (matches!(member_lit(&v_styleMap, "width")?, V::Undef) || (strict_eq(&member_lit(&v_styleMap, "width")?, &V::Null))) { obj(vec![]) } else { obj_lit(vec![("width", member_lit(&v_styleMap, "width")?)]) })])?);
    let mut v_field_2 = crate::rt::Lv::of(merge_list(&[obj_lit(vec![("outline", add(&crate::lit!("1px solid "), &(if (strict_eq(&v_variant, &crate::lit!("standard"))) { member_lit(&v_styleMap, "borderDefault")? } else { crate::lit!("transparent") }))?), ("borderRadius", v_borderRadius.clone())]), (if (truthy(&v_cmEditor)) { v_cmEditor.clone() } else { obj(vec![]) })])?);
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(!strict_eq(&v_variant, &crate::lit!("standard"))));
    let mut v_field_4 = crate::rt::Lv::of(merge_list(&[obj_lit(vec![("caretColor", member_lit(&v_styleMap, "caretColor")?), ("lineHeight", member_lit(&v_styleMap, "lineHeight")?)]), (if (truthy(&member_lit(&v_styleMap, "contentPaddingBottom")?)) { obj_lit(vec![("paddingTop", member_lit(&v_styleMap, "contentPadding")?), ("paddingBottom", member_lit(&v_styleMap, "contentPaddingBottom")?)]) } else { obj_lit(vec![("padding", member_lit(&v_styleMap, "contentPadding")?)]) }), (if (truthy(&v_cmContent)) { v_cmContent.clone() } else { obj(vec![]) })])?);
    let mut v_field_5 = crate::rt::Lv::of(obj_lit(vec![("backgroundColor", member_lit(&member_lit(&v_palette, "background")?, "default")?), ("color", member_lit(&member_lit(&v_palette, "text")?, "secondary")?), ("border", crate::lit!("none")), ("borderTopLeftRadius", v_borderRadius.clone()), ("borderBottomLeftRadius", v_borderRadius.clone())]));
    let mut v_called_6 = crate::rt::Lv::of(call_text(&v_spacing, &[n(1.0_f64)], "spacing")?);
    let mut v_field_8 = crate::rt::Lv::of(obj_lit(vec![("padding", add(&crate::lit!("0 "), &(call_text(&v_spacing, &[n(0.5_f64)], "spacing")?))?), ("backgroundColor", (if (strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("light"))) { member_lit(&member_lit(&v_palette, "background")?, "default")? } else { member_lit(&member_lit(&v_palette, "background")?, "paper")? })), ("borderColor", member_lit(&v_palette, "divider")?), ("color", member_lit(&member_lit(&v_palette, "primary")?, "main")?)]));
    return Ok((adapters::port("@codemirror/view.EditorView.theme", &[merge_then(&[obj_lit(vec![("&", v_field_1.clone()), ("&.cm-editor", v_field_2.clone())]), (if (truthy(&(if truthy(&*v_t_3) { v_t_3.clone() } else { v_readOnly.clone() }))) { obj(vec![]) } else { obj_lit(vec![("&.cm-editor:hover", obj_lit(vec![("outline", add(&crate::lit!("1px solid "), &member_lit(&v_styleMap, "textColor")?)?)]))]) }), (if (strict_eq(&v_variant, &crate::lit!("standard"))) { obj_lit(vec![("&.cm-editor.invalid", obj_lit(vec![("outline", add(&crate::lit!("1px solid "), &member_lit(&v_styleMap, "borderInvalid")?)?)])), ("&.cm-editor.cm-focused", obj_lit(vec![("outline", add(&crate::lit!("2px solid "), &member_lit(&v_styleMap, "borderFocused")?)?)])), ("&.cm-editor.cm-focused.invalid", obj_lit(vec![("outline", add(&crate::lit!("2px solid "), &member_lit(&v_styleMap, "borderInvalid")?)?)]))]) } else { (if (strict_eq(&v_variant, &crate::lit!("embed"))) { obj_lit(vec![("&.cm-editor.invalid", obj_lit(vec![("outline", add(&crate::lit!("1px solid "), &member_lit(&v_styleMap, "borderInvalid")?)?)])), ("&.cm-editor.cm-focused", obj_lit(vec![("outline", n(0.0_f64))])), ("&.cm-editor.cm-focused.invalid", obj_lit(vec![("outline", add(&crate::lit!("2px solid "), &member_lit(&v_styleMap, "borderInvalid")?)?)]))]) } else { obj(vec![]) }) })], vec![("& .cm-content", v_field_4.clone()), ("& .cm-cursor, & .cm-dropCursor", obj_lit(vec![("borderLeftColor", member_lit(&v_styleMap, "dropInCaretColor")?)])), ("& .cm-scroller", merge_list(&[obj_lit(vec![("lineHeight", member_lit(&v_styleMap, "lineHeight")?)]), (if (truthy(&v_cmScroller)) { v_cmScroller.clone() } else { obj(vec![]) })])?), ("&.cm-focused .cm-cursor", obj_lit(vec![("borderLeftColor", member_lit(&v_styleMap, "caretColor")?)])), ("&.cm-editor .cm-line", obj_lit(vec![("padding", member_lit(&v_styleMap, "linePadding")?)])), ("&.cm-editor.cm-focused .cm-activeLine", obj_lit(vec![("backgroundColor", member_lit(&v_styleMap, "activeLine")?)])), ("&.cm-editor .cm-activeLine", obj_lit(vec![("backgroundColor", crate::lit!("transparent"))])), ("&.cm-editor .cm-selectionMatch", obj_lit(vec![("backgroundColor", member_lit(&v_styleMap, "selectionMatch")?)])), ("&.cm-editor.cm-focused .cm-gutterElement.cm-activeLineGutter", obj_lit(vec![("backgroundColor", member_lit(&v_styleMap, "activeLineGutter")?)])), ("& .cm-gutterElement.cm-activeLineGutter", obj_lit(vec![("backgroundColor", crate::lit!("transparent"))])), ("&.cm-focused .cm-selectionBackground, & ::selection", obj_lit(vec![("backgroundColor", member_lit(&v_styleMap, "activeSelection")?)])), ("& .cm-gutters", v_field_5.clone()), ("& .cm-gutters .cm-lineNumbers .cm-gutterElement", obj_lit(vec![("paddingLeft", v_called_6.clone())])), ("&.cm-editor .cm-foldPlaceholder", v_field_8.clone())])?, obj_lit(vec![("dark", V::Bool(strict_eq(&member_lit(&v_palette, "mode")?, &crate::lit!("dark"))))])], "EditorView.theme")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetCode_WidgetCode_lambda_18 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetCode_WidgetCode_lambda_18(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetCode_WidgetCode_lambda_18(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_update: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_newValue: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_called_2 = crate::rt::Lv::undef();
    if (!(truthy(&member_lit(&v_update, "docChanged")?)) || !(type_is(&v_newValue, "string"))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&(p_isRemoteChange_isRemoteChange(&[], &[v_update.clone()])?))) {
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_2, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_newValue.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetCode_WidgetCode_lambda_18 (packages/material-code/src/WidgetCode/WidgetCode.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCode/WidgetCode.tsx:42#WidgetCode_WidgetCode_lambda_18
pub fn p_WidgetCode_WidgetCode_lambda_18(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_update: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_newValue: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_called_2 = crate::rt::Lv::undef();
    if (!(truthy(&member_lit(&v_update, "docChanged")?)) || !(type_is(&v_newValue, "string"))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&(p_isRemoteChange_isRemoteChange(&[], &[v_update.clone()])?))) {
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_2, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_newValue.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetCode_WidgetCode_lambda_19 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetCode_WidgetCode_lambda_19(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetCode_WidgetCode_lambda_19(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_showValidity = V::Undef;
    let v_showValidity: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_showValidity) };
    let mut ao_h_valid = V::Undef;
    let v_valid: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_valid) };
    let mut v_t_1 = crate::rt::Lv::of(not(&V::Bool(truthy(&v_showValidity))));
    return Ok((if (truthy(&(if truthy(&*v_t_1) { v_t_1.clone() } else { v_valid.clone() }))) { V::Undef } else { crate::lit!("invalid") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetCode_WidgetCode_lambda_19 (packages/material-code/src/WidgetCode/WidgetCode.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCode/WidgetCode.tsx:65#WidgetCode_WidgetCode_lambda_19
pub fn p_WidgetCode_WidgetCode_lambda_19(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_showValidity = V::Undef;
    let v_showValidity: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_showValidity) };
    let mut ao_h_valid = V::Undef;
    let v_valid: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_valid) };
    let mut v_t_1 = crate::rt::Lv::of(not(&V::Bool(truthy(&v_showValidity))));
    return Ok((if (truthy(&(if truthy(&*v_t_1) { v_t_1.clone() } else { v_valid.clone() }))) { V::Undef } else { crate::lit!("invalid") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetCodeSelectable_WidgetCodeSelectable_lambda_20 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_update: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_newValue: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_valueKey = V::Undef;
    let v_valueKey: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_valueKey) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut v_called_2 = crate::rt::Lv::undef();
    if (!(truthy(&member_lit(&v_update, "docChanged")?)) || !(type_is(&v_newValue, "string"))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&(p_isRemoteChange_isRemoteChange(&[], &[v_update.clone()])?))) {
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_2, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_valueKey.clone()], "storeKeys.push")?)), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_newValue.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_20 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:40#WidgetCodeSelectable_WidgetCodeSelectable_lambda_20
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_update: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_newValue: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_valueKey = V::Undef;
    let v_valueKey: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_valueKey) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut v_called_2 = crate::rt::Lv::undef();
    if (!(truthy(&member_lit(&v_update, "docChanged")?)) || !(type_is(&v_newValue, "string"))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&(p_isRemoteChange_isRemoteChange(&[], &[v_update.clone()])?))) {
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_2, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_valueKey.clone()], "storeKeys.push")?)), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_newValue.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetCodeSelectable_WidgetCodeSelectable_lambda_21 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChangeFormat = V::Undef;
    let v_onChangeFormat: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChangeFormat) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_formatKey = V::Undef;
    let v_formatKey: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_formatKey) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_required) };
    let mut v_called_1 = crate::rt::Lv::undef();
    if (truthy(&v_onChangeFormat)) {
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onChangeFormat, &[member_lit(&member_lit(&v_e, "target")?, "value")?], "onChangeFormat")?);
    }
    let mut v_called_2 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_formatKey.clone()], "storeKeys.push")?)), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", member_lit(&member_lit(&v_e, "target")?, "value")?)])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_21 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:59#WidgetCodeSelectable_WidgetCodeSelectable_lambda_21
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChangeFormat = V::Undef;
    let v_onChangeFormat: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChangeFormat) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_formatKey = V::Undef;
    let v_formatKey: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_formatKey) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_required) };
    let mut v_called_1 = crate::rt::Lv::undef();
    if (truthy(&v_onChangeFormat)) {
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onChangeFormat, &[member_lit(&member_lit(&v_e, "target")?, "value")?], "onChangeFormat")?);
    }
    let mut v_called_2 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_formatKey.clone()], "storeKeys.push")?)), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", member_lit(&member_lit(&v_e, "target")?, "value")?)])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetCodeSelectable_WidgetCodeSelectable_lambda_22 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_showValidity = V::Undef;
    let v_showValidity: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_showValidity) };
    let mut ao_h_valid = V::Undef;
    let v_valid: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_valid) };
    let mut v_t_1 = crate::rt::Lv::of(not(&V::Bool(truthy(&v_showValidity))));
    return Ok((if (truthy(&(if truthy(&*v_t_1) { v_t_1.clone() } else { v_valid.clone() }))) { V::Undef } else { crate::lit!("invalid") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_22 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:79#WidgetCodeSelectable_WidgetCodeSelectable_lambda_22
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_showValidity = V::Undef;
    let v_showValidity: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_showValidity) };
    let mut ao_h_valid = V::Undef;
    let v_valid: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_valid) };
    let mut v_t_1 = crate::rt::Lv::of(not(&V::Bool(truthy(&v_showValidity))));
    return Ok((if (truthy(&(if truthy(&*v_t_1) { v_t_1.clone() } else { v_valid.clone() }))) { V::Undef } else { crate::lit!("invalid") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetCodeSelectable_WidgetCodeSelectable_lambda_23 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23(bound, a_0)); }
    let v_f: &V = a_0;
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/MenuItem.value.MenuItem", &[], "")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", add(&crate::lit!("formats."), v_f)?), ("fallback", (*v_f).clone())], &[], "")?);
    return Ok((adapters::element(v_port_1.clone(), &[("key", (*v_f).clone()), ("value", (*v_f).clone()), ("dense", V::Bool(true))], &[v_port_2.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_23 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:112#WidgetCodeSelectable_WidgetCodeSelectable_lambda_23
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_f = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/MenuItem.value.MenuItem", &[], "")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", add(&crate::lit!("formats."), v_f)?), ("fallback", (*v_f).clone())], &[], "")?);
    return Ok((adapters::element(v_port_1.clone(), &[("key", (*v_f).clone()), ("value", (*v_f).clone()), ("dense", V::Bool(true))], &[v_port_2.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {

        _ => crate::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "useHighlightStyle_useHighlightStyle" => Some((p_useHighlightStyle_useHighlightStyle as ProcFn, &["arg_0"])),
        "useEditorTheme_useEditorTheme" => Some((p_useEditorTheme_useEditorTheme as ProcFn, &["readOnly", "dense", "customVariant", "customStyles", "styleOverride"])),
        "WidgetCode_WidgetCode" => Some((p_WidgetCode_WidgetCode as ProcFn, &["arg_0"])),
        "WidgetCodeSelectable_WidgetCodeSelectable" => Some((p_WidgetCodeSelectable_WidgetCodeSelectable as ProcFn, &["arg_0"])),
        "CodeBar_CodeBar" => Some((p_CodeBar_CodeBar as ProcFn, &["arg_0"])),
        "useHighlightStyle_useHighlightStyle_lambda_15" => Some((p_useHighlightStyle_useHighlightStyle_lambda_15 as ProcFn, &["headlineUnderline", "palette"])),
        "useEditorTheme_useEditorTheme_lambda_16" => Some((p_useEditorTheme_useEditorTheme_lambda_16 as ProcFn, &["customStyles", "palette", "dense", "spacing"])),
        "useEditorTheme_useEditorTheme_lambda_17" => Some((p_useEditorTheme_useEditorTheme_lambda_17 as ProcFn, &["styleMap", "variant", "borderRadius", "cmEditor", "readOnly", "cmContent", "cmScroller", "palette", "spacing"])),
        "WidgetCode_WidgetCode_lambda_18" => Some((p_WidgetCode_WidgetCode_lambda_18 as ProcFn, &["update", "newValue", "onChange", "storeKeys", "schema", "required"])),
        "WidgetCode_WidgetCode_lambda_19" => Some((p_WidgetCode_WidgetCode_lambda_19 as ProcFn, &["showValidity", "valid"])),
        "WidgetCodeSelectable_WidgetCodeSelectable_lambda_20" => Some((p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20 as ProcFn, &["update", "newValue", "onChange", "storeKeys", "valueKey", "schema", "required"])),
        "WidgetCodeSelectable_WidgetCodeSelectable_lambda_21" => Some((p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21 as ProcFn, &["e", "onChangeFormat", "onChange", "storeKeys", "formatKey", "schema", "required"])),
        "WidgetCodeSelectable_WidgetCodeSelectable_lambda_22" => Some((p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22 as ProcFn, &["showValidity", "valid"])),
        "WidgetCodeSelectable_WidgetCodeSelectable_lambda_23" => Some((p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23 as ProcFn, &["f"])),
        _ => None,
    }
}



/// the error boundary handler (static getDerivedStateFromError) of a React class component, by its model id
pub fn react_error_handler(id: &str) -> Option<ProcFn> {
    match id {

        _ => None,
    }
}

/// the library's module top levels (biz:init: a mixin onto a class's prototype, caches), run once, in module order,
/// whether class instances and prototypes cross the bridge live
pub const LIVE_OBJECTS: bool = false;

/// before anything else is called
pub fn init_library() -> Result<(), V> {
    library_init(&[])
}

/// one module's top level, run when the face loads that module
pub fn init_module(module: &str) -> Result<(), V> {
    match module {

        _ => Ok(()),
    }
}

/// every class by its model id
pub fn class(id: &str) -> Option<std::rc::Rc<Class>> {
    match id {

        _ => None,
    }
}
