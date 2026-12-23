use super::{Icon, SlideApp, json};
use craft::keymap::CommandRef;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button, ToggleButton};
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _, TooltipSpec};
use craft::ui::layout_components::Stack;
use craft::ui::runtime::commands;

/// Opens proofing, comparison and comment commands.
pub(crate) fn review(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("review.proofing", "Proofing", Icon::Spelling.id().into()), |ui| {
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "spelling"})))
            .icon(Icon::Spelling.id())
            .label(tl!("Spelling"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Button::command("review.thesaurusPane").icon(Icon::Thesaurus.id()).label(tl!("Thesaurus")).arrangement(Arrangement::Stacked).show(ui);
    });
    row.group(RibbonGroup::new("review.accessibility", "Accessibility", Icon::Accessibility.id().into()), |ui| {
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "accessibility"})))
            .icon(Icon::Accessibility.id())
            .label(crate::i18n::t_flat("Check Accessibility"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    row.group(RibbonGroup::new("review.language", "Language", Icon::Language.id().into()), |ui| {
        Button::new(tl!("Translate"))
            .icon(Icon::Translate.id())
            .arrangement(Arrangement::Stacked)
            .enabled(false)
            .tooltip(TooltipSpec::new(tl!("Translate")).disabled_text(tl!("Translation needs a language model (not bundled)")))
            .show(ui);
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "language"})))
            .icon(Icon::Language.id())
            .label(tl!("Language"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    row.group(RibbonGroup::new("review.compare", "Compare", Icon::Compare.id().into()), |ui| {
        Button::command("app.compareDialog").icon(Icon::Compare.id()).label(tl!("Compare")).arrangement(Arrangement::Stacked).show(ui);
        let comparing = commands::resolve(ui.ctx(), "review.endCompare").enabled;
        Button::command(CommandRef::with_params("review.accept", json!({"all": true})))
            .icon(Icon::Check.id())
            .label(crate::i18n::t_flat("Accept All"))
            .enabled(comparing)
            .arrangement(Arrangement::Stacked)
            .show(ui);
        if Button::command("review.endCompare").icon(Icon::Close.id()).label(tl!("End Review")).arrangement(Arrangement::Stacked).show(ui).clicked()
            && app.ui.pane.as_deref() == Some("revisions")
        {
            // The pane close follows End Review in the bound command's dispatch queue.
            let _ = commands::fire(ui.ctx(), CommandRef::with_params("view.pane", json!({"pane": null})), commands::FireSource::Pointer);
        }
    });
    row.group(RibbonGroup::new("review.changes", "Changes", Icon::Compare.id().into()), |ui| {
        Button::command(CommandRef::with_params("view.pane", json!({"pane": "changes"})))
            .icon(Icon::Compare.id())
            .label(tl!("Show Changes"))
            .arrangement(Arrangement::Stacked)
            .tooltip(TooltipSpec::new(tl!("Show Changes: what changed since this presentation was opened or saved")))
            .show(ui);
    });
    row.group(RibbonGroup::new("review.comments", "Comments", Icon::ShowComments.id().into()), |ui| {
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "comment"})))
            .icon(Icon::NewComment.id())
            .label(tl!("New Comment"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Stack::new().show(ui, |ui, _| {
            let params = match app.ui.comment_focus {
                Some((slide, index)) if app.session.active().is_some_and(|d| d.selection.slide == slide) => json!({"slide": slide, "index": index}),
                _ => json!({}),
            };
            // Without a chosen comment, Previous starts from the last one on this slide.
            let back = match (params.get("index"), app.session.active()) {
                (None, Some(d)) => json!({"slide": d.selection.slide + 1}),
                _ => params.clone(),
            };
            Button::command(CommandRef::with_params("comment.prev", back)).icon(Icon::PrevComment.id()).label(tl!("Previous")).show(ui);
            Button::command(CommandRef::with_params("comment.next", params)).icon(Icon::NextComment.id()).label(tl!("Next")).show(ui);
        });
        // Delete takes the chosen comment only; a slide's single comment needs no choosing.
        let chosen = app.session.active().and_then(|d| {
            let count = d.doc.slides.get(d.selection.slide)?.comments.len();
            match app.ui.comment_focus {
                Some((slide, index)) if slide == d.selection.slide && index < count => Some(index),
                _ => (count == 1).then_some(0),
            }
        });
        Button::command(CommandRef::with_params("comment.delete", json!({"index": chosen})))
            .icon(Icon::DeleteComment.id())
            .label(tl!("Delete"))
            .arrangement(Arrangement::Stacked)
            .enabled(chosen.is_some())
            .tooltip(TooltipSpec::new(tl!("Delete")).disabled_text(tl!("Choose a comment first")))
            .show(ui);
        ToggleButton::command(CommandRef::with_params("view.pane", json!({"pane": "comments", "toggle": true})))
            .icon(Icon::ShowComments.id())
            .label(crate::i18n::t_flat("Show Comments"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    super::missing::review(app, row);
}
