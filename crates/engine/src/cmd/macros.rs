//! Repeat (F4) and macros (View › Macros): running again what was run before.

use serde_json::{Value, json};

use super::{CommandSpec, always, bad, bool_param, cmd, has_doc, str_param};
use crate::{EngineError, MacroStep, Recording, Result, Session};

/// Most commands one macro holds.
const MAX_STEPS: usize = 1000;
/// Most macros kept.
const MAX_MACROS: usize = 200;
/// Longest parameters of a recorded command, as JSON: macros live in the settings file, so a
/// picture's own bytes stay out of it.
const MAX_PARAMS: usize = 64 * 1024;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "edit.repeat",
            label: "Repeat",
            menu: &["Edit"],
            shortcut: Some("F4"),
            params: "{} → {repeated: command id} runs the last change again, on what is selected now",
            enabled: can_repeat,
            run: repeat,
            journal: false,
            undoable: true,
        },
        cmd!(
            query "tools.recordMacro",
            "Record Macro",
            ["View", "Macros"],
            None,
            "{name?: string} → {recording, name, steps, skipped} starts recording the commands that are run; again to stop and keep them",
            always,
            record
        ),
        cmd!(
            query "tools.macros",
            "Macros",
            ["View", "Macros"],
            None,
            "{define?: {name, steps: [{command, params}]}, delete?: name} → {macros: [{name, steps}], recording}",
            always,
            macros
        ),
        CommandSpec {
            id: "tools.runMacro",
            label: "Run Macro",
            menu: &["View", "Macros"],
            shortcut: None,
            params: "{name} → {ran, steps} runs a macro's commands as one undo step",
            enabled: has_doc,
            run,
            journal: false,
            undoable: true,
        },
    ]
}

/// Commands Repeat passes over: they are about history, or are single keystrokes.
fn repeatable(spec: &CommandSpec) -> bool {
    spec.undoable && !matches!(spec.id, "edit.repeat" | "tools.runMacro" | "slide.notes") && !spec.id.starts_with("text.")
}

/// Commands a macro leaves out: undo would take back what came before the macro, and files belong
/// to the moment.
fn recordable(spec: &CommandSpec) -> bool {
    (spec.journal || spec.undoable)
        && !matches!(spec.id, "edit.undo" | "edit.redo" | "edit.repeat" | "tools.runMacro")
        && !spec.id.starts_with("file.")
}

/// Remembers a command that has just succeeded, for Repeat and for the macro being recorded.
pub(crate) fn note(s: &mut Session, spec: &CommandSpec, params: &Value) {
    if repeatable(spec) {
        s.last_repeatable = Some((spec.id.to_string(), params.clone()));
    }
    if recordable(spec) {
        add_step(s, spec.id, params);
    }
}

fn add_step(s: &mut Session, id: &str, params: &Value) {
    let Some(recording) = &mut s.recording else { return };
    if recording.steps.len() >= MAX_STEPS || params.to_string().len() > MAX_PARAMS {
        recording.skipped += 1;
    } else {
        recording.steps.push(MacroStep { command: id.to_string(), params: params.clone() });
    }
}

fn can_repeat(s: &Session) -> std::result::Result<(), String> {
    has_doc(s)?;
    if s.last_repeatable.is_some() { Ok(()) } else { Err("nothing to repeat".into()) }
}

fn repeat(s: &mut Session, _p: &Value) -> Result<Value> {
    let (id, mut params) = s.last_repeatable.clone().ok_or_else(|| bad("edit.repeat", "nothing to repeat"))?;
    // What is selected now takes the change, not the shapes it was first made on.
    if s.active().is_some_and(|d| !d.selection.shapes.is_empty())
        && let Some(p) = params.as_object_mut()
    {
        p.remove("ids");
    }
    s.execute(&id, &params)?;
    add_step(s, &id, &params);
    Ok(json!({"repeated": id}))
}

fn free_name(s: &Session) -> String {
    (1..).map(|n| format!("Macro{n}")).find(|name| !s.prefs.macros.contains_key(name)).unwrap_or_default()
}

fn record(s: &mut Session, p: &Value) -> Result<Value> {
    if let Some(Recording { name, steps, skipped }) = s.recording.take() {
        let n = steps.len();
        if n > 0 {
            keep(s, "tools.recordMacro", name.clone(), steps)?;
        }
        return Ok(json!({"recording": false, "name": name, "steps": n, "skipped": skipped}));
    }
    let name = str_param(p, "name").map(str::trim).filter(|n| !n.is_empty()).map_or_else(|| free_name(s), str::to_owned);
    s.recording = Some(Recording { name: name.clone(), ..Default::default() });
    Ok(json!({"recording": true, "name": name, "steps": 0, "skipped": 0}))
}

fn keep(s: &mut Session, cmd: &str, name: String, steps: Vec<MacroStep>) -> Result<()> {
    if s.prefs.macros.len() >= MAX_MACROS && !s.prefs.macros.contains_key(&name) {
        return Err(bad(cmd, format!("there are {MAX_MACROS} macros already; delete one first")));
    }
    s.prefs.macros.insert(name, steps);
    Ok(())
}

fn macros(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "tools.macros";
    if let Some(d) = p.get("define") {
        let name = str_param(d, "name").map(str::trim).filter(|n| !n.is_empty()).ok_or_else(|| bad(CMD, "`define` needs a `name`"))?;
        let steps: Vec<MacroStep> =
            d.get("steps").cloned().and_then(|v| serde_json::from_value(v).ok()).ok_or_else(|| bad(CMD, "`steps` is a list of {command, params}"))?;
        for step in &steps {
            if !super::find_command(&step.command).is_some_and(recordable) {
                return Err(bad(CMD, format!("a macro can't run `{}`", step.command)));
            }
        }
        if steps.len() > MAX_STEPS {
            return Err(bad(CMD, format!("a macro holds at most {MAX_STEPS} commands")));
        }
        keep(s, CMD, name.to_string(), steps)?;
    }
    if let Some(name) = str_param(p, "delete")
        && s.prefs.macros.remove(name).is_none()
    {
        return Err(bad(CMD, format!("no macro `{name}`")));
    }
    let list: Vec<Value> = s.prefs.macros.iter().map(|(name, steps)| json!({"name": name, "steps": steps})).collect();
    Ok(json!({"macros": list, "recording": s.recording.as_ref().map(|r| r.name.clone())}))
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "tools.runMacro";
    let name = str_param(p, "name").ok_or_else(|| bad(CMD, "missing `name`"))?;
    if s.recording.is_some() {
        return Err(bad(CMD, "stop recording first"));
    }
    let steps = s.prefs.macros.get(name).cloned().ok_or_else(|| bad(CMD, format!("no macro `{name}`")))?;
    for (i, step) in steps.iter().enumerate() {
        // Settings can be edited by hand, so what a macro holds is checked again here.
        if !super::find_command(&step.command).is_some_and(recordable) {
            return Err(bad(CMD, format!("a macro can't run `{}`", step.command)));
        }
        // The first failure ends the macro, and the presentation goes back to how it was.
        s.execute(&step.command, &step.params).map_err(|e| EngineError::Other(format!("{name} stopped at step {}: {e}", i + 1)))?;
    }
    Ok(json!({"ran": name, "steps": steps.len()}))
}

/// Dictate (Home): `value` turns it on or off, else it changes over.
pub(super) fn dictate_specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "tools.dictate",
        "Dictate",
        ["Home", "Voice"],
        None,
        "{on?: bool} → {on} types what is said at the caret, heard by Windows on this computer; again to stop",
        can_dictate,
        dictate
    )]
}

fn can_dictate(s: &Session) -> std::result::Result<(), String> {
    if s.dictation.on() {
        return Ok(());
    }
    if !crate::dictation::AVAILABLE {
        return Err("Dictate uses the speech recognition of Windows".into());
    }
    super::has_text(s).map_err(|_| "click in a text box first".to_string())
}

fn dictate(s: &mut Session, p: &Value) -> Result<Value> {
    let on = bool_param(p, "on").unwrap_or(!s.dictation.on());
    if on {
        if crate::file_access::current().is_some() {
            return Err(bad("tools.dictate", "an agent can't open the microphone"));
        }
        let uid = s.doc()?.uid;
        s.dictation.start(uid).map_err(EngineError::Other)?;
    } else {
        s.dictation.stop();
    }
    Ok(json!({"on": on}))
}

impl Session {
    /// Type what Dictate has heard since the last call at the caret, each phrase one undo step.
    /// Returns how many phrases were typed, and why dictation ended by itself if it did.
    pub fn take_dictation(&mut self) -> (usize, Option<String>) {
        if !self.dictation.on() {
            return (0, None);
        }
        // The words go only to the presentation, and the text, Dictate was started for.
        if self.active().is_none_or(|d| self.dictation.document != Some(d.uid) || d.selection.text.is_none()) {
            self.dictation.stop();
            return (0, Some("Dictate stopped: click in a text box to start it again.".into()));
        }
        let (phrases, ended) = self.dictation.take();
        let mut typed = 0;
        for phrase in phrases {
            let text = crate::dictation::typed(&phrase, &self.text_before_caret());
            if self.execute("text.insert", &json!({"text": text})).is_ok() {
                typed += 1;
            }
        }
        (typed, ended)
    }

    /// The text left of the insertion point, in its paragraph.
    fn text_before_caret(&self) -> String {
        let Some(st) = self.active() else { return String::new() };
        let Some((sel, body)) = st.selection.text.as_ref().and_then(|t| Some((t, super::text::body_of(st, t)?))) else { return String::new() };
        let (start, _) = sel.ordered();
        deckcraft_model::edit::text_range(body, (start.0, 0), start)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{Prefs, Session};

    fn slide() -> Session {
        let mut s = Session::with_new();
        s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
        s
    }

    fn fill_of(s: &Session, i: usize) -> Option<deckcraft_model::style::Fill> {
        s.doc().unwrap().shapes()[i].fill.clone()
    }

    #[test]
    fn repeat_changes_what_is_selected_now() {
        let mut s = slide();
        s.execute("shape.insert", &json!({"preset": "rect"})).unwrap();
        s.execute("shape.insert", &json!({"preset": "ellipse"})).unwrap();
        let ids: Vec<_> = s.doc().unwrap().shapes().iter().map(|x| x.id).collect();
        s.execute("shape.fill", &json!({"ids": [ids[0]], "color": "#C00000"})).unwrap();
        s.execute("edit.select", &json!({"ids": [ids[1]]})).unwrap();
        let before = fill_of(&s, 1);
        s.execute("edit.repeat", &json!({})).unwrap();
        assert_eq!(fill_of(&s, 1), fill_of(&s, 0));
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(fill_of(&s, 1), before, "Repeat is one undo step");
        // Undo is not what Repeat repeats.
        s.execute("edit.repeat", &json!({})).unwrap();
        assert_eq!(fill_of(&s, 1), fill_of(&s, 0));
    }

    #[test]
    fn a_recorded_macro_runs_as_one_undo_step_and_is_kept_in_the_settings() {
        let mut s = slide();
        s.execute("tools.recordMacro", &json!({"name": "Box"})).unwrap();
        s.execute("shape.insert", &json!({"preset": "rect"})).unwrap();
        s.execute("shape.fill", &json!({"color": "#C00000"})).unwrap();
        s.execute("edit.undo", &json!({})).unwrap();
        s.execute("edit.redo", &json!({})).unwrap();
        let kept = s.execute("tools.recordMacro", &json!({})).unwrap();
        assert_eq!(kept["steps"], 2, "undo and redo are not part of a macro");

        let saved = serde_json::to_value(&s.prefs).unwrap();
        let mut later = slide();
        later.prefs = serde_json::from_value::<Prefs>(saved).unwrap();
        later.execute("tools.runMacro", &json!({"name": "Box"})).unwrap();
        assert_eq!(later.doc().unwrap().shapes().len(), 1);
        assert_eq!(fill_of(&later, 0), fill_of(&s, 0));
        later.execute("edit.undo", &json!({})).unwrap();
        assert!(later.doc().unwrap().shapes().is_empty());
    }

    #[test]
    fn a_macro_that_fails_changes_nothing_and_cannot_touch_files_or_itself() {
        let mut s = slide();
        for id in ["file.save", "tools.runMacro", "edit.undo", "no.such"] {
            let refused = s.execute("tools.macros", &json!({"define": {"name": "M", "steps": [{"command": id}]}}));
            assert!(refused.is_err(), "{id}");
        }
        let steps = json!([{"command": "shape.insert", "params": {"preset": "rect"}}, {"command": "shape.insert", "params": {"preset": "nonsense"}}]);
        s.execute("tools.macros", &json!({"define": {"name": "M", "steps": steps}})).unwrap();
        assert!(s.execute("tools.runMacro", &json!({"name": "M"})).is_err());
        assert!(s.doc().unwrap().shapes().is_empty());
        s.execute("tools.macros", &json!({"delete": "M"})).unwrap();
        assert!(s.prefs.macros.is_empty());
    }

    #[test]
    fn dictated_phrases_are_typed_at_the_caret_until_the_text_is_left() {
        let mut s = slide();
        assert!(s.execute("tools.dictate", &json!({})).is_err(), "nothing to type into");
        s.execute("insert.textBox", &json!({})).unwrap();
        s.execute("tools.dictate", &json!({})).unwrap();
        s.dictation.hear("=hello world period");
        s.dictation.hear("=how are you question mark");
        assert_eq!(s.take_dictation(), (2, None));
        assert_eq!(s.doc().unwrap().shapes()[0].text.as_ref().unwrap().text(), "Hello world. How are you?");
        s.execute("text.exit", &json!({})).unwrap();
        s.dictation.hear("=lost");
        let (typed, why) = s.take_dictation();
        assert!(typed == 0 && why.is_some() && !s.dictation.on());
    }

    #[test]
    fn the_clipboard_pane_pastes_an_earlier_copy() {
        let mut s = slide();
        s.execute("shape.insert", &json!({"preset": "rect"})).unwrap();
        s.execute("edit.copy", &json!({})).unwrap();
        s.execute("edit.copy", &json!({})).unwrap();
        s.execute("shape.insert", &json!({"preset": "ellipse"})).unwrap();
        s.execute("edit.copy", &json!({})).unwrap();
        let items = s.execute("edit.clipboardItems", &json!({})).unwrap()["items"].as_array().unwrap().len();
        assert_eq!(items, 2, "the same copy is listed once");
        s.execute("edit.pasteItem", &json!({"index": 1})).unwrap();
        let geom = |s: &Session, i: usize| s.doc().unwrap().shapes()[i].geom.clone();
        assert_eq!(geom(&s, 2), geom(&s, 0));
        s.execute("edit.paste", &json!({})).unwrap();
        assert_eq!(geom(&s, 3), geom(&s, 0), "Paste goes on with the item picked");
        assert!(s.execute("edit.pasteItem", &json!({"index": 9})).is_err());
    }

    #[test]
    fn a_model_is_inserted_as_a_picture_inside_the_slide() {
        let mut s = slide();
        let obj = "v 0 0 0\nv 4 0 0\nv 4 1 0\nv 0 1 0\nf 1 2 3 4\n";
        let data = crate::cmd::base64_encode(obj.as_bytes());
        s.execute("insert.model3d", &json!({"data": data, "name": "plate.obj", "view": "front"})).unwrap();
        let doc = s.doc().unwrap();
        let shape = &doc.shapes()[0];
        assert!(matches!(shape.kind, deckcraft_model::ShapeKind::Picture { .. }));
        let x = shape.xfrm.unwrap();
        assert!(x.w > 2.0 * x.h && x.w < doc.doc.slide_size.width, "it keeps its proportions: {x:?}");
        assert!(s.execute("insert.model3d", &json!({"data": data, "name": "plate.txt"})).is_err());
    }
}
