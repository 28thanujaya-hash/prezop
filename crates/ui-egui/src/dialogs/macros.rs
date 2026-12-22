//! The Macros dialog (View › Macros) over the host's named-list dialog: run, delete and record.

use craft::ui::dialog::{DialogHost, DialogId, DialogResult, dialog_id};
use craft::ui::patterns::form_dialogs::{ActionEnabled, HostedListManager, ListManagerAction, ListManagerEntry};
use craft::ui::runtime::env::{Word, WordTemplate};
use egui::Context;
use serde_json::{Value, json};

use crate::SlideApp;

pub(crate) const KEY: &str = "macros";

/// Opens the kept macros with their number of steps.
pub(crate) fn open(app: &mut SlideApp, _ctx: &Context, host: &mut DialogHost, _params: &Value) -> Result<Option<DialogId>, String> {
    let recording = app.session.recording.is_some();
    let mut actions = vec![
        ListManagerAction::new("run", Word::plain("Run"), if recording { ActionEnabled::Never } else { ActionEnabled::on_entry() }),
        ListManagerAction::new("delete", Word::plain("Delete"), ActionEnabled::on_entry()).keeps_open(),
    ];
    actions.push(if recording {
        ListManagerAction::new("record", Word::plain("Stop Recording"), ActionEnabled::Always)
    } else {
        ListManagerAction::new("record", Word::plain("Record"), ActionEnabled::OnNewName)
    });
    let name = (1..).map(|n| format!("Macro{n}")).find(|name| !app.session.prefs.macros.contains_key(name)).unwrap_or_default();
    let dialog = HostedListManager::new(KEY, Word::plain(tl!("Macros")), Word::plain(tl!("Macro name:")), actions).entries(entries(app)).name(name);
    Ok(Some(host.open(dialog)))
}

/// Applies what was chosen in the dialog.
pub(crate) fn pump(app: &mut SlideApp, _ctx: &Context, host: &mut DialogHost) {
    let id = dialog_id(KEY);
    if let Some(choice) = host.get_mut_by_id::<HostedListManager>(id).and_then(HostedListManager::take_choice)
        && choice.action == "delete"
    {
        let _ = app.run("tools.macros", json!({"delete": choice.name}));
        if let Some(dialog) = host.get_mut_by_id::<HostedListManager>(id) {
            dialog.set_entries(entries(app));
        }
    }
    if let Some(DialogResult::Ok(choice)) = host.take_by_id::<HostedListManager>(id) {
        match choice.action.as_str() {
            "run" => {
                let _ = app.run("tools.runMacro", json!({"name": choice.name}));
            }
            "record" => record(app, Some(&choice.name)),
            _ => {}
        }
    }
}

/// Starts recording a macro, or stops and keeps the one being recorded, and says which.
pub(crate) fn record(app: &mut SlideApp, name: Option<&str>) {
    let Ok(done) = app.run("tools.recordMacro", name.map_or_else(|| json!({}), |name| json!({"name": name}))) else { return };
    let name = done["name"].as_str().unwrap_or_default();
    let (steps, skipped) = (done["steps"].as_u64().unwrap_or(0), done["skipped"].as_u64().unwrap_or(0));
    let mut message = if done["recording"] == true {
        format!("Recording {name}. Use View › Macros › Stop Recording when you are done.")
    } else if steps == 0 {
        "Nothing was recorded, so no macro was kept.".into()
    } else {
        format!("{name} is kept, with {steps} steps.")
    };
    if skipped > 0 {
        message.push_str(&format!(" {skipped} steps were too large to keep, such as a picture, and are not in it."));
    }
    app.set_status(message);
}

fn entries(app: &SlideApp) -> Vec<ListManagerEntry> {
    let count = WordTemplate::new(app.host.words().get(Word::plain("({n} steps)")));
    let macros = app.session.prefs.macros.iter();
    macros.map(|(name, steps)| ListManagerEntry::new(name, name).detail(count.fill(&[("n", &steps.len().to_string())]))).collect()
}
