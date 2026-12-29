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
    return Ok((adapters::derived(&[proc_value(p_useHighlightStyle_useHighlightStyle_lambda_15, vec![v_headlineUnderline.clone(), v_palette.clone()], ""), arr(vec![v_headlineUnderline.clone(), member_lit(&*v_palette, "mode")?, member_lit(&member_lit(&*v_palette, "text")?, "secondary")?, member_lit(&member_lit(&*v_palette, "error")?, "main")?])]) /* state.derived */?));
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
    return Ok((adapters::derived(&[proc_value(p_useEditorTheme_useEditorTheme_lambda_17, vec![v_styleMap.clone(), v_variant.clone(), v_borderRadius.clone(), v_cmEditor.clone(), (*v_readOnly).clone(), v_cmContent.clone(), v_cmScroller.clone(), v_palette.clone(), v_spacing.clone()], ""), arr(vec![v_palette.clone(), v_spacing.clone(), (*v_readOnly).clone(), v_styleMap.clone(), v_borderRadius.clone(), v_variant.clone(), v_cmEditor.clone(), v_cmScroller.clone(), v_cmContent.clone()])]) /* state.derived */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetCode (packages/material-code/src/WidgetCode/WidgetCode.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCode/WidgetCode.tsx:31#WidgetCode
pub fn p_WidgetCode_WidgetCode(bound: &[V], args: &[V]) -> R {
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
    let mut v_CodeBarComp = crate::rt::Lv::of((if (truthy(&*v_CustomCodeBar)) { v_CustomCodeBar.clone() } else { declared_value(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), p_CodeBar_CodeBar as ProcFn) }));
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

/// WidgetCodeSelectable (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:26#WidgetCodeSelectable
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable(bound: &[V], args: &[V]) -> R {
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
    let mut v_CodeBarComp = crate::rt::Lv::of((if (truthy(&*v_CustomCodeBar)) { v_CustomCodeBar.clone() } else { declared_value(proc_value(p_CodeBar_CodeBar, vec![], "CodeBar"), p_CodeBar_CodeBar as ProcFn) }));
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
        crate::rt::put_v(&mut *v_opt_44, (adapters::lib_method("immutable.map", &[v_opt_42.clone(), proc_value(p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23, vec![], "")], "")?));
    }
    let mut v_port_45 = crate::rt::Lv::of(adapters::element(v_port_40.clone(), &[("onChange", v_handleOnChangeFormat.clone()), ("value", (if (truthy(&*v_formatValue)) { v_formatValue.clone() } else { crate::lit!("") })), ("size", v_selectSize.clone()), ("disabled", v_readOnly.clone())], &[v_opt_44.clone()], "")?);
    let mut v_port_46 = crate::rt::Lv::of(adapters::element(v_CodeBarComp.clone(), &[("schema", v_schema.clone()), ("barBegin", v_port_45.clone()), ("barContent", v_barContent.clone()), ("barEnd", v_barEnd.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_29.clone(), V::Null, v_t_36.clone(), v_port_38.clone(), v_port_39.clone(), v_port_46.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CodeBar (packages/material-code/src/CodeBar/CodeBar.tsx)
/// @origin @ui-schema/material-code@0.0.0/CodeBar/CodeBar.tsx:17#CodeBar
pub fn p_CodeBar_CodeBar(bound: &[V], args: &[V]) -> R {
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

/// useHighlightStyle_useHighlightStyle_lambda_15 (packages/material-code/src/useHighlightStyle/useHighlightStyle.ts)
/// @origin @ui-schema/material-code@0.0.0/useHighlightStyle/useHighlightStyle.ts:14#useHighlightStyle_useHighlightStyle_lambda_15
pub fn p_useHighlightStyle_useHighlightStyle_lambda_15(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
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

/// useEditorTheme_useEditorTheme_lambda_17 (packages/material-code/src/useEditorTheme/useEditorTheme.ts)
/// @origin @ui-schema/material-code@0.0.0/useEditorTheme/useEditorTheme.ts:84#useEditorTheme_useEditorTheme_lambda_17
pub fn p_useEditorTheme_useEditorTheme_lambda_17(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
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

/// WidgetCodeSelectable_WidgetCodeSelectable_lambda_23 (packages/material-code/src/WidgetCodeSelectable/WidgetCodeSelectable.tsx)
/// @origin @ui-schema/material-code@0.0.0/WidgetCodeSelectable/WidgetCodeSelectable.tsx:112#WidgetCodeSelectable_WidgetCodeSelectable_lambda_23
pub fn p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23(bound: &[V], args: &[V]) -> R {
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
