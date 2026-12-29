// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host-cm@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;

/// the library's own record CodeMirrorCodeMirror_ValueContainerRefExtensions (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_CodeMirrorCodeMirror_ValueContainerRefExtensions {
    pub f_value: Option<V>,
    pub f_containerRef: Option<V>,
    pub f_extensions: Option<V>,
    pub f_onChange: Option<V>,
    pub f_onExternalChange: Option<V>,
    pub f_onViewLifecycle: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 6), an extra key by 6 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_CodeMirrorCodeMirror_ValueContainerRefExtensions {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_CodeMirrorCodeMirror_ValueContainerRefExtensions { f_value: None, f_containerRef: None, f_extensions: None, f_onChange: None, f_onExternalChange: None, f_onViewLifecycle: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_CodeMirrorCodeMirror_ValueContainerRefExtensions {
    pub const KEYS: [&'static str; 6] = ["value", "containerRef", "extensions", "onChange", "onExternalChange", "onViewLifecycle"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_value.as_ref().map(|x| (*x).clone()),
            1 => self.f_containerRef.as_ref().map(|x| (*x).clone()),
            2 => self.f_extensions.as_ref().map(|x| (*x).clone()),
            3 => self.f_onChange.as_ref().map(|x| (*x).clone()),
            4 => self.f_onExternalChange.as_ref().map(|x| (*x).clone()),
            5 => self.f_onViewLifecycle.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(6 + self.extra.len() - 1) as u16]);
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
            if c < 6 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 6) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_value = Some(x.clone()); }
                    1 => { r.f_containerRef = Some(x.clone()); }
                    2 => { r.f_extensions = Some(x.clone()); }
                    3 => { r.f_onChange = Some(x.clone()); }
                    4 => { r.f_onExternalChange = Some(x.clone()); }
                    5 => { r.f_onViewLifecycle = Some(x.clone()); }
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
                Some(0) => { r.f_value = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_containerRef = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_extensions = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_onChange = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_onExternalChange = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_onViewLifecycle = Some(x.clone()); order.push(5); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((6 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record DefaultHandlerDefaultHandler_ValueErrorContext (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_DefaultHandlerDefaultHandler_ValueErrorContext {
    pub f_value: Option<V>,
    pub f_error: Option<V>,
    pub f_context: Option<V>,
    pub f_widgetName: Option<V>,
    pub f_schemaType: Option<V>,
    pub f_widgets: Option<V>,
    pub f_Next: Option<V>,
    pub f_keywordLocation: Option<V>,
    pub f_instanceLocation: Option<V>,
    pub f_CodeMirror: Option<V>,
    pub f_extensions: Option<V>,
    pub f_formatValue: Option<V>,
    pub f_storeKeys: Option<V>,
    pub f_scopes: Option<V>,
    pub f_type: Option<V>,
    pub f_updater: Option<V>,
    pub f_schema: Option<V>,
    pub f_setCustomError: Option<V>,
    pub f_valid: Option<V>,
    pub f_showValidity: Option<V>,
    pub f_inputProps: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 21), an extra key by 21 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_DefaultHandlerDefaultHandler_ValueErrorContext {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_DefaultHandlerDefaultHandler_ValueErrorContext { f_value: None, f_error: None, f_context: None, f_widgetName: None, f_schemaType: None, f_widgets: None, f_Next: None, f_keywordLocation: None, f_instanceLocation: None, f_CodeMirror: None, f_extensions: None, f_formatValue: None, f_storeKeys: None, f_scopes: None, f_type: None, f_updater: None, f_schema: None, f_setCustomError: None, f_valid: None, f_showValidity: None, f_inputProps: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_DefaultHandlerDefaultHandler_ValueErrorContext {
    pub const KEYS: [&'static str; 21] = ["value", "error", "context", "widgetName", "schemaType", "widgets", "Next", "keywordLocation", "instanceLocation", "CodeMirror", "extensions", "formatValue", "storeKeys", "scopes", "type", "updater", "schema", "setCustomError", "valid", "showValidity", "inputProps"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_value.as_ref().map(|x| (*x).clone()),
            1 => self.f_error.as_ref().map(|x| (*x).clone()),
            2 => self.f_context.as_ref().map(|x| (*x).clone()),
            3 => self.f_widgetName.as_ref().map(|x| (*x).clone()),
            4 => self.f_schemaType.as_ref().map(|x| (*x).clone()),
            5 => self.f_widgets.as_ref().map(|x| (*x).clone()),
            6 => self.f_Next.as_ref().map(|x| (*x).clone()),
            7 => self.f_keywordLocation.as_ref().map(|x| (*x).clone()),
            8 => self.f_instanceLocation.as_ref().map(|x| (*x).clone()),
            9 => self.f_CodeMirror.as_ref().map(|x| (*x).clone()),
            10 => self.f_extensions.as_ref().map(|x| (*x).clone()),
            11 => self.f_formatValue.as_ref().map(|x| (*x).clone()),
            12 => self.f_storeKeys.as_ref().map(|x| (*x).clone()),
            13 => self.f_scopes.as_ref().map(|x| (*x).clone()),
            14 => self.f_type.as_ref().map(|x| (*x).clone()),
            15 => self.f_updater.as_ref().map(|x| (*x).clone()),
            16 => self.f_schema.as_ref().map(|x| (*x).clone()),
            17 => self.f_setCustomError.as_ref().map(|x| (*x).clone()),
            18 => self.f_valid.as_ref().map(|x| (*x).clone()),
            19 => self.f_showValidity.as_ref().map(|x| (*x).clone()),
            20 => self.f_inputProps.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(21 + self.extra.len() - 1) as u16]);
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
            if c < 21 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 21) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_value = Some(x.clone()); }
                    1 => { r.f_error = Some(x.clone()); }
                    2 => { r.f_context = Some(x.clone()); }
                    3 => { r.f_widgetName = Some(x.clone()); }
                    4 => { r.f_schemaType = Some(x.clone()); }
                    5 => { r.f_widgets = Some(x.clone()); }
                    6 => { r.f_Next = Some(x.clone()); }
                    7 => { r.f_keywordLocation = Some(x.clone()); }
                    8 => { r.f_instanceLocation = Some(x.clone()); }
                    9 => { r.f_CodeMirror = Some(x.clone()); }
                    10 => { r.f_extensions = Some(x.clone()); }
                    11 => { r.f_formatValue = Some(x.clone()); }
                    12 => { r.f_storeKeys = Some(x.clone()); }
                    13 => { r.f_scopes = Some(x.clone()); }
                    14 => { r.f_type = Some(x.clone()); }
                    15 => { r.f_updater = Some(x.clone()); }
                    16 => { r.f_schema = Some(x.clone()); }
                    17 => { r.f_setCustomError = Some(x.clone()); }
                    18 => { r.f_valid = Some(x.clone()); }
                    19 => { r.f_showValidity = Some(x.clone()); }
                    20 => { r.f_inputProps = Some(x.clone()); }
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
                Some(0) => { r.f_value = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_error = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_context = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_widgetName = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_schemaType = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_widgets = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_Next = Some(x.clone()); order.push(6); }
                Some(7) => { r.f_keywordLocation = Some(x.clone()); order.push(7); }
                Some(8) => { r.f_instanceLocation = Some(x.clone()); order.push(8); }
                Some(9) => { r.f_CodeMirror = Some(x.clone()); order.push(9); }
                Some(10) => { r.f_extensions = Some(x.clone()); order.push(10); }
                Some(11) => { r.f_formatValue = Some(x.clone()); order.push(11); }
                Some(12) => { r.f_storeKeys = Some(x.clone()); order.push(12); }
                Some(13) => { r.f_scopes = Some(x.clone()); order.push(13); }
                Some(14) => { r.f_type = Some(x.clone()); order.push(14); }
                Some(15) => { r.f_updater = Some(x.clone()); order.push(15); }
                Some(16) => { r.f_schema = Some(x.clone()); order.push(16); }
                Some(17) => { r.f_setCustomError = Some(x.clone()); order.push(17); }
                Some(18) => { r.f_valid = Some(x.clone()); order.push(18); }
                Some(19) => { r.f_showValidity = Some(x.clone()); order.push(19); }
                Some(20) => { r.f_inputProps = Some(x.clone()); order.push(20); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((21 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}

/// typed entry of useCodeMirror_useCodeMirror (&std::rc::Rc<R_CodeMirrorCodeMirror_ValueContainerRefExtensions>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useCodeMirror_useCodeMirror(bound: &[V], a_0: &std::rc::Rc<R_CodeMirrorCodeMirror_ValueContainerRefExtensions>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useCodeMirror_useCodeMirror(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_CodeMirrorCodeMirror_ValueContainerRefExtensions>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_onChange.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "onChange")? })));
    let mut v_part_3 = crate::rt::Lv::of((match &t_arg_0 { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "value")? }));
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, crate::lit!(""));
    }
    let mut v_value = crate::rt::Lv::of(v_part_3.clone());
    let mut v_extensions = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_extensions.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "extensions")? })));
    let mut v_containerRef = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_containerRef.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "containerRef")? })));
    let mut v_part_6 = crate::rt::Lv::of((match &t_arg_0 { Some(r) => r.f_onExternalChange.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "onExternalChange")? }));
    if matches!(*v_part_6, V::Undef) {
        crate::rt::put_v(&mut *v_part_6, declared_value(crate::rt::with_typed(proc_value(p_createEditorView_replaceWholeDoc, vec![], "replaceWholeDoc"), 591552515, t_createEditorView_replaceWholeDoc as usize), p_createEditorView_replaceWholeDoc as ProcFn));
    }
    let mut v_onExternalChange = crate::rt::Lv::of(v_part_6.clone());
    let mut v_onViewLifecycle = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_onViewLifecycle.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "onViewLifecycle")? })));
    let mut v_editorRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_onChangeRef = crate::rt::Lv::of((adapters::ref_cell(&[v_onChange.clone()]) /* state.ref */?));
    let mut v_onExternalChangeRef = crate::rt::Lv::of((adapters::ref_cell(&[v_onExternalChange.clone()]) /* state.ref */?));
    let mut v_onViewLifecycleRef = crate::rt::Lv::of((adapters::ref_cell(&[v_onViewLifecycle.clone()]) /* state.ref */?));
    let _ = put(&*v_onChangeRef, &crate::lit!("current"), v_onChange.clone()).map(|_| V::Null)?;
    let _ = put(&*v_onExternalChangeRef, &crate::lit!("current"), v_onExternalChange.clone()).map(|_| V::Null)?;
    let _ = put(&*v_onViewLifecycleRef, &crate::lit!("current"), v_onViewLifecycle.clone()).map(|_| V::Null)?;
    let mut v_lastValueRef = crate::rt::Lv::of((adapters::ref_cell(&[v_value.clone()]) /* state.ref */?));
    let mut v_readOnlyCompartment = crate::rt::Lv::of((adapters::ref_cell(&[(adapters::port("@codemirror/state.new.Compartment", &[], "")?)]) /* state.ref */?));
    let mut v_extensionCompartment = crate::rt::Lv::of((adapters::ref_cell(&[(adapters::port("@codemirror/state.new.Compartment", &[], "")?)]) /* state.ref */?));
    let mut v_port_17 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useCodeMirror_useCodeMirror_lambda_10, vec![v_lastValueRef.clone(), v_extensionCompartment.clone(), v_extensions.clone(), v_readOnlyCompartment.clone(), v_onChangeRef.clone(), v_containerRef.clone(), v_editorRef.clone(), v_onViewLifecycleRef.clone()], ""), arr(vec![v_containerRef.clone()])]) /* effect.after-layout */?);
    let mut v_editable = crate::rt::Lv::of(V::Bool(truthy(&*v_onChange)));
    let mut v_port_18 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useCodeMirror_useCodeMirror_lambda_11, vec![v_editorRef.clone(), v_readOnlyCompartment.clone(), v_editable.clone()], ""), arr(vec![v_editable.clone()])]) /* effect.after-layout */?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useCodeMirror_useCodeMirror_lambda_12, vec![v_editorRef.clone(), v_extensionCompartment.clone(), v_extensions.clone()], ""), arr(vec![v_extensions.clone()])]) /* effect.after-layout */?);
    let mut v_port_20 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useCodeMirror_useCodeMirror_lambda_13, vec![v_editorRef.clone(), v_lastValueRef.clone(), v_value.clone(), v_onExternalChangeRef.clone()], ""), arr(vec![v_value.clone()])]) /* effect.after-layout */?);
    return Ok(arr(vec![v_editorRef.clone(), member_lit(&*v_extensionCompartment, "current")?]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useCodeMirror (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:13#useCodeMirror
pub fn p_useCodeMirror_useCodeMirror(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_CodeMirrorCodeMirror_ValueContainerRefExtensions::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_useCodeMirror_useCodeMirror(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_part_3 = crate::rt::Lv::of(member_lit(v_arg_0, "value")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, crate::lit!(""));
    }
    let mut v_value = crate::rt::Lv::of(v_part_3.clone());
    let mut v_extensions = crate::rt::Lv::of((member_lit(v_arg_0, "extensions")?));
    let mut v_containerRef = crate::rt::Lv::of((member_lit(v_arg_0, "containerRef")?));
    let mut v_part_6 = crate::rt::Lv::of(member_lit(v_arg_0, "onExternalChange")?);
    if matches!(*v_part_6, V::Undef) {
        crate::rt::put_v(&mut *v_part_6, declared_value(crate::rt::with_typed(proc_value(p_createEditorView_replaceWholeDoc, vec![], "replaceWholeDoc"), 591552515, t_createEditorView_replaceWholeDoc as usize), p_createEditorView_replaceWholeDoc as ProcFn));
    }
    let mut v_onExternalChange = crate::rt::Lv::of(v_part_6.clone());
    let mut v_onViewLifecycle = crate::rt::Lv::of((member_lit(v_arg_0, "onViewLifecycle")?));
    let mut v_editorRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_onChangeRef = crate::rt::Lv::of((adapters::ref_cell(&[v_onChange.clone()]) /* state.ref */?));
    let mut v_onExternalChangeRef = crate::rt::Lv::of((adapters::ref_cell(&[v_onExternalChange.clone()]) /* state.ref */?));
    let mut v_onViewLifecycleRef = crate::rt::Lv::of((adapters::ref_cell(&[v_onViewLifecycle.clone()]) /* state.ref */?));
    let _ = put(&*v_onChangeRef, &crate::lit!("current"), v_onChange.clone()).map(|_| V::Null)?;
    let _ = put(&*v_onExternalChangeRef, &crate::lit!("current"), v_onExternalChange.clone()).map(|_| V::Null)?;
    let _ = put(&*v_onViewLifecycleRef, &crate::lit!("current"), v_onViewLifecycle.clone()).map(|_| V::Null)?;
    let mut v_lastValueRef = crate::rt::Lv::of((adapters::ref_cell(&[v_value.clone()]) /* state.ref */?));
    let mut v_readOnlyCompartment = crate::rt::Lv::of((adapters::ref_cell(&[(adapters::port("@codemirror/state.new.Compartment", &[], "")?)]) /* state.ref */?));
    let mut v_extensionCompartment = crate::rt::Lv::of((adapters::ref_cell(&[(adapters::port("@codemirror/state.new.Compartment", &[], "")?)]) /* state.ref */?));
    let mut v_port_17 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useCodeMirror_useCodeMirror_lambda_10, vec![v_lastValueRef.clone(), v_extensionCompartment.clone(), v_extensions.clone(), v_readOnlyCompartment.clone(), v_onChangeRef.clone(), v_containerRef.clone(), v_editorRef.clone(), v_onViewLifecycleRef.clone()], ""), arr(vec![v_containerRef.clone()])]) /* effect.after-layout */?);
    let mut v_editable = crate::rt::Lv::of(V::Bool(truthy(&*v_onChange)));
    let mut v_port_18 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useCodeMirror_useCodeMirror_lambda_11, vec![v_editorRef.clone(), v_readOnlyCompartment.clone(), v_editable.clone()], ""), arr(vec![v_editable.clone()])]) /* effect.after-layout */?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useCodeMirror_useCodeMirror_lambda_12, vec![v_editorRef.clone(), v_extensionCompartment.clone(), v_extensions.clone()], ""), arr(vec![v_extensions.clone()])]) /* effect.after-layout */?);
    let mut v_port_20 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useCodeMirror_useCodeMirror_lambda_13, vec![v_editorRef.clone(), v_lastValueRef.clone(), v_value.clone(), v_onExternalChangeRef.clone()], ""), arr(vec![v_value.clone()])]) /* effect.after-layout */?);
    return Ok(arr(vec![v_editorRef.clone(), member_lit(&*v_extensionCompartment, "current")?]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useExtension_useExtension (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useExtension_useExtension(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useExtension_useExtension(bound, a_0, a_1)); }
    let v_setupExtension: &V = a_0;
    let v_editorRef: &V = a_1;
    let mut v_configuredRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_compartmentRef = crate::rt::Lv::of((adapters::ref_cell(&[(adapters::port("@codemirror/state.new.Compartment", &[], "")?)]) /* state.ref */?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useExtension_useExtension_lambda_14, vec![v_configuredRef.clone(), (*v_setupExtension).clone(), (*v_editorRef).clone(), v_compartmentRef.clone()], ""), arr(vec![(*v_editorRef).clone(), (*v_setupExtension).clone()])]) /* effect.after-layout */?);
    return Ok(obj_lit(vec![("compartment", member_lit(&*v_compartmentRef, "current")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useExtension (packages/kit-codemirror/src/useExtension/useExtension.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useExtension/useExtension.ts:8#useExtension
pub fn p_useExtension_useExtension(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_useExtension_useExtension(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_setupExtension = args.get(0).unwrap_or(&V::Undef);
    let v_editorRef = args.get(1).unwrap_or(&V::Undef);
    let mut v_configuredRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_compartmentRef = crate::rt::Lv::of((adapters::ref_cell(&[(adapters::port("@codemirror/state.new.Compartment", &[], "")?)]) /* state.ref */?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_useExtension_useExtension_lambda_14, vec![v_configuredRef.clone(), (*v_setupExtension).clone(), (*v_editorRef).clone(), v_compartmentRef.clone()], ""), arr(vec![(*v_editorRef).clone(), (*v_setupExtension).clone()])]) /* effect.after-layout */?);
    return Ok(obj_lit(vec![("compartment", member_lit(&*v_compartmentRef, "current")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of CodeMirror_CodeMirror (&std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_CodeMirror_CodeMirror(bound: &[V], a_0: &std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_CodeMirror_CodeMirror(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("classNameContent"), &V::Null)?);
    let mut v_classNameContent = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("classNameContent"), None => member_lit(&*g_arg_0, "classNameContent")? })));
    let mut v_onChange = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("onChange"), None => member_lit(&*g_arg_0, "onChange")? })));
    let mut v_onViewLifecycle = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("onViewLifecycle"), None => member_lit(&*g_arg_0, "onViewLifecycle")? })));
    let mut v_onSetup = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("onSetup"), None => member_lit(&*g_arg_0, "onSetup")? })));
    let mut v_onExternalChange = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("onExternalChange"), None => member_lit(&*g_arg_0, "onExternalChange")? })));
    let mut v_part_7 = crate::rt::Lv::of((match &t_arg_0 { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "value")? }));
    if matches!(*v_part_7, V::Undef) {
        crate::rt::put_v(&mut *v_part_7, crate::lit!(""));
    }
    let mut v_value = crate::rt::Lv::of(v_part_7.clone());
    let mut v_extensions = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_extensions.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "extensions")? })));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), arr(vec![crate::lit!("classNameContent"), crate::lit!("onChange"), crate::lit!("onViewLifecycle"), crate::lit!("onSetup"), crate::lit!("onExternalChange"), crate::lit!("value"), crate::lit!("extensions")])], "")?));
    let mut v_containerRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_port_12 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(t_useCodeMirror_useCodeMirror(&[], &{ let s0 = v_onChange.clone(); let s1 = v_value.clone(); let s2 = v_extensions.clone(); let s3 = v_containerRef.clone(); let s4 = v_onExternalChange.clone(); let s5 = v_onViewLifecycle.clone(); let mut r: R_CodeMirrorCodeMirror_ValueContainerRefExtensions = R_CodeMirrorCodeMirror_ValueContainerRefExtensions { f_value: Some(s1), f_containerRef: Some(s3), f_extensions: Some(s2), f_onChange: Some(s0), f_onExternalChange: Some(s4), f_onViewLifecycle: Some(s5), order: crate::rt::order_add(&crate::rt::order_empty(), &[3, 0, 2, 1, 4, 5]), ..Default::default() }; std::rc::Rc::new(r) })?)], "")?);
    let mut v_done_13 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_14 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_13)) {
        crate::rt::put_v(&mut *v_port_15, adapters::loop_port("next", &[v_port_12.clone()], "")?);
        if truthy(&member_lit(&*v_port_15, "done")?) {
            crate::rt::put_v(&mut *v_done_13, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_14, member_lit(&*v_port_15, "value")?);
        }
    }
    let mut v_editorRef = crate::rt::Lv::of(v_part_14.clone());
    if truthy(&not(&*v_done_13)) {
        crate::rt::put_v(&mut *v_port_16, adapters::port("js.iteratorClose", &[v_port_12.clone()], "")?);
    }
    let mut v_r_18 = crate::rt::Lv::of(p_useExtension_useExtension(&[], &[(adapters::derived_fn(&[proc_value(p_CodeMirror_CodeMirror_lambda_28, vec![v_classNameContent.clone()], ""), arr(vec![v_classNameContent.clone()])]) /* state.derived-function */?), v_editorRef.clone()])?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_CodeMirror_CodeMirror_lambda_29, vec![v_onSetup.clone(), v_editorRef.clone()], ""), arr(vec![v_editorRef.clone(), v_onSetup.clone()])]) /* effect.after-layout */?);
    return Ok((adapters::port("framework.element", &[crate::lit!("div"), merge_list(&[obj_lit(vec![("ref", v_containerRef.clone())]), v_props.clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CodeMirror (packages/kit-codemirror/src/CodeMirror/CodeMirror.tsx)
/// @origin @ui-schema/kit-codemirror@0.0.0/CodeMirror/CodeMirror.tsx:30#CodeMirror
pub fn p_CodeMirror_CodeMirror(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_DefaultHandlerDefaultHandler_ValueErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_CodeMirror_CodeMirror(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("classNameContent"), &V::Null)?);
    let mut v_classNameContent = crate::rt::Lv::of((member_lit(v_arg_0, "classNameContent")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_onViewLifecycle = crate::rt::Lv::of((member_lit(v_arg_0, "onViewLifecycle")?));
    let mut v_onSetup = crate::rt::Lv::of((member_lit(v_arg_0, "onSetup")?));
    let mut v_onExternalChange = crate::rt::Lv::of((member_lit(v_arg_0, "onExternalChange")?));
    let mut v_part_7 = crate::rt::Lv::of(member_lit(v_arg_0, "value")?);
    if matches!(*v_part_7, V::Undef) {
        crate::rt::put_v(&mut *v_part_7, crate::lit!(""));
    }
    let mut v_value = crate::rt::Lv::of(v_part_7.clone());
    let mut v_extensions = crate::rt::Lv::of((member_lit(v_arg_0, "extensions")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("classNameContent"), crate::lit!("onChange"), crate::lit!("onViewLifecycle"), crate::lit!("onSetup"), crate::lit!("onExternalChange"), crate::lit!("value"), crate::lit!("extensions")])], "")?));
    let mut v_containerRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_port_12 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(p_useCodeMirror_useCodeMirror(&[], &[obj_lit(vec![("onChange", v_onChange.clone()), ("value", v_value.clone()), ("extensions", v_extensions.clone()), ("containerRef", v_containerRef.clone()), ("onExternalChange", v_onExternalChange.clone()), ("onViewLifecycle", v_onViewLifecycle.clone())])])?)], "")?);
    let mut v_done_13 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_14 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_13)) {
        crate::rt::put_v(&mut *v_port_15, adapters::loop_port("next", &[v_port_12.clone()], "")?);
        if truthy(&member_lit(&*v_port_15, "done")?) {
            crate::rt::put_v(&mut *v_done_13, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_14, member_lit(&*v_port_15, "value")?);
        }
    }
    let mut v_editorRef = crate::rt::Lv::of(v_part_14.clone());
    if truthy(&not(&*v_done_13)) {
        crate::rt::put_v(&mut *v_port_16, adapters::port("js.iteratorClose", &[v_port_12.clone()], "")?);
    }
    let mut v_r_18 = crate::rt::Lv::of(p_useExtension_useExtension(&[], &[(adapters::derived_fn(&[proc_value(p_CodeMirror_CodeMirror_lambda_28, vec![v_classNameContent.clone()], ""), arr(vec![v_classNameContent.clone()])]) /* state.derived-function */?), v_editorRef.clone()])?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::layout_effect(&[proc_value(p_CodeMirror_CodeMirror_lambda_29, vec![v_onSetup.clone(), v_editorRef.clone()], ""), arr(vec![v_editorRef.clone(), v_onSetup.clone()])]) /* effect.after-layout */?);
    return Ok((adapters::port("framework.element", &[crate::lit!("div"), merge_list(&[obj_lit(vec![("ref", v_containerRef.clone())]), v_props.clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of createEditorView_replaceWholeDoc (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_createEditorView_replaceWholeDoc(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_createEditorView_replaceWholeDoc(bound, a_0, a_1)); }
    let v_editor: &V = a_0;
    let v_nextValue: &V = a_1;
    let mut v_opt_4 = crate::rt::Lv::undef();
    if ((strict_eq(v_editor, &V::Null)) || truthy(&is_undefined(v_editor))) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (method_call(v_editor, &crate::lit!("dispatch"), &[obj_lit(vec![("annotations", (method_call(&member_lit(&(adapters::port("@codemirror/state.value.Transaction", &[], "")?), "remote")?, &crate::lit!("of"), &[V::Bool(true)], false, false, "Transaction.remote.of")?)), ("changes", obj_lit(vec![("from", n(0.0_f64)), ("to", member_lit(&member_lit(&member_lit(v_editor, "state")?, "doc")?, "length")?), ("insert", (*v_nextValue).clone())]))])], true, false, "editor?.dispatch")?));
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// replaceWholeDoc (packages/kit-codemirror/src/createEditorView/createEditorView.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/createEditorView/createEditorView.ts:8#replaceWholeDoc
pub fn p_createEditorView_replaceWholeDoc(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_createEditorView_replaceWholeDoc(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_editor = args.get(0).unwrap_or(&V::Undef);
    let v_nextValue = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_4 = crate::rt::Lv::undef();
    if ((strict_eq(v_editor, &V::Null)) || truthy(&is_undefined(v_editor))) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (method_call(v_editor, &crate::lit!("dispatch"), &[obj_lit(vec![("annotations", (method_call(&member_lit(&(adapters::port("@codemirror/state.value.Transaction", &[], "")?), "remote")?, &crate::lit!("of"), &[V::Bool(true)], false, false, "Transaction.remote.of")?)), ("changes", obj_lit(vec![("from", n(0.0_f64)), ("to", member_lit(&member_lit(&member_lit(v_editor, "state")?, "doc")?, "length")?), ("insert", (*v_nextValue).clone())]))])], true, false, "editor?.dispatch")?));
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of createEditorView_createEditorView (&V, &V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_createEditorView_createEditorView(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_createEditorView_createEditorView(bound, a_0, a_1, a_2, a_3)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_lastValueRef = args.get(0).unwrap_or(&V::Undef);
    let v_extensions = args.get(1).unwrap_or(&V::Undef);
    let v_onChangeRef = args.get(2).unwrap_or(&V::Undef);
    let v_parent = args.get(3).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::spread_src(&[(if (truthy(v_extensions)) { (*v_extensions).clone() } else { arr(vec![]) })], "")?);
    let mut v_called_3 = crate::rt::Lv::of(method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "updateListener")?, &crate::lit!("of"), &[proc_value(p_createEditorView_createEditorView_lambda_30, vec![(*v_lastValueRef).clone(), (*v_onChangeRef).clone()], "")], false, false, "EditorView.updateListener.of")?);
    return Ok((adapters::port("@codemirror/view.new.EditorView", &[obj_lit(vec![("state", (adapters::port("@codemirror/state.EditorState.create", &[obj_lit(vec![("extensions", concat_then(&[v_port_1.clone()], [v_called_3.clone()])), ("doc", member_lit(v_lastValueRef, "current")?)])], "EditorState.create")?)), ("parent", (*v_parent).clone())])], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// createEditorView (packages/kit-codemirror/src/createEditorView/createEditorView.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/createEditorView/createEditorView.ts:19#createEditorView
pub fn p_createEditorView_createEditorView(bound: &[V], args: &[V]) -> R {
    let v_lastValueRef = args.get(0).unwrap_or(&V::Undef);
    let v_extensions = args.get(1).unwrap_or(&V::Undef);
    let v_onChangeRef = args.get(2).unwrap_or(&V::Undef);
    let v_parent = args.get(3).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::spread_src(&[(if (truthy(v_extensions)) { (*v_extensions).clone() } else { arr(vec![]) })], "")?);
    let mut v_called_3 = crate::rt::Lv::of(method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "updateListener")?, &crate::lit!("of"), &[proc_value(p_createEditorView_createEditorView_lambda_30, vec![(*v_lastValueRef).clone(), (*v_onChangeRef).clone()], "")], false, false, "EditorView.updateListener.of")?);
    return Ok((adapters::port("@codemirror/view.new.EditorView", &[obj_lit(vec![("state", (adapters::port("@codemirror/state.EditorState.create", &[obj_lit(vec![("extensions", concat_then(&[v_port_1.clone()], [v_called_3.clone()])), ("doc", member_lit(v_lastValueRef, "current")?)])], "EditorState.create")?)), ("parent", (*v_parent).clone())])], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isRemoteChange_isRemoteChange (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isRemoteChange_isRemoteChange(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isRemoteChange_isRemoteChange(bound, a_0)); }
    let v_update: &V = a_0;
    return Ok((method_call(&(adapters::port("@codemirror/view.transactions", &[(*v_update).clone()], "")?), &crate::lit!("some"), &[crate::rt::with_typed(proc_value(p_isRemoteChange_isRemoteChange_lambda_31, vec![], ""), 2209869151, t_isRemoteChange_isRemoteChange_lambda_31 as usize)], false, false, "update.transactions.some")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isRemoteChange (packages/kit-codemirror/src/isRemoteChange/isRemoteChange.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/isRemoteChange/isRemoteChange.ts:4#isRemoteChange
pub fn p_isRemoteChange_isRemoteChange(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_isRemoteChange_isRemoteChange(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_update = args.get(0).unwrap_or(&V::Undef);
    return Ok((method_call(&(adapters::port("@codemirror/view.transactions", &[(*v_update).clone()], "")?), &crate::lit!("some"), &[crate::rt::with_typed(proc_value(p_isRemoteChange_isRemoteChange_lambda_31, vec![], ""), 2209869151, t_isRemoteChange_isRemoteChange_lambda_31 as usize)], false, false, "update.transactions.some")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useCodeMirror_useCodeMirror_lambda_10 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useCodeMirror_useCodeMirror_lambda_10(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useCodeMirror_useCodeMirror_lambda_10(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_lastValueRef = V::Undef;
    let v_lastValueRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_lastValueRef) };
    let mut ao_h_extensionCompartment = V::Undef;
    let v_extensionCompartment: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_extensionCompartment) };
    let mut ao_h_extensions = V::Undef;
    let v_extensions: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_extensions) };
    let mut ao_h_readOnlyCompartment = V::Undef;
    let v_readOnlyCompartment: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_readOnlyCompartment) };
    let mut ao_h_onChangeRef = V::Undef;
    let v_onChangeRef: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_onChangeRef) };
    let mut ao_h_containerRef = V::Undef;
    let v_containerRef: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_containerRef) };
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_editorRef) };
    let mut ao_h_onViewLifecycleRef = V::Undef;
    let v_onViewLifecycleRef: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_onViewLifecycleRef) };
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::of(method_call(&member_lit(&v_extensionCompartment, "current")?, &crate::lit!("of"), &[(if (truthy(&v_extensions)) { v_extensions.clone() } else { arr(vec![]) })], false, false, "extensionCompartment.current.of")?);
    let mut v_called_4 = crate::rt::Lv::of(method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "editable")?, &crate::lit!("of"), &[V::Bool(truthy(&member_lit(&v_onChangeRef, "current")?))], false, false, "EditorView.editable.of")?);
    let mut v_called_2 = crate::rt::Lv::of(method_call(&member_lit(&v_readOnlyCompartment, "current")?, &crate::lit!("of"), &[v_called_4.clone()], false, false, "readOnlyCompartment.current.of")?);
    let mut v_editorView = crate::rt::Lv::of((p_createEditorView_createEditorView(&[], &[v_lastValueRef.clone(), arr(vec![v_called_1.clone(), v_called_2.clone()]), v_onChangeRef.clone(), V::Undef])?));
    if (truthy(&v_containerRef)) {
        if ((strict_eq(&member_lit(&v_containerRef, "current")?, &V::Null)) || matches!(member_lit(&v_containerRef, "current")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (method_call(&member_lit(&v_containerRef, "current")?, &crate::lit!("append"), &[member_lit(&*v_editorView, "dom")?], true, false, "containerRef.current?.append")?));
        }
    }
    let _ = put(&v_editorRef, &crate::lit!("current"), v_editorView.clone()).map(|_| V::Null)?;
    if ((strict_eq(&member_lit(&v_onViewLifecycleRef, "current")?, &V::Null)) || matches!(member_lit(&v_onViewLifecycleRef, "current")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_8, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_8, method_call(&v_onViewLifecycleRef, &crate::lit!("current"), &[v_editorView.clone()], false, true, "onViewLifecycleRef.current")?);
    }
    return Ok(proc_value(p_useCodeMirror_useCodeMirror_lambda_10_lambda_32, vec![v_onViewLifecycleRef.clone(), v_editorView.clone(), v_editorRef.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useCodeMirror_useCodeMirror_lambda_10 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:52#useCodeMirror_useCodeMirror_lambda_10
pub fn p_useCodeMirror_useCodeMirror_lambda_10(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_lastValueRef = V::Undef;
    let v_lastValueRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_lastValueRef) };
    let mut ao_h_extensionCompartment = V::Undef;
    let v_extensionCompartment: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_extensionCompartment) };
    let mut ao_h_extensions = V::Undef;
    let v_extensions: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_extensions) };
    let mut ao_h_readOnlyCompartment = V::Undef;
    let v_readOnlyCompartment: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_readOnlyCompartment) };
    let mut ao_h_onChangeRef = V::Undef;
    let v_onChangeRef: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_onChangeRef) };
    let mut ao_h_containerRef = V::Undef;
    let v_containerRef: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_containerRef) };
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_editorRef) };
    let mut ao_h_onViewLifecycleRef = V::Undef;
    let v_onViewLifecycleRef: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_onViewLifecycleRef) };
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::of(method_call(&member_lit(&v_extensionCompartment, "current")?, &crate::lit!("of"), &[(if (truthy(&v_extensions)) { v_extensions.clone() } else { arr(vec![]) })], false, false, "extensionCompartment.current.of")?);
    let mut v_called_4 = crate::rt::Lv::of(method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "editable")?, &crate::lit!("of"), &[V::Bool(truthy(&member_lit(&v_onChangeRef, "current")?))], false, false, "EditorView.editable.of")?);
    let mut v_called_2 = crate::rt::Lv::of(method_call(&member_lit(&v_readOnlyCompartment, "current")?, &crate::lit!("of"), &[v_called_4.clone()], false, false, "readOnlyCompartment.current.of")?);
    let mut v_editorView = crate::rt::Lv::of((p_createEditorView_createEditorView(&[], &[v_lastValueRef.clone(), arr(vec![v_called_1.clone(), v_called_2.clone()]), v_onChangeRef.clone(), V::Undef])?));
    if (truthy(&v_containerRef)) {
        if ((strict_eq(&member_lit(&v_containerRef, "current")?, &V::Null)) || matches!(member_lit(&v_containerRef, "current")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (method_call(&member_lit(&v_containerRef, "current")?, &crate::lit!("append"), &[member_lit(&*v_editorView, "dom")?], true, false, "containerRef.current?.append")?));
        }
    }
    let _ = put(&v_editorRef, &crate::lit!("current"), v_editorView.clone()).map(|_| V::Null)?;
    if ((strict_eq(&member_lit(&v_onViewLifecycleRef, "current")?, &V::Null)) || matches!(member_lit(&v_onViewLifecycleRef, "current")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_8, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_8, method_call(&v_onViewLifecycleRef, &crate::lit!("current"), &[v_editorView.clone()], false, true, "onViewLifecycleRef.current")?);
    }
    return Ok(proc_value(p_useCodeMirror_useCodeMirror_lambda_10_lambda_32, vec![v_onViewLifecycleRef.clone(), v_editorView.clone(), v_editorRef.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useCodeMirror_useCodeMirror_lambda_11 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useCodeMirror_useCodeMirror_lambda_11(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useCodeMirror_useCodeMirror_lambda_11(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_editorRef) };
    let mut ao_h_readOnlyCompartment = V::Undef;
    let v_readOnlyCompartment: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_readOnlyCompartment) };
    let mut ao_h_editable = V::Undef;
    let v_editable: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_editable) };
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(&v_editorRef, "current")?, &V::Null)) || matches!(member_lit(&v_editorRef, "current")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_5, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_4, method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "editable")?, &crate::lit!("of"), &[v_editable.clone()], false, false, "EditorView.editable.of")?);
        crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_readOnlyCompartment, "current")?, &crate::lit!("reconfigure"), &[v_called_4.clone()], false, false, "readOnlyCompartment.current.reconfigure")?);
        crate::rt::put_v(&mut *v_opt_5, (method_call(&member_lit(&v_editorRef, "current")?, &crate::lit!("dispatch"), &[obj_lit(vec![("effects", v_called_2.clone())])], true, false, "editorRef.current?.dispatch")?));
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useCodeMirror_useCodeMirror_lambda_11 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:80#useCodeMirror_useCodeMirror_lambda_11
pub fn p_useCodeMirror_useCodeMirror_lambda_11(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_editorRef) };
    let mut ao_h_readOnlyCompartment = V::Undef;
    let v_readOnlyCompartment: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_readOnlyCompartment) };
    let mut ao_h_editable = V::Undef;
    let v_editable: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_editable) };
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(&v_editorRef, "current")?, &V::Null)) || matches!(member_lit(&v_editorRef, "current")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_5, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_4, method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "editable")?, &crate::lit!("of"), &[v_editable.clone()], false, false, "EditorView.editable.of")?);
        crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_readOnlyCompartment, "current")?, &crate::lit!("reconfigure"), &[v_called_4.clone()], false, false, "readOnlyCompartment.current.reconfigure")?);
        crate::rt::put_v(&mut *v_opt_5, (method_call(&member_lit(&v_editorRef, "current")?, &crate::lit!("dispatch"), &[obj_lit(vec![("effects", v_called_2.clone())])], true, false, "editorRef.current?.dispatch")?));
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useCodeMirror_useCodeMirror_lambda_12 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useCodeMirror_useCodeMirror_lambda_12(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useCodeMirror_useCodeMirror_lambda_12(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_editorRef) };
    let mut ao_h_extensionCompartment = V::Undef;
    let v_extensionCompartment: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_extensionCompartment) };
    let mut ao_h_extensions = V::Undef;
    let v_extensions: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_extensions) };
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(&v_editorRef, "current")?, &V::Null)) || matches!(member_lit(&v_editorRef, "current")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_extensionCompartment, "current")?, &crate::lit!("reconfigure"), &[(if (truthy(&v_extensions)) { v_extensions.clone() } else { arr(vec![]) })], false, false, "extensionCompartment.current.reconfigure")?);
        crate::rt::put_v(&mut *v_opt_3, (method_call(&member_lit(&v_editorRef, "current")?, &crate::lit!("dispatch"), &[obj_lit(vec![("effects", v_called_2.clone())])], true, false, "editorRef.current?.dispatch")?));
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useCodeMirror_useCodeMirror_lambda_12 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:86#useCodeMirror_useCodeMirror_lambda_12
pub fn p_useCodeMirror_useCodeMirror_lambda_12(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_editorRef) };
    let mut ao_h_extensionCompartment = V::Undef;
    let v_extensionCompartment: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_extensionCompartment) };
    let mut ao_h_extensions = V::Undef;
    let v_extensions: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_extensions) };
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(&v_editorRef, "current")?, &V::Null)) || matches!(member_lit(&v_editorRef, "current")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_extensionCompartment, "current")?, &crate::lit!("reconfigure"), &[(if (truthy(&v_extensions)) { v_extensions.clone() } else { arr(vec![]) })], false, false, "extensionCompartment.current.reconfigure")?);
        crate::rt::put_v(&mut *v_opt_3, (method_call(&member_lit(&v_editorRef, "current")?, &crate::lit!("dispatch"), &[obj_lit(vec![("effects", v_called_2.clone())])], true, false, "editorRef.current?.dispatch")?));
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useCodeMirror_useCodeMirror_lambda_13 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useCodeMirror_useCodeMirror_lambda_13(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useCodeMirror_useCodeMirror_lambda_13(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_editorRef) };
    let mut ao_h_lastValueRef = V::Undef;
    let v_lastValueRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_lastValueRef) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_value) };
    let mut ao_h_onExternalChangeRef = V::Undef;
    let v_onExternalChangeRef: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_onExternalChangeRef) };
    let mut v_previousValue = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    let mut v_editor = crate::rt::Lv::of(member_lit(&v_editorRef, "current")?);
    if !(truthy(&*v_editor)) {
        return Ok(V::Undef);
    } else {
        if (!strict_eq(&member_lit(&v_lastValueRef, "current")?, &v_value)) {
            crate::rt::put_v(&mut *v_previousValue, to_text(&member_lit(&member_lit(&*v_editor, "state")?, "doc")?)?);
            crate::rt::put_v(&mut *v_called_1, method_call(&v_onExternalChangeRef, &crate::lit!("current"), &[v_editor.clone(), v_value.clone(), v_previousValue.clone()], false, false, "onExternalChangeRef.current")?);
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useCodeMirror_useCodeMirror_lambda_13 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:92#useCodeMirror_useCodeMirror_lambda_13
pub fn p_useCodeMirror_useCodeMirror_lambda_13(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_editorRef) };
    let mut ao_h_lastValueRef = V::Undef;
    let v_lastValueRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_lastValueRef) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_value) };
    let mut ao_h_onExternalChangeRef = V::Undef;
    let v_onExternalChangeRef: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_onExternalChangeRef) };
    let mut v_previousValue = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    let mut v_editor = crate::rt::Lv::of(member_lit(&v_editorRef, "current")?);
    if !(truthy(&*v_editor)) {
        return Ok(V::Undef);
    } else {
        if (!strict_eq(&member_lit(&v_lastValueRef, "current")?, &v_value)) {
            crate::rt::put_v(&mut *v_previousValue, to_text(&member_lit(&member_lit(&*v_editor, "state")?, "doc")?)?);
            crate::rt::put_v(&mut *v_called_1, method_call(&v_onExternalChangeRef, &crate::lit!("current"), &[v_editor.clone(), v_value.clone(), v_previousValue.clone()], false, false, "onExternalChangeRef.current")?);
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useExtension_useExtension_lambda_14 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useExtension_useExtension_lambda_14(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useExtension_useExtension_lambda_14(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_configuredRef = V::Undef;
    let v_configuredRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_configuredRef) };
    let mut ao_h_setupExtension = V::Undef;
    let v_setupExtension: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_setupExtension) };
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_editorRef) };
    let mut ao_h_compartmentRef = V::Undef;
    let v_compartmentRef: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_compartmentRef) };
    let mut v_compartment = crate::rt::Lv::undef();
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_isInitialSetup = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_extension = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_1 = crate::rt::Lv::of(member_lit(&v_configuredRef, "current")?);
    if ((truthy(&((if (truthy(&*v_t_1)) { V::Bool(strict_eq(&member_lit(&member_lit(&v_configuredRef, "current")?, "cb")?, &v_setupExtension)) } else { v_t_1.clone() })))) && (strict_eq(&member_lit(&member_lit(&v_configuredRef, "current")?, "view")?, &member_lit(&v_editorRef, "current")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_compartment, member_lit(&v_compartmentRef, "current")?);
        if (truthy(&member_lit(&v_editorRef, "current")?)) {
            crate::rt::put_v(&mut *v_opt_3, member_lit(&v_configuredRef, "current")?);
            crate::rt::put_v(&mut *v_isInitialSetup, V::Bool(!strict_eq(&(if ((strict_eq(&*v_opt_3, &V::Null)) || matches!(*v_opt_3, V::Undef)) { V::Undef } else { member_lit(&*v_opt_3, "view")? }), &member_lit(&v_editorRef, "current")?)));
            if (type_is(&v_setupExtension, "function")) {
                crate::rt::put_v(&mut *v_t_5, (call_text(&v_setupExtension, &[], "setupExtension")?));
            } else {
                crate::rt::put_v(&mut *v_t_5, v_setupExtension.clone());
            }
            crate::rt::put_v(&mut *v_extension, v_t_5.clone());
            if (truthy(&*v_isInitialSetup)) {
                crate::rt::put_v(&mut *v_port_7, adapters::port("@codemirror/state.value.StateEffect", &[], "")?);
                crate::rt::put_v(&mut *v_called_9, method_call(&*v_compartment, &crate::lit!("of"), &[v_extension.clone()], false, false, "compartment.of")?);
                crate::rt::put_v(&mut *v_t_11, (method_call(&member_lit(&*v_port_7, "appendConfig")?, &crate::lit!("of"), &[v_called_9.clone()], false, false, "StateEffect.appendConfig.of")?));
            } else {
                crate::rt::put_v(&mut *v_t_11, (method_call(&*v_compartment, &crate::lit!("reconfigure"), &[v_extension.clone()], false, false, "compartment.reconfigure")?));
            }
            crate::rt::put_v(&mut *v_called_6, method_call(&member_lit(&v_editorRef, "current")?, &crate::lit!("dispatch"), &[obj_lit(vec![("effects", v_t_11.clone())])], false, false, "editorRef.current.dispatch")?);
            let _ = put(&v_configuredRef, &crate::lit!("current"), obj_lit(vec![("view", member_lit(&v_editorRef, "current")?), ("cb", v_setupExtension.clone())])).map(|_| V::Null)?;
        } else {
            let _ = put(&v_configuredRef, &crate::lit!("current"), V::Null).map(|_| V::Null)?;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useExtension_useExtension_lambda_14 (packages/kit-codemirror/src/useExtension/useExtension.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useExtension/useExtension.ts:16#useExtension_useExtension_lambda_14
pub fn p_useExtension_useExtension_lambda_14(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_configuredRef = V::Undef;
    let v_configuredRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_configuredRef) };
    let mut ao_h_setupExtension = V::Undef;
    let v_setupExtension: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_setupExtension) };
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_editorRef) };
    let mut ao_h_compartmentRef = V::Undef;
    let v_compartmentRef: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_compartmentRef) };
    let mut v_compartment = crate::rt::Lv::undef();
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_isInitialSetup = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_extension = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_1 = crate::rt::Lv::of(member_lit(&v_configuredRef, "current")?);
    if ((truthy(&((if (truthy(&*v_t_1)) { V::Bool(strict_eq(&member_lit(&member_lit(&v_configuredRef, "current")?, "cb")?, &v_setupExtension)) } else { v_t_1.clone() })))) && (strict_eq(&member_lit(&member_lit(&v_configuredRef, "current")?, "view")?, &member_lit(&v_editorRef, "current")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_compartment, member_lit(&v_compartmentRef, "current")?);
        if (truthy(&member_lit(&v_editorRef, "current")?)) {
            crate::rt::put_v(&mut *v_opt_3, member_lit(&v_configuredRef, "current")?);
            crate::rt::put_v(&mut *v_isInitialSetup, V::Bool(!strict_eq(&(if ((strict_eq(&*v_opt_3, &V::Null)) || matches!(*v_opt_3, V::Undef)) { V::Undef } else { member_lit(&*v_opt_3, "view")? }), &member_lit(&v_editorRef, "current")?)));
            if (type_is(&v_setupExtension, "function")) {
                crate::rt::put_v(&mut *v_t_5, (call_text(&v_setupExtension, &[], "setupExtension")?));
            } else {
                crate::rt::put_v(&mut *v_t_5, v_setupExtension.clone());
            }
            crate::rt::put_v(&mut *v_extension, v_t_5.clone());
            if (truthy(&*v_isInitialSetup)) {
                crate::rt::put_v(&mut *v_port_7, adapters::port("@codemirror/state.value.StateEffect", &[], "")?);
                crate::rt::put_v(&mut *v_called_9, method_call(&*v_compartment, &crate::lit!("of"), &[v_extension.clone()], false, false, "compartment.of")?);
                crate::rt::put_v(&mut *v_t_11, (method_call(&member_lit(&*v_port_7, "appendConfig")?, &crate::lit!("of"), &[v_called_9.clone()], false, false, "StateEffect.appendConfig.of")?));
            } else {
                crate::rt::put_v(&mut *v_t_11, (method_call(&*v_compartment, &crate::lit!("reconfigure"), &[v_extension.clone()], false, false, "compartment.reconfigure")?));
            }
            crate::rt::put_v(&mut *v_called_6, method_call(&member_lit(&v_editorRef, "current")?, &crate::lit!("dispatch"), &[obj_lit(vec![("effects", v_t_11.clone())])], false, false, "editorRef.current.dispatch")?);
            let _ = put(&v_configuredRef, &crate::lit!("current"), obj_lit(vec![("view", member_lit(&v_editorRef, "current")?), ("cb", v_setupExtension.clone())])).map(|_| V::Null)?;
        } else {
            let _ = put(&v_configuredRef, &crate::lit!("current"), V::Null).map(|_| V::Null)?;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of CodeMirror_CodeMirror_lambda_28 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_CodeMirror_CodeMirror_lambda_28(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_CodeMirror_CodeMirror_lambda_28(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_classNameContent = V::Undef;
    let v_classNameContent: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_classNameContent) };
    return Ok((adapters::port("@codemirror/state.Prec.lowest", &[(method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "editorAttributes")?, &crate::lit!("of"), &[obj_lit(vec![("class", (if (truthy(&v_classNameContent)) { v_classNameContent.clone() } else { crate::lit!("") }))])], false, false, "EditorView.editorAttributes.of")?)], "Prec.lowest")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CodeMirror_CodeMirror_lambda_28 (packages/kit-codemirror/src/CodeMirror/CodeMirror.tsx)
/// @origin @ui-schema/kit-codemirror@0.0.0/CodeMirror/CodeMirror.tsx:56#CodeMirror_CodeMirror_lambda_28
pub fn p_CodeMirror_CodeMirror_lambda_28(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_classNameContent = V::Undef;
    let v_classNameContent: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_classNameContent) };
    return Ok((adapters::port("@codemirror/state.Prec.lowest", &[(method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "editorAttributes")?, &crate::lit!("of"), &[obj_lit(vec![("class", (if (truthy(&v_classNameContent)) { v_classNameContent.clone() } else { crate::lit!("") }))])], false, false, "EditorView.editorAttributes.of")?)], "Prec.lowest")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of CodeMirror_CodeMirror_lambda_29 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_CodeMirror_CodeMirror_lambda_29(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_CodeMirror_CodeMirror_lambda_29(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onSetup = V::Undef;
    let v_onSetup: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onSetup) };
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_editorRef) };
    if !(truthy(&v_onSetup)) {
        return Ok(V::Undef);
    } else {
        return Ok((call_text(&v_onSetup, &[member_lit(&v_editorRef, "current")?], "onSetup")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CodeMirror_CodeMirror_lambda_29 (packages/kit-codemirror/src/CodeMirror/CodeMirror.tsx)
/// @origin @ui-schema/kit-codemirror@0.0.0/CodeMirror/CodeMirror.tsx:62#CodeMirror_CodeMirror_lambda_29
pub fn p_CodeMirror_CodeMirror_lambda_29(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onSetup = V::Undef;
    let v_onSetup: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onSetup) };
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_editorRef) };
    if !(truthy(&v_onSetup)) {
        return Ok(V::Undef);
    } else {
        return Ok((call_text(&v_onSetup, &[member_lit(&v_editorRef, "current")?], "onSetup")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of createEditorView_createEditorView_lambda_30 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_createEditorView_createEditorView_lambda_30(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_createEditorView_createEditorView_lambda_30(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_viewUpdate: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_lastValueRef = V::Undef;
    let v_lastValueRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_lastValueRef) };
    let mut v_onChangeRef = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_texts = crate::rt::Lv::undef();
    let mut v_next = crate::rt::Lv::undef();
    let mut v_prev = crate::rt::Lv::undef();
    let mut v_onChange = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if (truthy(&member_lit(&member_lit(&v_viewUpdate, "view")?, "destroyed")?)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_texts, arr(vec![V::Undef, V::Undef]));
        if (truthy(&member_lit(&v_viewUpdate, "docChanged")?)) {
            crate::rt::put_v(&mut *v_next, to_text(&member_lit(&member_lit(&v_viewUpdate, "state")?, "doc")?)?);
            crate::rt::put_v(&mut *v_prev, member_lit(&v_lastValueRef, "current")?);
            let _ = put(&v_lastValueRef, &crate::lit!("current"), v_next.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_texts, arr(vec![v_next.clone(), v_prev.clone()]));
        }
        crate::rt::put_v(&mut *v_onChange, (if ((strict_eq(&v_onChangeRef, &V::Null)) || matches!(v_onChangeRef, V::Undef)) { V::Undef } else { member_lit(&v_onChangeRef, "current")? }));
        if !(truthy(&*v_onChange)) {
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_1, call_text(&*v_onChange, &[v_viewUpdate.clone(), member(&*v_texts, &n(0.0_f64))?, member(&*v_texts, &n(1.0_f64))?], "onChange")?);
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// createEditorView_createEditorView_lambda_30 (packages/kit-codemirror/src/createEditorView/createEditorView.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/createEditorView/createEditorView.ts:29#createEditorView_createEditorView_lambda_30
pub fn p_createEditorView_createEditorView_lambda_30(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_viewUpdate: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_lastValueRef = V::Undef;
    let v_lastValueRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_lastValueRef) };
    let mut v_onChangeRef = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_texts = crate::rt::Lv::undef();
    let mut v_next = crate::rt::Lv::undef();
    let mut v_prev = crate::rt::Lv::undef();
    let mut v_onChange = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if (truthy(&member_lit(&member_lit(&v_viewUpdate, "view")?, "destroyed")?)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_texts, arr(vec![V::Undef, V::Undef]));
        if (truthy(&member_lit(&v_viewUpdate, "docChanged")?)) {
            crate::rt::put_v(&mut *v_next, to_text(&member_lit(&member_lit(&v_viewUpdate, "state")?, "doc")?)?);
            crate::rt::put_v(&mut *v_prev, member_lit(&v_lastValueRef, "current")?);
            let _ = put(&v_lastValueRef, &crate::lit!("current"), v_next.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_texts, arr(vec![v_next.clone(), v_prev.clone()]));
        }
        crate::rt::put_v(&mut *v_onChange, (if ((strict_eq(&v_onChangeRef, &V::Null)) || matches!(v_onChangeRef, V::Undef)) { V::Undef } else { member_lit(&v_onChangeRef, "current")? }));
        if !(truthy(&*v_onChange)) {
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_1, call_text(&*v_onChange, &[v_viewUpdate.clone(), member(&*v_texts, &n(0.0_f64))?, member(&*v_texts, &n(1.0_f64))?], "onChange")?);
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isRemoteChange_isRemoteChange_lambda_31 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isRemoteChange_isRemoteChange_lambda_31(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isRemoteChange_isRemoteChange_lambda_31(bound, a_0)); }
    let v_t: &V = a_0;
    return Ok((method_call(v_t, &crate::lit!("annotation"), &[member_lit(&(adapters::port("@codemirror/state.value.Transaction", &[], "")?), "remote")?], false, false, "t.annotation")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isRemoteChange_isRemoteChange_lambda_31 (packages/kit-codemirror/src/isRemoteChange/isRemoteChange.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/isRemoteChange/isRemoteChange.ts:5#isRemoteChange_isRemoteChange_lambda_31
pub fn p_isRemoteChange_isRemoteChange_lambda_31(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_isRemoteChange_isRemoteChange_lambda_31(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_t = args.get(0).unwrap_or(&V::Undef);
    return Ok((method_call(v_t, &crate::lit!("annotation"), &[member_lit(&(adapters::port("@codemirror/state.value.Transaction", &[], "")?), "remote")?], false, false, "t.annotation")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useCodeMirror_useCodeMirror_lambda_10_lambda_32 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useCodeMirror_useCodeMirror_lambda_10_lambda_32(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useCodeMirror_useCodeMirror_lambda_10_lambda_32(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onViewLifecycleRef = V::Undef;
    let v_onViewLifecycleRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onViewLifecycleRef) };
    let mut v_editorView = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_editorRef) };
    let mut v_called_1 = crate::rt::Lv::undef();
    let mut v_opt_3 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(&v_onViewLifecycleRef, "current")?, &V::Null)) || matches!(member_lit(&v_onViewLifecycleRef, "current")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_1, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_1, method_call(&v_onViewLifecycleRef, &crate::lit!("current"), &[V::Null, V::Bool(true)], false, true, "onViewLifecycleRef.current")?);
    }
    if ((strict_eq(&v_editorView, &V::Null)) || matches!(v_editorView, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_3, (method_call(&v_editorView, &crate::lit!("destroy"), &[], true, false, "editorView?.destroy")?));
    }
    let _ = put(&v_editorRef, &crate::lit!("current"), V::Null).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useCodeMirror_useCodeMirror_lambda_10_lambda_32 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:71#useCodeMirror_useCodeMirror_lambda_10_lambda_32
pub fn p_useCodeMirror_useCodeMirror_lambda_10_lambda_32(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onViewLifecycleRef = V::Undef;
    let v_onViewLifecycleRef: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onViewLifecycleRef) };
    let mut v_editorView = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_editorRef = V::Undef;
    let v_editorRef: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_editorRef) };
    let mut v_called_1 = crate::rt::Lv::undef();
    let mut v_opt_3 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(&v_onViewLifecycleRef, "current")?, &V::Null)) || matches!(member_lit(&v_onViewLifecycleRef, "current")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_1, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_1, method_call(&v_onViewLifecycleRef, &crate::lit!("current"), &[V::Null, V::Bool(true)], false, true, "onViewLifecycleRef.current")?);
    }
    if ((strict_eq(&v_editorView, &V::Null)) || matches!(v_editorView, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_3, (method_call(&v_editorView, &crate::lit!("destroy"), &[], true, false, "editorView?.destroy")?));
    }
    let _ = put(&v_editorRef, &crate::lit!("current"), V::Null).map(|_| V::Null)?;
    return Ok(V::Undef);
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
        "useCodeMirror_useCodeMirror" => Some((p_useCodeMirror_useCodeMirror as ProcFn, &["arg_0"])),
        "useExtension_useExtension" => Some((p_useExtension_useExtension as ProcFn, &["setupExtension", "editorRef"])),
        "CodeMirror_CodeMirror" => Some((p_CodeMirror_CodeMirror as ProcFn, &["arg_0"])),
        "createEditorView_replaceWholeDoc" => Some((p_createEditorView_replaceWholeDoc as ProcFn, &["editor", "nextValue"])),
        "createEditorView_createEditorView" => Some((p_createEditorView_createEditorView as ProcFn, &["lastValueRef", "extensions", "onChangeRef", "parent"])),
        "isRemoteChange_isRemoteChange" => Some((p_isRemoteChange_isRemoteChange as ProcFn, &["update"])),
        "useCodeMirror_useCodeMirror_lambda_10" => Some((p_useCodeMirror_useCodeMirror_lambda_10 as ProcFn, &["lastValueRef", "extensionCompartment", "extensions", "readOnlyCompartment", "onChangeRef", "containerRef", "editorRef", "onViewLifecycleRef"])),
        "useCodeMirror_useCodeMirror_lambda_11" => Some((p_useCodeMirror_useCodeMirror_lambda_11 as ProcFn, &["editorRef", "readOnlyCompartment", "editable"])),
        "useCodeMirror_useCodeMirror_lambda_12" => Some((p_useCodeMirror_useCodeMirror_lambda_12 as ProcFn, &["editorRef", "extensionCompartment", "extensions"])),
        "useCodeMirror_useCodeMirror_lambda_13" => Some((p_useCodeMirror_useCodeMirror_lambda_13 as ProcFn, &["editorRef", "lastValueRef", "value", "onExternalChangeRef"])),
        "useExtension_useExtension_lambda_14" => Some((p_useExtension_useExtension_lambda_14 as ProcFn, &["configuredRef", "setupExtension", "editorRef", "compartmentRef"])),
        "CodeMirror_CodeMirror_lambda_28" => Some((p_CodeMirror_CodeMirror_lambda_28 as ProcFn, &["classNameContent"])),
        "CodeMirror_CodeMirror_lambda_29" => Some((p_CodeMirror_CodeMirror_lambda_29 as ProcFn, &["onSetup", "editorRef"])),
        "createEditorView_createEditorView_lambda_30" => Some((p_createEditorView_createEditorView_lambda_30 as ProcFn, &["viewUpdate", "lastValueRef", "onChangeRef"])),
        "isRemoteChange_isRemoteChange_lambda_31" => Some((p_isRemoteChange_isRemoteChange_lambda_31 as ProcFn, &["t"])),
        "useCodeMirror_useCodeMirror_lambda_10_lambda_32" => Some((p_useCodeMirror_useCodeMirror_lambda_10_lambda_32 as ProcFn, &["onViewLifecycleRef", "editorView", "editorRef"])),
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
