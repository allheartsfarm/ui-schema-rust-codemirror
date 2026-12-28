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

/// useHighlightStyle (packages/material-code/src/useHighlightStyle/useHighlightStyle.ts)
/// @origin @ui-schema/material-code@0.0.0/useHighlightStyle/useHighlightStyle.ts:6#useHighlightStyle
pub fn p_useHighlightStyle_useHighlightStyle(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_headlineUnderline: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_check_4: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    if truthy(&is_undefined(&v_arg_0)) {
        v_arg_0 = obj(vec![]);
    }
    v_check_1 = destructure(&v_arg_0, &crate::lit!("headlineUnderline"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("headlineUnderline"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_part_2 = V::Bool(true);
    }
    v_headlineUnderline = v_part_2.clone();
    v_port_3 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_4 = destructure(&v_port_3, &crate::lit!("palette"), &V::Null)?;
    v_part_5 = member(&v_port_3, &crate::lit!("palette"))?;
    v_palette = v_part_5.clone();
    v_port_6 = adapters::port("react.useMemo", &[proc_value(p_useHighlightStyle_useHighlightStyle_lambda_15, vec![v_headlineUnderline.clone(), v_palette.clone()], ""), arr(vec![v_headlineUnderline.clone(), member(&v_palette, &crate::lit!("mode"))?, member(&member(&v_palette, &crate::lit!("text"))?, &crate::lit!("secondary"))?, member(&member(&v_palette, &crate::lit!("error"))?, &crate::lit!("main"))?])], "React.useMemo")?;
    return Ok(v_port_6.clone());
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
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_shape: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_components: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_variant: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_styleBorderRadius: V = V::Undef;
    let mut v_borderRadiusTmp: V = V::Undef;
    let mut v_borderRadius: V = V::Undef;
    let mut v_check_13: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_cmEditor: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_cmScroller: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_cmContent: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_styleMap: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    if truthy(&is_undefined(&v_styleOverride)) {
        v_styleOverride = obj(vec![]);
    }
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_part_4 = member(&v_port_1, &crate::lit!("spacing"))?;
    v_spacing = v_part_4.clone();
    v_part_5 = member(&v_port_1, &crate::lit!("shape"))?;
    v_shape = v_part_5.clone();
    v_part_6 = member(&v_port_1, &crate::lit!("components"))?;
    v_components = v_part_6.clone();
    v_t_9 = (*v_customVariant).clone();
    if truthy(&not(&V::Bool(truthy(&v_t_9)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_components, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_components) } }) {
            v_opt_7 = V::Undef;
        } else {
            v_opt_7 = member(&v_components, &crate::lit!("MuiTextField"))?;
        }
        if truthy(&{ let t = V::Bool(strict_eq(&v_opt_7, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_7) } }) {
            v_opt_8 = V::Undef;
        } else {
            v_opt_8 = member(&v_opt_7, &crate::lit!("defaultProps"))?;
        }
        v_t_9 = (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_8, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_8) } }) { V::Undef } else { member(&v_opt_8, &crate::lit!("variant"))? });
    }
    v_variant = (if truthy(&V::Bool(truthy(&v_t_9))) { v_t_9.clone() } else { crate::lit!("standard") });
    if truthy(&{ let t = V::Bool(strict_eq(&v_components, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_components) } }) {
        v_opt_10 = V::Undef;
    } else {
        v_opt_10 = member(&v_components, &crate::lit!("MuiOutlinedInput"))?;
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_opt_10, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_10) } }) {
        v_opt_11 = V::Undef;
    } else {
        v_opt_11 = member(&v_opt_10, &crate::lit!("styleOverrides"))?;
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_opt_11, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_11) } }) {
        v_opt_12 = V::Undef;
    } else {
        v_opt_12 = member(&v_opt_11, &crate::lit!("root"))?;
    }
    v_styleBorderRadius = (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_12, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_12) } }) { V::Undef } else { member(&v_opt_12, &crate::lit!("borderRadius"))? });
    v_borderRadiusTmp = (if truthy(&not(&is_undefined(&v_styleBorderRadius))) { v_styleBorderRadius.clone() } else { member(&v_shape, &crate::lit!("borderRadius"))? });
    v_borderRadius = (if truthy(&V::Bool(strict_eq(&v_variant, &crate::lit!("standard")))) { (if truthy(&V::Bool(strict_eq(&type_of(&v_borderRadiusTmp), &crate::lit!("number")))) { add(&v_borderRadiusTmp, &crate::lit!("px"))? } else { v_borderRadiusTmp.clone() }) } else { n(0.0_f64) });
    v_check_13 = destructure(&v_styleOverride, &crate::lit!("cmEditor"), &crate::lit!("styleOverride"))?;
    v_part_14 = member(&v_styleOverride, &crate::lit!("cmEditor"))?;
    v_cmEditor = v_part_14.clone();
    v_part_15 = member(&v_styleOverride, &crate::lit!("cmScroller"))?;
    v_cmScroller = v_part_15.clone();
    v_part_16 = member(&v_styleOverride, &crate::lit!("cmContent"))?;
    v_cmContent = v_part_16.clone();
    v_port_17 = adapters::port("react.useMemo", &[proc_value(p_useEditorTheme_useEditorTheme_lambda_16, vec![(*v_customStyles).clone(), v_palette.clone(), (*v_dense).clone(), v_spacing.clone()], ""), arr(vec![(*v_customStyles).clone(), (*v_dense).clone(), v_palette.clone(), v_spacing.clone()])], "React.useMemo")?;
    v_styleMap = v_port_17.clone();
    v_port_18 = adapters::port("react.useMemo", &[proc_value(p_useEditorTheme_useEditorTheme_lambda_17, vec![v_styleMap.clone(), v_variant.clone(), v_borderRadius.clone(), v_cmEditor.clone(), (*v_readOnly).clone(), v_cmContent.clone(), v_cmScroller.clone(), v_palette.clone(), v_spacing.clone()], ""), arr(vec![v_palette.clone(), v_spacing.clone(), (*v_readOnly).clone(), v_styleMap.clone(), v_borderRadius.clone(), v_variant.clone(), v_cmEditor.clone(), v_cmScroller.clone(), v_cmContent.clone()])], "React.useMemo")?;
    return Ok(v_port_18.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCode (packages/material-code/src/WidgetCode/WidgetCode.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCode/WidgetCode.tsx:31#WidgetCode
pub fn p_WidgetCode_WidgetCode(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_readOnlyProp: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_CodeMirror: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_extensions: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_barBegin: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_barContent: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_barEnd: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_formatValue: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_CustomCodeBar: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_handleOnChange: V = V::Undef;
    let mut v_opt_20: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_opt_22: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_classNameContent: V = V::Undef;
    let mut v_CodeBarComp: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_showTitle: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_t_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_t_40: V = V::Undef;
    let mut v_called_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("readOnly"))?;
    v_readOnlyProp = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("CodeMirror"))?;
    v_CodeMirror = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("extensions"))?;
    v_extensions = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("barBegin"))?;
    v_barBegin = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("barContent"))?;
    v_barContent = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("barEnd"))?;
    v_barEnd = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("formatValue"))?;
    v_formatValue = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("CodeBar"))?;
    v_CustomCodeBar = v_part_17.clone();
    v_port_18 = adapters::port("react.useCallback", &[proc_value(p_WidgetCode_WidgetCode_lambda_18, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()])], "React.useCallback")?;
    v_handleOnChange = v_port_18.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_20 = V::Undef;
    } else {
        v_called_19 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], true, false, "schema?.getIn")?;
        v_opt_20 = v_called_19.clone();
    }
    v_hideTitle = v_opt_20.clone();
    v_t_23 = v_readOnlyProp.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_23)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_22 = V::Undef;
        } else {
            v_called_21 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], true, false, "schema?.get")?;
            v_opt_22 = v_called_21.clone();
        }
        v_t_23 = v_opt_22.clone();
    }
    v_readOnly = v_t_23.clone();
    v_port_24 = adapters::port("react.useMemo", &[proc_value(p_WidgetCode_WidgetCode_lambda_19, vec![v_showValidity.clone(), v_valid.clone()], ""), arr(vec![v_valid.clone(), v_showValidity.clone()])], "React.useMemo")?;
    v_classNameContent = v_port_24.clone();
    v_CodeBarComp = (if truthy(&V::Bool(truthy(&v_CustomCodeBar))) { v_CustomCodeBar.clone() } else { declared_value(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), p_CodeBar_CodeBar as ProcFn) });
    v_t_25 = (if truthy(&V::Bool(truthy(&v_required))) { v_required.clone() } else { v_formatValue.clone() });
    v_showTitle = (if truthy(&V::Bool(truthy(&v_t_25))) { v_t_25.clone() } else { not(&V::Bool(truthy(&v_hideTitle))) });
    v_port_26 = adapters::port("framework.fragment", &[], "")?;
    if truthy(&V::Bool(truthy(&v_showTitle))) {
        v_port_27 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_28 = adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?;
        v_t_29 = not(&V::Bool(truthy(&v_valid)));
        if truthy(&V::Bool(truthy(&v_hideTitle))) {
            v_t_33 = V::Null;
        } else {
            v_port_30 = adapters::port("framework.fragment", &[], "")?;
            v_port_31 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())])], "")?;
            v_port_32 = adapters::port("framework.element", &[v_port_30.clone(), V::Null, v_port_31.clone(), (if truthy(&V::Bool(truthy(&v_required))) { crate::lit!(" *") } else { V::Null })], "")?;
            v_t_33 = v_port_32.clone();
        }
        if truthy(&V::Bool(truthy(&v_formatValue))) {
            v_port_34 = adapters::port("framework.fragment", &[], "")?;
            v_port_35 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", add(&crate::lit!("formats."), &v_formatValue)?), ("fallback", v_formatValue.clone())])], "")?;
            v_port_36 = adapters::port("framework.element", &[v_port_34.clone(), V::Null, (if truthy(&V::Bool(truthy(&v_hideTitle))) { V::Null } else { crate::lit!(" (") }), v_port_35.clone(), (if truthy(&V::Bool(truthy(&v_hideTitle))) { V::Null } else { crate::lit!(")") })], "")?;
            v_t_37 = v_port_36.clone();
        } else {
            v_t_37 = V::Null;
        }
        v_port_38 = adapters::port("framework.element", &[v_port_28.clone(), obj(vec![("error", (if truthy(&v_t_29) { v_showValidity.clone() } else { v_t_29.clone() }))]), v_t_33.clone(), v_t_37.clone()], "")?;
        v_port_39 = adapters::port("framework.element", &[v_port_27.clone(), obj(vec![("mb", n(0.5_f64))]), v_port_38.clone()], "")?;
        v_t_40 = v_port_39.clone();
    } else {
        v_t_40 = V::Null;
    }
    v_called_41 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?;
    v_port_42 = adapters::port("framework.element", &[v_CodeMirror.clone(), obj(vec![("value", (if truthy(&V::Bool(truthy(&v_value))) { v_value.clone() } else { crate::lit!("") })), ("onChange", (if truthy(&V::Bool(truthy(&v_readOnly))) { V::Undef } else { v_handleOnChange.clone() })), ("extensions", v_extensions.clone()), ("classNameContent", v_classNameContent.clone()), ("dense", v_called_41.clone())])], "")?;
    v_port_43 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_44 = adapters::port("framework.element", &[v_CodeBarComp.clone(), obj(vec![("schema", v_schema.clone()), ("barBegin", v_barBegin.clone()), ("barContent", v_barContent.clone()), ("barEnd", v_barEnd.clone())])], "")?;
    v_port_45 = adapters::port("framework.element", &[v_port_26.clone(), V::Null, v_t_40.clone(), v_port_42.clone(), v_port_43.clone(), v_port_44.clone()], "")?;
    return Ok(v_port_45.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCodeSelectable (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:26#WidgetCodeSelectable
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_readOnlyProp: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_CodeMirror: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_extensions: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_formatValue: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_formatKey: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_valueKey: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_barContent: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_barEnd: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_selectSize: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_onChangeFormat: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_CustomCodeBar: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_handleOnChange: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_handleOnChangeFormat: V = V::Undef;
    let mut v_opt_24: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_opt_26: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_classNameContent: V = V::Undef;
    let mut v_CodeBarComp: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_t_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_opt_42: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_opt_44: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("readOnly"))?;
    v_readOnlyProp = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("CodeMirror"))?;
    v_CodeMirror = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("extensions"))?;
    v_extensions = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("formatValue"))?;
    v_formatValue = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("formatKey"))?;
    v_formatKey = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("valueKey"))?;
    v_valueKey = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("barContent"))?;
    v_barContent = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("barEnd"))?;
    v_barEnd = v_part_17.clone();
    v_part_18 = member(v_arg_0, &crate::lit!("selectSize"))?;
    if truthy(&is_undefined(&v_part_18)) {
        v_part_18 = crate::lit!("small");
    }
    v_selectSize = v_part_18.clone();
    v_part_19 = member(v_arg_0, &crate::lit!("onChangeFormat"))?;
    v_onChangeFormat = v_part_19.clone();
    v_part_20 = member(v_arg_0, &crate::lit!("CodeBar"))?;
    v_CustomCodeBar = v_part_20.clone();
    v_port_21 = adapters::port("react.useCallback", &[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20, vec![v_onChange.clone(), v_storeKeys.clone(), v_valueKey.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_valueKey.clone()])], "React.useCallback")?;
    v_handleOnChange = v_port_21.clone();
    v_port_22 = adapters::port("react.useCallback", &[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21, vec![v_onChangeFormat.clone(), v_onChange.clone(), v_storeKeys.clone(), v_formatKey.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_onChangeFormat.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_formatKey.clone()])], "React.useCallback")?;
    v_handleOnChangeFormat = v_port_22.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_24 = V::Undef;
    } else {
        v_port_23 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema?.getIn")?;
        v_opt_24 = v_port_23.clone();
    }
    v_hideTitle = v_opt_24.clone();
    v_t_27 = v_readOnlyProp.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_27)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_26 = V::Undef;
        } else {
            v_port_25 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema?.get")?;
            v_opt_26 = v_port_25.clone();
        }
        v_t_27 = v_opt_26.clone();
    }
    v_readOnly = v_t_27.clone();
    v_port_28 = adapters::port("react.useMemo", &[proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22, vec![v_showValidity.clone(), v_valid.clone()], ""), arr(vec![v_valid.clone(), v_showValidity.clone()])], "React.useMemo")?;
    v_classNameContent = v_port_28.clone();
    v_CodeBarComp = (if truthy(&V::Bool(truthy(&v_CustomCodeBar))) { v_CustomCodeBar.clone() } else { declared_value(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), p_CodeBar_CodeBar as ProcFn) });
    v_port_29 = adapters::port("framework.fragment", &[], "")?;
    if truthy(&V::Bool(truthy(&v_hideTitle))) {
        v_t_36 = V::Null;
    } else {
        v_port_30 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_31 = adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?;
        v_t_32 = not(&V::Bool(truthy(&v_valid)));
        v_port_33 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())])], "")?;
        v_port_34 = adapters::port("framework.element", &[v_port_31.clone(), obj(vec![("error", (if truthy(&v_t_32) { v_showValidity.clone() } else { v_t_32.clone() }))]), v_port_33.clone(), (if truthy(&V::Bool(truthy(&v_required))) { crate::lit!(" *") } else { V::Null })], "")?;
        v_port_35 = adapters::port("framework.element", &[v_port_30.clone(), obj(vec![("mb", n(0.5_f64))]), v_port_34.clone()], "")?;
        v_t_36 = v_port_35.clone();
    }
    v_port_37 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")])], "schema.getIn")?;
    v_port_38 = adapters::port("framework.element", &[v_CodeMirror.clone(), obj(vec![("value", (if truthy(&V::Bool(truthy(&v_value))) { v_value.clone() } else { crate::lit!("") })), ("onChange", (if truthy(&V::Bool(truthy(&v_readOnly))) { V::Undef } else { v_handleOnChange.clone() })), ("extensions", v_extensions.clone()), ("classNameContent", v_classNameContent.clone()), ("dense", v_port_37.clone())])], "")?;
    v_port_39 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_40 = adapters::port("@mui/material/Select.value.Select", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_42 = V::Undef;
    } else {
        v_port_41 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("format")], "schema?.get")?;
        v_opt_42 = v_port_41.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_opt_42, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_42) } }) {
        v_opt_44 = V::Undef;
    } else {
        v_port_43 = adapters::port("immutable.map", &[v_opt_42.clone(), proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23, vec![], "")], "")?;
        v_opt_44 = v_port_43.clone();
    }
    v_port_45 = adapters::port("framework.element", &[v_port_40.clone(), obj(vec![("onChange", v_handleOnChangeFormat.clone()), ("value", (if truthy(&V::Bool(truthy(&v_formatValue))) { v_formatValue.clone() } else { crate::lit!("") })), ("size", v_selectSize.clone()), ("disabled", v_readOnly.clone())]), v_opt_44.clone()], "")?;
    v_port_46 = adapters::port("framework.element", &[v_CodeBarComp.clone(), obj(vec![("schema", v_schema.clone()), ("barBegin", v_port_45.clone()), ("barContent", v_barContent.clone()), ("barEnd", v_barEnd.clone())])], "")?;
    v_port_47 = adapters::port("framework.element", &[v_port_29.clone(), V::Null, v_t_36.clone(), v_port_38.clone(), v_port_39.clone(), v_port_46.clone()], "")?;
    return Ok(v_port_47.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CodeBar (packages/material-code/src/CodeBar/CodeBar.tsx)
/// @origin @ui-schema/material-code@0.0.0/CodeBar/CodeBar.tsx:17#CodeBar
pub fn p_CodeBar_CodeBar(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_barBegin: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_barContent: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_barEnd: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_spacingTop: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("barBegin"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("barBegin"))?;
    v_barBegin = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("barContent"))?;
    v_barContent = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("barEnd"))?;
    v_barEnd = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("spacingTop"))?;
    if truthy(&is_undefined(&v_part_6)) {
        v_part_6 = n(0.5_f64);
    }
    v_spacingTop = v_part_6.clone();
    v_t_7 = (if truthy(&V::Bool(truthy(&v_barBegin))) { v_barBegin.clone() } else { v_barContent.clone() });
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_t_7))) { v_t_7.clone() } else { v_barEnd.clone() })))) {
        v_port_8 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        if truthy(&V::Bool(truthy(&v_barContent))) {
            v_port_9 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
            v_port_10 = adapters::port("framework.element", &[v_port_9.clone(), obj(vec![("ml", (if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_barBegin))) { v_barContent.clone() } else { v_barBegin.clone() })))) { n(1.0_f64) } else { n(0.0_f64) })), ("mr", (if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_barEnd))) { v_barContent.clone() } else { v_barEnd.clone() })))) { n(1.0_f64) } else { n(0.0_f64) })), ("style", obj(vec![("overflow", crate::lit!("auto"))]))]), (if truthy(&V::Bool(truthy(&v_barContent))) { v_barContent.clone() } else { V::Null })], "")?;
            v_t_11 = v_port_10.clone();
        } else {
            v_t_11 = V::Null;
        }
        v_port_12 = adapters::port("framework.element", &[v_port_8.clone(), obj(vec![("mt", v_spacingTop.clone()), ("style", merge_maps(&arr(vec![(if truthy(&V::Bool(truthy(&v_style))) { v_style.clone() } else { obj(vec![]) }), obj(vec![("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("overflow", crate::lit!("auto"))])]))?)]), (if truthy(&V::Bool(truthy(&v_barBegin))) { v_barBegin.clone() } else { V::Null }), v_t_11.clone(), (if truthy(&V::Bool(truthy(&v_barEnd))) { v_barEnd.clone() } else { V::Null })], "")?;
        v_t_13 = v_port_12.clone();
    } else {
        v_t_13 = V::Null;
    }
    return Ok(v_t_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useHighlightStyle_useHighlightStyle_lambda_15 (packages/material-code/src/useHighlightStyle/useHighlightStyle.ts)
/// @origin @ui-schema/material-code@0.0.0/useHighlightStyle/useHighlightStyle.ts:14#useHighlightStyle_useHighlightStyle_lambda_15
pub fn p_useHighlightStyle_useHighlightStyle_lambda_15(bound: &[V], args: &[V]) -> R {
    let mut v_headlineUnderline = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_palette = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_field_14: V = V::Undef;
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
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_item_41: V = V::Undef;
    let mut v_item_42: V = V::Undef;
    let mut v_item_43: V = V::Undef;
    let mut v_item_44: V = V::Undef;
    let mut v_item_45: V = V::Undef;
    let mut v_item_46: V = V::Undef;
    let mut v_item_47: V = V::Undef;
    let mut v_item_48: V = V::Undef;
    let mut v_item_49: V = V::Undef;
    let mut v_item_50: V = V::Undef;
    let mut v_item_51: V = V::Undef;
    let mut v_item_52: V = V::Undef;
    let mut v_item_53: V = V::Undef;
    let mut v_item_54: V = V::Undef;
    let mut v_item_55: V = V::Undef;
    let mut v_item_56: V = V::Undef;
    let mut v_item_57: V = V::Undef;
    let mut v_item_58: V = V::Undef;
    let mut v_item_59: V = V::Undef;
    let mut v_item_60: V = V::Undef;
    let mut v_item_61: V = V::Undef;
    let mut v_item_62: V = V::Undef;
    let mut v_item_63: V = V::Undef;
    let mut v_port_64: V = V::Undef;
    v_port_1 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_2 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_3 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_4 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_5 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_6 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_7 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_8 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_9 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_10 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_11 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_12 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_13 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_field_14 = arr(vec![member(&v_port_8, &crate::lit!("atom"))?, member(&v_port_9, &crate::lit!("bool"))?, member(&v_port_10, &crate::lit!("null"))?, member(&v_port_11, &crate::lit!("url"))?, member(&v_port_12, &crate::lit!("contentSeparator"))?, member(&v_port_13, &crate::lit!("labelName"))?]);
    v_port_15 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_16 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_17 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_18 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_19 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_20 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_21 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_22 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_23 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_24 = adapters::port("@lezer/highlight.tags.special", &[member(&v_port_23, &crate::lit!("string"))?], "tags.special")?;
    v_port_25 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_26 = adapters::port("@lezer/highlight.tags.definition", &[member(&v_port_25, &crate::lit!("variableName"))?], "tags.definition")?;
    v_port_27 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_28 = adapters::port("@lezer/highlight.tags.special", &[member(&v_port_27, &crate::lit!("variableName"))?], "tags.special")?;
    v_port_29 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_30 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_31 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_32 = adapters::port("@lezer/highlight.tags.local", &[member(&v_port_31, &crate::lit!("variableName"))?], "tags.local")?;
    v_port_33 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_34 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_35 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_36 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_37 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_38 = adapters::port("@lezer/highlight.tags.definition", &[member(&v_port_37, &crate::lit!("propertyName"))?], "tags.definition")?;
    v_port_39 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_port_40 = adapters::port("@lezer/highlight.value.tags", &[], "")?;
    v_item_41 = obj(vec![("tag", member(&v_port_1, &crate::lit!("link"))?), ("textDecoration", crate::lit!("underline"))]);
    v_item_42 = merge_maps(&arr(vec![obj(vec![("tag", member(&v_port_2, &crate::lit!("heading"))?)]), (if truthy(&V::Bool(truthy(&v_headlineUnderline))) { obj(vec![("textDecoration", crate::lit!("underline"))]) } else { obj(vec![]) }), obj(vec![("fontWeight", crate::lit!("bold"))])]))?;
    v_item_43 = obj(vec![("tag", member(&v_port_3, &crate::lit!("meta"))?), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#43978b") } else { crate::lit!("#2a719b") }))]);
    v_item_44 = obj(vec![("tag", member(&v_port_4, &crate::lit!("emphasis"))?), ("fontStyle", crate::lit!("italic"))]);
    v_item_45 = obj(vec![("tag", member(&v_port_5, &crate::lit!("strong"))?), ("fontWeight", crate::lit!("bold"))]);
    v_item_46 = obj(vec![("tag", member(&v_port_6, &crate::lit!("strikethrough"))?), ("textDecoration", crate::lit!("line-through"))]);
    v_item_47 = obj(vec![("tag", member(&v_port_7, &crate::lit!("keyword"))?), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#f746ec") } else { crate::lit!("#8e0b99") }))]);
    v_item_48 = obj(vec![("tag", v_field_14.clone()), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#978ed3") } else { crate::lit!("#121cb1") }))]);
    v_item_49 = obj(vec![("tag", arr(vec![member(&v_port_15, &crate::lit!("literal"))?])), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#2da273") } else { crate::lit!("#116644") }))]);
    v_item_50 = obj(vec![("tag", arr(vec![member(&v_port_16, &crate::lit!("inserted"))?])), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#1a9544") } else { crate::lit!("#068248") }))]);
    v_item_51 = obj(vec![("tag", arr(vec![member(&v_port_17, &crate::lit!("deleted"))?])), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#d22c2c") } else { crate::lit!("#aa1111") }))]);
    v_item_52 = obj(vec![("tag", arr(vec![member(&v_port_18, &crate::lit!("brace"))?])), ("color", member(&member(&v_palette, &crate::lit!("text"))?, &crate::lit!("secondary"))?)]);
    v_item_53 = obj(vec![("tag", arr(vec![member(&v_port_19, &crate::lit!("bracket"))?])), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#4b88d7") } else { crate::lit!("#0d64d5") }))]);
    v_item_54 = obj(vec![("tag", arr(vec![member(&v_port_20, &crate::lit!("string"))?])), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#83ca69") } else { crate::lit!("#08822c") }))]);
    v_item_55 = obj(vec![("tag", arr(vec![member(&v_port_21, &crate::lit!("regexp"))?, member(&v_port_22, &crate::lit!("escape"))?, v_port_24.clone()])), ("color", crate::lit!("#ee4400"))]);
    v_item_56 = obj(vec![("tag", arr(vec![v_port_26.clone(), v_port_28.clone(), member(&v_port_29, &crate::lit!("variableName"))?, member(&v_port_30, &crate::lit!("attributeName"))?])), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#5279ec") } else { crate::lit!("#255fb9") }))]);
    v_item_57 = obj(vec![("tag", v_port_32.clone()), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#8e6bdf") } else { crate::lit!("#6b38e1") }))]);
    v_item_58 = obj(vec![("tag", arr(vec![member(&v_port_33, &crate::lit!("typeName"))?, member(&v_port_34, &crate::lit!("namespace"))?])), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#ec4837") } else { crate::lit!("#b7382b") }))]);
    v_item_59 = obj(vec![("tag", member(&v_port_35, &crate::lit!("className"))?), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#3c8b9b") } else { crate::lit!("#116677") }))]);
    v_item_60 = obj(vec![("tag", arr(vec![member(&v_port_36, &crate::lit!("macroName"))?])), ("color", crate::lit!("#225566"))]);
    v_item_61 = obj(vec![("tag", v_port_38.clone()), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#2981df") } else { crate::lit!("#0000cc") }))]);
    v_item_62 = obj(vec![("tag", member(&v_port_39, &crate::lit!("comment"))?), ("color", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark")))) { crate::lit!("#738284") } else { crate::lit!("#6b7677") }))]);
    v_item_63 = obj(vec![("tag", member(&v_port_40, &crate::lit!("invalid"))?), ("color", member(&member(&v_palette, &crate::lit!("error"))?, &crate::lit!("main"))?)]);
    v_port_64 = adapters::port("@codemirror/language.HighlightStyle.define", &[arr(vec![v_item_41.clone(), v_item_42.clone(), v_item_43.clone(), v_item_44.clone(), v_item_45.clone(), v_item_46.clone(), v_item_47.clone(), v_item_48.clone(), v_item_49.clone(), v_item_50.clone(), v_item_51.clone(), v_item_52.clone(), v_item_53.clone(), v_item_54.clone(), v_item_55.clone(), v_item_56.clone(), v_item_57.clone(), v_item_58.clone(), v_item_59.clone(), v_item_60.clone(), v_item_61.clone(), v_item_62.clone(), v_item_63.clone()])], "HighlightStyle.define")?;
    return Ok(v_port_64.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useEditorTheme_useEditorTheme_lambda_16 (packages/material-code/src/useEditorTheme/useEditorTheme.ts)
/// @origin @ui-schema/material-code@0.0.0/useEditorTheme/useEditorTheme.ts:54#useEditorTheme_useEditorTheme_lambda_16
pub fn p_useEditorTheme_useEditorTheme_lambda_16(bound: &[V], args: &[V]) -> R {
    let mut v_customStyles = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_palette = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_dense = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_spacing = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_t_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_field_23: V = V::Undef;
    let mut v_field_24: V = V::Undef;
    v_t_1 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("textColor"))? });
    v_t_2 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("caretColor"))? });
    v_t_3 = (if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("textColor"))? }) });
    v_t_4 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("dropInCaretColor"))? });
    v_t_5 = (if truthy(&V::Bool(truthy(&v_t_4))) { v_t_4.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("caretColor"))? }) });
    v_t_6 = (if truthy(&V::Bool(truthy(&v_t_5))) { v_t_5.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("textColor"))? }) });
    v_t_7 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("headlineColor"))? });
    v_t_8 = (if truthy(&V::Bool(truthy(&v_t_7))) { v_t_7.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("textColor"))? }) });
    v_t_9 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("backgroundColor"))? });
    if truthy(&V::Bool(truthy(&v_dense))) {
        v_t_10 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("lineHeightDense"))? });
        v_t_12 = (if truthy(&V::Bool(truthy(&v_t_10))) { v_t_10.clone() } else { crate::lit!("1.3em") });
    } else {
        v_t_11 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("lineHeight"))? });
        v_t_12 = (if truthy(&V::Bool(truthy(&v_t_11))) { v_t_11.clone() } else { crate::lit!("1.43125em") });
    }
    if truthy(&V::Bool(truthy(&v_dense))) {
        v_t_14 = n(0.0_f64);
    } else {
        v_called_13 = call_text(&v_spacing, &[n(0.5_f64)], "spacing")?;
        v_t_14 = add(&v_called_13, &crate::lit!(" 0"))?;
    }
    if truthy(&V::Bool(strict_eq(&type_of(&(if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("paddingBottom"))? })), &crate::lit!("number")))) {
        v_t_18 = add(&(if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("paddingBottom"))? }), &crate::lit!("px"))?;
    } else {
        if truthy(&V::Bool(strict_eq(&type_of(&(if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("paddingBottom"))? })), &crate::lit!("string")))) {
            v_t_17 = add(&(if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("paddingBottom"))? }), &crate::lit!("px"))?;
        } else {
            if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("paddingBottom"))? })))) {
                v_called_15 = call_text(&v_spacing, &[n(8.0_f64)], "spacing")?;
                v_t_16 = v_called_15.clone();
            } else {
                v_t_16 = V::Undef;
            }
            v_t_17 = v_t_16.clone();
        }
        v_t_18 = v_t_17.clone();
    }
    v_t_19 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("selectionMatch"))? });
    v_t_20 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("activeLineGutter"))? });
    v_t_21 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("activeLine"))? });
    v_t_22 = (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("activeSelection"))? });
    v_field_23 = (if truthy(&V::Bool(truthy(&v_t_22))) { v_t_22.clone() } else { (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("light")))) { member(&member(&v_palette, &crate::lit!("info"))?, &crate::lit!("light"))? } else { member(&member(&v_palette, &crate::lit!("info"))?, &crate::lit!("dark"))? }) });
    v_field_24 = (if truthy(&V::Bool(strict_eq(&(if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("width"))? }), &V::Null))) { V::Null } else { (if truthy(&is_undefined(&(if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("width"))? }))) { crate::lit!("100%") } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("width"))? }) }) });
    return Ok(obj(vec![("fontSize", (if truthy(&{ let t = V::Bool(strict_eq(&v_customStyles, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_customStyles) } }) { V::Undef } else { member(&v_customStyles, &crate::lit!("fontSize"))? })), ("textColor", (if truthy(&V::Bool(truthy(&v_t_1))) { v_t_1.clone() } else { member(&member(&v_palette, &crate::lit!("text"))?, &crate::lit!("primary"))? })), ("caretColor", (if truthy(&V::Bool(truthy(&v_t_3))) { v_t_3.clone() } else { member(&member(&v_palette, &crate::lit!("text"))?, &crate::lit!("primary"))? })), ("dropInCaretColor", (if truthy(&V::Bool(truthy(&v_t_6))) { v_t_6.clone() } else { member(&member(&v_palette, &crate::lit!("text"))?, &crate::lit!("primary"))? })), ("headlineColor", (if truthy(&V::Bool(truthy(&v_t_8))) { v_t_8.clone() } else { member(&member(&v_palette, &crate::lit!("text"))?, &crate::lit!("primary"))? })), ("backgroundColor", (if truthy(&V::Bool(truthy(&v_t_9))) { v_t_9.clone() } else { member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))? })), ("lineHeight", v_t_12.clone()), ("linePadding", (if truthy(&V::Bool(truthy(&v_dense))) { crate::lit!("0 2px 0 4px") } else { crate::lit!("0px 3px 0px 4px") })), ("contentPadding", v_t_14.clone()), ("contentPaddingBottom", v_t_18.clone()), ("borderDefault", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("light")))) { crate::lit!("rgba(0, 0, 0, 0.23)") } else { crate::lit!("rgba(255, 255, 255, 0.23)") })), ("borderFocused", member(&member(&v_palette, &crate::lit!("primary"))?, &crate::lit!("main"))?), ("borderInvalid", member(&member(&v_palette, &crate::lit!("error"))?, &crate::lit!("main"))?), ("selectionMatch", (if truthy(&V::Bool(truthy(&v_t_19))) { v_t_19.clone() } else { crate::lit!("#ae38a782") })), ("activeLineGutter", (if truthy(&V::Bool(truthy(&v_t_20))) { v_t_20.clone() } else { member(&v_palette, &crate::lit!("divider"))? })), ("activeLine", (if truthy(&V::Bool(truthy(&v_t_21))) { v_t_21.clone() } else { member(&v_palette, &crate::lit!("divider"))? })), ("activeSelection", v_field_23.clone()), ("width", v_field_24.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useEditorTheme_useEditorTheme_lambda_17 (packages/material-code/src/useEditorTheme/useEditorTheme.ts)
/// @origin @ui-schema/material-code@0.0.0/useEditorTheme/useEditorTheme.ts:84#useEditorTheme_useEditorTheme_lambda_17
pub fn p_useEditorTheme_useEditorTheme_lambda_17(bound: &[V], args: &[V]) -> R {
    let mut v_styleMap = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_variant = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_borderRadius = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_cmEditor = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_readOnly = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_cmContent = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_cmScroller = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 6) };
    let mut v_palette = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 7) };
    let mut v_spacing = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 8) };
    let mut v_field_1: V = V::Undef;
    let mut v_field_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_field_4: V = V::Undef;
    let mut v_field_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_field_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_field_1 = merge_maps(&arr(vec![(if truthy(&V::Bool(truthy(&member(&v_styleMap, &crate::lit!("fontSize"))?))) { obj(vec![("fontSize", member(&v_styleMap, &crate::lit!("fontSize"))?)]) } else { obj(vec![]) }), obj(vec![("color", member(&v_styleMap, &crate::lit!("textColor"))?), ("caretColor", member(&v_styleMap, &crate::lit!("caretColor"))?), ("backgroundColor", member(&v_styleMap, &crate::lit!("backgroundColor"))?)]), (if truthy(&{ let t = is_undefined(&member(&v_styleMap, &crate::lit!("width"))?); if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_styleMap, &crate::lit!("width"))?, &V::Null)) } }) { obj(vec![]) } else { obj(vec![("width", member(&v_styleMap, &crate::lit!("width"))?)]) })]))?;
    v_field_2 = merge_maps(&arr(vec![obj(vec![("outline", add(&crate::lit!("1px solid "), &(if truthy(&V::Bool(strict_eq(&v_variant, &crate::lit!("standard")))) { member(&v_styleMap, &crate::lit!("borderDefault"))? } else { crate::lit!("transparent") }))?), ("borderRadius", v_borderRadius.clone())]), (if truthy(&V::Bool(truthy(&v_cmEditor))) { v_cmEditor.clone() } else { obj(vec![]) })]))?;
    v_t_3 = V::Bool(!strict_eq(&v_variant, &crate::lit!("standard")));
    v_field_4 = merge_maps(&arr(vec![obj(vec![("caretColor", member(&v_styleMap, &crate::lit!("caretColor"))?), ("lineHeight", member(&v_styleMap, &crate::lit!("lineHeight"))?)]), (if truthy(&V::Bool(truthy(&member(&v_styleMap, &crate::lit!("contentPaddingBottom"))?))) { obj(vec![("paddingTop", member(&v_styleMap, &crate::lit!("contentPadding"))?), ("paddingBottom", member(&v_styleMap, &crate::lit!("contentPaddingBottom"))?)]) } else { obj(vec![("padding", member(&v_styleMap, &crate::lit!("contentPadding"))?)]) }), (if truthy(&V::Bool(truthy(&v_cmContent))) { v_cmContent.clone() } else { obj(vec![]) })]))?;
    v_field_5 = obj(vec![("backgroundColor", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("default"))?), ("color", member(&member(&v_palette, &crate::lit!("text"))?, &crate::lit!("secondary"))?), ("border", crate::lit!("none")), ("borderTopLeftRadius", v_borderRadius.clone()), ("borderBottomLeftRadius", v_borderRadius.clone())]);
    v_called_6 = call_text(&v_spacing, &[n(1.0_f64)], "spacing")?;
    v_called_7 = call_text(&v_spacing, &[n(0.5_f64)], "spacing")?;
    v_field_8 = obj(vec![("padding", add(&crate::lit!("0 "), &v_called_7)?), ("backgroundColor", (if truthy(&V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("light")))) { member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("default"))? } else { member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))? })), ("borderColor", member(&v_palette, &crate::lit!("divider"))?), ("color", member(&member(&v_palette, &crate::lit!("primary"))?, &crate::lit!("main"))?)]);
    v_port_9 = adapters::port("@codemirror/view.EditorView.theme", &[merge_maps(&arr(vec![obj(vec![("&", v_field_1.clone()), ("&.cm-editor", v_field_2.clone())]), (if truthy(&V::Bool(truthy(&(if truthy(&v_t_3) { v_t_3.clone() } else { v_readOnly.clone() })))) { obj(vec![]) } else { obj(vec![("&.cm-editor:hover", obj(vec![("outline", add(&crate::lit!("1px solid "), &member(&v_styleMap, &crate::lit!("textColor"))?)?)]))]) }), (if truthy(&V::Bool(strict_eq(&v_variant, &crate::lit!("standard")))) { obj(vec![("&.cm-editor.invalid", obj(vec![("outline", add(&crate::lit!("1px solid "), &member(&v_styleMap, &crate::lit!("borderInvalid"))?)?)])), ("&.cm-editor.cm-focused", obj(vec![("outline", add(&crate::lit!("2px solid "), &member(&v_styleMap, &crate::lit!("borderFocused"))?)?)])), ("&.cm-editor.cm-focused.invalid", obj(vec![("outline", add(&crate::lit!("2px solid "), &member(&v_styleMap, &crate::lit!("borderInvalid"))?)?)]))]) } else { (if truthy(&V::Bool(strict_eq(&v_variant, &crate::lit!("embed")))) { obj(vec![("&.cm-editor.invalid", obj(vec![("outline", add(&crate::lit!("1px solid "), &member(&v_styleMap, &crate::lit!("borderInvalid"))?)?)])), ("&.cm-editor.cm-focused", obj(vec![("outline", n(0.0_f64))])), ("&.cm-editor.cm-focused.invalid", obj(vec![("outline", add(&crate::lit!("2px solid "), &member(&v_styleMap, &crate::lit!("borderInvalid"))?)?)]))]) } else { obj(vec![]) }) }), obj(vec![("& .cm-content", v_field_4.clone()), ("& .cm-cursor, & .cm-dropCursor", obj(vec![("borderLeftColor", member(&v_styleMap, &crate::lit!("dropInCaretColor"))?)])), ("& .cm-scroller", merge_maps(&arr(vec![obj(vec![("lineHeight", member(&v_styleMap, &crate::lit!("lineHeight"))?)]), (if truthy(&V::Bool(truthy(&v_cmScroller))) { v_cmScroller.clone() } else { obj(vec![]) })]))?), ("&.cm-focused .cm-cursor", obj(vec![("borderLeftColor", member(&v_styleMap, &crate::lit!("caretColor"))?)])), ("&.cm-editor .cm-line", obj(vec![("padding", member(&v_styleMap, &crate::lit!("linePadding"))?)])), ("&.cm-editor.cm-focused .cm-activeLine", obj(vec![("backgroundColor", member(&v_styleMap, &crate::lit!("activeLine"))?)])), ("&.cm-editor .cm-activeLine", obj(vec![("backgroundColor", crate::lit!("transparent"))])), ("&.cm-editor .cm-selectionMatch", obj(vec![("backgroundColor", member(&v_styleMap, &crate::lit!("selectionMatch"))?)])), ("&.cm-editor.cm-focused .cm-gutterElement.cm-activeLineGutter", obj(vec![("backgroundColor", member(&v_styleMap, &crate::lit!("activeLineGutter"))?)])), ("& .cm-gutterElement.cm-activeLineGutter", obj(vec![("backgroundColor", crate::lit!("transparent"))])), ("&.cm-focused .cm-selectionBackground, & ::selection", obj(vec![("backgroundColor", member(&v_styleMap, &crate::lit!("activeSelection"))?)])), ("& .cm-gutters", v_field_5.clone()), ("& .cm-gutters .cm-lineNumbers .cm-gutterElement", obj(vec![("paddingLeft", v_called_6.clone())])), ("&.cm-editor .cm-foldPlaceholder", v_field_8.clone())])]))?, obj(vec![("dark", V::Bool(strict_eq(&member(&v_palette, &crate::lit!("mode"))?, &crate::lit!("dark"))))])], "EditorView.theme")?;
    return Ok(v_port_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCode_WidgetCode_lambda_18 (packages/material-code/src/WidgetCode/WidgetCode.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCode/WidgetCode.tsx:42#WidgetCode_WidgetCode_lambda_18
pub fn p_WidgetCode_WidgetCode_lambda_18(bound: &[V], args: &[V]) -> R {
    let mut v_update = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_newValue = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_r_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(truthy(&member(&v_update, &crate::lit!("docChanged"))?))); if truthy(&t) { t } else { not(&V::Bool(strict_eq(&type_of(&v_newValue), &crate::lit!("string")))) } }) {
        return Ok(V::Undef);
    } else {
        v_r_1 = p_isRemoteChange_isRemoteChange(&[], &[v_update.clone()])?;
        if truthy(&V::Bool(truthy(&v_r_1))) {
            return Ok(V::Undef);
        } else {
            v_called_2 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj(vec![("value", v_newValue.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCode_WidgetCode_lambda_19 (packages/material-code/src/WidgetCode/WidgetCode.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCode/WidgetCode.tsx:65#WidgetCode_WidgetCode_lambda_19
pub fn p_WidgetCode_WidgetCode_lambda_19(bound: &[V], args: &[V]) -> R {
    let mut v_showValidity = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_valid = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_t_1: V = V::Undef;
    v_t_1 = not(&V::Bool(truthy(&v_showValidity)));
    return Ok((if truthy(&V::Bool(truthy(&(if truthy(&v_t_1) { v_t_1.clone() } else { v_valid.clone() })))) { V::Undef } else { crate::lit!("invalid") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_20 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:40#WidgetCodeSelectable_WidgetCodeSelectable_lambda_20
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20(bound: &[V], args: &[V]) -> R {
    let mut v_update = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_newValue = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_valueKey = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_r_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(truthy(&member(&v_update, &crate::lit!("docChanged"))?))); if truthy(&t) { t } else { not(&V::Bool(strict_eq(&type_of(&v_newValue), &crate::lit!("string")))) } }) {
        return Ok(V::Undef);
    } else {
        v_r_1 = p_isRemoteChange_isRemoteChange(&[], &[v_update.clone()])?;
        if truthy(&V::Bool(truthy(&v_r_1))) {
            return Ok(V::Undef);
        } else {
            v_port_3 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_valueKey.clone()], "storeKeys.push")?;
            v_called_2 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_port_3.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj(vec![("value", v_newValue.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_21 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:59#WidgetCodeSelectable_WidgetCodeSelectable_lambda_21
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChangeFormat = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_formatKey = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_schema = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_required = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_called_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    if truthy(&V::Bool(truthy(&v_onChangeFormat))) {
        v_called_1 = call_text(&v_onChangeFormat, &[member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?], "onChangeFormat")?;
    }
    v_port_3 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_formatKey.clone()], "storeKeys.push")?;
    v_called_2 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_port_3.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj(vec![("value", member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?)])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_22 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:79#WidgetCodeSelectable_WidgetCodeSelectable_lambda_22
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22(bound: &[V], args: &[V]) -> R {
    let mut v_showValidity = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_valid = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_t_1: V = V::Undef;
    v_t_1 = not(&V::Bool(truthy(&v_showValidity)));
    return Ok((if truthy(&V::Bool(truthy(&(if truthy(&v_t_1) { v_t_1.clone() } else { v_valid.clone() })))) { V::Undef } else { crate::lit!("invalid") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_23 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:112#WidgetCodeSelectable_WidgetCodeSelectable_lambda_23
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23(bound: &[V], args: &[V]) -> R {
    let v_f = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/MenuItem.value.MenuItem", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", add(&crate::lit!("formats."), v_f)?), ("fallback", (*v_f).clone())])], "")?;
    v_port_3 = adapters::port("framework.element", &[v_port_1.clone(), obj(vec![("key", (*v_f).clone()), ("value", (*v_f).clone()), ("dense", V::Bool(true))]), v_port_2.clone()], "")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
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
