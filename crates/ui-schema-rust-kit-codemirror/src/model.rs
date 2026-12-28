// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host-cm@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;

/// useCodeMirror (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:13#useCodeMirror
pub fn p_useCodeMirror_useCodeMirror(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_extensions: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_containerRef: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onExternalChange: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_onViewLifecycle: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_editorRef: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_onChangeRef: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_onExternalChangeRef: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_onViewLifecycleRef: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_lastValueRef: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_readOnlyCompartment: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_extensionCompartment: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_editable: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onChange"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("value"))?;
    if truthy(&is_undefined(&v_part_3)) {
        v_part_3 = crate::lit!("");
    }
    v_value = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("extensions"))?;
    v_extensions = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("containerRef"))?;
    v_containerRef = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("onExternalChange"))?;
    if truthy(&is_undefined(&v_part_6)) {
        v_part_6 = declared_value(proc_value(p_createEditorView_replaceWholeDoc, vec![], "replaceWholeDoc"), p_createEditorView_replaceWholeDoc as ProcFn);
    }
    v_onExternalChange = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("onViewLifecycle"))?;
    v_onViewLifecycle = v_part_7.clone();
    v_port_8 = adapters::port("react.useRef", &[V::Null], "useRef")?;
    v_editorRef = v_port_8.clone();
    v_port_9 = adapters::port("react.useRef", &[v_onChange.clone()], "useRef")?;
    v_onChangeRef = v_port_9.clone();
    v_port_10 = adapters::port("react.useRef", &[v_onExternalChange.clone()], "useRef")?;
    v_onExternalChangeRef = v_port_10.clone();
    v_port_11 = adapters::port("react.useRef", &[v_onViewLifecycle.clone()], "useRef")?;
    v_onViewLifecycleRef = v_port_11.clone();
    let _ = put(&v_onChangeRef, &crate::lit!("current"), v_onChange.clone()).map(|_| V::Null)?;
    let _ = put(&v_onExternalChangeRef, &crate::lit!("current"), v_onExternalChange.clone()).map(|_| V::Null)?;
    let _ = put(&v_onViewLifecycleRef, &crate::lit!("current"), v_onViewLifecycle.clone()).map(|_| V::Null)?;
    v_port_12 = adapters::port("react.useRef", &[v_value.clone()], "useRef")?;
    v_lastValueRef = v_port_12.clone();
    v_port_13 = adapters::port("@codemirror/state.new.Compartment", &[], "")?;
    v_port_14 = adapters::port("react.useRef", &[v_port_13.clone()], "useRef")?;
    v_readOnlyCompartment = v_port_14.clone();
    v_port_15 = adapters::port("@codemirror/state.new.Compartment", &[], "")?;
    v_port_16 = adapters::port("react.useRef", &[v_port_15.clone()], "useRef")?;
    v_extensionCompartment = v_port_16.clone();
    v_port_17 = adapters::port("react.useLayoutEffect", &[proc_value(p_useCodeMirror_useCodeMirror_lambda_10, vec![v_lastValueRef.clone(), v_extensionCompartment.clone(), v_extensions.clone(), v_readOnlyCompartment.clone(), v_onChangeRef.clone(), v_containerRef.clone(), v_editorRef.clone(), v_onViewLifecycleRef.clone()], ""), arr(vec![v_containerRef.clone()])], "useLayoutEffect")?;
    v_editable = V::Bool(truthy(&v_onChange));
    v_port_18 = adapters::port("react.useLayoutEffect", &[proc_value(p_useCodeMirror_useCodeMirror_lambda_11, vec![v_editorRef.clone(), v_readOnlyCompartment.clone(), v_editable.clone()], ""), arr(vec![v_editable.clone()])], "useLayoutEffect")?;
    v_port_19 = adapters::port("react.useLayoutEffect", &[proc_value(p_useCodeMirror_useCodeMirror_lambda_12, vec![v_editorRef.clone(), v_extensionCompartment.clone(), v_extensions.clone()], ""), arr(vec![v_extensions.clone()])], "useLayoutEffect")?;
    v_port_20 = adapters::port("react.useLayoutEffect", &[proc_value(p_useCodeMirror_useCodeMirror_lambda_13, vec![v_editorRef.clone(), v_lastValueRef.clone(), v_value.clone(), v_onExternalChangeRef.clone()], ""), arr(vec![v_value.clone()])], "useLayoutEffect")?;
    return Ok(arr(vec![v_editorRef.clone(), member(&v_extensionCompartment, &crate::lit!("current"))?]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useExtension (packages/kit-codemirror/src/useExtension/useExtension.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useExtension/useExtension.ts:8#useExtension
pub fn p_useExtension_useExtension(bound: &[V], args: &[V]) -> R {
    let v_setupExtension = args.get(0).unwrap_or(&V::Undef);
    let v_editorRef = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_configuredRef: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_compartmentRef: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_port_1 = adapters::port("react.useRef", &[V::Null], "useRef")?;
    v_configuredRef = v_port_1.clone();
    v_port_2 = adapters::port("@codemirror/state.new.Compartment", &[], "")?;
    v_port_3 = adapters::port("react.useRef", &[v_port_2.clone()], "useRef")?;
    v_compartmentRef = v_port_3.clone();
    v_port_4 = adapters::port("react.useLayoutEffect", &[proc_value(p_useExtension_useExtension_lambda_14, vec![v_configuredRef.clone(), (*v_setupExtension).clone(), (*v_editorRef).clone(), v_compartmentRef.clone()], ""), arr(vec![(*v_editorRef).clone(), (*v_setupExtension).clone()])], "useLayoutEffect")?;
    return Ok(obj(vec![("compartment", member(&v_compartmentRef, &crate::lit!("current"))?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CodeMirror (packages/kit-codemirror/src/CodeMirror/CodeMirror.tsx)
/// @origin @ui-schema/kit-codemirror@0.0.0/CodeMirror/CodeMirror.tsx:30#CodeMirror
pub fn p_CodeMirror_CodeMirror(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_classNameContent: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onViewLifecycle: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onSetup: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onExternalChange: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_extensions: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_containerRef: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_done_13: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_editorRef: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_r_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("classNameContent"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("classNameContent"))?;
    v_classNameContent = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onViewLifecycle"))?;
    v_onViewLifecycle = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onSetup"))?;
    v_onSetup = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("onExternalChange"))?;
    v_onExternalChange = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("value"))?;
    if truthy(&is_undefined(&v_part_7)) {
        v_part_7 = crate::lit!("");
    }
    v_value = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("extensions"))?;
    v_extensions = v_part_8.clone();
    v_port_9 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("classNameContent"), crate::lit!("onChange"), crate::lit!("onViewLifecycle"), crate::lit!("onSetup"), crate::lit!("onExternalChange"), crate::lit!("value"), crate::lit!("extensions")])], "")?;
    v_props = v_port_9.clone();
    v_port_10 = adapters::port("react.useRef", &[V::Null], "useRef")?;
    v_containerRef = v_port_10.clone();
    v_r_11 = p_useCodeMirror_useCodeMirror(&[], &[obj(vec![("onChange", v_onChange.clone()), ("value", v_value.clone()), ("extensions", v_extensions.clone()), ("containerRef", v_containerRef.clone()), ("onExternalChange", v_onExternalChange.clone()), ("onViewLifecycle", v_onViewLifecycle.clone())])])?;
    v_port_12 = adapters::port("js.iterator", &[v_r_11.clone()], "")?;
    v_done_13 = V::Bool(false);
    v_part_14 = V::Undef;
    if truthy(&not(&v_done_13)) {
        v_port_15 = adapters::port("js.next", &[v_port_12.clone()], "")?;
        if truthy(&member(&v_port_15, &crate::lit!("done"))?) {
            v_done_13 = V::Bool(true);
        } else {
            v_part_14 = member(&v_port_15, &crate::lit!("value"))?;
        }
    }
    v_editorRef = v_part_14.clone();
    if truthy(&not(&v_done_13)) {
        v_port_16 = adapters::port("js.iteratorClose", &[v_port_12.clone()], "")?;
    }
    v_port_17 = adapters::port("react.useCallback", &[proc_value(p_CodeMirror_CodeMirror_lambda_28, vec![v_classNameContent.clone()], ""), arr(vec![v_classNameContent.clone()])], "useCallback")?;
    v_r_18 = p_useExtension_useExtension(&[], &[v_port_17.clone(), v_editorRef.clone()])?;
    v_port_19 = adapters::port("react.useLayoutEffect", &[proc_value(p_CodeMirror_CodeMirror_lambda_29, vec![v_onSetup.clone(), v_editorRef.clone()], ""), arr(vec![v_editorRef.clone(), v_onSetup.clone()])], "useLayoutEffect")?;
    v_port_20 = adapters::port("framework.element", &[crate::lit!("div"), merge_maps(&arr(vec![obj(vec![("ref", v_containerRef.clone())]), v_props.clone()]))?], "")?;
    return Ok(v_port_20.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// replaceWholeDoc (packages/kit-codemirror/src/createEditorView/createEditorView.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/createEditorView/createEditorView.ts:8#replaceWholeDoc
pub fn p_createEditorView_replaceWholeDoc(bound: &[V], args: &[V]) -> R {
    let v_editor = args.get(0).unwrap_or(&V::Undef);
    let v_nextValue = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_4: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(v_editor, &V::Null)); if truthy(&t) { t } else { is_undefined(v_editor) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_2 = adapters::port("@codemirror/state.value.Transaction", &[], "")?;
        v_called_3 = method_call(&member(&v_port_2, &crate::lit!("remote"))?, &crate::lit!("of"), &[V::Bool(true)], false, false, "Transaction.remote.of")?;
        v_called_1 = method_call(v_editor, &crate::lit!("dispatch"), &[obj(vec![("annotations", v_called_3.clone()), ("changes", obj(vec![("from", n(0.0_f64)), ("to", member(&member(&member(v_editor, &crate::lit!("state"))?, &crate::lit!("doc"))?, &crate::lit!("length"))?), ("insert", (*v_nextValue).clone())]))])], true, false, "editor?.dispatch")?;
        v_opt_4 = v_called_1.clone();
    }
    return Ok(V::Undef);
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
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_port_1 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(v_extensions))) { (*v_extensions).clone() } else { arr(vec![]) })], "")?;
    v_port_2 = adapters::port("@codemirror/view.value.EditorView", &[], "")?;
    v_called_3 = method_call(&member(&v_port_2, &crate::lit!("updateListener"))?, &crate::lit!("of"), &[proc_value(p_createEditorView_createEditorView_lambda_30, vec![(*v_lastValueRef).clone(), (*v_onChangeRef).clone()], "")], false, false, "EditorView.updateListener.of")?;
    v_port_4 = adapters::port("@codemirror/state.EditorState.create", &[obj(vec![("extensions", concatenate(&[v_port_1.clone(), arr(vec![v_called_3.clone()])])), ("doc", member(v_lastValueRef, &crate::lit!("current"))?)])], "EditorState.create")?;
    v_port_5 = adapters::port("@codemirror/view.new.EditorView", &[obj(vec![("state", v_port_4.clone()), ("parent", (*v_parent).clone())])], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isRemoteChange (packages/kit-codemirror/src/isRemoteChange/isRemoteChange.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/isRemoteChange/isRemoteChange.ts:4#isRemoteChange
pub fn p_isRemoteChange_isRemoteChange(bound: &[V], args: &[V]) -> R {
    let v_update = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_port_1 = adapters::port("@codemirror/view.transactions", &[(*v_update).clone()], "")?;
    v_called_2 = method_call(&v_port_1, &crate::lit!("some"), &[proc_value(p_isRemoteChange_isRemoteChange_lambda_31, vec![], "")], false, false, "update.transactions.some")?;
    return Ok(v_called_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useCodeMirror_useCodeMirror_lambda_10 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:52#useCodeMirror_useCodeMirror_lambda_10
pub fn p_useCodeMirror_useCodeMirror_lambda_10(bound: &[V], args: &[V]) -> R {
    let mut v_lastValueRef = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_extensionCompartment = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_extensions = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_readOnlyCompartment = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_onChangeRef = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_containerRef = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_editorRef = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 6) };
    let mut v_onViewLifecycleRef = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 7) };
    let mut v_called_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_editorView: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    v_called_1 = method_call(&member(&v_extensionCompartment, &crate::lit!("current"))?, &crate::lit!("of"), &[(if truthy(&V::Bool(truthy(&v_extensions))) { v_extensions.clone() } else { arr(vec![]) })], false, false, "extensionCompartment.current.of")?;
    v_port_3 = adapters::port("@codemirror/view.value.EditorView", &[], "")?;
    v_called_4 = method_call(&member(&v_port_3, &crate::lit!("editable"))?, &crate::lit!("of"), &[V::Bool(truthy(&member(&v_onChangeRef, &crate::lit!("current"))?))], false, false, "EditorView.editable.of")?;
    v_called_2 = method_call(&member(&v_readOnlyCompartment, &crate::lit!("current"))?, &crate::lit!("of"), &[v_called_4.clone()], false, false, "readOnlyCompartment.current.of")?;
    v_r_5 = p_createEditorView_createEditorView(&[], &[v_lastValueRef.clone(), arr(vec![v_called_1.clone(), v_called_2.clone()]), v_onChangeRef.clone(), V::Undef])?;
    v_editorView = v_r_5.clone();
    if truthy(&V::Bool(truthy(&v_containerRef))) {
        if truthy(&{ let t = V::Bool(strict_eq(&member(&v_containerRef, &crate::lit!("current"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_containerRef, &crate::lit!("current"))?) } }) {
            v_opt_7 = V::Undef;
        } else {
            v_called_6 = method_call(&member(&v_containerRef, &crate::lit!("current"))?, &crate::lit!("append"), &[member(&v_editorView, &crate::lit!("dom"))?], true, false, "containerRef.current?.append")?;
            v_opt_7 = v_called_6.clone();
        }
    }
    let _ = put(&v_editorRef, &crate::lit!("current"), v_editorView.clone()).map(|_| V::Null)?;
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_onViewLifecycleRef, &crate::lit!("current"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_onViewLifecycleRef, &crate::lit!("current"))?) } }) {
        v_called_8 = V::Undef;
    } else {
        v_called_8 = method_call(&v_onViewLifecycleRef, &crate::lit!("current"), &[v_editorView.clone()], false, true, "onViewLifecycleRef.current")?;
    }
    return Ok(proc_value(p_useCodeMirror_useCodeMirror_lambda_10_lambda_32, vec![v_onViewLifecycleRef.clone(), v_editorView.clone(), v_editorRef.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useCodeMirror_useCodeMirror_lambda_11 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:80#useCodeMirror_useCodeMirror_lambda_11
pub fn p_useCodeMirror_useCodeMirror_lambda_11(bound: &[V], args: &[V]) -> R {
    let mut v_editorRef = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_readOnlyCompartment = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_editable = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_opt_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_editorRef, &crate::lit!("current"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_editorRef, &crate::lit!("current"))?) } }) {
        v_opt_5 = V::Undef;
    } else {
        v_port_3 = adapters::port("@codemirror/view.value.EditorView", &[], "")?;
        v_called_4 = method_call(&member(&v_port_3, &crate::lit!("editable"))?, &crate::lit!("of"), &[v_editable.clone()], false, false, "EditorView.editable.of")?;
        v_called_2 = method_call(&member(&v_readOnlyCompartment, &crate::lit!("current"))?, &crate::lit!("reconfigure"), &[v_called_4.clone()], false, false, "readOnlyCompartment.current.reconfigure")?;
        v_called_1 = method_call(&member(&v_editorRef, &crate::lit!("current"))?, &crate::lit!("dispatch"), &[obj(vec![("effects", v_called_2.clone())])], true, false, "editorRef.current?.dispatch")?;
        v_opt_5 = v_called_1.clone();
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useCodeMirror_useCodeMirror_lambda_12 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:86#useCodeMirror_useCodeMirror_lambda_12
pub fn p_useCodeMirror_useCodeMirror_lambda_12(bound: &[V], args: &[V]) -> R {
    let mut v_editorRef = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_extensionCompartment = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_extensions = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_opt_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_editorRef, &crate::lit!("current"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_editorRef, &crate::lit!("current"))?) } }) {
        v_opt_3 = V::Undef;
    } else {
        v_called_2 = method_call(&member(&v_extensionCompartment, &crate::lit!("current"))?, &crate::lit!("reconfigure"), &[(if truthy(&V::Bool(truthy(&v_extensions))) { v_extensions.clone() } else { arr(vec![]) })], false, false, "extensionCompartment.current.reconfigure")?;
        v_called_1 = method_call(&member(&v_editorRef, &crate::lit!("current"))?, &crate::lit!("dispatch"), &[obj(vec![("effects", v_called_2.clone())])], true, false, "editorRef.current?.dispatch")?;
        v_opt_3 = v_called_1.clone();
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useCodeMirror_useCodeMirror_lambda_13 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:92#useCodeMirror_useCodeMirror_lambda_13
pub fn p_useCodeMirror_useCodeMirror_lambda_13(bound: &[V], args: &[V]) -> R {
    let mut v_editorRef = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_lastValueRef = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_value = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_onExternalChangeRef = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_editor: V = V::Undef;
    let mut v_previousValue: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_editor = member(&v_editorRef, &crate::lit!("current"))?;
    if truthy(&not(&V::Bool(truthy(&v_editor)))) {
        return Ok(V::Undef);
    } else {
        if truthy(&V::Bool(!strict_eq(&member(&v_lastValueRef, &crate::lit!("current"))?, &v_value))) {
            v_previousValue = to_text(&member(&member(&v_editor, &crate::lit!("state"))?, &crate::lit!("doc"))?)?;
            v_called_1 = method_call(&v_onExternalChangeRef, &crate::lit!("current"), &[v_editor.clone(), v_value.clone(), v_previousValue.clone()], false, false, "onExternalChangeRef.current")?;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useExtension_useExtension_lambda_14 (packages/kit-codemirror/src/useExtension/useExtension.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useExtension/useExtension.ts:16#useExtension_useExtension_lambda_14
pub fn p_useExtension_useExtension_lambda_14(bound: &[V], args: &[V]) -> R {
    let mut v_configuredRef = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_setupExtension = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_editorRef = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_compartmentRef = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_t_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_compartment: V = V::Undef;
    let mut v_opt_3: V = V::Undef;
    let mut v_isInitialSetup: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_extension: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    v_t_1 = member(&v_configuredRef, &crate::lit!("current"))?;
    v_t_2 = (if truthy(&V::Bool(truthy(&v_t_1))) { V::Bool(strict_eq(&member(&member(&v_configuredRef, &crate::lit!("current"))?, &crate::lit!("cb"))?, &v_setupExtension)) } else { v_t_1.clone() });
    if truthy(&{ let t = V::Bool(truthy(&v_t_2)); if truthy(&t) { V::Bool(strict_eq(&member(&member(&v_configuredRef, &crate::lit!("current"))?, &crate::lit!("view"))?, &member(&v_editorRef, &crate::lit!("current"))?)) } else { t } }) {
        return Ok(V::Undef);
    } else {
        v_compartment = member(&v_compartmentRef, &crate::lit!("current"))?;
        if truthy(&V::Bool(truthy(&member(&v_editorRef, &crate::lit!("current"))?))) {
            v_opt_3 = member(&v_configuredRef, &crate::lit!("current"))?;
            v_isInitialSetup = V::Bool(!strict_eq(&(if truthy(&{ let t = V::Bool(strict_eq(&v_opt_3, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_3) } }) { V::Undef } else { member(&v_opt_3, &crate::lit!("view"))? }), &member(&v_editorRef, &crate::lit!("current"))?));
            if truthy(&V::Bool(strict_eq(&type_of(&v_setupExtension), &crate::lit!("function")))) {
                v_called_4 = call_text(&v_setupExtension, &[], "setupExtension")?;
                v_t_5 = v_called_4.clone();
            } else {
                v_t_5 = v_setupExtension.clone();
            }
            v_extension = v_t_5.clone();
            if truthy(&V::Bool(truthy(&v_isInitialSetup))) {
                v_port_7 = adapters::port("@codemirror/state.value.StateEffect", &[], "")?;
                v_called_9 = method_call(&v_compartment, &crate::lit!("of"), &[v_extension.clone()], false, false, "compartment.of")?;
                v_called_8 = method_call(&member(&v_port_7, &crate::lit!("appendConfig"))?, &crate::lit!("of"), &[v_called_9.clone()], false, false, "StateEffect.appendConfig.of")?;
                v_t_11 = v_called_8.clone();
            } else {
                v_called_10 = method_call(&v_compartment, &crate::lit!("reconfigure"), &[v_extension.clone()], false, false, "compartment.reconfigure")?;
                v_t_11 = v_called_10.clone();
            }
            v_called_6 = method_call(&member(&v_editorRef, &crate::lit!("current"))?, &crate::lit!("dispatch"), &[obj(vec![("effects", v_t_11.clone())])], false, false, "editorRef.current.dispatch")?;
            let _ = put(&v_configuredRef, &crate::lit!("current"), obj(vec![("view", member(&v_editorRef, &crate::lit!("current"))?), ("cb", v_setupExtension.clone())])).map(|_| V::Null)?;
        } else {
            let _ = put(&v_configuredRef, &crate::lit!("current"), V::Null).map(|_| V::Null)?;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CodeMirror_CodeMirror_lambda_28 (packages/kit-codemirror/src/CodeMirror/CodeMirror.tsx)
/// @origin @ui-schema/kit-codemirror@0.0.0/CodeMirror/CodeMirror.tsx:56#CodeMirror_CodeMirror_lambda_28
pub fn p_CodeMirror_CodeMirror_lambda_28(bound: &[V], args: &[V]) -> R {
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

/// CodeMirror_CodeMirror_lambda_29 (packages/kit-codemirror/src/CodeMirror/CodeMirror.tsx)
/// @origin @ui-schema/kit-codemirror@0.0.0/CodeMirror/CodeMirror.tsx:62#CodeMirror_CodeMirror_lambda_29
pub fn p_CodeMirror_CodeMirror_lambda_29(bound: &[V], args: &[V]) -> R {
    let mut v_onSetup = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_editorRef = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    if truthy(&not(&V::Bool(truthy(&v_onSetup)))) {
        return Ok(V::Undef);
    } else {
        v_called_1 = call_text(&v_onSetup, &[member(&v_editorRef, &crate::lit!("current"))?], "onSetup")?;
        return Ok(v_called_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createEditorView_createEditorView_lambda_30 (packages/kit-codemirror/src/createEditorView/createEditorView.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/createEditorView/createEditorView.ts:29#createEditorView_createEditorView_lambda_30
pub fn p_createEditorView_createEditorView_lambda_30(bound: &[V], args: &[V]) -> R {
    let mut v_viewUpdate = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_lastValueRef = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChangeRef = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_texts: V = V::Undef;
    let mut v_next: V = V::Undef;
    let mut v_prev: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&V::Bool(truthy(&member(&member(&v_viewUpdate, &crate::lit!("view"))?, &crate::lit!("destroyed"))?))) {
        return Ok(V::Undef);
    } else {
        v_texts = arr(vec![V::Undef, V::Undef]);
        if truthy(&V::Bool(truthy(&member(&v_viewUpdate, &crate::lit!("docChanged"))?))) {
            v_next = to_text(&member(&member(&v_viewUpdate, &crate::lit!("state"))?, &crate::lit!("doc"))?)?;
            v_prev = member(&v_lastValueRef, &crate::lit!("current"))?;
            let _ = put(&v_lastValueRef, &crate::lit!("current"), v_next.clone()).map(|_| V::Null)?;
            v_texts = arr(vec![v_next.clone(), v_prev.clone()]);
        }
        v_onChange = (if truthy(&{ let t = V::Bool(strict_eq(&v_onChangeRef, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_onChangeRef) } }) { V::Undef } else { member(&v_onChangeRef, &crate::lit!("current"))? });
        if truthy(&not(&V::Bool(truthy(&v_onChange)))) {
            return Ok(V::Undef);
        } else {
            v_called_1 = call_text(&v_onChange, &[v_viewUpdate.clone(), member(&v_texts, &n(0.0_f64))?, member(&v_texts, &n(1.0_f64))?], "onChange")?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isRemoteChange_isRemoteChange_lambda_31 (packages/kit-codemirror/src/isRemoteChange/isRemoteChange.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/isRemoteChange/isRemoteChange.ts:5#isRemoteChange_isRemoteChange_lambda_31
pub fn p_isRemoteChange_isRemoteChange_lambda_31(bound: &[V], args: &[V]) -> R {
    let v_t = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("@codemirror/state.value.Transaction", &[], "")?;
    v_called_1 = method_call(v_t, &crate::lit!("annotation"), &[member(&v_port_2, &crate::lit!("remote"))?], false, false, "t.annotation")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useCodeMirror_useCodeMirror_lambda_10_lambda_32 (packages/kit-codemirror/src/useCodeMirror/useCodeMirror.ts)
/// @origin @ui-schema/kit-codemirror@0.0.0/useCodeMirror/useCodeMirror.ts:71#useCodeMirror_useCodeMirror_lambda_10_lambda_32
pub fn p_useCodeMirror_useCodeMirror_lambda_10_lambda_32(bound: &[V], args: &[V]) -> R {
    let mut v_onViewLifecycleRef = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_editorView = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_editorRef = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_called_1: V = V::Undef;
    let mut v_opt_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_onViewLifecycleRef, &crate::lit!("current"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_onViewLifecycleRef, &crate::lit!("current"))?) } }) {
        v_called_1 = V::Undef;
    } else {
        v_called_1 = method_call(&v_onViewLifecycleRef, &crate::lit!("current"), &[V::Null, V::Bool(true)], false, true, "onViewLifecycleRef.current")?;
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_editorView, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_editorView) } }) {
        v_opt_3 = V::Undef;
    } else {
        v_called_2 = method_call(&v_editorView, &crate::lit!("destroy"), &[], true, false, "editorView?.destroy")?;
        v_opt_3 = v_called_2.clone();
    }
    let _ = put(&v_editorRef, &crate::lit!("current"), V::Null).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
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
