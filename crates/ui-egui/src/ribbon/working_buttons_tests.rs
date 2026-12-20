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
