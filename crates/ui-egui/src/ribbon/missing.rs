//! Ribbon buttons from the missing-command plan. Each one calls a command that already
//! exists. A feature this app does not have yet stays grey and says so: the ribbon shows what is
//! still to be built.

use super::{Icon, SlideApp};
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button, ToggleButton};
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _, TooltipSpec, Trigger};
use craft::ui::controls::disclosure::DisclosureGlyph;
use craft::ui::menu::{Menu, MenuItem};
use craft::ui::runtime::access::PopupKind;
use craft::ui::runtime::commands::{self, CommandRef};
use serde_json::{Value, json};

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
    row.group(RibbonGroup::new("home.findReplace", "Format", Icon::FormatBackground.id().into()), |ui| {
        menu(app, ui, "Find and Replace", Icon::Search, &[("Find", "app.find", json!({})), ("Replace", "app.replace", json!({}))]);
        run(ui, "Format Object…", Icon::FormatBackground, "view.pane", json!({"pane": "format"}));
        design_suggestions(ui);
    });
    row.group(RibbonGroup::new("home.voice", "Voice", Icon::Record.id().into()), |ui| {
        run(ui, "Clipboard Pane…", Icon::Paste, "view.pane", json!({"pane": "clipboard"}));
        let why = if deckcraft_engine::dictation::AVAILABLE { "Click in a text box first" } else { "Dictate uses the speech recognition of Windows" };
        ToggleButton::command("tools.dictate")
            .icon(Icon::Record.id())
            .label(tl!("Dictate"))
            .arrangement(Arrangement::Stacked)
            .tooltip(TooltipSpec::new(tl!("Dictate: speak, and Windows types what you say")).disabled_text(tl!(why)))
            .show(ui);
    });
}

/// Insert › Screenshot, 3D Models and Object.
pub(super) fn insert(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("insert.captured", "Images", Icon::Screenshot.id().into()), |ui| {
        let available = deckcraft_engine::screen_capture::AVAILABLE;
        let shot = Button::command("app.screenshot").icon(Icon::Screenshot.id()).label(tl!("Screenshot")).arrangement(Arrangement::Stacked).tooltip(
            TooltipSpec::new(tl!("Screenshot: put a picture of the screen behind PrezoP on the slide"))
                .disabled_text(tl!("Screenshot works on Windows only")),
        );
        if available { shot } else { shot.enabled(false) }.show(ui);
        const PICK: &str = "app.insertModelDialog";
        menu(
            app,
            ui,
            "3D Models",
            Icon::Models3d,
            &[
                ("From the Corner…", PICK, json!({"view": "isometric"})),
                ("From the Front…", PICK, json!({"view": "front"})),
                ("From the Back…", PICK, json!({"view": "back"})),
                ("From the Left…", PICK, json!({"view": "left"})),
                ("From the Right…", PICK, json!({"view": "right"})),
                ("From the Top…", PICK, json!({"view": "top"})),
            ],
        );
    });
    row.group(RibbonGroup::new("insert.object", "Text", Icon::Object.id().into()), |ui| {
        Button::command("app.insertObjectDialog")
            .icon(Icon::Object.id())
            .label(tl!("Object…"))
            .arrangement(Arrangement::Stacked)
            .tooltip(TooltipSpec::new(tl!("Object: keep any file inside the presentation, shown as an icon")))
            .show(ui);
    });
}

/// Opens the Design Ideas pane, which offers layouts for the slide.
fn design_suggestions(ui: &mut egui::Ui) {
    run(ui, "Design Suggestions", Icon::DesignIdeas, "view.pane", json!({"pane": "designer"}));
}

pub(super) fn draw(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("draw.replay", "Replay", Icon::InkToShape.id().into()), |ui| {
        Button::command("review.inkReplay").icon(Icon::InkToShape.id()).label(tl!("Ink Replay")).arrangement(Arrangement::Stacked).show(ui);
        run(ui, "Undo Last", Icon::Undo, "edit.undo", json!({}));
        let can = commands::resolve(ui.ctx(), "edit.repeat").enabled;
        run(ui, if can { "Repeat" } else { "Can't Repeat" }, Icon::Redo, "edit.repeat", json!({}));
        link(app, ui, "Ink Help", deckcraft_engine::links::APP_PAGE);
    });
}

/// Design › Themes: every theme by name.
pub(super) fn design(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    let names: Vec<String> = deckcraft_model::theme::builtin_themes().iter().map(|theme| theme.name.clone()).collect();
    row.group(RibbonGroup::new("design.slideThemes", "Themes", Icon::Themes.id().into()), |ui| {
        let rows: Vec<(String, Value)> = names.iter().map(|name| (name.clone(), json!({"name": name}))).collect();
        named(ui, "Slide Themes", Icon::Themes, "design.theme", &rows);
        design_suggestions(ui);
    });
    let _ = app;
}

/// Transitions › Transition to This Slide: every transition by name.
pub(super) fn transitions(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("transitions.named", "Transition to This Slide", Icon::EffectOptions.id().into()), |ui| {
        let rows: Vec<(String, Value)> =
            deckcraft_model::anim::TRANSITIONS.iter().map(|kind| (crate::i18n::t_flat(kind.1).to_string(), json!({"kind": kind.0}))).collect();
        named(ui, "All Transitions", Icon::EffectOptions, "transition.set", &rows);
    });
    let _ = app;
}

/// A menu of one command's choices under names that the program holds in a list.
fn named(ui: &mut egui::Ui, label: &'static str, icon: Icon, id: &'static str, rows: &[(String, Value)]) {
    let opener = Button::new(tl!(label))
        .icon(icon.id())
        .arrangement(Arrangement::Stacked)
        .trailing_icon(DisclosureGlyph::menu_button())
        .popup(PopupKind::Menu)
        .show(ui);
    Menu::new(tl!(label)).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
        for (name, params) in rows {
            if MenuItem::command(CommandRef::with_params(id, params.clone())).label(name.clone()).show(ui).ran {
                cx.request_close();
            }
        }
    });
}

pub(super) fn slide_show(_app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("show.setupExtra", "Monitors", Icon::PresenterView.id().into()), |ui| {
        run(ui, "Monitor", Icon::PresenterView, "show.presenter", json!({"monitor": 0}));
    });
}

pub(super) fn record(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("record.capture", "Export", Icon::Export.id().into()), |ui| {
        run(ui, "Export…", Icon::Export, "app.exportDialog", json!({}));
        let show = Button::new(tl!("Save as Show")).icon(Icon::SetUpShow.id()).arrangement(Arrangement::Stacked);
        if show.enabled(app.session.active().is_some()).show(ui).clicked() {
            app.export_as("ppsx", json!({}));
        }
    });
    let slide = app.session.active().map_or(0, |d| d.selection.slide);
    row.group(RibbonGroup::new("record.edit", "Edit", Icon::Record.id().into()), |ui| {
        run(ui, "Preview", Icon::Play, "show.start", json!({"from": slide}));
        clear_recording(app, ui, slide);
    });
}

/// Record › Clear Recording: forgets the recorded slide times, which are what a rehearsal leaves behind.
fn clear_recording(app: &mut SlideApp, ui: &mut egui::Ui, slide: usize) {
    let timed: Vec<usize> = app.session.active().map_or_else(Vec::new, |d| {
        let recorded = |i: usize| d.doc.slides.get(i).and_then(|s| s.transition.as_ref()).is_some_and(|t| t.advance_after_ms.is_some());
        (0..d.doc.slides.len()).filter(|i| recorded(*i)).collect()
    });
    let opener = Button::new(tl!("Clear Recording"))
        .icon(Icon::Record.id())
        .arrangement(Arrangement::Stacked)
        .trailing_icon(DisclosureGlyph::menu_button())
        .popup(PopupKind::Menu)
        .enabled(!timed.is_empty())
        .tooltip(TooltipSpec::new(tl!("Clear Recording")).disabled_text(tl!("No slide has a recorded time")))
        .show(ui);
    let mut clear: Vec<usize> = Vec::new();
    Menu::new(tl!("Clear Recording")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
        if MenuItem::new(tl!("Clear Timing on Current Slide")).enabled(timed.contains(&slide)).show(ui).ran {
            clear = vec![slide];
            cx.request_close();
        }
        if MenuItem::new(tl!("Clear Timings on All Slides")).show(ui).ran {
            clear = timed.clone();
            cx.request_close();
        }
    });
    for index in clear {
        let _ = app.run("transition.timing", json!({"index": index, "after": null, "onClick": true}));
    }
}

/// A button that opens a page in the browser.
fn link(app: &mut SlideApp, ui: &mut egui::Ui, label: &'static str, url: &str) {
    let icon = match label {
        "Contact Support" => Icon::Support,
        "Feedback" => Icon::Feedback,
        "What's New" => Icon::WhatsNew,
        _ => Icon::Help,
    };
    if Button::new(tl!(label)).icon(icon.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
        app.open_url(url);
    }
}

pub(super) fn review(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("review.ink", "Ink", Icon::Pen.id().into()), |ui| {
        ToggleButton::command("review.hideInk").icon(Icon::EyeOff.id()).label(tl!("Hide Ink")).arrangement(Arrangement::Stacked).show(ui);
    });
    let unread = !crate::panels::comments::unread(app).is_empty();
    row.group(RibbonGroup::new("review.read", "Comments", Icon::NewComment.id().into()), |ui| {
        Button::command("comment.markAllRead")
            .icon(Icon::NewComment.id())
            .label(tl!("Mark All as Read"))
            .arrangement(Arrangement::Stacked)
            .enabled(unread)
            .tooltip(TooltipSpec::new(tl!("Mark All as Read")).disabled_text(tl!("Every comment here is read")))
            .show(ui);
    });
}

pub(super) fn view(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    // The windows this app has open: the editor's presentations, each of which can come to the front.
    let open: Vec<(usize, String, bool)> = {
        let active = app.session.active().map(|d| d.uid);
        app.session.documents().iter().enumerate().map(|(i, d)| (i, d.title(), Some(d.uid) == active)).collect()
    };
    row.group(RibbonGroup::new("view.arrange", "Window", Icon::NewWindow.id().into()), |ui| {
        let opener = Button::new(tl!("Switch Windows"))
            .icon(Icon::NewWindow.id())
            .arrangement(Arrangement::Stacked)
            .enabled(open.len() > 1)
            .tooltip(TooltipSpec::new(tl!("Switch Windows")).disabled_text(tl!("Only one presentation is open")))
            .trailing_icon(DisclosureGlyph::menu_button())
            .popup(PopupKind::Menu)
            .show(ui);
        let entries: Vec<_> = open.iter().map(|(i, title, on)| Entry::new(*i, title.clone()).checked(*on)).collect();
        if let Some(index) = Menu::new(tl!("Switch Windows")).values().opened_by(&opener.response, Trigger::Click).pick(ui, &entries).picked {
            let _ = app.run("window.next", json!({"index": index}));
        }
    });
    row.group(RibbonGroup::new("view.place", "Window", Icon::NewWindow.id().into()), |ui| {
        for (label, id, tip) in [
            ("Arrange All", "window.arrangeAll", "Arrange All: put the open windows side by side"),
            ("Cascade", "window.cascade", "Cascade: put the open windows over one another"),
        ] {
            Button::command(id)
                .icon(Icon::NewWindow.id())
                .label(tl!(label))
                .arrangement(Arrangement::Stacked)
                .enabled(!open.is_empty() && !cfg!(target_arch = "wasm32"))
                .tooltip(TooltipSpec::new(tl!(tip)).disabled_text(tl!("Windows can be arranged in the desktop app only")))
                .show(ui);
        }
    });
    row.group(RibbonGroup::new("view.split", "Window", Icon::More.id().into()), |ui| {
        const MOVE: &str = "view.moveSplit";
        menu(
            app,
            ui,
            "Move Split",
            Icon::More,
            &[
                ("Slide List Wider", MOVE, json!({"pane": "slides", "by": 40})),
                ("Slide List Narrower", MOVE, json!({"pane": "slides", "by": -40})),
                ("Notes Taller", MOVE, json!({"pane": "notes", "by": 40})),
                ("Notes Shorter", MOVE, json!({"pane": "notes", "by": -40})),
                ("Reset", MOVE, json!({"reset": true})),
            ],
        );
    });
    row.group(RibbonGroup::new("view.macros", "Macros", Icon::Macros.id().into()), |ui| macros(app, ui));
    let tone = app.ui.grayscale;
    row.group(RibbonGroup::new("view.color", "Color/Grayscale", Icon::Grayscale.id().into()), |ui| {
        use crate::textures::Tone;
        for (label, icon, on, params) in [
            ("Black and White", Icon::Grayscale, Tone::BlackWhite, json!({"on": true, "blackWhite": true})),
            ("Color", Icon::Palette, Tone::Color, json!({"on": false})),
        ] {
            ToggleButton::new(crate::i18n::t_flat(label), Bind::given(tone == on))
                .command(CommandRef::with_params("view.grayscale", params))
                .icon(icon.id())
                .arrangement(Arrangement::Stacked)
                .show(ui);
        }
    });
    row.group(RibbonGroup::new("view.gridSettings", "Show", Icon::Gridlines.id().into()), |ui| {
        run(ui, "Grid Settings…", Icon::Settings, "view.gridOptions", json!({}));
    });
}

/// View › Macros: the list of macros, and recording one.
fn macros(app: &mut SlideApp, ui: &mut egui::Ui) {
    let opener = Button::new(tl!("Macros"))
        .icon(Icon::Macros.id())
        .arrangement(Arrangement::Stacked)
        .trailing_icon(DisclosureGlyph::menu_button())
        .popup(PopupKind::Menu)
        .show(ui);
    let recording = app.session.recording.is_some();
    Menu::new(tl!("Macros")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
        if MenuItem::new(tl!("View Macros…")).show(ui).ran {
            app.open_dialog("macros", json!({}));
            cx.request_close();
        }
        if MenuItem::new(if recording { tl!("Stop Recording") } else { tl!("Record Macro") }).show(ui).ran {
            crate::dialogs::macros::record(app, None);
            cx.request_close();
        }
    });
}

pub(crate) fn help(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("help.main", "Help", Icon::Help.id().into()), |ui| {
        if Button::new(tl!("Help")).icon(Icon::Help.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
            app.open_url(deckcraft_engine::links::APP_PAGE);
        }
        run(ui, "Search Commands", Icon::Search, "app.palette", json!({}));
        link(app, ui, "Contact Support", deckcraft_engine::links::ISSUES);
        link(app, ui, "Feedback", deckcraft_engine::links::ISSUES);
        link(app, ui, "What's New", &format!("{}/releases", deckcraft_engine::links::GITHUB));
    });
}

pub(super) fn table_design(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("table.pens", "Draw Borders", Icon::Borders.id().into()), |ui| {
        pen_menu(app, ui, "Pen Color", &[("Black", "#000000"), ("Blue", "#2E75B6"), ("Red", "#C00000"), ("Green", "#548235")], "color");
        pen_menu(app, ui, "Pen Style", &[("Solid", "solid"), ("Dash", "dash"), ("Dot", "sysDot"), ("Dash Dot", "dashDot")], "dash");
        pen_menu(app, ui, "Pen Weight", &[("0.5 pt", "0.5"), ("1 pt", "1"), ("1.5 pt", "1.5"), ("2.25 pt", "2.25"), ("3 pt", "3")], "width");
    });
    row.group(RibbonGroup::new("table.wordart", "Text Art Styles", Icon::TextEffects.id().into()), |ui| {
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
        ToggleButton::command("view.tableGridlines")
            .icon(Icon::Gridlines.id())
            .label(tl!("View Gridlines"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    let _ = app;
}

pub(super) fn picture(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("picture.extra", "Adjust", Icon::CompressPictures.id().into()), |ui| {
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
    let adjust = app.session.active().and_then(|d| {
        d.selected_shapes().iter().find_map(|s| match &s.kind {
            deckcraft_model::ShapeKind::Picture { fill } => Some((fill.adjust.brightness, fill.adjust.contrast)),
            _ => None,
        })
    });
    let (light, contrast) = adjust.unwrap_or_default();
    let step = |key: &str, from: f64, by: f64| json!({key: ((from + by).clamp(-1.0, 1.0) * 100.0).round() / 100.0});
    row.group(RibbonGroup::new("picture.edit", "Adjust", Icon::ChangePicture.id().into()), |ui| {
        menu(
            app,
            ui,
            "Edit Picture",
            Icon::ChangePicture,
            &[
                ("Rotate Right 90°", "arrange.rotateRight", json!({})),
                ("Rotate Left 90°", "arrange.rotateLeft", json!({})),
                ("Flip Horizontal", "arrange.flipHorizontal", json!({})),
                ("Flip Vertical", "arrange.flipVertical", json!({})),
                ("Brighter", "picture.adjust", step("brightness", light, 0.1)),
                ("Darker", "picture.adjust", step("brightness", light, -0.1)),
                ("More Contrast", "picture.adjust", step("contrast", contrast, 0.1)),
                ("Less Contrast", "picture.adjust", step("contrast", contrast, -0.1)),
                ("Save a Copy to Edit in Another Program…", "app.savePictureCopy", json!({})),
                ("Load the Edited Picture…", "app.changePictureDialog", json!({})),
                ("Undo All Picture Edits", "picture.reset", json!({})),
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
                ("Picture List", "picture.layout", json!({"kind": "pictureList"})),
                ("Picture Caption", "picture.layout", json!({"kind": "pictureCaption"})),
                ("Picture Process", "picture.layout", json!({"kind": "pictureProcess"})),
                ("Picture Horizontal List", "picture.layout", json!({"kind": "pictureHList"})),
            ],
        );
        run(ui, "Selection Pane…", Icon::SelectionPane, "view.pane", json!({"pane": "selection"}));
    });
}

pub(super) fn shape(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("shape.object", "Text Styles", Icon::TextEffects.id().into()), |ui| {
        run(ui, "Format Object…", Icon::FormatBackground, "view.pane", json!({"pane": "format"}));
        let opener = Button::new(tl!("Text Styles"))
            .icon(Icon::TextEffects.id())
            .arrangement(Arrangement::Stacked)
            .trailing_icon(DisclosureGlyph::menu_button())
            .popup(PopupKind::Menu)
            .show(ui);
        Menu::new(tl!("Text Styles")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
            for (label, color, bold) in [("Fill - Dark", "#1F4E79", true), ("Fill - Accent", "#2E75B6", false), ("Fill - Black", "#000000", true)] {
                if MenuItem::new(tl!(label)).show(ui).ran {
                    let _ = app.run("format.color", json!({"color": color}));
                    let _ = app.run("format.bold", json!({"on": bold}));
                    cx.request_close();
                }
            }
        });
    });
}

pub(super) fn chart_design(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("chart.layouts", "Chart Layouts", Icon::ChartStyles.id().into()), |ui| {
        menu(
            app,
            ui,
            "Quick Layout",
            Icon::ChartElements,
            &[
                ("Title and legend", "chart.options", json!({"title": "Chart Title", "legend": "b", "dataLabels": false})),
                ("Title and labels", "chart.options", json!({"title": "Chart Title", "dataLabels": true})),
                ("Clean", "chart.options", json!({"title": null, "legend": null, "dataLabels": false, "gridlines": false})),
            ],
        );
        menu(
            app,
            ui,
            "Change Colors",
            Icon::Palette,
            &[("Colorful", "chart.options", json!({"palette": "colorful"})), ("Monochrome", "chart.options", json!({"palette": "monochrome"}))],
        );
        menu(
            app,
            ui,
            "Chart Styles",
            Icon::ChartStyles,
            &[
                ("Colorful, title and legend", "chart.options", json!({"palette": "colorful", "title": "Chart Title", "legend": "b"})),
                ("Colorful, with labels", "chart.options", json!({"palette": "colorful", "dataLabels": true, "gridlines": false})),
                ("Monochrome, title and legend", "chart.options", json!({"palette": "monochrome", "title": "Chart Title", "legend": "b"})),
                ("Monochrome, clean", "chart.options", json!({"palette": "monochrome", "title": null, "legend": null, "gridlines": false})),
            ],
        );
    });
    row.group(RibbonGroup::new("chart.dataExtra", "Data", Icon::EditData.id().into()), |ui| {
        run(ui, "Switch Row/Column", Icon::SwitchRowCol, "chart.data", json!({"swap": true}));
        run(ui, "Select Data…", Icon::EditData, "app.dialog", json!({"id": "chartData"}));
        run(ui, "Refresh Data", Icon::Loop, "chart.data", json!({"refresh": true}));
    });
}

pub(super) fn chart_format(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("chart.selection", "Current Selection", Icon::FormatBackground.id().into()), |ui| {
        run(ui, "Format Object…", Icon::FormatBackground, "view.pane", json!({"pane": "format"}));
        run(ui, "Format Selection", Icon::Settings, "view.pane", json!({"pane": "format"}));
        run(ui, "Reset to Match Style", Icon::ChartStyles, "chart.series", json!({"series": null, "fill": null, "line": null}));
        run(ui, "Selection Pane…", Icon::SelectionPane, "view.pane", json!({"pane": "selection"}));
    });
    // The text of a chart (title, axes, legend and labels) has one colour.
    let text = |color: &str| json!({"textColor": color});
    row.group(RibbonGroup::new("chart.wordart", "Text Art Styles", Icon::FontColor.id().into()), |ui| {
        menu(
            app,
            ui,
            "Text Fill",
            Icon::FontColor,
            &[
                ("Automatic", "chart.options", json!({"textColor": null})),
                ("Black", "chart.options", text("#000000")),
                ("White", "chart.options", text("#FFFFFF")),
                ("Red", "chart.options", text("#C00000")),
                ("Green", "chart.options", text("#548235")),
                ("Blue", "chart.options", text("#2E75B6")),
            ],
        );
        menu(
            app,
            ui,
            "Text Styles",
            Icon::WordArt,
            &[
                ("Fill - Dark", "chart.options", text("#1F4E79")),
                ("Fill - Accent", "chart.options", text("accent1")),
                ("Fill - Black", "chart.options", text("#000000")),
            ],
        );
        const FX: &str = "chart.textEffects";
        menu(
            app,
            ui,
            "Text Effects",
            Icon::TextEffects,
            &[
                ("No Shadow", FX, json!({"shadow": "none"})),
                ("Shadow Below Right", FX, json!({"shadow": "outer"})),
                ("Shadow Below", FX, json!({"shadow": "bottom"})),
                ("Shadow All Around", FX, json!({"shadow": "center"})),
                ("No Glow", FX, json!({"glow": null})),
                ("Glow, 5 pt", FX, json!({"glow": 5})),
                ("Glow, 8 pt", FX, json!({"glow": 8})),
                ("Glow, 11 pt", FX, json!({"glow": 11})),
                ("Glow, 18 pt", FX, json!({"glow": 18})),
            ],
        );
        run(ui, "Format Text Effects…", Icon::Settings, "view.pane", json!({"pane": "textEffects"}));
    });
    row.group(RibbonGroup::new("chart.shapes", "Insert Shapes", Icon::Shapes.id().into()), |ui| {
        let opener = Button::new(tl!("Shapes"))
            .icon(Icon::Shapes.id())
            .arrangement(Arrangement::Stacked)
            .trailing_icon(DisclosureGlyph::menu_button())
            .popup(PopupKind::Menu)
            .show(ui);
        Menu::new(tl!("Shapes")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
            if let Some(preset) = super::galleries::shapes_gallery(ui, cx) {
                let _ = app.run("tool.set", json!({"kind": "shape", "preset": preset}));
                cx.request_close();
            }
        });
    });
    let series: Vec<String> = app
        .session
        .active()
        .and_then(|d| {
            d.selected_shapes().first().and_then(|s| match &s.kind {
                deckcraft_model::ShapeKind::Chart(c) => Some(
                    c.series
                        .iter()
                        .enumerate()
                        .map(
                            |(i, s)| {
                                if s.name.is_empty() { crate::i18n::fmt(tl!("Series {n}"), &[("n", &(i + 1).to_string())]) } else { s.name.clone() }
                            },
                        )
                        .collect(),
                ),
                _ => None,
            })
        })
        .unwrap_or_default();
    row.group(RibbonGroup::new("chart.shapeStyles", "Shape Styles", Icon::ShapeFill.id().into()), |ui| {
        for (label, icon, field, none) in
            [("Shape Fill", Icon::ShapeFill, "fill", "No Fill"), ("Shape Outline", Icon::ShapeOutline, "line", "No Outline")]
        {
            let opener = Button::new(tl!(label))
                .icon(icon.id())
                .arrangement(Arrangement::Stacked)
                .enabled(!series.is_empty())
                .trailing_icon(DisclosureGlyph::menu_button())
                .popup(PopupKind::Menu)
                .show(ui);
            Menu::new(tl!(label)).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
                for (i, name) in series.iter().enumerate() {
                    Menu::submenu_row(ui, name.clone(), |ui, _| {
                        if MenuItem::command(CommandRef::with_params("chart.series", json!({"series": i, field: null})))
                            .label(tl!("Automatic"))
                            .show(ui)
                            .ran
                        {
                            cx.request_close();
                        }
                        if MenuItem::command(CommandRef::with_params("chart.series", json!({"series": i, field: "none"})))
                            .label(tl!(none))
                            .show(ui)
                            .ran
                        {
                            cx.request_close();
                        }
                        for (color, value) in [
                            ("Theme Color 1", "accent1"),
                            ("Theme Color 2", "accent2"),
                            ("Theme Color 3", "accent3"),
                            ("Theme Color 4", "accent4"),
                            ("Theme Color 5", "accent5"),
                            ("Theme Color 6", "accent6"),
                            ("Black", "#000000"),
                            ("White", "#FFFFFF"),
                            ("Red", "#C00000"),
                            ("Orange", "#ED7D31"),
                            ("Yellow", "#FFC000"),
                            ("Green", "#548235"),
                            ("Blue", "#2E75B6"),
                            ("Purple", "#7030A0"),
                        ] {
                            if MenuItem::command(CommandRef::with_params("chart.series", json!({"series": i, field: value})))
                                .label(tl!(color))
                                .show(ui)
                                .ran
                            {
                                cx.request_close();
                            }
                        }
                    });
                }
            });
        }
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
    if Button::new(tl!("Format Text Effects…")).icon(Icon::Settings.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
        app.ui.format_tab = "text".into();
        let _ = app.run("view.pane", json!({"pane": "format"}));
    }
}

/// The buttons of tab `tab` whose feature the app does not have yet.
fn unbuilt(tab: &str) -> &'static [(&'static str, Icon)] {
    match tab {
        "Home" => &[("Add-ins", Icon::More)],
        "Insert" => &[("Cameo", Icon::Cameo), ("Screen Recording…", Icon::ScreenRecording)],
        "Slide Show" => &[
            ("Record", Icon::Record),
            ("Always Use Subtitles", Icon::Subtitles),
            ("Subtitle Settings", Icon::Settings),
            ("Keep Slides Updated", Icon::SetUpShow),
            ("Rehearse with Coach", Icon::Coach),
        ],
        "Record" => &[
            ("Cameo", Icon::Cameo),
            ("Screen Recording", Icon::ScreenRecording),
            ("Export to Video", Icon::Export),
            ("Reset to Cameo", Icon::ResetPicture),
        ],
        "Help" => &[("Show Training", Icon::Training), ("Get Mobile App", Icon::Mobile)],
        _ => &[],
    }
}

/// The grey buttons at the end of a tab, for features still to be built.
pub(super) fn not_built_yet(row: &mut RibbonRow<'_>, tab: &str) {
    let buttons = unbuilt(tab);
    if buttons.is_empty() {
        return;
    }
    row.group(RibbonGroup::new("notBuiltYet", tl!("Not built yet"), Icon::More.id().into()), |ui| {
        for (label, icon) in buttons {
            let label = crate::i18n::t_flat(label);
            Button::new(label.clone())
                .icon(icon.id())
                .arrangement(Arrangement::Stacked)
                .enabled(false)
                .tooltip(TooltipSpec::new(label).disabled_text(tl!("Not built yet")))
                .show(ui);
        }
    });
}
