//! Every enabled ribbon button does something: an unbuilt feature is grey, the new chart and
//! picture choices change the slide, and Switch Windows brings the picked presentation forward.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use deckcraft_engine::Session;
use deckcraft_model::ShapeKind;
use deckcraft_model::style::Fill;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::json;

use crate::{Services, SlideApp};

fn harness(s: Session, tab: &str) -> Harness<'static, SlideApp> {
    let mut h = crate::test_harness::harness_with(s, Services::default(), Harness::builder().with_size(egui::vec2(1800.0, 900.0)), |_| {});
    h.state_mut().ui.tab = tab.into();
    h.run_steps(3);
    h
}

fn blank() -> Session {
    let mut s = Session::with_new();
    s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
    s
}

fn click(h: &mut Harness<'_, SlideApp>, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(3);
}

/// What the app cannot do yet stays on the ribbon in grey, so the missing work can be seen, and no
/// button only answers with a message.
#[test]
fn unbuilt_features_stay_on_the_ribbon_in_grey() {
    use egui_kittest::kittest::NodeT as _;
    assert!(!include_str!("missing.rs").contains("app.notice"), "a button that only shows a message is not a working button");
    for (tab, label) in
        [("Insert", "3D Models"), ("Draw", "Ink to Math"), ("Slide Show", "Rehearse with Coach"), ("Record", "Cameo"), ("View", "Macros")]
    {
        let mut h = harness(blank(), tab);
        h.set_size(egui::vec2(6000.0, 900.0));
        h.run_steps(3);
        assert!(h.get_by_label(label).accesskit_node().is_disabled(), "{tab} > {label} cannot be pressed");
    }
}

#[test]
fn shape_fill_colours_one_series_of_the_chart() {
    let mut s = blank();
    s.execute("insert.chart", &json!({"type": "column"})).unwrap();
    let mut h = harness(s, "Format");
    let name = match &h.state().session.active().unwrap().selected_shapes()[0].kind {
        ShapeKind::Chart(c) => c.series[0].name.clone(),
        _ => panic!("the new chart is selected"),
    };
    click(&mut h, "Shape Fill");
    click(&mut h, &name);
    click(&mut h, "Red");
    let doc = h.state().session.active().unwrap();
    let ShapeKind::Chart(c) = &doc.selected_shapes()[0].kind else { panic!("still a chart") };
    assert!(matches!(c.series[0].fill, Some(Fill::Solid { .. })));
    assert_eq!(c.series[1].fill, None, "the other series keeps its colour");
}

#[test]
fn switch_windows_brings_the_picked_presentation_forward() {
    let mut s = Session::with_new();
    s.execute("file.new", &json!({})).unwrap();
    assert_eq!(s.documents().len(), 2);
    s.set_active(1);
    s.doc_mut().unwrap().title = "Second deck".into();
    s.set_active(0);
    let mut h = harness(s, "View");
    click(&mut h, "Switch Windows");
    h.get_all_by_label("Second deck").last().unwrap().click();
    h.run_steps(3);
    assert_eq!(h.state().session.active_index(), Some(1));
}

fn notes(s: &mut Session, texts: &[&str]) {
    for text in texts {
        s.execute("comment.add", &json!({"text": text})).unwrap();
    }
}

fn texts(h: &Harness<'_, SlideApp>) -> Vec<String> {
    h.state().session.active().unwrap().doc.slides.iter().flat_map(|slide| slide.comments.iter().map(|c| c.text.clone())).collect()
}

/// Design Ideas stays open while a new file without slides comes in: its pictures have no slide to show.
#[test]
fn design_ideas_survives_a_file_without_slides() {
    let mut h = harness(Session::with_new(), "Design");
    h.state_mut().run("view.pane", json!({"pane": "designer"})).unwrap();
    h.run_steps(10);
    h.state_mut().run("file.new", json!({})).unwrap();
    while !h.state().session.active().unwrap().doc.slides.is_empty() {
        h.state_mut().run("slide.delete", json!({"index": 0})).unwrap();
    }
    h.run_steps(10);
    assert_eq!(h.state().ui.pane.as_deref(), Some("designer"));
    let gone = deckcraft_render::Image::default();
    assert_eq!(crate::textures::to_color_image(&gone, false).size, [1, 1], "a missing slide never makes a texture without pixels");
}

#[test]
fn delete_removes_the_chosen_comment_only() {
    use egui_kittest::kittest::NodeT as _;
    let mut s = blank();
    notes(&mut s, &["one", "two", "three"]);
    let mut h = harness(s, "Review");
    assert!(h.get_by_label("Delete").accesskit_node().is_disabled(), "with several comments, one is chosen first");
    let slide = h.state().session.active().unwrap().selection.slide;
    crate::panels::comments::focus_comment(h.state_mut(), slide, 1);
    h.state_mut().ui.pane = None;
    h.run_steps(3);
    click(&mut h, "Delete");
    assert_eq!(texts(&h), ["one", "three"]);
    assert_eq!(h.state().ui.comment_focus, None);
}

#[test]
fn previous_comment_steps_back_and_says_when_it_is_the_first() {
    let mut s = blank();
    notes(&mut s, &["one", "two"]);
    let mut h = harness(s, "Review");
    for expected in [1, 0, 0] {
        h.state_mut().ui.pane = None;
        h.run_steps(2);
        click(&mut h, "Previous");
        assert_eq!(h.state().ui.comment_focus.map(|(_, index)| index), Some(expected));
    }
    assert!(h.state_mut().shown_status().unwrap().contains("This is the first comment."));
}

/// No button ever leaves the ribbon: every one in `kept_buttons.txt` (`tab|label`) is still there, working or grey.
#[test]
fn no_button_leaves_the_ribbon() {
    use egui_kittest::kittest::{By, NodeT as _};
    use std::collections::{BTreeMap, BTreeSet};
    let plain = |text: &str| text.replace('\n', " ").replace('…', "...").replace('\u{2011}', "-").trim().to_lowercase();
    let mut kept: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for line in include_str!("kept_buttons.txt").lines() {
        let (tab, label) = line.split_once('|').unwrap();
        kept.entry(tab).or_default().push(label);
    }
    let mut missing = Vec::new();
    for (tab, labels) in kept {
        let mut s = blank();
        let setup = match tab {
            "Home" => Some(("insert.textBox", json!({"text": "Some words"}))),
            "Shape Format" => Some(("shape.insert", json!({"preset": "rect", "rect": [200, 150, 200, 120]}))),
            "Picture Format" => Some((
                "insert.picture",
                json!({"data": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "name": "photo.png"}),
            )),
            "Table Design" | "Layout" => Some(("insert.table", json!({"rows": 2, "cols": 2}))),
            "Chart Design" | "Format" => Some(("insert.chart", json!({"type": "column"}))),
            "SmartArt Design" => Some(("insert.smartArt", json!({"kind": "process", "items": ["One", "Two"]}))),
            "Slide Master" => Some(("view.slideMaster", json!({}))),
            "Handout Master" => Some(("view.handoutMaster", json!({}))),
            "Notes Master" => Some(("view.notesMaster", json!({}))),
            _ => None,
        };
        if let Some((id, params)) = setup {
            s.execute(id, &params).unwrap();
        }
        let mut h = harness(s, tab);
        h.set_size(egui::vec2(6000.0, 900.0));
        h.run_steps(3);
        let shown: BTreeSet<String> =
            h.query_all(By::new().predicate(|n| n.label().is_some())).filter_map(|n| n.accesskit_node().label()).map(|l| plain(&l)).collect();
        missing.extend(labels.into_iter().filter(|label| !shown.contains(&plain(label))).map(|label| format!("{tab}|{label}")));
    }
    assert!(missing.is_empty(), "left the ribbon:\n{}", missing.join("\n"));
}

/// Record › Clear Recording drops the slide times a rehearsal stored, and is grey when there are none.
#[test]
fn clear_recording_forgets_the_slide_times() {
    use egui_kittest::kittest::NodeT as _;
    let s = blank();
    let times = |h: &Harness<'_, SlideApp>| -> Vec<Option<u32>> {
        let doc = &h.state().session.active().unwrap().doc;
        doc.slides.iter().map(|s| s.transition.as_ref().and_then(|t| t.advance_after_ms)).collect()
    };
    let mut h = harness(s, "Record");
    h.set_size(egui::vec2(4000.0, 900.0));
    h.run_steps(3);
    assert!(h.get_by_label("Clear Recording").accesskit_node().is_disabled());
    for index in 0..2 {
        h.state_mut().run("transition.timing", json!({"index": index, "after": 4000})).unwrap();
    }
    h.run_steps(3);
    assert_eq!(times(&h), [Some(4000), Some(4000)]);
    click(&mut h, "Clear Recording");
    click(&mut h, "Clear Timings on All Slides");
    assert_eq!(times(&h), [None, None]);
}

/// Review › Mark All as Read: a comment by someone else is unread until it is pressed.
#[test]
fn mark_all_as_read_clears_the_unread_comments() {
    use egui_kittest::kittest::NodeT as _;
    let mut s = blank();
    s.prefs.author = "Dana Reviewer".into();
    s.execute("comment.add", &json!({"text": "Please check this"})).unwrap();
    s.prefs.author = "Someone Else".into();
    let mut h = harness(s, "Review");
    h.set_size(egui::vec2(4000.0, 900.0));
    h.run_steps(3);
    assert_eq!(crate::panels::comments::unread(h.state()).len(), 1);
    click(&mut h, "Mark All as Read");
    assert!(crate::panels::comments::unread(h.state()).is_empty());
    assert!(h.get_by_label("Mark All as Read").accesskit_node().is_disabled());
}
