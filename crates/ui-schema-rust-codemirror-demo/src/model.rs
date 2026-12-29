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

/// CustomCodeMirror (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:55#CustomCodeMirror
pub fn p_ao_screen_host_cm_src_index_CustomCodeMirror(bound: &[V], args: &[V]) -> R {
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

/// CustomWidgetCode (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:94#CustomWidgetCode
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCode(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_format = crate::rt::Lv::of((adapters::im_get(&(member_lit(v_props, "schema")?), &(crate::lit!("format")), "props.schema.get")?));
    let mut v_extensions = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4, vec![v_format.clone()], ""), arr(vec![v_format.clone()])]) /* state.derived */?));
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetCode_WidgetCode, vec![], "WidgetCode"), p_WidgetCode_WidgetCode as ProcFn), merge_then(&[(*v_props).clone()], vec![("CodeMirror", declared_value(export_value(p_ao_screen_host_cm_src_index_CustomCodeMirror, "CustomCodeMirror", "ao_screen_host_cm_src_index_CustomCodeMirror"), p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn)), ("extensions", v_extensions.clone()), ("formatValue", v_format.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CustomWidgetCodeSelectable (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:101#CustomWidgetCodeSelectable
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable(bound: &[V], args: &[V]) -> R {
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
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable, vec![], "WidgetCodeSelectable"), p_WidgetCodeSelectable_WidgetCodeSelectable as ProcFn), merge_then(&[v_props.clone()], vec![("CodeMirror", declared_value(export_value(p_ao_screen_host_cm_src_index_CustomCodeMirror, "CustomCodeMirror", "ao_screen_host_cm_src_index_CustomCodeMirror"), p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn)), ("extensions", v_extensions.clone()), ("formatKey", v_formatKey.clone()), ("valueKey", v_valueKey.clone()), ("value", v_codeValue.clone()), ("formatValue", v_format.clone()), ("barContent", v_t_20.clone())])?], "")?));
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
    let mut v_onChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_9, vec![v_setStore.clone()], ""), arr(vec![])]) /* state.derived-function */?));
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
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_valueKey.clone()], "storeKeys.push")?)), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24, vec![v_value.clone()], "updater")), ("schema", v_schema.clone())])], "onChange")?));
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

/// ao_screen_host_cm_src_index_Screen_lambda_9 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:146#ao_screen_host_cm_src_index_Screen_lambda_9
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_9(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    return Ok((call_text(&v_setStore, &[proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25, vec![v_actions.clone()], "")], "setStore")?));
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
        crate::rt::put_v(&mut *v_field_7, merge_then(&[(p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?)], vec![("Code", declared_value(export_value(p_ao_screen_host_cm_src_index_CustomWidgetCode, "CustomWidgetCode", "ao_screen_host_cm_src_index_CustomWidgetCode"), p_ao_screen_host_cm_src_index_CustomWidgetCode as ProcFn)), ("CodeSelectable", declared_value(export_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable, "CustomWidgetCodeSelectable", "ao_screen_host_cm_src_index_CustomWidgetCodeSelectable"), p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable as ProcFn))])?);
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

/// ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:123#ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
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

/// ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:146#ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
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
