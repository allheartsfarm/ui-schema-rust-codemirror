// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host-cm@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_dictionary::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_schema::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_kit_codemirror::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_material_code::model::*;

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

/// typed entry of ao_screen_host_cm_src_index_CustomCodeMirror (&std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomCodeMirror(bound: &[V], a_0: &std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomCodeMirror(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "value")? })));
    let mut v_extensions = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_extensions.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "extensions")? })));
    let mut v_dense = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("dense"), None => member_lit(&*g_arg_0, "dense")? })));
    let mut v_variant = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("variant"), None => member_lit(&*g_arg_0, "variant")? })));
    let mut v_onChange = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("onChange"), None => member_lit(&*g_arg_0, "onChange")? })));
    let mut v_style = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("style"), None => member_lit(&*g_arg_0, "style")? })));
    let mut v_classNameContent = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("classNameContent"), None => member_lit(&*g_arg_0, "classNameContent")? })));
    let mut v_minHeight = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("minHeight"), None => member_lit(&*g_arg_0, "minHeight")? })));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), arr(vec![crate::lit!("value"), crate::lit!("extensions"), crate::lit!("dense"), crate::lit!("variant"), crate::lit!("onChange"), crate::lit!("style"), crate::lit!("classNameContent"), crate::lit!("minHeight")])], "")?));
    let mut v_extensionsAll = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1, vec![v_extensions.clone()], ""), arr(vec![v_extensions.clone()])]) /* state.derived */?));
    let mut v_containerRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_port_14 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(p_useCodeMirror_useCodeMirror(&[], &[obj_lit(vec![("onChange", v_onChange.clone()), ("value", (if (truthy(&*v_value)) { v_value.clone() } else { crate::lit!("") })), ("extensions", v_extensionsAll.clone()), ("containerRef", v_containerRef.clone())])])?)], "")?);
    let mut v_done_15 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_16 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_15)) {
        crate::rt::put_v(&mut *v_port_17, adapters::loop_port("next", &[v_port_14.clone()], "")?);
        if truthy(&member_lit(&*v_port_17, "done")?) {
            crate::rt::put_v(&mut *v_done_15, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_16, member_lit(&*v_port_17, "value")?);
        }
    }
    let mut v_editorRef = crate::rt::Lv::of(v_part_16.clone());
    if truthy(&not(&*v_done_15)) {
        crate::rt::put_v(&mut *v_port_18, adapters::port("js.iteratorClose", &[v_port_14.clone()], "")?);
    }
    let mut v_r_20 = crate::rt::Lv::of(p_useExtension_useExtension(&[], &[(adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2, vec![v_classNameContent.clone()], ""), arr(vec![v_classNameContent.clone()])]) /* state.derived */?), v_editorRef.clone()])?);
    let mut v_highlightStyle = crate::rt::Lv::of((p_useHighlightStyle_useHighlightStyle(&[], &[V::Undef])?));
    let mut v_r_23 = crate::rt::Lv::of(p_useExtension_useExtension(&[], &[(adapters::derived_fn(&[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3, vec![v_highlightStyle.clone()], ""), arr(vec![v_highlightStyle.clone()])]) /* state.derived-function */?), v_editorRef.clone()])?);
    let mut v_r_25 = crate::rt::Lv::of(p_useExtension_useExtension(&[], &[(p_useEditorTheme_useEditorTheme(&[], &[is_undefined(&*v_onChange), v_dense.clone(), v_variant.clone(), V::Undef, V::Undef])?), v_editorRef.clone()])?);
    return Ok((adapters::port("framework.element", &[crate::lit!("div"), merge_then(&[obj_lit(vec![("ref", v_containerRef.clone())]), v_props.clone()], vec![("style", (if (truthy(&*v_minHeight)) { merge_then(&[v_style.clone()], vec![("display", crate::lit!("flex")), ("minHeight", v_minHeight.clone())])? } else { v_style.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CustomCodeMirror (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:55#CustomCodeMirror
pub fn p_ao_screen_host_cm_src_index_CustomCodeMirror(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_DefaultHandlerDefaultHandler_ValueErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_cm_src_index_CustomCodeMirror(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_extensions = crate::rt::Lv::of((member_lit(v_arg_0, "extensions")?));
    let mut v_dense = crate::rt::Lv::of((member_lit(v_arg_0, "dense")?));
    let mut v_variant = crate::rt::Lv::of((member_lit(v_arg_0, "variant")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_style = crate::rt::Lv::of((member_lit(v_arg_0, "style")?));
    let mut v_classNameContent = crate::rt::Lv::of((member_lit(v_arg_0, "classNameContent")?));
    let mut v_minHeight = crate::rt::Lv::of((member_lit(v_arg_0, "minHeight")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value"), crate::lit!("extensions"), crate::lit!("dense"), crate::lit!("variant"), crate::lit!("onChange"), crate::lit!("style"), crate::lit!("classNameContent"), crate::lit!("minHeight")])], "")?));
    let mut v_extensionsAll = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1, vec![v_extensions.clone()], ""), arr(vec![v_extensions.clone()])]) /* state.derived */?));
    let mut v_containerRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_port_14 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(p_useCodeMirror_useCodeMirror(&[], &[obj_lit(vec![("onChange", v_onChange.clone()), ("value", (if (truthy(&*v_value)) { v_value.clone() } else { crate::lit!("") })), ("extensions", v_extensionsAll.clone()), ("containerRef", v_containerRef.clone())])])?)], "")?);
    let mut v_done_15 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_16 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_15)) {
        crate::rt::put_v(&mut *v_port_17, adapters::loop_port("next", &[v_port_14.clone()], "")?);
        if truthy(&member_lit(&*v_port_17, "done")?) {
            crate::rt::put_v(&mut *v_done_15, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_16, member_lit(&*v_port_17, "value")?);
        }
    }
    let mut v_editorRef = crate::rt::Lv::of(v_part_16.clone());
    if truthy(&not(&*v_done_15)) {
        crate::rt::put_v(&mut *v_port_18, adapters::port("js.iteratorClose", &[v_port_14.clone()], "")?);
    }
    let mut v_r_20 = crate::rt::Lv::of(p_useExtension_useExtension(&[], &[(adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2, vec![v_classNameContent.clone()], ""), arr(vec![v_classNameContent.clone()])]) /* state.derived */?), v_editorRef.clone()])?);
    let mut v_highlightStyle = crate::rt::Lv::of((p_useHighlightStyle_useHighlightStyle(&[], &[V::Undef])?));
    let mut v_r_23 = crate::rt::Lv::of(p_useExtension_useExtension(&[], &[(adapters::derived_fn(&[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3, vec![v_highlightStyle.clone()], ""), arr(vec![v_highlightStyle.clone()])]) /* state.derived-function */?), v_editorRef.clone()])?);
    let mut v_r_25 = crate::rt::Lv::of(p_useExtension_useExtension(&[], &[(p_useEditorTheme_useEditorTheme(&[], &[is_undefined(&*v_onChange), v_dense.clone(), v_variant.clone(), V::Undef, V::Undef])?), v_editorRef.clone()])?);
    return Ok((adapters::port("framework.element", &[crate::lit!("div"), merge_then(&[obj_lit(vec![("ref", v_containerRef.clone())]), v_props.clone()], vec![("style", (if (truthy(&*v_minHeight)) { merge_then(&[v_style.clone()], vec![("display", crate::lit!("flex")), ("minHeight", v_minHeight.clone())])? } else { v_style.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomWidgetCode (&std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomWidgetCode(bound: &[V], a_0: &std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomWidgetCode(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut v_format = crate::rt::Lv::of((adapters::im_get(&((match &t_props { Some(r) => r.f_schema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "schema")? })), &(crate::lit!("format")), "props.schema.get")?));
    let mut v_extensions = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4, vec![v_format.clone()], ""), arr(vec![v_format.clone()])]) /* state.derived */?));
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetCode_WidgetCode, vec![], "WidgetCode"), p_WidgetCode_WidgetCode as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("CodeMirror", declared_value(crate::rt::with_typed(export_value(p_ao_screen_host_cm_src_index_CustomCodeMirror, "CustomCodeMirror", "ao_screen_host_cm_src_index_CustomCodeMirror"), 179071805, t_ao_screen_host_cm_src_index_CustomCodeMirror as usize), p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn)), ("extensions", v_extensions.clone()), ("formatValue", v_format.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CustomWidgetCode (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:94#CustomWidgetCode
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCode(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_DefaultHandlerDefaultHandler_ValueErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_cm_src_index_CustomWidgetCode(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_format = crate::rt::Lv::of((adapters::im_get(&(member_lit(v_props, "schema")?), &(crate::lit!("format")), "props.schema.get")?));
    let mut v_extensions = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4, vec![v_format.clone()], ""), arr(vec![v_format.clone()])]) /* state.derived */?));
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetCode_WidgetCode, vec![], "WidgetCode"), p_WidgetCode_WidgetCode as ProcFn), merge_then(&[(*v_props).clone()], vec![("CodeMirror", declared_value(crate::rt::with_typed(export_value(p_ao_screen_host_cm_src_index_CustomCodeMirror, "CustomCodeMirror", "ao_screen_host_cm_src_index_CustomCodeMirror"), 179071805, t_ao_screen_host_cm_src_index_CustomCodeMirror as usize), p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn)), ("extensions", v_extensions.clone()), ("formatValue", v_format.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomWidgetCodeSelectable (&std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable(bound: &[V], a_0: &std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_opt_11 = crate::rt::Lv::undef();
    let mut v_opt_15 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_prop_18 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "value")? })));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), arr(vec![crate::lit!("value")])], "")?));
    let mut v_check_4 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_props, "onChange")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_valueType = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?));
    let mut v_formatKey = crate::rt::Lv::of((if (strict_eq(&*v_valueType, &crate::lit!("array"))) { n(0.0_f64) } else { crate::lit!("lang") }));
    let mut v_valueKey = crate::rt::Lv::of((if (strict_eq(&*v_valueType, &crate::lit!("array"))) { n(1.0_f64) } else { crate::lit!("code") }));
    let mut v_valueMap = crate::rt::Lv::of((if (truthy(&(adapters::is_map_of(&*v_value)?))) { v_value.clone() } else { V::Undef }));
    if ((strict_eq(&*v_valueMap, &V::Null)) || matches!(*v_valueMap, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_11, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_11, (adapters::im_get(&*v_valueMap, &*v_formatKey, "valueMap?.get")?));
    }
    let mut v_t_13 = crate::rt::Lv::of(v_opt_11.clone());
    if !(truthy(&*v_t_13)) {
        crate::rt::put_v(&mut *v_t_13, (adapters::im_get_slot(&*v_schema, crate::slot!("formatDefault"), &crate::lit!("formatDefault"), "schema.get")?));
    }
    let mut v_format = crate::rt::Lv::of(v_t_13.clone());
    if ((strict_eq(&*v_valueMap, &V::Null)) || matches!(*v_valueMap, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_15, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_15, (adapters::im_get(&*v_valueMap, &*v_valueKey, "valueMap?.get")?));
    }
    let mut v_codeValue = crate::rt::Lv::of(v_opt_15.clone());
    let mut v_extensions = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5, vec![v_format.clone()], ""), arr(vec![v_format.clone()])]) /* state.derived */?));
    if (strict_eq(&*v_format, &crate::lit!("json"))) {
        crate::rt::put_v(&mut *v_port_17, adapters::port("@mui/material/Button.value.Button", &[], "")?);
        crate::rt::put_v(&mut *v_prop_18, proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6, vec![v_onChange.clone(), v_storeKeys.clone(), v_valueKey.clone(), v_value.clone(), v_schema.clone()], ""));
        crate::rt::put_v(&mut *v_t_20, (adapters::element(v_port_17.clone(), &[("onClick", v_prop_18.clone())], &[crate::lit!("beautify code")], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_20, V::Undef);
    }
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable, vec![], "WidgetCodeSelectable"), p_WidgetCodeSelectable_WidgetCodeSelectable as ProcFn), merge_then(&[v_props.clone()], vec![("CodeMirror", declared_value(crate::rt::with_typed(export_value(p_ao_screen_host_cm_src_index_CustomCodeMirror, "CustomCodeMirror", "ao_screen_host_cm_src_index_CustomCodeMirror"), 179071805, t_ao_screen_host_cm_src_index_CustomCodeMirror as usize), p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn)), ("extensions", v_extensions.clone()), ("formatKey", v_formatKey.clone()), ("valueKey", v_valueKey.clone()), ("value", v_codeValue.clone()), ("formatValue", v_format.clone()), ("barContent", v_t_20.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CustomWidgetCodeSelectable (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:101#CustomWidgetCodeSelectable
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_DefaultHandlerDefaultHandler_ValueErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_11 = crate::rt::Lv::undef();
    let mut v_opt_15 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_prop_18 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value")])], "")?));
    let mut v_check_4 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_props, "onChange")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_valueType = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?));
    let mut v_formatKey = crate::rt::Lv::of((if (strict_eq(&*v_valueType, &crate::lit!("array"))) { n(0.0_f64) } else { crate::lit!("lang") }));
    let mut v_valueKey = crate::rt::Lv::of((if (strict_eq(&*v_valueType, &crate::lit!("array"))) { n(1.0_f64) } else { crate::lit!("code") }));
    let mut v_valueMap = crate::rt::Lv::of((if (truthy(&(adapters::is_map_of(&*v_value)?))) { v_value.clone() } else { V::Undef }));
    if ((strict_eq(&*v_valueMap, &V::Null)) || matches!(*v_valueMap, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_11, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_11, (adapters::im_get(&*v_valueMap, &*v_formatKey, "valueMap?.get")?));
    }
    let mut v_t_13 = crate::rt::Lv::of(v_opt_11.clone());
    if !(truthy(&*v_t_13)) {
        crate::rt::put_v(&mut *v_t_13, (adapters::im_get_slot(&*v_schema, crate::slot!("formatDefault"), &crate::lit!("formatDefault"), "schema.get")?));
    }
    let mut v_format = crate::rt::Lv::of(v_t_13.clone());
    if ((strict_eq(&*v_valueMap, &V::Null)) || matches!(*v_valueMap, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_15, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_15, (adapters::im_get(&*v_valueMap, &*v_valueKey, "valueMap?.get")?));
    }
    let mut v_codeValue = crate::rt::Lv::of(v_opt_15.clone());
    let mut v_extensions = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5, vec![v_format.clone()], ""), arr(vec![v_format.clone()])]) /* state.derived */?));
    if (strict_eq(&*v_format, &crate::lit!("json"))) {
        crate::rt::put_v(&mut *v_port_17, adapters::port("@mui/material/Button.value.Button", &[], "")?);
        crate::rt::put_v(&mut *v_prop_18, proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6, vec![v_onChange.clone(), v_storeKeys.clone(), v_valueKey.clone(), v_value.clone(), v_schema.clone()], ""));
        crate::rt::put_v(&mut *v_t_20, (adapters::element(v_port_17.clone(), &[("onClick", v_prop_18.clone())], &[crate::lit!("beautify code")], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_20, V::Undef);
    }
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable, vec![], "WidgetCodeSelectable"), p_WidgetCodeSelectable_WidgetCodeSelectable as ProcFn), merge_then(&[v_props.clone()], vec![("CodeMirror", declared_value(crate::rt::with_typed(export_value(p_ao_screen_host_cm_src_index_CustomCodeMirror, "CustomCodeMirror", "ao_screen_host_cm_src_index_CustomCodeMirror"), 179071805, t_ao_screen_host_cm_src_index_CustomCodeMirror as usize), p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn)), ("extensions", v_extensions.clone()), ("formatKey", v_formatKey.clone()), ("valueKey", v_valueKey.clone()), ("value", v_codeValue.clone()), ("formatValue", v_format.clone()), ("barContent", v_t_20.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Screen (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:143#Screen
pub fn p_ao_screen_host_cm_src_index_Screen(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_v = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_called_20 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("screen"), &V::Null)?);
    let mut v_screen = crate::rt::Lv::of((member_lit(v_arg_0, "screen")?));
    let mut v_onStore = crate::rt::Lv::of((member_lit(v_arg_0, "onStore")?));
    let mut v_onValidity = crate::rt::Lv::of((member_lit(v_arg_0, "onValidity")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_7, vec![v_screen.clone()], "")]) /* state.cell */)?)], "")?);
    let mut v_done_7 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_8 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_9, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_9, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_8, member_lit(&*v_port_9, "value")?);
        }
    }
    let mut v_store = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_setStore = crate::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_schema = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_8, vec![v_screen.clone()], ""), arr(vec![v_screen.clone()])]) /* state.derived */?));
    let mut v_onChange = crate::rt::Lv::of((adapters::derived_fn(&[crate::rt::with_typed(proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_9, vec![v_setStore.clone()], ""), 179071805, t_ao_screen_host_cm_src_index_Screen_lambda_9 as usize), arr(vec![])]) /* state.derived-function */?));
    if (truthy(&*v_onStore)) {
        crate::rt::put_v(&mut *v_v, (method_call(&*v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?));
        if (truthy(&(if (truthy(&*v_v)) { member_lit(&*v_v, "toJS")? } else { v_v.clone() }))) {
            crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.toJS", &[v_v.clone()], "v.toJS")?));
        } else {
            crate::rt::put_v(&mut *v_t_18, (if ((strict_eq(&*v_v, &V::Null)) || matches!(*v_v, V::Undef)) { V::Null } else { v_v.clone() }));
        }
        crate::rt::put_v(&mut *v_called_16, call_text(&*v_onStore, &[v_t_18.clone()], "onStore")?);
    }
    if (truthy(&*v_onValidity)) {
        crate::rt::put_v(&mut *v_v, (method_call(&*v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?));
        if (truthy(&(if (truthy(&*v_v)) { member_lit(&*v_v, "toJS")? } else { v_v.clone() }))) {
            crate::rt::put_v(&mut *v_t_22, (adapters::lib_method("immutable.toJS", &[v_v.clone()], "v.toJS")?));
        } else {
            crate::rt::put_v(&mut *v_t_22, (if ((strict_eq(&*v_v, &V::Null)) || matches!(*v_v, V::Undef)) { V::Null } else { v_v.clone() }));
        }
        crate::rt::put_v(&mut *v_called_20, call_text(&*v_onValidity, &[v_t_22.clone()], "onValidity")?);
    }
    let mut v_value_23 = crate::rt::Lv::of(p_ao_screen_host_cm_src_index_binding_value(&[], &[])?);
    let mut v_value_24 = crate::rt::Lv::of(p_ao_screen_host_cm_src_index_t_value(&[], &[])?);
    let mut v_value_25 = crate::rt::Lv::of(p_ao_screen_host_cm_src_index_validate_value(&[], &[])?);
    let mut v_port_26 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_schema.clone())], &[], "")?);
    let mut v_port_27 = crate::rt::Lv::of(adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_26.clone()], "")?);
    let mut v_port_28 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), &[("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member_lit(&*v_screen, "showValidity")?)))))], &[v_port_27.clone()], "")?);
    return Ok((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_value_23.clone()), ("t", v_value_24.clone()), ("validate", v_value_25.clone())], &[v_port_28.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_kit_codemirror (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:163#__package_kit_codemirror (made once)
pub fn p_ao_screen_host_cm_src_index___package_kit_codemirror_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ao_screen_host_cm_src_index___package_kit_codemirror_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ao_screen_host_cm_src_index___package_kit_codemirror_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index___package_kit_codemirror_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index___package_kit_codemirror_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index___package_kit_codemirror_value"), arr(vec![declared_value(proc_value(p_CodeMirror_CodeMirror, vec![], "CodeMirror"), p_CodeMirror_CodeMirror as ProcFn), declared_value(proc_value(p_createEditorView_replaceWholeDoc, vec![], "replaceWholeDoc"), p_createEditorView_replaceWholeDoc as ProcFn), declared_value(proc_value(p_createEditorView_createEditorView, vec![], "createEditorView"), p_createEditorView_createEditorView as ProcFn), declared_value(proc_value(p_isRemoteChange_isRemoteChange, vec![], "isRemoteChange"), p_isRemoteChange_isRemoteChange as ProcFn), declared_value(proc_value(p_useCodeMirror_useCodeMirror, vec![], "useCodeMirror"), p_useCodeMirror_useCodeMirror as ProcFn), declared_value(proc_value(p_useExtension_useExtension, vec![], "useExtension"), p_useExtension_useExtension as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index___package_kit_codemirror_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_material_code (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:169#__package_material_code (made once)
pub fn p_ao_screen_host_cm_src_index___package_material_code_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ao_screen_host_cm_src_index___package_material_code_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ao_screen_host_cm_src_index___package_material_code_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index___package_material_code_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index___package_material_code_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index___package_material_code_value"), arr(vec![declared_value(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), p_CodeBar_CodeBar as ProcFn), declared_value(proc_value(p_useEditorTheme_useEditorTheme, vec![], "useEditorTheme"), p_useEditorTheme_useEditorTheme as ProcFn), declared_value(proc_value(p_useHighlightStyle_useHighlightStyle, vec![], "useHighlightStyle"), p_useHighlightStyle_useHighlightStyle as ProcFn), declared_value(proc_value(p_WidgetCode_WidgetCode, vec![], "WidgetCode"), p_WidgetCode_WidgetCode as ProcFn), declared_value(proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable, vec![], "WidgetCodeSelectable"), p_WidgetCodeSelectable_WidgetCodeSelectable as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index___package_material_code_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_extensions = V::Undef;
    let v_extensions: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_extensions) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@codemirror/view.lineNumbers", &[], "lineNumbers")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("@codemirror/view.value.EditorView", &[], "")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("@codemirror/view.highlightActiveLineGutter", &[], "highlightActiveLineGutter")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("@codemirror/view.highlightSpecialChars", &[], "highlightSpecialChars")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@codemirror/commands.history", &[], "history")?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("@codemirror/language.foldGutter", &[], "foldGutter")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("@codemirror/view.drawSelection", &[], "drawSelection")?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::port("@codemirror/view.dropCursor", &[], "dropCursor")?);
    let mut v_called_10 = crate::rt::Lv::of(method_call(&member_lit(&(adapters::port("@codemirror/state.value.EditorState", &[], "")?), "allowMultipleSelections")?, &crate::lit!("of"), &[V::Bool(true)], false, false, "EditorState.allowMultipleSelections.of")?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::port("@codemirror/state.new.Compartment", &[], "")?);
    let mut v_called_13 = crate::rt::Lv::of(method_call(&member_lit(&(adapters::port("@codemirror/state.value.EditorState", &[], "")?), "tabSize")?, &crate::lit!("of"), &[n(4.0_f64)], false, false, "EditorState.tabSize.of")?);
    let mut v_port_14 = crate::rt::Lv::of(adapters::port("@codemirror/state.of", &[v_port_11.clone(), v_called_13.clone()], "")?);
    let mut v_port_15 = crate::rt::Lv::of(adapters::port("@codemirror/language.indentOnInput", &[], "indentOnInput")?);
    let mut v_port_16 = crate::rt::Lv::of(adapters::port("@codemirror/language.bracketMatching", &[], "bracketMatching")?);
    let mut v_port_17 = crate::rt::Lv::of(adapters::port("@codemirror/autocomplete.closeBrackets", &[], "closeBrackets")?);
    let mut v_port_18 = crate::rt::Lv::of(adapters::port("@codemirror/autocomplete.autocompletion", &[], "autocompletion")?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::port("@codemirror/view.rectangularSelection", &[], "rectangularSelection")?);
    let mut v_port_20 = crate::rt::Lv::of(adapters::port("@codemirror/view.highlightActiveLine", &[], "highlightActiveLine")?);
    let mut v_port_21 = crate::rt::Lv::of(adapters::port("@codemirror/search.highlightSelectionMatches", &[], "highlightSelectionMatches")?);
    let mut v_port_23 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/autocomplete.value.closeBracketsKeymap", &[], "")?)], "closeBracketsKeymap")?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/commands.value.defaultKeymap", &[], "")?)], "defaultKeymap")?);
    let mut v_port_27 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/search.value.searchKeymap", &[], "")?)], "searchKeymap")?);
    let mut v_port_29 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/commands.value.historyKeymap", &[], "")?)], "historyKeymap")?);
    let mut v_port_31 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/language.value.foldKeymap", &[], "")?)], "foldKeymap")?);
    let mut v_port_33 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/autocomplete.value.completionKeymap", &[], "")?)], "completionKeymap")?);
    let mut v_port_35 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/lint.value.lintKeymap", &[], "")?)], "lintKeymap")?);
    let mut v_port_36 = crate::rt::Lv::of(adapters::port("@codemirror/commands.value.indentWithTab", &[], "")?);
    let mut v_port_37 = crate::rt::Lv::of(adapters::port("@codemirror/view.keymap.of", &[concat_then(&[v_port_23.clone(), v_port_25.clone(), v_port_27.clone(), v_port_29.clone(), v_port_31.clone(), v_port_33.clone(), v_port_35.clone()], [v_port_36.clone()])], "keymap.of")?);
    let mut v_port_38 = crate::rt::Lv::of(adapters::loop_port("items", &[(if (truthy(&v_extensions)) { v_extensions.clone() } else { arr(vec![]) })], "")?);
    return Ok(concatenate(&[arr(vec![v_port_1.clone(), member_lit(&*v_port_2, "lineWrapping")?, v_port_3.clone(), v_port_4.clone(), v_port_5.clone(), v_port_6.clone(), v_port_7.clone(), v_port_8.clone(), v_called_10.clone(), v_port_14.clone(), v_port_15.clone(), v_port_16.clone(), v_port_17.clone(), v_port_18.clone(), v_port_19.clone(), v_port_20.clone(), v_port_21.clone(), v_port_37.clone()]), v_port_38.clone()]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:56#ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1
pub fn p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_extensions = V::Undef;
    let v_extensions: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_extensions) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@codemirror/view.lineNumbers", &[], "lineNumbers")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("@codemirror/view.value.EditorView", &[], "")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("@codemirror/view.highlightActiveLineGutter", &[], "highlightActiveLineGutter")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("@codemirror/view.highlightSpecialChars", &[], "highlightSpecialChars")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@codemirror/commands.history", &[], "history")?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("@codemirror/language.foldGutter", &[], "foldGutter")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("@codemirror/view.drawSelection", &[], "drawSelection")?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::port("@codemirror/view.dropCursor", &[], "dropCursor")?);
    let mut v_called_10 = crate::rt::Lv::of(method_call(&member_lit(&(adapters::port("@codemirror/state.value.EditorState", &[], "")?), "allowMultipleSelections")?, &crate::lit!("of"), &[V::Bool(true)], false, false, "EditorState.allowMultipleSelections.of")?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::port("@codemirror/state.new.Compartment", &[], "")?);
    let mut v_called_13 = crate::rt::Lv::of(method_call(&member_lit(&(adapters::port("@codemirror/state.value.EditorState", &[], "")?), "tabSize")?, &crate::lit!("of"), &[n(4.0_f64)], false, false, "EditorState.tabSize.of")?);
    let mut v_port_14 = crate::rt::Lv::of(adapters::port("@codemirror/state.of", &[v_port_11.clone(), v_called_13.clone()], "")?);
    let mut v_port_15 = crate::rt::Lv::of(adapters::port("@codemirror/language.indentOnInput", &[], "indentOnInput")?);
    let mut v_port_16 = crate::rt::Lv::of(adapters::port("@codemirror/language.bracketMatching", &[], "bracketMatching")?);
    let mut v_port_17 = crate::rt::Lv::of(adapters::port("@codemirror/autocomplete.closeBrackets", &[], "closeBrackets")?);
    let mut v_port_18 = crate::rt::Lv::of(adapters::port("@codemirror/autocomplete.autocompletion", &[], "autocompletion")?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::port("@codemirror/view.rectangularSelection", &[], "rectangularSelection")?);
    let mut v_port_20 = crate::rt::Lv::of(adapters::port("@codemirror/view.highlightActiveLine", &[], "highlightActiveLine")?);
    let mut v_port_21 = crate::rt::Lv::of(adapters::port("@codemirror/search.highlightSelectionMatches", &[], "highlightSelectionMatches")?);
    let mut v_port_23 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/autocomplete.value.closeBracketsKeymap", &[], "")?)], "closeBracketsKeymap")?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/commands.value.defaultKeymap", &[], "")?)], "defaultKeymap")?);
    let mut v_port_27 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/search.value.searchKeymap", &[], "")?)], "searchKeymap")?);
    let mut v_port_29 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/commands.value.historyKeymap", &[], "")?)], "historyKeymap")?);
    let mut v_port_31 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/language.value.foldKeymap", &[], "")?)], "foldKeymap")?);
    let mut v_port_33 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/autocomplete.value.completionKeymap", &[], "")?)], "completionKeymap")?);
    let mut v_port_35 = crate::rt::Lv::of(adapters::loop_port("items", &[(adapters::port("@codemirror/lint.value.lintKeymap", &[], "")?)], "lintKeymap")?);
    let mut v_port_36 = crate::rt::Lv::of(adapters::port("@codemirror/commands.value.indentWithTab", &[], "")?);
    let mut v_port_37 = crate::rt::Lv::of(adapters::port("@codemirror/view.keymap.of", &[concat_then(&[v_port_23.clone(), v_port_25.clone(), v_port_27.clone(), v_port_29.clone(), v_port_31.clone(), v_port_33.clone(), v_port_35.clone()], [v_port_36.clone()])], "keymap.of")?);
    let mut v_port_38 = crate::rt::Lv::of(adapters::loop_port("items", &[(if (truthy(&v_extensions)) { v_extensions.clone() } else { arr(vec![]) })], "")?);
    return Ok(concatenate(&[arr(vec![v_port_1.clone(), member_lit(&*v_port_2, "lineWrapping")?, v_port_3.clone(), v_port_4.clone(), v_port_5.clone(), v_port_6.clone(), v_port_7.clone(), v_port_8.clone(), v_called_10.clone(), v_port_14.clone(), v_port_15.clone(), v_port_16.clone(), v_port_17.clone(), v_port_18.clone(), v_port_19.clone(), v_port_20.clone(), v_port_21.clone(), v_port_37.clone()]), v_port_38.clone()]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_classNameContent = V::Undef;
    let v_classNameContent: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_classNameContent) };
    return Ok((adapters::port("@codemirror/state.Prec.lowest", &[(method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "editorAttributes")?, &crate::lit!("of"), &[obj_lit(vec![("class", (if (truthy(&v_classNameContent)) { v_classNameContent.clone() } else { crate::lit!("") }))])], false, false, "EditorView.editorAttributes.of")?)], "Prec.lowest")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:79#ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2
pub fn p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_classNameContent = V::Undef;
    let v_classNameContent: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_classNameContent) };
    return Ok((adapters::port("@codemirror/state.Prec.lowest", &[(method_call(&member_lit(&(adapters::port("@codemirror/view.value.EditorView", &[], "")?), "editorAttributes")?, &crate::lit!("of"), &[obj_lit(vec![("class", (if (truthy(&v_classNameContent)) { v_classNameContent.clone() } else { crate::lit!("") }))])], false, false, "EditorView.editorAttributes.of")?)], "Prec.lowest")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_highlightStyle = V::Undef;
    let v_highlightStyle: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_highlightStyle) };
    let mut v_t_2 = crate::rt::Lv::of(v_highlightStyle.clone());
    if !(truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::port("@codemirror/language.value.defaultHighlightStyle", &[], "")?));
    }
    return Ok((adapters::port("@codemirror/language.syntaxHighlighting", &[v_t_2.clone(), obj_lit(vec![("fallback", V::Bool(true))])], "syntaxHighlighting")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:81#ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3
pub fn p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_highlightStyle = V::Undef;
    let v_highlightStyle: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_highlightStyle) };
    let mut v_t_2 = crate::rt::Lv::of(v_highlightStyle.clone());
    if !(truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::port("@codemirror/language.value.defaultHighlightStyle", &[], "")?));
    }
    return Ok((adapters::port("@codemirror/language.syntaxHighlighting", &[v_t_2.clone(), obj_lit(vec![("fallback", V::Bool(true))])], "syntaxHighlighting")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_format = V::Undef;
    let v_format: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_format) };
    return Ok((p_ao_screen_host_cm_src_index_languages(&[], &[v_format.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:96#ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_format = V::Undef;
    let v_format: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_format) };
    return Ok((p_ao_screen_host_cm_src_index_languages(&[], &[v_format.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_format = V::Undef;
    let v_format: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_format) };
    return Ok((p_ao_screen_host_cm_src_index_languages(&[], &[v_format.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:109#ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_format = V::Undef;
    let v_format: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_format) };
    return Ok((p_ao_screen_host_cm_src_index_languages(&[], &[v_format.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_valueKey = V::Undef;
    let v_valueKey: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_valueKey) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_value) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_schema) };
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_valueKey.clone()], "storeKeys.push")?)), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", crate::rt::with_typed(proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24, vec![v_value.clone()], "updater"), 179071805, t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24 as usize)), ("schema", v_schema.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:119#ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_valueKey = V::Undef;
    let v_valueKey: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_valueKey) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_value) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_schema) };
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_valueKey.clone()], "storeKeys.push")?)), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", crate::rt::with_typed(proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24, vec![v_value.clone()], "updater"), 179071805, t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24 as usize)), ("schema", v_schema.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_Screen_lambda_7 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_Screen_lambda_7(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_Screen_lambda_7(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    let mut v_t_1 = crate::rt::Lv::of(member_lit(&v_screen, "data")?);
    return Ok((p_UIStore_createStore(&[], &[(p_createMap_createOrdered(&[], &[(if ((strict_eq(&*v_t_1, &V::Null)) || matches!(*v_t_1, V::Undef)) { obj(vec![]) } else { v_t_1.clone() })])?)])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_Screen_lambda_7 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:144#ao_screen_host_cm_src_index_Screen_lambda_7
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_7(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    let mut v_t_1 = crate::rt::Lv::of(member_lit(&v_screen, "data")?);
    return Ok((p_UIStore_createStore(&[], &[(p_createMap_createOrdered(&[], &[(if ((strict_eq(&*v_t_1, &V::Null)) || matches!(*v_t_1, V::Undef)) { obj(vec![]) } else { v_t_1.clone() })])?)])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_Screen_lambda_8 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_Screen_lambda_8(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_Screen_lambda_8(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    return Ok((p_createMap_createOrderedMap(&[], &[member_lit(&v_screen, "schema")?])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_Screen_lambda_8 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:145#ao_screen_host_cm_src_index_Screen_lambda_8
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_8(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    return Ok((p_createMap_createOrderedMap(&[], &[member_lit(&v_screen, "schema")?])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_Screen_lambda_9 (&std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_Screen_lambda_9(bound: &[V], a_0: &std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_Screen_lambda_9(bound, a_0)); }
    let mut t_actions: Option<std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>> = Some(a_0.clone());
    let mut g_actions = crate::rt::Lv::undef();
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = bound_lent(bound, 0, &mut ao_h_setStore);
    return Ok((call_text(&v_setStore, &[crate::rt::with_typed(proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25, vec![(match &t_actions { Some(r) => r.to_v(), None => g_actions.clone() })], ""), 2209869151, t_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25 as usize)], "setStore")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_Screen_lambda_9 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:146#ao_screen_host_cm_src_index_Screen_lambda_9
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_9(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_DefaultHandlerDefaultHandler_ValueErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_cm_src_index_Screen_lambda_9(bound, &a_0);
        }
    }
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    return Ok((call_text(&v_setStore, &[crate::rt::with_typed(proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25, vec![v_actions.clone()], ""), 2209869151, t_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25 as usize)], "setStore")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// binding (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:133#binding (made once)
pub fn p_ao_screen_host_cm_src_index_binding_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_field_5 = crate::rt::Lv::undef();
    let mut v_field_7 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index_binding_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_binding_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ds_material_src_Binding_Components_Components_bindingComponents_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_ValidatorPlugin_validatorPlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_RequiredPlugin_requiredPlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_r_4, p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_2.clone(), v_value_3.clone()])])?);
        crate::rt::put_v(&mut *v_field_5, arr(vec![declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_4.clone(), declared_value(proc_value(p_GridItemPlugin_GridItemPlugin, vec![], "GridItemPlugin"), p_GridItemPlugin_GridItemPlugin as ProcFn), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)]));
        crate::rt::put_v(&mut *v_field_7, merge_then(&[(p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?)], vec![("Code", declared_value(crate::rt::with_typed(export_value(p_ao_screen_host_cm_src_index_CustomWidgetCode, "CustomWidgetCode", "ao_screen_host_cm_src_index_CustomWidgetCode"), 179071805, t_ao_screen_host_cm_src_index_CustomWidgetCode as usize), p_ao_screen_host_cm_src_index_CustomWidgetCode as ProcFn)), ("CodeSelectable", declared_value(crate::rt::with_typed(export_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable, "CustomWidgetCodeSelectable", "ao_screen_host_cm_src_index_CustomWidgetCodeSelectable"), 179071805, t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable as usize), p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable as ProcFn))])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index_binding_value"), merge_then(&[v_value_1.clone()], vec![("widgetPlugins", v_field_5.clone()), ("widgets", v_field_7.clone()), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn))])?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_binding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// t (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:141#t (made once)
pub fn p_ao_screen_host_cm_src_index_t_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index_t_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_t_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_makeTranslator_makeTranslator(&[], &[(p_ao_screen_host_cm_src_index_dicEN_value(&[], &[])?), crate::lit!("en")])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index_t_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_t_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:139#validate (made once)
pub fn p_ao_screen_host_cm_src_index_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index_validate_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_validate_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_Validator_Validator(&[], &[(p_StandardValidators_standardValidators_value(&[], &[])?)])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index_validate_value"), member_lit(&*v_r_2, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// languages (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:86#languages
pub fn p_ao_screen_host_cm_src_index_languages(bound: &[V], args: &[V]) -> R {
    let v_format = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    if (strict_eq(v_format, &crate::lit!("json"))) {
        crate::rt::put_v(&mut *v_t_2, arr(vec![(adapters::port("@codemirror/lang-json.json", &[], "json")?)]));
    } else {
        crate::rt::put_v(&mut *v_t_2, arr(vec![]));
    }
    let mut v_port_3 = crate::rt::Lv::of(adapters::loop_port("items", &[v_t_2.clone()], "")?);
    if (strict_eq(v_format, &crate::lit!("javascript"))) {
        crate::rt::put_v(&mut *v_t_5, arr(vec![(adapters::port("@codemirror/lang-javascript.javascript", &[], "javascript")?)]));
    } else {
        crate::rt::put_v(&mut *v_t_5, arr(vec![]));
    }
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("items", &[v_t_5.clone()], "")?);
    if (strict_eq(v_format, &crate::lit!("html"))) {
        crate::rt::put_v(&mut *v_t_8, arr(vec![(adapters::port("@codemirror/lang-html.html", &[], "html")?)]));
    } else {
        crate::rt::put_v(&mut *v_t_8, arr(vec![]));
    }
    let mut v_port_9 = crate::rt::Lv::of(adapters::loop_port("items", &[v_t_8.clone()], "")?);
    if (strict_eq(v_format, &crate::lit!("css"))) {
        crate::rt::put_v(&mut *v_t_11, arr(vec![(adapters::port("@codemirror/lang-css.css", &[], "css")?)]));
    } else {
        crate::rt::put_v(&mut *v_t_11, arr(vec![]));
    }
    let mut v_port_12 = crate::rt::Lv::of(adapters::loop_port("items", &[v_t_11.clone()], "")?);
    return Ok(concatenate(&[v_port_3.clone(), v_port_6.clone(), v_port_9.clone(), v_port_12.clone()]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24 (&std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24(bound: &[V], a_0: &std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_value = if bound.is_empty() { V::Undef } else { bound_arg(bound, 0) };
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("value"), &V::Null)?);
    crate::rt::put_v(&mut v_value, ((match &t_arg_0 { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "value")? })));
    let mut v_formattedValue = crate::rt::Lv::of(v_value.clone());
    let mut v_caught_3 = crate::rt::Lv::of(V::Null);
    if (true) {
        match adapters::port("js.JSON.parse", &[v_value.clone()], "JSON.parse") { Ok(x) => { *v_port_6 = x; } Err(e) => { *v_caught_3 = e; } }
        if (!strict_eq(&*v_caught_3, &V::Null)) {
        } else {
            match adapters::port("js.JSON.stringify", &[v_port_6.clone(), V::Undef, n(4.0_f64)], "JSON.stringify") { Ok(x) => { *v_port_7 = x; } Err(e) => { *v_caught_3 = e; } }
            if (!strict_eq(&*v_caught_3, &V::Null)) {
            } else {
                crate::rt::put_v(&mut *v_formattedValue, v_port_7.clone());
            }
        }
    }
    if (!strict_eq(&*v_caught_3, &V::Null)) {
        crate::rt::put_v(&mut *v_e, (if (kind_is(&*v_caught_3, "error")) { get(&*v_caught_3, "value")? } else { v_caught_3.clone() }));
    }
    return Ok(obj_lit(vec![("value", v_formattedValue.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:123#ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_DefaultHandlerDefaultHandler_ValueErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24(bound, &a_0);
        }
    }
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    crate::rt::put_v(&mut v_value, (member_lit(&v_arg_0, "value")?));
    let mut v_formattedValue = crate::rt::Lv::of(v_value.clone());
    let mut v_caught_3 = crate::rt::Lv::of(V::Null);
    if (true) {
        match adapters::port("js.JSON.parse", &[v_value.clone()], "JSON.parse") { Ok(x) => { *v_port_6 = x; } Err(e) => { *v_caught_3 = e; } }
        if (!strict_eq(&*v_caught_3, &V::Null)) {
        } else {
            match adapters::port("js.JSON.stringify", &[v_port_6.clone(), V::Undef, n(4.0_f64)], "JSON.stringify") { Ok(x) => { *v_port_7 = x; } Err(e) => { *v_caught_3 = e; } }
            if (!strict_eq(&*v_caught_3, &V::Null)) {
            } else {
                crate::rt::put_v(&mut *v_formattedValue, v_port_7.clone());
            }
        }
    }
    if (!strict_eq(&*v_caught_3, &V::Null)) {
        crate::rt::put_v(&mut *v_e, (if (kind_is(&*v_caught_3, "error")) { get(&*v_caught_3, "value")? } else { v_caught_3.clone() }));
    }
    return Ok(obj_lit(vec![("value", v_formattedValue.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25(bound, a_0)); }
    let v_prev: &V = a_0;
    let mut t_actions: Option<std::rc::Rc<R_DefaultHandlerDefaultHandler_ValueErrorContext>> = None;
    let mut g_actions = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 0); match R_DefaultHandlerDefaultHandler_ValueErrorContext::from_v(&x) { Some(r) => { t_actions = Some(r); } None => { t_actions = None; *g_actions = x; } } }
    return Ok((call_text(&(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[(match &t_actions { Some(r) => r.to_v(), None => g_actions.clone() })], "fn_1")?), &[v_prev.clone()], "called_2")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:146#ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_prev: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_actions = V::Undef;
    let v_actions: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_actions) };
    return Ok((call_text(&(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[v_actions.clone()], "fn_1")?), &[v_prev.clone()], "called_2")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dicEN (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:140#dicEN (made once)
pub fn p_ao_screen_host_cm_src_index_dicEN_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index_dicEN_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_dicEN_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_en_errors_errors_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_en_labels_labels_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_en_formats_formats_value(&[], &[])?);
        crate::rt::put_v(&mut *v_r_4, p_createMap_createMap(&[], &[obj_lit(vec![("error", v_value_1.clone()), ("labels", merge_list(&[v_value_2.clone()])?), ("formats", merge_list(&[v_value_3.clone()])?)])])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index_dicEN_value"), v_r_4.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_dicEN_value"))?);
    }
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
        "ao_screen_host_cm_src_index_CustomCodeMirror" => Some((p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn, &["arg_0"])),
        "ao_screen_host_cm_src_index_CustomWidgetCode" => Some((p_ao_screen_host_cm_src_index_CustomWidgetCode as ProcFn, &["props"])),
        "ao_screen_host_cm_src_index_CustomWidgetCodeSelectable" => Some((p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable as ProcFn, &["arg_0"])),
        "ao_screen_host_cm_src_index_Screen" => Some((p_ao_screen_host_cm_src_index_Screen as ProcFn, &["arg_0"])),
        "ao_screen_host_cm_src_index___package_kit_codemirror_value" => Some((p_ao_screen_host_cm_src_index___package_kit_codemirror_value as ProcFn, &[])),
        "ao_screen_host_cm_src_index___package_material_code_value" => Some((p_ao_screen_host_cm_src_index___package_material_code_value as ProcFn, &[])),
        "ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1" => Some((p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1 as ProcFn, &["extensions"])),
        "ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2" => Some((p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2 as ProcFn, &["classNameContent"])),
        "ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3" => Some((p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3 as ProcFn, &["highlightStyle"])),
        "ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4" => Some((p_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4 as ProcFn, &["format"])),
        "ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5" => Some((p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5 as ProcFn, &["format"])),
        "ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6" => Some((p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6 as ProcFn, &["onChange", "storeKeys", "valueKey", "value", "schema"])),
        "ao_screen_host_cm_src_index_Screen_lambda_7" => Some((p_ao_screen_host_cm_src_index_Screen_lambda_7 as ProcFn, &["screen"])),
        "ao_screen_host_cm_src_index_Screen_lambda_8" => Some((p_ao_screen_host_cm_src_index_Screen_lambda_8 as ProcFn, &["screen"])),
        "ao_screen_host_cm_src_index_Screen_lambda_9" => Some((p_ao_screen_host_cm_src_index_Screen_lambda_9 as ProcFn, &["actions", "setStore"])),
        "ao_screen_host_cm_src_index_binding_value" => Some((p_ao_screen_host_cm_src_index_binding_value as ProcFn, &[])),
        "ao_screen_host_cm_src_index_t_value" => Some((p_ao_screen_host_cm_src_index_t_value as ProcFn, &[])),
        "ao_screen_host_cm_src_index_validate_value" => Some((p_ao_screen_host_cm_src_index_validate_value as ProcFn, &[])),
        "ao_screen_host_cm_src_index_languages" => Some((p_ao_screen_host_cm_src_index_languages as ProcFn, &["format"])),
        "ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24" => Some((p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24 as ProcFn, &["arg_0", "value"])),
        "ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25" => Some((p_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25 as ProcFn, &["prev", "actions"])),
        "ao_screen_host_cm_src_index_dicEN_value" => Some((p_ao_screen_host_cm_src_index_dicEN_value as ProcFn, &[])),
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
