# Parity

How close these crates are to react-codemirror at commit `2ff088e`, counted by the release command (`node convert/cli.mjs package release ui-schema-rust-codemirror`) each time the crates are made. A count that falls fails the release.

## Parity per package

Ours of the original's, counted by the release command. Tests: the original's own test cases that run and pass as Rust tests. Exports: each export of the package's source found in the crates. Imports: the crate depends on what its package.json names. Functions: the original's functions with a Rust function. Files: the original's source files, and the Rust modules they are written into today. Model types: the parameters, results and locals of the package's own functions that the model types (annotations and the TypeScript checker).

| Package | Crate | Tests | Exports | Imports | Functions | Plain Rust types | Typed answers checked | Model types | Files |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `@ui-schema/kit-codemirror` | `ui-schema-rust-kit-codemirror` | 0 of 0 | 6 of 6 | match, 5 of 5 files | 16 of 16 | 0 of 6 | 0 of 0 | 66 of 95 | 5 files in 1 module |
| `@ui-schema/material-code` | `ui-schema-rust-material-code` | 0 of 0 | 5 of 5 | match, 5 of 5 files | 14 of 14 | 0 of 5 | 0 of 0 | 92 of 121 | 5 files in 1 module |

### Exports without plain Rust types, and why

- `@ui-schema/kit-codemirror`: 6 exports are runtime values (V) in Rust; no typed signatures yet
- `@ui-schema/material-code`: 5 exports are runtime values (V) in Rust; no typed signatures yet

The original packages ship no test files of their own, so "Tests" has nothing to count. Their behaviour is held instead by the recorded uses below and by the demo's checks.

## Types, recorded uses, JavaScript

| Package | Types | Recorded uses (unique calls) | Replayed on the translated JavaScript | Replayed on Rust | JavaScript files in the crate |
| --- | --- | --- | --- | --- | --- |
| `@ui-schema/kit-codemirror` | 0 of 6 | 290 | 290 (10 functions) | 269 of 290 | 0 |
| `@ui-schema/material-code` | 0 of 5 | 527 | 527 (23 functions) | 508 of 527 | 0 |

Types: each export's TypeScript signature. In Rust the exports are functions over the runtime's values, so none has a typed signature yet. Recorded uses: the calls recorded while the original's demo and stories ran (the translator's package gate), replayed on the translated JavaScript and on the Rust build. The package gate's recorded uses replayed on each package's Rust build compiled to WebAssembly (ports answered by the JavaScript host): `node convert/package-gate/rust-replay.mjs ui-schema <package>` after the gate has scored it. Dec 28 2026.

- `@ui-schema/kit-codemirror`: 269 of 290 the same. 21 differ only in the TypeError's text: the original ran through Babel, so V8 names Babel's lowered callee (`editor.dispatch`, `_containerRef$current.append`) where the Rust build names the source's (`editor?.dispatch`, `containerRef.current?.append`)
- `@ui-schema/material-code`: 508 of 527 the same. 2 useEditorTheme cases with an Immutable.js value inside a style: the original throws style-mod's RangeError, the Rust build's bridge hands the value back as a plain object and the theme is made; the 17 useHighlightStyle cases after them differ only in style-mod's shared class-name counter (two names fewer)

## The demo's checks (`cargo test`)

| Test file | Passed | Failed |
| --- | --- | --- |
| `lib` | 0 | 0 |
| `editors` | 3 | 0 |
| `screens` | 2 | 0 |
| `doc` | 0 | 0 |

Screens drawn headlessly: all 3.

## Every original function, by source file and line

| Package | Source | Function | Rust |
| --- | --- | --- | --- |
| `@ui-schema/kit-codemirror` | `CodeMirror/CodeMirror.tsx:30` | `CodeMirror` | `p_CodeMirror_CodeMirror` |
| `@ui-schema/kit-codemirror` | `CodeMirror/CodeMirror.tsx:56` | `CodeMirror_CodeMirror_lambda_1` | `p_CodeMirror_CodeMirror_lambda_28` |
| `@ui-schema/kit-codemirror` | `CodeMirror/CodeMirror.tsx:62` | `CodeMirror_CodeMirror_lambda_2` | `p_CodeMirror_CodeMirror_lambda_29` |
| `@ui-schema/kit-codemirror` | `createEditorView/createEditorView.ts:8` | `replaceWholeDoc` | `p_createEditorView_replaceWholeDoc` |
| `@ui-schema/kit-codemirror` | `createEditorView/createEditorView.ts:19` | `createEditorView` | `p_createEditorView_createEditorView` |
| `@ui-schema/kit-codemirror` | `createEditorView/createEditorView.ts:29` | `createEditorView_createEditorView_lambda_3` | `p_createEditorView_createEditorView_lambda_30` |
| `@ui-schema/kit-codemirror` | `isRemoteChange/isRemoteChange.ts:4` | `isRemoteChange` | `p_isRemoteChange_isRemoteChange` |
| `@ui-schema/kit-codemirror` | `isRemoteChange/isRemoteChange.ts:5` | `isRemoteChange_isRemoteChange_lambda_4` | `p_isRemoteChange_isRemoteChange_lambda_31` |
| `@ui-schema/kit-codemirror` | `useCodeMirror/useCodeMirror.ts:13` | `useCodeMirror` | `p_useCodeMirror_useCodeMirror` |
| `@ui-schema/kit-codemirror` | `useCodeMirror/useCodeMirror.ts:52` | `useCodeMirror_useCodeMirror_lambda_5` | `p_useCodeMirror_useCodeMirror_lambda_10` |
| `@ui-schema/kit-codemirror` | `useCodeMirror/useCodeMirror.ts:71` | `useCodeMirror_useCodeMirror_lambda_5_lambda_10` | `p_useCodeMirror_useCodeMirror_lambda_10_lambda_32` |
| `@ui-schema/kit-codemirror` | `useCodeMirror/useCodeMirror.ts:80` | `useCodeMirror_useCodeMirror_lambda_6` | `p_useCodeMirror_useCodeMirror_lambda_11` |
| `@ui-schema/kit-codemirror` | `useCodeMirror/useCodeMirror.ts:86` | `useCodeMirror_useCodeMirror_lambda_7` | `p_useCodeMirror_useCodeMirror_lambda_12` |
| `@ui-schema/kit-codemirror` | `useCodeMirror/useCodeMirror.ts:92` | `useCodeMirror_useCodeMirror_lambda_8` | `p_useCodeMirror_useCodeMirror_lambda_13` |
| `@ui-schema/kit-codemirror` | `useExtension/useExtension.ts:8` | `useExtension` | `p_useExtension_useExtension` |
| `@ui-schema/kit-codemirror` | `useExtension/useExtension.ts:16` | `useExtension_useExtension_lambda_9` | `p_useExtension_useExtension_lambda_14` |
| `@ui-schema/material-code` | `CodeBar/CodeBar.tsx:17` | `CodeBar` | `p_CodeBar_CodeBar` |
| `@ui-schema/material-code` | `useEditorTheme/useEditorTheme.ts:28` | `useEditorTheme` | `p_useEditorTheme_useEditorTheme` |
| `@ui-schema/material-code` | `useEditorTheme/useEditorTheme.ts:54` | `useEditorTheme_useEditorTheme_lambda_1` | `p_useEditorTheme_useEditorTheme_lambda_16` |
| `@ui-schema/material-code` | `useEditorTheme/useEditorTheme.ts:84` | `useEditorTheme_useEditorTheme_lambda_2` | `p_useEditorTheme_useEditorTheme_lambda_17` |
| `@ui-schema/material-code` | `useHighlightStyle/useHighlightStyle.ts:6` | `useHighlightStyle` | `p_useHighlightStyle_useHighlightStyle` |
| `@ui-schema/material-code` | `useHighlightStyle/useHighlightStyle.ts:14` | `useHighlightStyle_useHighlightStyle_lambda_3` | `p_useHighlightStyle_useHighlightStyle_lambda_15` |
| `@ui-schema/material-code` | `WidgetCode/WidgetCode.tsx:31` | `WidgetCode` | `p_WidgetCode_WidgetCode` |
| `@ui-schema/material-code` | `WidgetCode/WidgetCode.tsx:42` | `WidgetCode_WidgetCode_lambda_4` | `p_WidgetCode_WidgetCode_lambda_18` |
| `@ui-schema/material-code` | `WidgetCode/WidgetCode.tsx:65` | `WidgetCode_WidgetCode_lambda_5` | `p_WidgetCode_WidgetCode_lambda_19` |
| `@ui-schema/material-code` | `WidgetCodeSelectable/WidgetCodeSelectable.tsx:26` | `WidgetCodeSelectable` | `p_WidgetCodeSelectable_WidgetCodeSelectable` |
| `@ui-schema/material-code` | `WidgetCodeSelectable/WidgetCodeSelectable.tsx:40` | `WidgetCodeSelectable_WidgetCodeSelectable_lambda_6` | `p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_20` |
| `@ui-schema/material-code` | `WidgetCodeSelectable/WidgetCodeSelectable.tsx:59` | `WidgetCodeSelectable_WidgetCodeSelectable_lambda_7` | `p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_21` |
| `@ui-schema/material-code` | `WidgetCodeSelectable/WidgetCodeSelectable.tsx:79` | `WidgetCodeSelectable_WidgetCodeSelectable_lambda_8` | `p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_22` |
| `@ui-schema/material-code` | `WidgetCodeSelectable/WidgetCodeSelectable.tsx:112` | `WidgetCodeSelectable_WidgetCodeSelectable_lambda_9` | `p_WidgetCodeSelectable_WidgetCodeSelectable_lambda_23` |
