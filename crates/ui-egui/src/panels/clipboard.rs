use super::{SlideApp, Ui, json, run};
use craft::behavior::{ColumnKey, ColumnWidth, keyed};
use craft::i18n::Word;
use craft::ui::buttons::Button;
use craft::ui::contract::{ActivateOn, CollectionEvent, ColumnSpec, Props as _, SelectMode, Show as _, ShowCollection as _, Sizing};
use craft::ui::display::{Shade, Text};
use craft::ui::list::{List, ListRow};
use deckcraft_engine::Clipboard;

/// What a copy is called in the list: its first words, else how much of what it holds.
fn title(clip: &Clipboard) -> String {
    let words: String = clip.plain.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
    let count = |one: &'static str, many: &'static str, n: usize| {
        let text = if n == 1 { tl!(one) } else { tl!(many) };
        crate::i18n::fmt(text, &[("n", &n.to_string())])
    };
    let kind = if !clip.slides.is_empty() {
        count("1 slide", "{n} slides", clip.slides.len())
    } else if !clip.shapes.is_empty() {
        count("1 object", "{n} objects", clip.shapes.len())
    } else {
        return words;
    };
    if words.is_empty() { kind } else { format!("{kind}: {words}") }
}

/// Lists what was copied in PrezoP, newest first; a click pastes it.
pub(super) fn clipboard(app: &mut SlideApp, ui: &mut Ui) {
    if app.session.clipboard_history.is_empty() {
        Text::new(Word::plain(tl!("What you copy in PrezoP is kept here, to paste again later."))).shade(Shade::Muted).show(ui);
        return;
    }
    if Button::new(Word::plain(tl!("Clear All"))).show(ui).clicked() {
        run(app, "edit.clipboardItems", json!({"clear": true}));
        return;
    }
    Text::new(Word::plain(tl!("Click an item to paste it."))).shade(Shade::Muted).show(ui);
    let items: Vec<(usize, String)> = app.session.clipboard_history.iter().map(title).enumerate().collect();
    let source = keyed(&items, |(at, _)| *at);
    const ITEM: ColumnKey = ColumnKey::new("item");
    let out = List::<usize>::new(Word::plain("Clipboard"))
        .select(SelectMode::None)
        .activate(ActivateOn::Click)
        .natural_height(true)
        .sizing(Sizing::Fill)
        .columns(vec![ColumnSpec::new(ITEM, Word::plain("Item"), ColumnWidth::fill(1.0))])
        .header(false)
        .show_items(ui, &source, &mut |at, _| {
            let text = items.get(*at).map(|(_, text)| text.clone()).unwrap_or_default();
            ListRow::new(text.clone()).cell(ITEM, text)
        });
    for event in out.events {
        if let CollectionEvent::Activate(at) = event
            && let Ok(reply) = app.run("edit.pasteItem", json!({"index": at}))
        {
            // Ctrl+V reads the system clipboard, so it gets the picked item too.
            app.offer_clipboard(ui.ctx(), &reply);
        }
    }
}
