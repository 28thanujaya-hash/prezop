use super::{SlideApp, Ui, Value, json, run};
use craft::behavior::{ColumnKey, ColumnWidth, keyed};
use craft::i18n::Word;
use craft::ui::choice::Segmented;
use craft::ui::contract::{ActivateOn, Bind, CollectionEvent, ColumnSpec, Entry, Props as _, SelectMode, Show as _, ShowCollection as _, Sizing};
use craft::ui::display::{Shade, Text};
use craft::ui::list::{List, ListRow};

/// The changes last worked out, and what they were worked out from.
type Kept = ((u64, u64, usize, bool), Vec<Value>);

/// One line for a change: what happened to which slide, and in what.
fn title(change: &Value) -> String {
    let text = match change["kind"].as_str() {
        Some("added") => tl!("Slide {n} added"),
        Some("removed") => tl!("Slide {n} deleted"),
        _ => tl!("Slide {n} changed"),
    };
    let number = change["number"].as_u64().unwrap_or(0).to_string();
    let head = crate::i18n::fmt(text, &[("n", &number)]);
    let details: Vec<&str> = change["details"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if details.is_empty() { head } else { format!("{head}: {}", details.join("; ")) }
}

/// Lists what changed in the presentation since it was opened or last saved; a click goes to the slide.
pub(super) fn changes(app: &mut SlideApp, ui: &mut Ui) {
    let choice = ui.scope_id().with("changes.since");
    let mut saved = ui.data(|d| d.get_temp::<bool>(choice)).unwrap_or(false);
    let entries = [Entry::new(false, Word::plain(tl!("Since opening"))), Entry::new(true, Word::plain(tl!("Since last save")))];
    if let Some(picked) = Segmented::new(Word::plain(tl!("Show Changes")), Bind::given(saved), &entries).show(ui).events.committed() {
        saved = *picked;
        ui.data_mut(|d| d.insert_temp(choice, saved));
    }
    let Some(st) = app.session.active() else { return };
    let before = if saved { &st.saved_doc } else { &st.opened_doc };
    let key = (st.uid, st.revision, std::sync::Arc::as_ptr(before) as usize, saved);
    // Comparing the presentations is slow work for every frame: it is done again after an edit only.
    let kept_at = ui.scope_id().with("changes.kept");
    let kept = ui.data(|d| d.get_temp::<Kept>(kept_at)).filter(|(of, _)| *of == key);
    let found = kept.map(|(_, found)| found).unwrap_or_else(|| {
        let since = if saved { "saved" } else { "opened" };
        let reply = app.session.execute("review.showChanges", &json!({"since": since})).unwrap_or_default();
        let found = reply["changes"].as_array().cloned().unwrap_or_default();
        ui.data_mut(|d| d.insert_temp(kept_at, (key, found.clone())));
        found
    });
    if found.is_empty() {
        Text::new(Word::plain(tl!("Nothing has changed."))).shade(Shade::Muted).show(ui);
        return;
    }
    Text::new(Word::plain(tl!("Click a change to go to its slide."))).shade(Shade::Muted).show(ui);
    let items: Vec<(usize, String)> = found.iter().map(title).enumerate().collect();
    let source = keyed(&items, |(at, _)| *at);
    const ITEM: ColumnKey = ColumnKey::new("change");
    let out = List::<usize>::new(Word::plain(tl!("Changes")))
        .select(SelectMode::None)
        .activate(ActivateOn::Click)
        .natural_height(true)
        .sizing(Sizing::Fill)
        .columns(vec![ColumnSpec::new(ITEM, Word::plain(tl!("Change")), ColumnWidth::fill(1.0))])
        .header(false)
        .show_items(ui, &source, &mut |at, _| {
            let text = items.get(*at).map(|(_, text)| text.clone()).unwrap_or_default();
            ListRow::new(text.clone()).cell(ITEM, text)
        });
    for event in out.events {
        if let CollectionEvent::Activate(at) = event
            && let Some(slide) = found.get(at).and_then(|c| c["slide"].as_u64())
        {
            run(app, "slide.go", json!({"index": slide}));
        }
    }
}
