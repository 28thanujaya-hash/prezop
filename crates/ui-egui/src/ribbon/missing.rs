//! Ribbon buttons from the missing-command plan. Each one calls a command that already
//! exists, or `app.notice` when the service is not in this app.

use super::galleries::shapes_gallery;
use super::{Icon, SlideApp};
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button, ToggleButton};
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _, TooltipSpec, Trigger};
use craft::ui::controls::disclosure::DisclosureGlyph;
use craft::ui::menu::{Menu, MenuItem};
use craft::ui::runtime::access::PopupKind;
use craft::ui::runtime::commands::CommandRef;
use serde_json::{Value, json};

fn say(app: &mut SlideApp, ui: &mut egui::Ui, label: &'static str, icon: Icon, message: &'static str) {
    if Button::new(tl!(label)).icon(icon.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
        let _ = app.run("app.notice", json!({"message": message}));
    }
}

fn menu(app: &mut SlideApp, ui: &mut egui::Ui, label: &'static str, icon: Icon, rows: &[(&'static str, &'static str, Value)]) {
    let opener = Button::new(tl!(label))
        .icon(icon.id())
        .arrangement(Arrangement::Stacked)
        .trailing_icon(DisclosureGlyph::menu_button())
        .popup(PopupKind::Menu)
        .show(ui);
    Menu::new(tl!(label)).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
        for (text, id, params) in rows {
            if MenuItem::command(CommandRef::with_params(*id, params.clone())).label(tl!(*text)).show(ui).ran {
                cx.request_close();
            }
        }
    });
    let _ = app;
}

fn run(ui: &mut egui::Ui, label: &'static str, icon: Icon, id: &'static str, params: Value) {
    Button::command(CommandRef::with_params(id, params)).icon(icon.id()).label(tl!(label)).arrangement(Arrangement::Stacked).show(ui);
}

pub(super) fn home(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("home.addins", "Add-ins", Icon::More.id().into()), |ui| {
        say(app, ui, "Add-ins", Icon::More, "An add-in store is not in this app.");
    });
    row.group(RibbonGroup::new("home.suggestions", "Designer", Icon::DesignIdeas.id().into()), |ui| {
        say(app, ui, "Design Suggestions", Icon::DesignIdeas, "Design Suggestions is not in this app.");
    });
    row.group(RibbonGroup::new("home.voice", "Voice", Icon::Record.id().into()), |ui| {
        say(app, ui, "Dictate", Icon::Record, "Speech recognition is not in this app.");
    });
    row.group(RibbonGroup::new("home.findReplace", "Editing", Icon::Search.id().into()), |ui| {
        menu(app, ui, "Find and Replace", Icon::Search, &[("Find", "app.find", json!({})), ("Replace", "app.replace", json!({}))]);
        run(ui, "Format Object…", Icon::FormatBackground, "view.pane", json!({"pane": "format"}));
    });
    row.group(RibbonGroup::new("home.officeClipboard", "Clipboard", Icon::Paste.id().into()), |ui| {
        say(app, ui, "Office Clipboard…", Icon::Paste, "This app keeps one copied item. A pane of recent copies is not in this app.");
    });
}

pub(super) fn insert(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("insert.models", "Illustrations", Icon::Models3d.id().into()), |ui| {
        say(app, ui, "3D Models", Icon::Models3d, "A 3D model file cannot be placed yet. There is no reader in this app.");
        say(app, ui, "Cameo", Icon::Cameo, "A camera picture is not part of this file editor.");
    });
    row.group(RibbonGroup::new("insert.object", "Text", Icon::Object.id().into()), |ui| {
        say(app, ui, "Object…", Icon::Object, "Embedding another program's object needs the operating system, and is not in this app.");
    });
    row.group(RibbonGroup::new("insert.capture", "Media", Icon::ScreenRecording.id().into()), |ui| {
        say(app, ui, "Screen Recording…", Icon::ScreenRecording, "Screen recording is not in this app.");
    });
}

pub(super) fn draw(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("draw.undo", "History", Icon::Undo.id().into()), |ui| {
        Button::command("edit.undo").icon(Icon::Undo.id()).label(tl!("Undo Last")).arrangement(Arrangement::Stacked).show(ui);
        Button::new(tl!("Can't Repeat"))
            .icon(Icon::Redo.id())
            .arrangement(Arrangement::Stacked)
            .enabled(false)
            .tooltip(TooltipSpec::new(tl!("Can't Repeat")).disabled_text(tl!("Nothing to repeat")))
            .show(ui);
    });
    row.group(RibbonGroup::new("draw.lasso", "Tools", Icon::LassoSelect.id().into()), |ui| {
        ToggleButton::command(super::states::tool_ref(&deckcraft_engine::ToolKind::Select, false))
            .label(tl!("Lasso Select"))
            .icon(Icon::LassoSelect.id())
            .arrangement(Arrangement::Stacked)
            .show(ui);
        if Button::new(tl!("Ink Help")).icon(Icon::Help.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
            let _ = app.run("app.palette", json!({}));
        }
        Button::command("review.inkReplay").icon(Icon::InkToShape.id()).label(tl!("Ink Replay")).arrangement(Arrangement::Stacked).show(ui);
    });
}

pub(super) fn design(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    let names: Vec<String> = deckcraft_model::theme::builtin_themes().iter().map(|theme| theme.name.clone()).collect();
    row.group(RibbonGroup::new("design.slideThemes", "Themes", Icon::Themes.id().into()), |ui| {
        let opener = Button::new(tl!("SlideThemesGallery"))
            .icon(Icon::Themes.id())
            .arrangement(Arrangement::Stacked)
            .trailing_icon(DisclosureGlyph::menu_button())
            .popup(PopupKind::Menu)
            .show(ui);
        Menu::new(tl!("SlideThemesGallery")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
            for name in &names {
                if MenuItem::command(CommandRef::with_params("design.theme", json!({"name": name}))).label(name.clone()).show(ui).ran {
                    cx.request_close();
                }
            }
        });
        say(app, ui, "Design Suggestions", Icon::DesignIdeas, "Design Suggestions is not in this app.");
    });
}

pub(super) fn transitions(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    let kinds: Vec<(&str, &str)> = deckcraft_model::anim::TRANSITIONS.iter().map(|row| (row.0, row.1)).collect();
    row.group(RibbonGroup::new("transitions.named", "Transition to This Slide", Icon::EffectOptions.id().into()), |ui| {
        let opener = Button::new(tl!("AnimationTransitionGallery"))
            .icon(Icon::EffectOptions.id())
            .arrangement(Arrangement::Stacked)
            .trailing_icon(DisclosureGlyph::menu_button())
            .popup(PopupKind::Menu)
            .show(ui);
        Menu::new(tl!("AnimationTransitionGallery")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
            for (kind, label) in &kinds {
                if MenuItem::command(CommandRef::with_params("transition.set", json!({"kind": kind}))).label(tl!(*label)).show(ui).ran {
                    cx.request_close();
                }
            }
        });
    });
    let _ = app;
}

pub(super) fn slide_show(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("show.captions", "Captions & Subtitles", Icon::Subtitles.id().into()), |ui| {
        say(app, ui, "Always Use Subtitles", Icon::Subtitles, "Subtitles are not in this app.");
        say(app, ui, "Subtitle Settings", Icon::Subtitles, "Subtitles are not in this app.");
    });
    row.group(RibbonGroup::new("show.setupExtra", "Set Up", Icon::SetUpShow.id().into()), |ui| {
        say(app, ui, "Keep Slides Updated", Icon::SetUpShow, "Keeping slides updated from a shared file is not in this app.");
        say(app, ui, "Rehearse with Coach", Icon::Coach, "Rehearse with Coach is not in this app.");
        run(ui, "Monitor", Icon::PresenterView, "show.presenter", json!({"monitor": 0}));
    });
}

pub(super) fn record(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("record.capture", "Record", Icon::Record.id().into()), |ui| {
        say(app, ui, "Screen Recording", Icon::ScreenRecording, "Screen recording is not in this app.");
        say(app, ui, "Clear Recording", Icon::Record, "There is no recording in this app to clear.");
        say(app, ui, "Preview", Icon::Play, "There is no recording in this app to preview.");
        say(app, ui, "Reset to Cameo", Icon::Cameo, "A camera picture is not part of this file editor.");
        run(ui, "Save as Show", Icon::Export, "app.exportDialog", json!({}));
        run(ui, "Export to Video", Icon::Export, "app.exportDialog", json!({}));
    });
}

pub(super) fn review(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("review.ink", "Ink", Icon::Pen.id().into()), |ui| {
        ToggleButton::command("review.hideInk").icon(Icon::EyeOff.id()).label(tl!("Hide Ink")).arrangement(Arrangement::Stacked).show(ui);
    });
    row.group(RibbonGroup::new("review.read", "Comments", Icon::NewComment.id().into()), |ui| {
        run(ui, "Mark All as Read", Icon::NewComment, "comment.resolve", json!({"all": true, "resolved": true}));
    });
    row.group(RibbonGroup::new("review.changes", "Compare", Icon::Compare.id().into()), |ui| {
        say(app, ui, "Show Changes", Icon::Compare, "Shared-file history is not in this app.");
    });
}

pub(super) fn view(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("view.arrange", "Window", Icon::NewWindow.id().into()), |ui| {
        say(app, ui, "Arrange All", Icon::NewWindow, "Arranging windows is not in this app. New Window opens a second view of this presentation.");
        say(app, ui, "Cascade", Icon::NewWindow, "Cascading windows is not in this app. New Window opens a second view of this presentation.");
        run(ui, "Switch Windows", Icon::NewWindow, "view.newWindow", json!({}));
        say(app, ui, "Move Split", Icon::More, "There is no split in this app to move.");
    });
    row.group(RibbonGroup::new("view.color", "Color/Grayscale", Icon::Grayscale.id().into()), |ui| {
        run(ui, "Black and White", Icon::Grayscale, "view.grayscale", json!({"on": true}));
        run(ui, "Color", Icon::Palette, "view.grayscale", json!({"on": false}));
    });
    row.group(RibbonGroup::new("view.gridSettings", "Show", Icon::Gridlines.id().into()), |ui| {
        run(ui, "Grid Settings…", Icon::Settings, "view.gridOptions", json!({}));
    });
    row.group(RibbonGroup::new("view.macros", "Macros", Icon::Macros.id().into()), |ui| {
        say(app, ui, "Macros", Icon::Macros, "A macro runner is not in this app.");
    });
}

pub(crate) fn help(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("help.main", "Help", Icon::Help.id().into()), |ui| {
        if Button::new(tl!("Help")).icon(Icon::Search.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
            let _ = app.run("app.palette", json!({}));
        }
        say(app, ui, "Contact Support", Icon::Help, "Contact Support is not in this app.");
        say(app, ui, "Feedback", Icon::Help, "Feedback is not in this app.");
        say(app, ui, "Show Training", Icon::Help, "Training is not in this app.");
        say(app, ui, "What's New", Icon::Help, "What's New is not in this app.");
        say(app, ui, "Get PowerPoint Mobile App", Icon::Help, "The PowerPoint mobile app is not in this app.");
    });
}

pub(super) fn table_design(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("table.pens", "Draw Borders", Icon::Borders.id().into()), |ui| {
        pen_menu(app, ui, "Pen Color", &[("Black", "#000000"), ("Blue", "#2E75B6"), ("Red", "#C00000"), ("Green", "#548235")], "color");
        pen_menu(app, ui, "Pen Style", &[("Solid", "solid"), ("Dash", "dash"), ("Dot", "sysDot"), ("Dash Dot", "dashDot")], "dash");
        pen_menu(app, ui, "Pen Weight", &[("0.5 pt", "0.5"), ("1 pt", "1"), ("1.5 pt", "1.5"), ("2.25 pt", "2.25"), ("3 pt", "3")], "width");
    });
    row.group(RibbonGroup::new("table.wordart", "WordArt Styles", Icon::TextEffects.id().into()), |ui| {
        text_fill(app, ui);
        text_effects(app, ui);
        format_text(app, ui);
    });
}

fn pen_menu(app: &mut SlideApp, ui: &mut egui::Ui, label: &'static str, rows: &[(&'static str, &'static str)], field: &'static str) {
    let opener = Button::new(tl!(label))
        .icon(Icon::Borders.id())
        .arrangement(Arrangement::Stacked)
        .trailing_icon(DisclosureGlyph::menu_button())
        .popup(PopupKind::Menu)
        .show(ui);
    Menu::new(tl!(label)).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
        for (text, value) in rows {
            if MenuItem::new(tl!(*text)).show(ui).ran {
                app.table_pen[field] = if field == "width" { json!(value.parse::<f64>().unwrap_or(1.0)) } else { json!(value) };
                let mut params = app.table_pen.clone();
                params["which"] = json!("all");
                let _ = app.run("table.borders", params);
                cx.request_close();
            }
        }
    });
}

pub(super) fn table_layout(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("table.lock", "Cell Size", Icon::Lock.id().into()), |ui| {
        ToggleButton::command("view.tableLock").icon(Icon::Lock.id()).label(tl!("Lock Aspect Ratio")).arrangement(Arrangement::Stacked).show(ui);
    });
    row.group(RibbonGroup::new("table.grid", "Table", Icon::Gridlines.id().into()), |ui| {
        ToggleButton::command("view.tableGridlines").icon(Icon::Gridlines.id()).label(tl!("View Gridlines")).arrangement(Arrangement::Stacked).show(ui);
    });
    let _ = app;
}

pub(super) fn picture(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("picture.extra", "Adjust", Icon::CompressPictures.id().into()), |ui| {
        say(app, ui, "Edit Picture", Icon::ChangePicture, "An external picture editor is not wired.");
        menu(
            app,
            ui,
            "Picture Quality",
            Icon::CompressPictures,
            &[
                ("HD (330 ppi)", "picture.compress", json!({"ppi": 330})),
                ("Print (220 ppi)", "picture.compress", json!({"ppi": 220})),
                ("Web (150 ppi)", "picture.compress", json!({"ppi": 150})),
                ("E-mail (96 ppi)", "picture.compress", json!({"ppi": 96})),
            ],
        );
    });
    row.group(RibbonGroup::new("picture.layout", "Picture Styles", Icon::SmartArt.id().into()), |ui| {
        menu(
            app,
            ui,
            "Picture Layout",
            Icon::SmartArt,
            &[
                ("Picture List", "insert.smartArt", json!({"kind": "pictureList", "items": ["Picture"]})),
                ("Picture Caption", "insert.smartArt", json!({"kind": "pictureCaption", "items": ["Picture"]})),
                ("Picture Process", "insert.smartArt", json!({"kind": "pictureProcess", "items": ["Picture"]})),
                ("Picture Horizontal List", "insert.smartArt", json!({"kind": "pictureHList", "items": ["Picture"]})),
            ],
        );
        run(ui, "Selection Pane…", Icon::SelectionPane, "view.pane", json!({"pane": "selection"}));
    });
}

pub(super) fn shape(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("shape.object", "Shape Styles", Icon::FormatBackground.id().into()), |ui| {
        run(ui, "Format Object…", Icon::FormatBackground, "view.pane", json!({"pane": "format"}));
        text_styles(app, ui);
    });
}

pub(super) fn chart_design(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("chart.layouts", "Chart Layouts", Icon::ChartStyles.id().into()), |ui| {
        menu(
            app,
            ui,
            "Quick Layout",
            Icon::ChartStyles,
            &[
                ("Title and legend", "chart.options", json!({"title": "Chart Title", "legend": "b", "dataLabels": false})),
                ("Title and labels", "chart.options", json!({"title": "Chart Title", "dataLabels": true})),
                ("Clean", "chart.options", json!({"title": null, "legend": null, "dataLabels": false, "gridlines": false})),
            ],
        );
        menu(
            app,
            ui,
            "ChartStylesGallery",
            Icon::ChartStyles,
            &[
                ("Colorful", "chart.options", json!({"palette": "colorful"})),
                ("Monochrome", "chart.options", json!({"palette": "monochrome"})),
            ],
        );
    });
    row.group(RibbonGroup::new("chart.dataExtra", "Data", Icon::EditData.id().into()), |ui| {
        run(ui, "Switch Row/Column", Icon::SwitchRowCol, "chart.data", json!({"swap": true}));
        run(ui, "Select Data…", Icon::EditData, "app.dialog", json!({"id": "chartData"}));
        run(ui, "Refresh Data", Icon::EditData, "chart.data", json!({"refresh": true}));
    });
}

pub(super) fn chart_format(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("chart.selection", "Current Selection", Icon::FormatBackground.id().into()), |ui| {
        run(ui, "Format Object…", Icon::FormatBackground, "view.pane", json!({"pane": "format"}));
        run(ui, "Format Selection", Icon::FormatBackground, "view.pane", json!({"pane": "format"}));
        run(ui, "Reset to Match Style", Icon::ChartStyles, "chart.options", json!({"textColor": null}));
        run(ui, "Selection Pane…", Icon::SelectionPane, "view.pane", json!({"pane": "selection"}));
    });
    row.group(RibbonGroup::new("chart.wordart", "WordArt Styles", Icon::TextEffects.id().into()), |ui| {
        text_fill(app, ui);
        text_effects(app, ui);
        format_text(app, ui);
        text_styles(app, ui);
    });
    row.group(RibbonGroup::new("chart.shapes", "Insert Shapes", Icon::Shapes.id().into()), |ui| {
        let opener = Button::new(tl!("ShapesInsertGallery"))
            .icon(Icon::Shapes.id())
            .arrangement(Arrangement::Stacked)
            .trailing_icon(DisclosureGlyph::menu_button())
            .popup(PopupKind::Menu)
            .show(ui);
        Menu::new(tl!("ShapesInsertGallery")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
            if let Some(preset) = shapes_gallery(ui, cx) {
                let _ = app.run("tool.set", json!({"kind": "shape", "preset": preset}));
                cx.request_close();
            }
        });
    });
}

pub(super) fn smartart(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    let index = app.ui.smartart_row;
    row.group(RibbonGroup::new("diagram.bullets", "Create Graphic", Icon::Bullets.id().into()), |ui| {
        run(ui, "Add Bullet", Icon::Bullets, "smartArt.addNode", json!({"index": index, "position": "below"}));
        if Button::new(tl!("Move Before")).icon(Icon::InsertAbove.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
            move_node(app, -1);
        }
        if Button::new(tl!("Move After")).icon(Icon::InsertBelow.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
            move_node(app, 1);
        }
    });
    row.group(RibbonGroup::new("diagram.reset", "Reset", Icon::ResetSlide.id().into()), |ui| {
        run(ui, "Reset Graphic", Icon::ResetSlide, "smartArt.style", json!({"style": "flat"}));
    });
}

fn move_node(app: &mut SlideApp, delta: isize) {
    let Ok(value) = app.run("smartArt.nodes", json!({})) else { return };
    let Some(mut nodes) = value.get("nodes").and_then(Value::as_array).cloned() else { return };
    if nodes.is_empty() {
        return;
    }
    let i = app.ui.smartart_row.min(nodes.len() - 1);
    let j = i as isize + delta;
    if j < 0 || j as usize >= nodes.len() {
        app.set_status("That node cannot move further.");
        return;
    }
    nodes.swap(i, j as usize);
    let _ = app.run("smartArt.setNodes", json!({"nodes": nodes}));
}

pub(super) fn colors(app: &mut SlideApp, row: &mut RibbonRow<'_>, id: &'static str) {
    let names: Vec<String> = deckcraft_model::theme::builtin_color_schemes().iter().map(|scheme| scheme.name.clone()).collect();
    row.group(RibbonGroup::new(id, "Themes", Icon::Palette.id().into()), |ui| {
        let opener = Button::new(tl!("Colors"))
            .icon(Icon::Palette.id())
            .arrangement(Arrangement::Stacked)
            .trailing_icon(DisclosureGlyph::menu_button())
            .popup(PopupKind::Menu)
            .show(ui);
        Menu::new(tl!("Colors")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
            for name in &names {
                if MenuItem::command(CommandRef::with_params("design.colors", json!({"name": name}))).label(name.clone()).show(ui).ran {
                    cx.request_close();
                }
            }
        });
    });
    let _ = app;
}

pub(super) fn slide_master(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("master.insertCopy", "Edit Master", Icon::NewSlide.id().into()), |ui| {
        Button::command("master.insertMaster").icon(Icon::NewSlide.id()).label(tl!("Insert Slide Master")).arrangement(Arrangement::Stacked).show(ui);
    });
    colors(app, row, "slideMaster.colors");
}

fn orientation(ui: &mut egui::Ui, label: &'static str, layout: &'static str) {
    let opener = Button::new(tl!(label))
        .icon(Icon::Layout.id())
        .arrangement(Arrangement::Stacked)
        .trailing_icon(DisclosureGlyph::menu_button())
        .popup(PopupKind::Menu)
        .show(ui);
    Menu::new(tl!(label)).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
        for (text, value) in [("Portrait", "portrait"), ("Landscape", "landscape")] {
            if MenuItem::command(CommandRef::with_params("view.paperOrientation", json!({"orientation": value, "layout": layout})))
                .label(tl!(text))
                .show(ui)
                .ran
            {
                cx.request_close();
            }
        }
    });
}

pub(super) fn handout(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("handout.orientation", "Page Setup", Icon::Layout.id().into()), |ui| {
        orientation(ui, "Handout Orientation", "h6");
    });
    colors(app, row, "handout.colors");
}

pub(super) fn notes(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("notes.orientation", "Page Setup", Icon::Layout.id().into()), |ui| {
        orientation(ui, "Notes Page Orientation", "notes");
    });
    colors(app, row, "notes.colors");
}

fn text_fill(app: &mut SlideApp, ui: &mut egui::Ui) {
    menu(
        app,
        ui,
        "Text Fill",
        Icon::FontColor,
        &[
            ("Dark", "format.color", json!({"color": "#1F4E79"})),
            ("Accent", "format.color", json!({"color": "#2E75B6"})),
            ("Light", "format.color", json!({"color": "#5B9BD5"})),
            ("Black", "format.color", json!({"color": "#000000"})),
        ],
    );
}

fn text_effects(app: &mut SlideApp, ui: &mut egui::Ui) {
    menu(
        app,
        ui,
        "Text Effects",
        Icon::TextEffects,
        &[
            ("Bold", "format.bold", json!({"on": true})),
            ("Italic", "format.italic", json!({"on": true})),
            ("Outline", "format.textOutline", json!({"color": "#1F4E79"})),
        ],
    );
}

fn format_text(app: &mut SlideApp, ui: &mut egui::Ui) {
    if Button::new(tl!("Format Text Effects…")).icon(Icon::TextEffects.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
        app.ui.format_tab = "text".into();
        let _ = app.run("view.pane", json!({"pane": "format"}));
    }
}

fn text_styles(app: &mut SlideApp, ui: &mut egui::Ui) {
    let opener = Button::new(tl!("TextStylesGallery"))
        .icon(Icon::TextEffects.id())
        .arrangement(Arrangement::Stacked)
        .trailing_icon(DisclosureGlyph::menu_button())
        .popup(PopupKind::Menu)
        .show(ui);
    Menu::new(tl!("TextStylesGallery")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
        for (label, color, bold) in [("Fill - Dark", "#1F4E79", true), ("Fill - Accent", "#2E75B6", false), ("Fill - Black", "#000000", true)] {
            if MenuItem::new(tl!(label)).show(ui).ran {
                let _ = app.run("format.color", json!({"color": color}));
                let _ = app.run("format.bold", json!({"on": bold}));
                cx.request_close();
            }
        }
    });
}
