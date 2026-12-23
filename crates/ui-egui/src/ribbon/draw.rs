use super::{Icon, SlideApp, states};
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button, ToggleButton};
use craft::ui::contract::{Props as _, Show as _, TooltipSpec};
use deckcraft_engine::ToolKind;
use serde_json::json;

/// The Tools group's toggles.
pub(super) fn tools() -> [(Icon, &'static str, ToolKind); 3] {
    [
        (Icon::LassoSelect, "Select", ToolKind::Select),
        (Icon::LassoSelect, "Lasso Select", ToolKind::Lasso),
        (Icon::Eraser, "Eraser", ToolKind::Ink { mode: "eraser".into(), color: deckcraft_color::Rgba::BLACK, width: 2.0 }),
    ]
}

/// The Pens group's toggles.
pub(super) fn pens() -> [(Icon, &'static str, ToolKind); 7] {
    [
        (Icon::Pen, "Black Pen", "pen", deckcraft_color::Rgba::rgb(20, 20, 20), 1.5),
        (Icon::Pen, "Red Pen", "pen", deckcraft_color::Rgba::rgb(0xD8, 0x3F, 0x3F), 1.5),
        (Icon::Pen, "Blue Pen", "pen", deckcraft_color::Rgba::rgb(0x2E, 0x6F, 0xD8), 1.5),
        (Icon::Pencil, "Pencil", "pen", deckcraft_color::Rgba::rgb(90, 90, 90), 1.0),
        (Icon::HighlighterPen, "Highlighter", "highlighter", deckcraft_color::Rgba::rgb(255, 230, 0), 10.0),
        (Icon::Pen, "Brush Pen", "pen", deckcraft_color::Rgba::rgb(0x1F, 0x4E, 0x79), 4.5),
        (Icon::Pen, "Fountain Pen", "pen", deckcraft_color::Rgba::BLACK, 2.25),
    ]
    .map(|(icon, label, mode, color, width)| (icon, label, ToolKind::Ink { mode: mode.into(), color, width }))
}

/// Opens the drawing tools and ink conversion groups.
pub(crate) fn draw(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("tools", tl!("Tools"), Icon::LassoSelect.id().into()), |ui| {
        for (icon, label, kind) in tools() {
            ToggleButton::command(states::tool_ref(&kind, false)).label(tl!(label)).icon(icon.id()).arrangement(Arrangement::Stacked).show(ui);
        }
        ToggleButton::command("view.ruler").label(tl!("Ruler")).icon(Icon::Ruler.id()).arrangement(Arrangement::Stacked).show(ui);
    });
    row.group(RibbonGroup::new("pens", tl!("Pens"), Icon::Pen.id().into()), |ui| {
        let pen = ToolKind::Ink { mode: "pen".into(), color: deckcraft_color::Rgba::rgb(20, 20, 20), width: 1.5 };
        ToggleButton::command(states::tool_ref(&pen, false)).label(tl!("Pen")).icon(Icon::Pen.id()).arrangement(Arrangement::Stacked).show(ui);
        for (icon, label, kind) in pens() {
            ToggleButton::command(states::tool_ref(&kind, false)).label(tl!(label)).icon(icon.id()).arrangement(Arrangement::Stacked).show(ui);
        }
    });
    row.group(RibbonGroup::new("convert", tl!("Convert"), Icon::InkToShape.id().into()), |ui| {
        let has_ink = app.session.doc().is_ok_and(|d| d.shapes().iter().any(|s| matches!(s.kind, deckcraft_model::ShapeKind::Ink { .. })));
        if Button::new(tl!("Ink to Shape"))
            .icon(Icon::InkToShape.id())
            .arrangement(Arrangement::Stacked)
            .enabled(has_ink)
            .tooltip(TooltipSpec::new(tl!("Ink to Shape: turn drawn lines, rectangles, ovals and triangles into shapes")))
            .show(ui)
            .clicked()
        {
            let select = states::tool_ref(&ToolKind::Select, false);
            let _ = app.run(&select.id, select.params);
            let _ = app.run("draw.inkToShape", json!({}));
        }
        let text = Button::new(tl!("Ink to Text")).icon(Icon::InkToText.id()).arrangement(Arrangement::Stacked).enabled(has_ink).tooltip(
            TooltipSpec::new(tl!("Ink to Text: turn printed letters written with the pen into typed text (not joined writing)"))
                .disabled_text(tl!("Write something with the pen first")),
        );
        if text.show(ui).clicked() {
            let select = states::tool_ref(&ToolKind::Select, false);
            let _ = app.run(&select.id, select.params);
            let _ = app.run("draw.inkToText", json!({}));
        }
        let math = Button::new(tl!("Ink to Math")).icon(Icon::InkToMath.id()).arrangement(Arrangement::Stacked).enabled(has_ink).tooltip(
            TooltipSpec::new(tl!("Ink to Math: turn an equation written with the pen into text"))
                .disabled_text(tl!("Write an equation with the pen first")),
        );
        if math.show(ui).clicked() {
            let select = states::tool_ref(&ToolKind::Select, false);
            let _ = app.run(&select.id, select.params);
            let _ = app.run("draw.inkToMath", json!({}));
        }
    });
    super::missing::draw(app, row);
}
