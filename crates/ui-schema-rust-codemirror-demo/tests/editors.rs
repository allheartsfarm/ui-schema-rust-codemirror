//! The code editors of the demo screens, drawn and typed into headlessly: the editors show their documents (the
//! read-only one too), with line numbers; a key press and typing reach the first editor through CodeMirror's
//! transactions, its update listener and WidgetCode's onChange, so the store holds the typed text (closeBrackets
//! closes the brace, as in the browser); the read-only editor ignores typing.
//! Hand-written template (release set demo.tests); the screens are generated.
// The egui line: Cargo features egui-0-37, egui-0-38 (with several on, the newest wins); `egui::` below names it.
#[cfg(feature = "egui-0-38")]
extern crate egui_0_38 as egui;
#[cfg(all(feature = "egui-0-37", not(any(feature = "egui-0-38"))))]
extern crate egui_0_37 as egui;
#[cfg(feature = "egui-0-38")]
extern crate eframe_0_38 as eframe;
#[cfg(all(feature = "egui-0-37", not(any(feature = "egui-0-38"))))]
extern crate eframe_0_37 as eframe;


#[path = "../examples/demo/screens.rs"]
mod screens;

use ui_schema_rust_codemirror_demo::{Form, Value};

fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    fn walk(s: &egui::Shape, out: &mut Vec<String>) {
        match s { egui::Shape::Text(t) => out.push(t.galley.text().to_string()), egui::Shape::Vec(v) => for x in v { walk(x, out) }, _ => {} }
    }
    let mut out = vec![];
    for c in shapes { walk(&c.shape, &mut out); }
    out
}
fn frame(ctx: &egui::Context, form: &mut Form, events: Vec<egui::Event>) -> Vec<String> {
    let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| { form.show(ui).unwrap(); });
    out.textures_delta.clear();
    texts(&out.shapes)
}
fn screen(name: &str) -> Form {
    let text = screens::SCREENS.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no screen {name}")).1;
    Form::from_screen(&Value::from_json(text).unwrap()).unwrap()
}
fn tab() -> egui::Event { egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() } }

#[test]
fn editors_show_their_documents() {
    let ctx = egui::Context::default();
    let mut form = screen("demoWidget");
    let mut shown = vec![];
    for _ in 0..3 { shown = frame(&ctx, &mut form, vec![]); }
    let readonly = ".h1 {\n    font-size: 1rem;\n    font-weight: 700;\n    border-bottom: 1px solid #fefefe;\n}";
    assert!(shown.iter().any(|t| t == readonly), "the read-only editor shows its document: {shown:?}");
    assert!(shown.iter().any(|t| t.starts_with(".h1 {") && t.contains(".h3 {")), "the default value fills its editor");
    for n in 1..=17 { assert!(shown.iter().any(|t| t == &n.to_string()), "line number {n} is drawn"); }
    assert!(shown.iter().any(|t| t == "Max. Length: 25."), "the default value's validity error shows");
}

#[test]
fn typing_reaches_the_store() {
    let ctx = egui::Context::default();
    let mut form = screen("demoWidget");
    for _ in 0..3 { frame(&ctx, &mut form, vec![]); }
    frame(&ctx, &mut form, vec![tab()]);
    frame(&ctx, &mut form, vec![egui::Event::Text("{\"a\": 1".into())]);
    let shown = frame(&ctx, &mut form, vec![]);
    let values = form.values().to_json();
    assert!(values.contains(r#""plain":"{\"a\": 1}""#), "the first editor's text is in the store: {values}");
    assert!(shown.iter().any(|t| t == "{\"a\": 1}"), "the editor shows the typed text");
    assert!(values.contains(r#""css_readonly":".h1 {"#), "the read-only value is kept");
}

#[test]
fn every_language_screen_draws_its_code() {
    let ctx = egui::Context::default();
    let mut form = screen("languages");
    let mut shown = vec![];
    for _ in 0..3 { shown = frame(&ctx, &mut form, vec![]); }
    assert!(shown.iter().any(|t| t.contains("function f(x)")), "the JavaScript editor shows its code");
    assert!(shown.iter().any(|t| t.contains("<script>let x = 1</script>")), "the HTML editor shows its code");
}
