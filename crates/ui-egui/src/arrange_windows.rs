//! View › Arrange All and Cascade: the editor's window and the second one, put beside or over
//! one another on the screen the editor is on.

use craft::ui::runtime::windows::{WindowAction, WindowHost};
use egui::{Pos2, Rect, Vec2, ViewportId, pos2, vec2};
use serde_json::{Value, json};

use crate::SlideApp;
use crate::doc_window::DocWindow;

/// How the windows are placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrange {
    /// Side by side, each in its share of the screen.
    Beside,
    /// Over one another, each a little lower and further in than the one before.
    Cascade,
}

/// Frames waited for a window that is being opened.
const PATIENCE: u32 = 60;
/// Kept free at the foot of the screen for the taskbar, points: the system doesn't tell its size.
const TASKBAR: f32 = 48.0;
/// How far each cascaded window is from the one before, points: a title bar's height.
const STEP: f32 = 32.0;

/// `window.arrangeAll` and `window.cascade`. With a second presentation open and no second window, one is opened on it.
pub(crate) fn command(app: &mut SlideApp, how: Arrange) -> Result<Value, String> {
    if cfg!(target_arch = "wasm32") {
        return Err("windows can be arranged in the desktop app only".into());
    }
    let active = app.session.active().ok_or("open a presentation first")?.uid;
    if app.doc_window.is_none() {
        let other = app.session.documents().iter().find(|d| d.uid != active && !d.doc.slides.is_empty());
        app.doc_window = other.map(|d| DocWindow { uid: d.uid, slide: d.selection.slide.min(d.doc.slides.len() - 1), viewport: None });
    }
    app.arrange_windows = Some((how, PATIENCE));
    Ok(json!({"windows": 1 + usize::from(app.doc_window.is_some())}))
}

/// Where `count` windows go in `area`.
fn places(area: Rect, count: usize, how: Arrange) -> Vec<Rect> {
    let n = count.max(1) as f32;
    (0..count)
        .map(|i| match how {
            Arrange::Beside => {
                let w = area.width() / n;
                Rect::from_min_size(pos2(area.min.x + w * i as f32, area.min.y), vec2(w, area.height()))
            }
            Arrange::Cascade => Rect::from_min_size(area.min + Vec2::splat(STEP * i as f32), area.size() * 0.75),
        })
        .collect()
}

/// The part of the screen under the editor's window that windows may take.
fn area(ctx: &egui::Context) -> Option<Rect> {
    let (screen, outer) = ctx.input_for(ViewportId::ROOT, |i| (i.viewport().monitor_size, i.viewport().outer_rect));
    let screen = screen.filter(|s| s.x > 200.0 && s.y > 200.0 && s.is_finite())?;
    // Screens stand beside one another; the window is on the one its middle is over.
    let corner = |at: f32, size: f32| (at / size).floor() * size;
    let from = outer.filter(|r| r.is_finite()).map_or(Pos2::ZERO, |r| pos2(corner(r.center().x, screen.x), corner(r.center().y, screen.y)));
    Some(Rect::from_min_size(from, vec2(screen.x, screen.y - TASKBAR)))
}

/// Places the windows once each of them is open.
pub(crate) fn show(app: &mut SlideApp, ctx: &egui::Context) {
    let Some((how, patience)) = app.arrange_windows else { return };
    let second = app.doc_window.as_ref();
    let host = WindowHost::of(ctx);
    let ready = second.is_none_or(|w| w.viewport.is_some_and(|v| host.facts(v).is_some()));
    if !ready && patience > 0 {
        app.arrange_windows = Some((how, patience - 1));
        ctx.request_repaint();
        return;
    }
    app.arrange_windows = None;
    let windows: Vec<ViewportId> = std::iter::once(ViewportId::ROOT).chain(second.and_then(|w| w.viewport).filter(|_| ready)).collect();
    let Some(area) = area(ctx).filter(|_| ready) else {
        app.set_status(tl!("The windows could not be arranged on this screen"));
        return;
    };
    let mut placed = true;
    for (window, place) in windows.iter().zip(places(area, windows.len(), how)) {
        placed &= host.act(*window, WindowAction::SetMaximized(false));
        placed &= host.set_outer(*window, place);
    }
    if !placed {
        app.set_status(tl!("The windows could not be arranged on this screen"));
    }
    // The last of a cascade is in front.
    if how == Arrange::Cascade
        && let Some(last) = windows.last()
    {
        host.act(*last, WindowAction::Focus);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_beside_one_another_fill_the_area_and_a_cascade_shows_each_title() {
        let area = Rect::from_min_size(pos2(1366.0, 0.0), vec2(1366.0, 720.0));
        let beside = places(area, 2, Arrange::Beside);
        assert!(!beside[0].intersects(beside[1].shrink(1.0)));
        assert_eq!(beside[0].union(beside[1]), area);
        let cascade = places(area, 2, Arrange::Cascade);
        assert!(cascade.iter().all(|r| area.contains_rect(*r)));
        assert!(cascade[1].min.y > cascade[0].min.y && cascade[1].intersects(cascade[0]));
    }
}
