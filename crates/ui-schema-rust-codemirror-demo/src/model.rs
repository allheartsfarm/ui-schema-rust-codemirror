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
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_extensions: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_variant: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_classNameContent: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_minHeight: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_extensionsAll: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_containerRef: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_done_15: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_editorRef: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_r_20: V = V::Undef;
    let mut v_r_21: V = V::Undef;
    let mut v_highlightStyle: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_r_23: V = V::Undef;
    let mut v_r_24: V = V::Undef;
    let mut v_r_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("extensions"))?;
    v_extensions = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("dense"))?;
    v_dense = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("variant"))?;
    v_variant = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("classNameContent"))?;
    v_classNameContent = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("minHeight"))?;
    v_minHeight = v_part_9.clone();
    v_port_10 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value"), crate::lit!("extensions"), crate::lit!("dense"), crate::lit!("variant"), crate::lit!("onChange"), crate::lit!("style"), crate::lit!("classNameContent"), crate::lit!("minHeight")])], "")?;
    v_props = v_port_10.clone();
    v_port_11 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_1, vec![v_extensions.clone()], ""), arr(vec![v_extensions.clone()])], "React.useMemo")?;
    v_extensionsAll = v_port_11.clone();
    v_port_12 = adapters::port("react.useRef", &[V::Null], "React.useRef")?;
    v_containerRef = v_port_12.clone();
    v_r_13 = p_useCodeMirror_useCodeMirror(&[], &[obj(vec![("onChange", v_onChange.clone()), ("value", (if truthy(&V::Bool(truthy(&v_value))) { v_value.clone() } else { crate::lit!("") })), ("extensions", v_extensionsAll.clone()), ("containerRef", v_containerRef.clone())])])?;
    v_port_14 = adapters::port("js.iterator", &[v_r_13.clone()], "")?;
    v_done_15 = V::Bool(false);
    v_part_16 = V::Undef;
    if truthy(&not(&v_done_15)) {
        v_port_17 = adapters::port("js.next", &[v_port_14.clone()], "")?;
        if truthy(&member(&v_port_17, &crate::lit!("done"))?) {
            v_done_15 = V::Bool(true);
        } else {
            v_part_16 = member(&v_port_17, &crate::lit!("value"))?;
        }
    }
    v_editorRef = v_part_16.clone();
    if truthy(&not(&v_done_15)) {
        v_port_18 = adapters::port("js.iteratorClose", &[v_port_14.clone()], "")?;
    }
    v_port_19 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2, vec![v_classNameContent.clone()], ""), arr(vec![v_classNameContent.clone()])], "useMemo")?;
    v_r_20 = p_useExtension_useExtension(&[], &[v_port_19.clone(), v_editorRef.clone()])?;
    v_r_21 = p_useHighlightStyle_useHighlightStyle(&[], &[V::Undef])?;
    v_highlightStyle = v_r_21.clone();
    v_port_22 = adapters::port("react.useCallback", &[proc_value(p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3, vec![v_highlightStyle.clone()], ""), arr(vec![v_highlightStyle.clone()])], "useCallback")?;
    v_r_23 = p_useExtension_useExtension(&[], &[v_port_22.clone(), v_editorRef.clone()])?;
    v_r_24 = p_useEditorTheme_useEditorTheme(&[], &[is_undefined(&v_onChange), v_dense.clone(), v_variant.clone(), V::Undef, V::Undef])?;
    v_r_25 = p_useExtension_useExtension(&[], &[v_r_24.clone(), v_editorRef.clone()])?;
    v_port_26 = adapters::port("framework.element", &[crate::lit!("div"), merge_maps(&arr(vec![obj(vec![("ref", v_containerRef.clone())]), v_props.clone(), obj(vec![("style", (if truthy(&V::Bool(truthy(&v_minHeight))) { merge_maps(&arr(vec![v_style.clone(), obj(vec![("display", crate::lit!("flex")), ("minHeight", v_minHeight.clone())])]))? } else { v_style.clone() }))])]))?], "")?;
    return Ok(v_port_26.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CustomWidgetCode (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:94#CustomWidgetCode
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCode(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_extensions: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[member(v_props, &crate::lit!("schema"))?, crate::lit!("format")], "props.schema.get")?;
    v_format = v_port_1.clone();
    v_port_2 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4, vec![v_format.clone()], ""), arr(vec![v_format.clone()])], "React.useMemo")?;
    v_extensions = v_port_2.clone();
    v_port_3 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetCode_WidgetCode, vec![], "WidgetCode"), p_WidgetCode_WidgetCode as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("CodeMirror", declared_value(export_value(p_ao_screen_host_cm_src_index_CustomCodeMirror, "CustomCodeMirror", "ao_screen_host_cm_src_index_CustomCodeMirror"), p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn)), ("extensions", v_extensions.clone()), ("formatValue", v_format.clone())])]))?], "")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CustomWidgetCodeSelectable (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:101#CustomWidgetCodeSelectable
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_check_4: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_valueType: V = V::Undef;
    let mut v_formatKey: V = V::Undef;
    let mut v_valueKey: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_valueMap: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_codeValue: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_extensions: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_prop_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value")])], "")?;
    v_props = v_port_3.clone();
    v_check_4 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_5 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_5.clone();
    v_part_6 = member(&v_props, &crate::lit!("onChange"))?;
    v_onChange = v_part_6.clone();
    v_part_7 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_7.clone();
    v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
    v_valueType = v_port_8.clone();
    v_formatKey = (if truthy(&V::Bool(strict_eq(&v_valueType, &crate::lit!("array")))) { n(0.0_f64) } else { crate::lit!("lang") });
    v_valueKey = (if truthy(&V::Bool(strict_eq(&v_valueType, &crate::lit!("array")))) { n(1.0_f64) } else { crate::lit!("code") });
    v_port_9 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
    v_valueMap = (if truthy(&V::Bool(truthy(&v_port_9))) { v_value.clone() } else { V::Undef });
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueMap, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueMap) } }) {
        v_opt_11 = V::Undef;
    } else {
        v_port_10 = adapters::port("immutable.get", &[v_valueMap.clone(), v_formatKey.clone()], "valueMap?.get")?;
        v_opt_11 = v_port_10.clone();
    }
    v_t_13 = v_opt_11.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_13)))) {
        v_port_12 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("formatDefault")], "schema.get")?;
        v_t_13 = v_port_12.clone();
    }
    v_format = v_t_13.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueMap, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueMap) } }) {
        v_opt_15 = V::Undef;
    } else {
        v_port_14 = adapters::port("immutable.get", &[v_valueMap.clone(), v_valueKey.clone()], "valueMap?.get")?;
        v_opt_15 = v_port_14.clone();
    }
    v_codeValue = v_opt_15.clone();
    v_port_16 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5, vec![v_format.clone()], ""), arr(vec![v_format.clone()])], "React.useMemo")?;
    v_extensions = v_port_16.clone();
    if truthy(&V::Bool(strict_eq(&v_format, &crate::lit!("json")))) {
        v_port_17 = adapters::port("@mui/material/Button.value.Button", &[], "")?;
        v_prop_18 = proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6, vec![v_onChange.clone(), v_storeKeys.clone(), v_valueKey.clone(), v_value.clone(), v_schema.clone()], "");
        v_port_19 = adapters::port("framework.element", &[v_port_17.clone(), obj(vec![("onClick", v_prop_18.clone())]), crate::lit!("beautify code")], "")?;
        v_t_20 = v_port_19.clone();
    } else {
        v_t_20 = V::Undef;
    }
    v_port_21 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable, vec![], "WidgetCodeSelectable"), p_WidgetCodeSelectable_WidgetCodeSelectable as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("CodeMirror", declared_value(export_value(p_ao_screen_host_cm_src_index_CustomCodeMirror, "CustomCodeMirror", "ao_screen_host_cm_src_index_CustomCodeMirror"), p_ao_screen_host_cm_src_index_CustomCodeMirror as ProcFn)), ("extensions", v_extensions.clone()), ("formatKey", v_formatKey.clone()), ("valueKey", v_valueKey.clone()), ("value", v_codeValue.clone()), ("formatValue", v_format.clone()), ("barContent", v_t_20.clone())])]))?], "")?;
    return Ok(v_port_21.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Screen (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:143#Screen
pub fn p_ao_screen_host_cm_src_index_Screen(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_screen: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onStore: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onValidity: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_done_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_setStore: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_value_23: V = V::Undef;
    let mut v_value_24: V = V::Undef;
    let mut v_value_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("screen"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("screen"))?;
    v_screen = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("onStore"))?;
    v_onStore = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onValidity"))?;
    v_onValidity = v_part_4.clone();
    v_port_5 = or_not_iterable(adapters::port("react.useState", &[proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_7, vec![v_screen.clone()], "")], "React.useState"))?;
    v_port_6 = adapters::port("js.iterator", &[v_port_5.clone()], "")?;
    v_done_7 = V::Bool(false);
    v_part_8 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_9 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_9, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_8 = member(&v_port_9, &crate::lit!("value"))?;
        }
    }
    v_store = v_part_8.clone();
    v_part_10 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_11 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_11, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_10 = member(&v_port_11, &crate::lit!("value"))?;
        }
    }
    v_setStore = v_part_10.clone();
    if truthy(&not(&v_done_7)) {
        v_port_12 = adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?;
    }
    v_port_13 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_8, vec![v_screen.clone()], ""), arr(vec![v_screen.clone()])], "React.useMemo")?;
    v_schema = v_port_13.clone();
    v_port_14 = adapters::port("react.useCallback", &[proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_9, vec![v_setStore.clone()], ""), arr(vec![])], "React.useCallback")?;
    v_onChange = v_port_14.clone();
    if truthy(&V::Bool(truthy(&v_onStore))) {
        v_called_15 = method_call(&v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
        v_v = v_called_15.clone();
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_v))) { member(&v_v, &crate::lit!("toJS"))? } else { v_v.clone() })))) {
            v_port_17 = adapters::port("immutable.toJS", &[v_v.clone()], "v.toJS")?;
            v_t_18 = v_port_17.clone();
        } else {
            v_t_18 = (if truthy(&{ let t = V::Bool(strict_eq(&v_v, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_v) } }) { V::Null } else { v_v.clone() });
        }
        v_called_16 = call_text(&v_onStore, &[v_t_18.clone()], "onStore")?;
    }
    if truthy(&V::Bool(truthy(&v_onValidity))) {
        v_called_19 = method_call(&v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?;
        v_v = v_called_19.clone();
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_v))) { member(&v_v, &crate::lit!("toJS"))? } else { v_v.clone() })))) {
            v_port_21 = adapters::port("immutable.toJS", &[v_v.clone()], "v.toJS")?;
            v_t_22 = v_port_21.clone();
        } else {
            v_t_22 = (if truthy(&{ let t = V::Bool(strict_eq(&v_v, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_v) } }) { V::Null } else { v_v.clone() });
        }
        v_called_20 = call_text(&v_onValidity, &[v_t_22.clone()], "onValidity")?;
    }
    v_value_23 = p_ao_screen_host_cm_src_index_binding_value(&[], &[])?;
    v_value_24 = p_ao_screen_host_cm_src_index_t_value(&[], &[])?;
    v_value_25 = p_ao_screen_host_cm_src_index_validate_value(&[], &[])?;
    v_port_26 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("isRoot", V::Bool(true)), ("schema", v_schema.clone())])], "")?;
    v_port_27 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_26.clone()], "")?;
    v_port_28 = adapters::port("framework.element", &[declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), obj(vec![("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member(&v_screen, &crate::lit!("showValidity"))?)))))]), v_port_27.clone()], "")?;
    v_port_29 = adapters::port("framework.element", &[declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), obj(vec![("binding", v_value_23.clone()), ("t", v_value_24.clone()), ("validate", v_value_25.clone())]), v_port_28.clone()], "")?;
    return Ok(v_port_29.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_kit_codemirror (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:163#__package_kit_codemirror (made once)
pub fn p_ao_screen_host_cm_src_index___package_kit_codemirror_value(bound: &[V], args: &[V]) -> R {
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
    let mut v_extensions = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    v_port_1 = adapters::port("@codemirror/view.lineNumbers", &[], "lineNumbers")?;
    v_port_2 = adapters::port("@codemirror/view.value.EditorView", &[], "")?;
    v_port_3 = adapters::port("@codemirror/view.highlightActiveLineGutter", &[], "highlightActiveLineGutter")?;
    v_port_4 = adapters::port("@codemirror/view.highlightSpecialChars", &[], "highlightSpecialChars")?;
    v_port_5 = adapters::port("@codemirror/commands.history", &[], "history")?;
    v_port_6 = adapters::port("@codemirror/language.foldGutter", &[], "foldGutter")?;
    v_port_7 = adapters::port("@codemirror/view.drawSelection", &[], "drawSelection")?;
    v_port_8 = adapters::port("@codemirror/view.dropCursor", &[], "dropCursor")?;
    v_port_9 = adapters::port("@codemirror/state.value.EditorState", &[], "")?;
    v_called_10 = method_call(&member(&v_port_9, &crate::lit!("allowMultipleSelections"))?, &crate::lit!("of"), &[V::Bool(true)], false, false, "EditorState.allowMultipleSelections.of")?;
    v_port_11 = adapters::port("@codemirror/state.new.Compartment", &[], "")?;
    v_port_12 = adapters::port("@codemirror/state.value.EditorState", &[], "")?;
    v_called_13 = method_call(&member(&v_port_12, &crate::lit!("tabSize"))?, &crate::lit!("of"), &[n(4.0_f64)], false, false, "EditorState.tabSize.of")?;
    v_port_14 = adapters::port("@codemirror/state.of", &[v_port_11.clone(), v_called_13.clone()], "")?;
    v_port_15 = adapters::port("@codemirror/language.indentOnInput", &[], "indentOnInput")?;
    v_port_16 = adapters::port("@codemirror/language.bracketMatching", &[], "bracketMatching")?;
    v_port_17 = adapters::port("@codemirror/autocomplete.closeBrackets", &[], "closeBrackets")?;
    v_port_18 = adapters::port("@codemirror/autocomplete.autocompletion", &[], "autocompletion")?;
    v_port_19 = adapters::port("@codemirror/view.rectangularSelection", &[], "rectangularSelection")?;
    v_port_20 = adapters::port("@codemirror/view.highlightActiveLine", &[], "highlightActiveLine")?;
    v_port_21 = adapters::port("@codemirror/search.highlightSelectionMatches", &[], "highlightSelectionMatches")?;
    v_port_22 = adapters::port("@codemirror/autocomplete.value.closeBracketsKeymap", &[], "")?;
    v_port_23 = adapters::port("js.items", &[v_port_22.clone()], "closeBracketsKeymap")?;
    v_port_24 = adapters::port("@codemirror/commands.value.defaultKeymap", &[], "")?;
    v_port_25 = adapters::port("js.items", &[v_port_24.clone()], "defaultKeymap")?;
    v_port_26 = adapters::port("@codemirror/search.value.searchKeymap", &[], "")?;
    v_port_27 = adapters::port("js.items", &[v_port_26.clone()], "searchKeymap")?;
    v_port_28 = adapters::port("@codemirror/commands.value.historyKeymap", &[], "")?;
    v_port_29 = adapters::port("js.items", &[v_port_28.clone()], "historyKeymap")?;
    v_port_30 = adapters::port("@codemirror/language.value.foldKeymap", &[], "")?;
    v_port_31 = adapters::port("js.items", &[v_port_30.clone()], "foldKeymap")?;
    v_port_32 = adapters::port("@codemirror/autocomplete.value.completionKeymap", &[], "")?;
    v_port_33 = adapters::port("js.items", &[v_port_32.clone()], "completionKeymap")?;
    v_port_34 = adapters::port("@codemirror/lint.value.lintKeymap", &[], "")?;
    v_port_35 = adapters::port("js.items", &[v_port_34.clone()], "lintKeymap")?;
    v_port_36 = adapters::port("@codemirror/commands.value.indentWithTab", &[], "")?;
    v_port_37 = adapters::port("@codemirror/view.keymap.of", &[concatenate(&[v_port_23.clone(), v_port_25.clone(), v_port_27.clone(), v_port_29.clone(), v_port_31.clone(), v_port_33.clone(), v_port_35.clone(), arr(vec![v_port_36.clone()])])], "keymap.of")?;
    v_port_38 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_extensions))) { v_extensions.clone() } else { arr(vec![]) })], "")?;
    return Ok(concatenate(&[arr(vec![v_port_1.clone(), member(&v_port_2, &crate::lit!("lineWrapping"))?, v_port_3.clone(), v_port_4.clone(), v_port_5.clone(), v_port_6.clone(), v_port_7.clone(), v_port_8.clone(), v_called_10.clone(), v_port_14.clone(), v_port_15.clone(), v_port_16.clone(), v_port_17.clone(), v_port_18.clone(), v_port_19.clone(), v_port_20.clone(), v_port_21.clone(), v_port_37.clone()]), v_port_38.clone()]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:79#ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2
pub fn p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_2(bound: &[V], args: &[V]) -> R {
    let mut v_classNameContent = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::port("@codemirror/view.value.EditorView", &[], "")?;
    v_called_2 = method_call(&member(&v_port_1, &crate::lit!("editorAttributes"))?, &crate::lit!("of"), &[obj(vec![("class", (if truthy(&V::Bool(truthy(&v_classNameContent))) { v_classNameContent.clone() } else { crate::lit!("") }))])], false, false, "EditorView.editorAttributes.of")?;
    v_port_3 = adapters::port("@codemirror/state.Prec.lowest", &[v_called_2.clone()], "Prec.lowest")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:81#ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3
pub fn p_ao_screen_host_cm_src_index_CustomCodeMirror_lambda_3(bound: &[V], args: &[V]) -> R {
    let mut v_highlightStyle = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_t_2 = v_highlightStyle.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_2)))) {
        v_port_1 = adapters::port("@codemirror/language.value.defaultHighlightStyle", &[], "")?;
        v_t_2 = v_port_1.clone();
    }
    v_port_3 = adapters::port("@codemirror/language.syntaxHighlighting", &[v_t_2.clone(), obj(vec![("fallback", V::Bool(true))])], "syntaxHighlighting")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:96#ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCode_lambda_4(bound: &[V], args: &[V]) -> R {
    let mut v_format = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_ao_screen_host_cm_src_index_languages(&[], &[v_format.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:109#ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_5(bound: &[V], args: &[V]) -> R {
    let mut v_format = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_ao_screen_host_cm_src_index_languages(&[], &[v_format.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:119#ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_valueKey = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_value = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_port_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_valueKey.clone()], "storeKeys.push")?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_port_2.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24, vec![v_value.clone()], "updater")), ("schema", v_schema.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_Screen_lambda_7 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:144#ao_screen_host_cm_src_index_Screen_lambda_7
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_7(bound: &[V], args: &[V]) -> R {
    let mut v_screen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    v_t_1 = member(&v_screen, &crate::lit!("data"))?;
    v_r_2 = p_createMap_createOrdered(&[], &[(if truthy(&{ let t = V::Bool(strict_eq(&v_t_1, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_t_1) } }) { obj(vec![]) } else { v_t_1.clone() })])?;
    v_r_3 = p_UIStore_createStore(&[], &[v_r_2.clone()])?;
    return Ok(v_r_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_Screen_lambda_8 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:145#ao_screen_host_cm_src_index_Screen_lambda_8
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_8(bound: &[V], args: &[V]) -> R {
    let mut v_screen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_createMap_createOrderedMap(&[], &[member(&v_screen, &crate::lit!("schema"))?])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_Screen_lambda_9 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:146#ao_screen_host_cm_src_index_Screen_lambda_9
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_9(bound: &[V], args: &[V]) -> R {
    let mut v_actions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setStore, &[proc_value(p_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25, vec![v_actions.clone()], "")], "setStore")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// binding (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:133#binding (made once)
pub fn p_ao_screen_host_cm_src_index_binding_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_field_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_field_7: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index_binding_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_binding_value"))?);
    } else {
        v_value_1 = p_ds_material_src_Binding_Components_Components_bindingComponents_value(&[], &[])?;
        v_value_2 = p_ValidatorPlugin_validatorPlugin_value(&[], &[])?;
        v_value_3 = p_RequiredPlugin_requiredPlugin_value(&[], &[])?;
        v_r_4 = p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_2.clone(), v_value_3.clone()])])?;
        v_field_5 = arr(vec![declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_4.clone(), declared_value(proc_value(p_GridItemPlugin_GridItemPlugin, vec![], "GridItemPlugin"), p_GridItemPlugin_GridItemPlugin as ProcFn), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)]);
        v_value_6 = p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?;
        v_field_7 = merge_maps(&arr(vec![v_value_6.clone(), obj(vec![("Code", declared_value(export_value(p_ao_screen_host_cm_src_index_CustomWidgetCode, "CustomWidgetCode", "ao_screen_host_cm_src_index_CustomWidgetCode"), p_ao_screen_host_cm_src_index_CustomWidgetCode as ProcFn)), ("CodeSelectable", declared_value(export_value(p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable, "CustomWidgetCodeSelectable", "ao_screen_host_cm_src_index_CustomWidgetCodeSelectable"), p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable as ProcFn))])]))?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index_binding_value"), merge_maps(&arr(vec![v_value_1.clone(), obj(vec![("widgetPlugins", v_field_5.clone()), ("widgets", v_field_7.clone()), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn))])]))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_binding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// t (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:141#t (made once)
pub fn p_ao_screen_host_cm_src_index_t_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index_t_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_t_value"))?);
    } else {
        v_value_1 = p_ao_screen_host_cm_src_index_dicEN_value(&[], &[])?;
        v_r_2 = p_makeTranslator_makeTranslator(&[], &[v_value_1.clone(), crate::lit!("en")])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index_t_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_t_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:139#validate (made once)
pub fn p_ao_screen_host_cm_src_index_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index_validate_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_validate_value"))?);
    } else {
        v_value_1 = p_StandardValidators_standardValidators_value(&[], &[])?;
        v_r_2 = p_Validator_Validator(&[], &[v_value_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index_validate_value"), member(&v_r_2, &crate::lit!("validate"))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// languages (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:86#languages
pub fn p_ao_screen_host_cm_src_index_languages(bound: &[V], args: &[V]) -> R {
    let v_format = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    if truthy(&V::Bool(strict_eq(v_format, &crate::lit!("json")))) {
        v_port_1 = adapters::port("@codemirror/lang-json.json", &[], "json")?;
        v_t_2 = arr(vec![v_port_1.clone()]);
    } else {
        v_t_2 = arr(vec![]);
    }
    v_port_3 = adapters::port("js.items", &[v_t_2.clone()], "")?;
    if truthy(&V::Bool(strict_eq(v_format, &crate::lit!("javascript")))) {
        v_port_4 = adapters::port("@codemirror/lang-javascript.javascript", &[], "javascript")?;
        v_t_5 = arr(vec![v_port_4.clone()]);
    } else {
        v_t_5 = arr(vec![]);
    }
    v_port_6 = adapters::port("js.items", &[v_t_5.clone()], "")?;
    if truthy(&V::Bool(strict_eq(v_format, &crate::lit!("html")))) {
        v_port_7 = adapters::port("@codemirror/lang-html.html", &[], "html")?;
        v_t_8 = arr(vec![v_port_7.clone()]);
    } else {
        v_t_8 = arr(vec![]);
    }
    v_port_9 = adapters::port("js.items", &[v_t_8.clone()], "")?;
    if truthy(&V::Bool(strict_eq(v_format, &crate::lit!("css")))) {
        v_port_10 = adapters::port("@codemirror/lang-css.css", &[], "css")?;
        v_t_11 = arr(vec![v_port_10.clone()]);
    } else {
        v_t_11 = arr(vec![]);
    }
    v_port_12 = adapters::port("js.items", &[v_t_11.clone()], "")?;
    return Ok(concatenate(&[v_port_3.clone(), v_port_6.clone(), v_port_9.clone(), v_port_12.clone()]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:123#ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24
pub fn p_ao_screen_host_cm_src_index_CustomWidgetCodeSelectable_lambda_6_lambda_24(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_formattedValue: V = V::Undef;
    let mut v_caught_3: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_e: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_formattedValue = v_value.clone();
    v_caught_3 = V::Null;
    if truthy(&V::Bool(true)) {
        match adapters::port("js.JSON.parse", &[v_value.clone()], "JSON.parse") { Ok(x) => { v_port_6 = x; } Err(e) => { v_caught_3 = e; } }
        if truthy(&V::Bool(!strict_eq(&v_caught_3, &V::Null))) {
        } else {
            match adapters::port("js.JSON.stringify", &[v_port_6.clone(), V::Undef, n(4.0_f64)], "JSON.stringify") { Ok(x) => { v_port_7 = x; } Err(e) => { v_caught_3 = e; } }
            if truthy(&V::Bool(!strict_eq(&v_caught_3, &V::Null))) {
            } else {
                v_formattedValue = v_port_7.clone();
            }
        }
    }
    if truthy(&V::Bool(!strict_eq(&v_caught_3, &V::Null))) {
        v_e = (if truthy(&V::Bool(strict_eq(&kind_of(&v_caught_3), &crate::lit!("error")))) { get(&v_caught_3, "value")? } else { v_caught_3.clone() });
    }
    return Ok(obj(vec![("value", v_formattedValue.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25 (packages/ao-screen-host-cm/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:146#ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25
pub fn p_ao_screen_host_cm_src_index_Screen_lambda_9_lambda_25(bound: &[V], args: &[V]) -> R {
    let mut v_prev = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_actions = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fn_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_fn_1 = p_storeUpdater_storeUpdater_value(&[], &[])?;
    v_called_2 = call_text(&v_fn_1, &[v_actions.clone()], "fn_1")?;
    v_called_3 = call_text(&v_called_2, &[v_prev.clone()], "called_2")?;
    return Ok(v_called_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dicEN (made once)
/// @origin @ui-schema/ao-screen-host-cm@0.0.0/index.tsx:140#dicEN (made once)
pub fn p_ao_screen_host_cm_src_index_dicEN_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_cm_src_index_dicEN_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_dicEN_value"))?);
    } else {
        v_value_1 = p_en_errors_errors_value(&[], &[])?;
        v_value_2 = p_en_labels_labels_value(&[], &[])?;
        v_value_3 = p_en_formats_formats_value(&[], &[])?;
        v_r_4 = p_createMap_createMap(&[], &[obj(vec![("error", v_value_1.clone()), ("labels", merge_maps(&arr(vec![v_value_2.clone()]))?), ("formats", merge_maps(&arr(vec![v_value_3.clone()]))?)])])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_cm_src_index_dicEN_value"), v_r_4.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_cm_src_index_dicEN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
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
