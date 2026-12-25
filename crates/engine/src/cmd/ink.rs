//! Draw tab commands over the slide's ink: Lasso Select, Ink to Text and Ink to Math.

use deckcraft_geom::{Point, Xfrm};
use deckcraft_model::{InkStroke, Shape, ShapeId, ShapeKind};
use serde_json::{Value, json};

use super::{CommandSpec, NO_ID_SPACE, bad, bool_or, cmd, has_slide, xfrm_of};
use crate::{Result, Session};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "draw.lasso",
            "Lasso Select",
            ["Draw", "Tools"],
            None,
            "{points: [[x, y], …] slide pt (≥ 3), add?: bool} → {selected: [ids]} selects the pen strokes and shapes inside the loop",
            has_slide,
            lasso
        ),
        cmd!(
            "draw.inkToText",
            "Ink to Text",
            ["Draw", "Convert"],
            None,
            "{} → {id, text} reads the selected handwriting, else all of the slide's, and puts it in a text box in its place. Reads separate (printed) Latin letters, digits and common punctuation, not joined writing",
            has_slide,
            ink_to_text
        ),
        cmd!(
            "draw.inkToMath",
            "Ink to Math",
            ["Draw", "Convert"],
            None,
            "{} → {id, text} reads the selected handwriting, else all of the slide's, as an equation and puts it in a text box in its place",
            has_slide,
            ink_to_math
        ),
    ]
}

/// Whether `p` is inside the loop (even-odd).
fn inside(lasso: &[Point], p: Point) -> bool {
    let mut within = false;
    let ends = lasso.iter().skip(1).chain(lasso.first());
    for (a, b) in lasso.iter().zip(ends) {
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            within = !within;
        }
    }
    within
}

/// Most of what `points` gives is inside the loop: a hurried loop cuts a corner.
fn mostly_inside(lasso: &[Point], points: impl Iterator<Item = Point>) -> bool {
    let (mut within, mut all) = (0usize, 0usize);
    for p in points {
        all += 1;
        within += usize::from(inside(lasso, p));
    }
    all > 0 && within * 10 >= all * 7
}

fn stroke_points(stroke: &InkStroke, x: &Xfrm) -> Vec<Point> {
    let place = x.affine();
    stroke.points.iter().map(|(px, py, _)| place * Point::new(*px, *py)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect()
}

/// The strokes as an ink shape of their own size, so the shape can be moved by its frame.
fn own_shape(id: ShapeId, mut strokes: Vec<InkStroke>, place: &Xfrm) -> Option<Shape> {
    for stroke in &mut strokes {
        let points = stroke_points(stroke, place);
        stroke.points = points.into_iter().zip(&stroke.points).map(|(p, old)| (p.x, p.y, old.2)).collect();
    }
    let points = || strokes.iter().flat_map(|s| s.points.iter().map(|p| Point::new(p.0, p.1)));
    let first = points().next()?;
    let bounds = points().fold(deckcraft_geom::Rect::from_points(first, first), |r, p| r.union_pt(p));
    for (x, y, _) in strokes.iter_mut().flat_map(|s| s.points.iter_mut()) {
        *x -= bounds.x0;
        *y -= bounds.y0;
    }
    Some(Shape {
        id,
        name: format!("Ink {}", id.0),
        xfrm: Some(Xfrm::new(bounds.x0, bounds.y0, bounds.width().max(1.0), bounds.height().max(1.0))),
        kind: ShapeKind::Ink { strokes },
        ..Default::default()
    })
}

fn lasso(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "draw.lasso";
    let pair = |v: &Value| {
        let (x, y) = (v.get(0)?.as_f64()?, v.get(1)?.as_f64()?);
        (x.is_finite() && y.is_finite()).then(|| Point::new(x, y))
    };
    let points: Option<Vec<Point>> = p.get("points").and_then(Value::as_array).and_then(|a| a.iter().map(pair).collect());
    let points = points
        .filter(|v| (3..=crate::tools::MAX_GESTURE_POINTS).contains(&v.len()))
        .ok_or_else(|| bad(CMD, "`points` needs three or more [x, y]"))?;
    let add = bool_or(p, "add", false);

    let st = s.doc()?;
    let mut selected: Vec<ShapeId> = vec![];
    // Ink shapes of which only some strokes are inside: those strokes get a shape of their own.
    let mut split: Vec<(ShapeId, Vec<bool>)> = vec![];
    for sh in st.shapes().iter().filter(|sh| !sh.hidden && !sh.locked) {
        let place = xfrm_of(&st.doc, &st.selection, sh);
        if let ShapeKind::Ink { strokes } = &sh.kind {
            let taken: Vec<bool> = strokes.iter().map(|k| mostly_inside(&points, stroke_points(k, &place).into_iter())).collect();
            // The slide's ink layer is as large as the slide; what is taken from it is not.
            if taken.contains(&true) && (taken.contains(&false) || is_layer(&st.doc, sh)) {
                split.push((sh.id, taken));
            } else if taken.contains(&true) {
                selected.push(sh.id);
            }
            continue;
        }
        let affine = place.affine();
        let grid = (0..=4).flat_map(|i| (0..=4).map(move |j| (f64::from(i) / 4.0, f64::from(j) / 4.0)));
        if mostly_inside(&points, grid.map(|(u, v)| affine * Point::new(u * place.w, v * place.h))) {
            selected.push(sh.id);
        }
    }
    if !split.is_empty() {
        let made = s.edit(|doc, sel| {
            let mut made = vec![];
            for (ink, taken) in split {
                let id = ShapeId(doc.alloc_id().ok_or_else(|| bad(CMD, NO_ID_SPACE))?);
                let list = crate::shapes_mut(doc, sel).ok_or_else(|| bad(CMD, "no slide"))?;
                let Some(at) = list.iter().position(|sh| sh.id == ink) else { continue };
                let place = list[at].xfrm.unwrap_or_default();
                let ShapeKind::Ink { strokes } = &mut list[at].kind else { continue };
                let mut flags = taken.into_iter();
                let (own, rest): (Vec<_>, Vec<_>) = std::mem::take(strokes).into_iter().partition(|_| flags.next().unwrap_or(false));
                let empty = rest.is_empty();
                *strokes = rest;
                let Some(shape) = own_shape(id, own, &place) else { continue };
                if empty {
                    list[at] = shape;
                } else {
                    list.insert(at, shape);
                }
                made.push(id);
            }
            Ok(made)
        })?;
        selected.extend(made);
    }
    s.select(|_, sel| {
        sel.text = None;
        sel.cells = None;
        if !add {
            sel.shapes.clear();
        }
        for id in &selected {
            if !sel.shapes.contains(id) {
                sel.shapes.push(*id);
            }
        }
    })?;
    Ok(json!({"selected": selected}))
}

/// The slide's ink layer, which the pen adds strokes to: an ink shape as large as the slide.
pub(crate) fn is_layer(doc: &deckcraft_model::Presentation, sh: &Shape) -> bool {
    is_layer_sized(doc.slide_size, sh)
}

/// [`is_layer`] for a slide of `size`.
pub(crate) fn is_layer_sized(size: deckcraft_geom::Size, sh: &Shape) -> bool {
    matches!(sh.kind, ShapeKind::Ink { .. })
        && sh.xfrm.is_none_or(|x| (x.w - size.width).abs() < 1.0 && (x.h - size.height).abs() < 1.0 && x.rot == 0.0 && !x.flip_h && !x.flip_v)
}

/// The linear equation as one line of text: powers and indexes of digits become raised and lowered
/// characters, and a fraction of single terms loses its brackets.
fn one_line(linear: &str) -> String {
    const UP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
    const DOWN: &str = "₀₁₂₃₄₅₆₇₈₉";
    let moved = |text: &str, up: bool| -> Option<String> {
        text.chars()
            .map(|c| match c {
                '0'..='9' => (if up { UP } else { DOWN }).chars().nth(c.to_digit(10)? as usize),
                '+' => Some(if up { '⁺' } else { '₊' }),
                '-' => Some(if up { '⁻' } else { '₋' }),
                'n' if up => Some('ⁿ'),
                'n' => Some('ₙ'),
                'x' if up => Some('ˣ'),
                'x' => Some('ₓ'),
                _ => None,
            })
            .collect()
    };
    let mut out = String::new();
    let mut rest = linear;
    while let Some(c) = rest.chars().next() {
        let after = &rest[c.len_utf8()..];
        if matches!(c, '^' | '_')
            && let Some(inner) = after.strip_prefix('(')
            && let Some(end) = inner.find(')')
            && let Some(text) = moved(&inner[..end], c == '^')
        {
            out.push_str(&text);
            rest = &inner[end + 1..];
            continue;
        }
        // `(a)` beside a division line, of one letter or number.
        if c == '('
            && let Some(end) = after.find(')')
            && !after[..end].is_empty()
            && after[..end].chars().all(|c| c.is_alphanumeric() || c == '.')
            && (out.ends_with('/') || after[end + 1..].starts_with('/'))
        {
            out.push_str(&after[..end]);
            rest = &after[end + 1..];
            continue;
        }
        out.push(if c == '-' { '−' } else { c });
        rest = after;
    }
    out
}

/// Handwriting on the slide, taken to be read.
struct Written {
    shapes: Vec<ShapeId>,
    strokes: Vec<crate::ink_math::Stroke>,
    color: Option<deckcraft_color::Rgba>,
    /// Its left, top, right and bottom edges, slide points.
    bounds: [f32; 4],
}

/// The selected handwriting, else all of the slide's; `None` when there is none.
fn handwriting(s: &Session) -> Result<Option<Written>> {
    let st = s.doc()?;
    let ink = |sh: &&Shape| matches!(sh.kind, ShapeKind::Ink { .. });
    let picked: Vec<ShapeId> = st.selected_shapes().into_iter().filter(ink).map(|sh| sh.id).collect();
    let mut shapes = vec![];
    let mut strokes: Vec<crate::ink_math::Stroke> = vec![];
    let mut color = None;
    for sh in st.shapes().iter().filter(ink).filter(|sh| picked.is_empty() || picked.contains(&sh.id)) {
        let ShapeKind::Ink { strokes: drawn } = &sh.kind else { continue };
        let place = xfrm_of(&st.doc, &st.selection, sh);
        shapes.push(sh.id);
        color = color.or_else(|| drawn.first().map(|k| k.color));
        strokes.extend(drawn.iter().map(|k| stroke_points(k, &place).into_iter().map(|p| [p.x as f32, p.y as f32]).collect()));
    }
    strokes.retain(|k: &crate::ink_math::Stroke| !k.is_empty());
    let Some([x, y]) = strokes.first().and_then(|k| k.first()).copied() else { return Ok(None) };
    let bounds = strokes.iter().flatten().fold([x, y, x, y], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
    Ok(Some(Written { shapes, strokes, color, bounds }))
}

/// Puts a text box of `text`, `size` pt, where `ink` was, in the ink's colour. → its id
fn replace_ink(s: &mut Session, cmd: &str, ink: &Written, text: &str, size: f64, italic: bool) -> Result<Value> {
    s.edit(|doc, sel| {
        let list = crate::shapes_mut(doc, sel).ok_or_else(|| bad(cmd, "no slide"))?;
        super::edit::remove_shapes(list, &ink.shapes);
        sel.shapes.clear();
        sel.text = None;
        Ok(())
    })?;
    let [x0, y0, _, y1] = ink.bounds;
    let made = s.execute("insert.textBox", &json!({"rect": [x0, y0, 0.0, y1 - y0], "text": text}))?;
    if italic {
        s.execute("format.italic", &json!({"on": true}))?;
    }
    s.execute("format.size", &json!({"size": size}))?;
    if let Some(c) = ink.color {
        s.execute("format.color", &json!({"color": format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)}))?;
    }
    Ok(made["id"].clone())
}

fn ink_to_math(s: &mut Session, _p: &Value) -> Result<Value> {
    const CMD: &str = "draw.inkToMath";
    let ink = handwriting(s)?.ok_or_else(|| bad(CMD, "write an equation with the pen first"))?;
    if ink.strokes.len() > crate::ink_math::MAX_STROKES {
        return Err(bad(CMD, "that is too much ink for one equation; pick part of it with Lasso Select"));
    }
    let linear = crate::ink_math::read(&ink.strokes)
        .ok_or_else(|| bad(CMD, "that writing could not be read as an equation. Write it larger, with space between the signs"))?;
    let text = one_line(&linear);
    // About as tall as it was written.
    let size = f64::from(ink.bounds[3] - ink.bounds[1]).clamp(18.0, 60.0).round();
    let id = replace_ink(s, CMD, &ink, &text, size, true)?;
    Ok(json!({"id": id, "text": text}))
}

fn ink_to_text(s: &mut Session, _p: &Value) -> Result<Value> {
    const CMD: &str = "draw.inkToText";
    let ink = handwriting(s)?.ok_or_else(|| bad(CMD, "write something with the pen first"))?;
    if ink.strokes.len() > crate::ink_text::MAX_STROKES {
        return Err(bad(CMD, "that is too much ink at once; pick part of it with Lasso Select"));
    }
    let dictionary = crate::spell::dictionary("en-US");
    let read = crate::ink_text::read(&ink.strokes, dictionary.as_deref())
        .ok_or_else(|| bad(CMD, "that writing could not be read. Write larger, separate letters, not joined ones"))?;
    // Capitals are about 0.7 of the font size.
    let size = (f64::from(read.capital) / 0.7).clamp(12.0, 96.0).round();
    let id = replace_ink(s, CMD, &ink, &read.text, size, false)?;
    Ok(json!({"id": id, "text": read.text}))
}

#[cfg(test)]
mod tests {
    use super::one_line;
    use crate::{Mods, PointerEvent, PointerKind, Session, ToolKind};
    use deckcraft_model::ShapeKind;
    use serde_json::json;

    fn drag(s: &mut Session, points: &[(f64, f64)]) {
        let last = points.len() - 1;
        for (i, (x, y)) in points.iter().enumerate() {
            let kind = if i == 0 { PointerKind::Down } else { PointerKind::Drag };
            s.pointer(PointerEvent { kind, x: *x, y: *y, mods: Mods::default(), tol: 4.0, pressure: None }).unwrap();
            if i == last {
                s.pointer(PointerEvent { kind: PointerKind::Up, x: *x, y: *y, mods: Mods::default(), tol: 4.0, pressure: None }).unwrap();
            }
        }
    }

    fn pen(s: &mut Session, points: &[(f64, f64)]) {
        s.set_tool(ToolKind::Ink { mode: "pen".into(), color: deckcraft_color::Rgba::BLACK, width: 2.0 });
        drag(s, points);
    }

    fn strokes(s: &Session) -> Vec<usize> {
        let count = |k: &ShapeKind| if let ShapeKind::Ink { strokes } = k { strokes.len() } else { 0 };
        s.doc().unwrap().shapes().iter().map(|x| count(&x.kind)).collect()
    }

    fn slide() -> Session {
        let mut s = Session::with_new();
        s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
        s
    }

    #[test]
    fn a_loop_takes_the_strokes_and_shapes_inside_it() {
        let mut s = slide();
        pen(&mut s, &[(100.0, 100.0), (120.0, 110.0), (140.0, 100.0)]);
        pen(&mut s, &[(400.0, 100.0), (420.0, 110.0), (440.0, 100.0)]);
        s.execute("shape.insert", &json!({"preset": "rect", "rect": [100, 130, 40, 20]})).unwrap();
        s.execute("shape.insert", &json!({"preset": "rect", "rect": [400, 130, 40, 20]})).unwrap();
        s.set_tool(ToolKind::Lasso);
        drag(&mut s, &[(80.0, 80.0), (160.0, 80.0), (160.0, 170.0), (80.0, 170.0)]);
        assert_eq!(strokes(&s), [1, 1, 0, 0], "the stroke in the loop is on its own");
        assert_eq!(s.tool.kind, ToolKind::Select, "what was picked can be moved at once");
        let selected = s.doc().unwrap().selection.shapes.clone();
        assert_eq!(selected.len(), 2);

        // Moved ink is erased where it stands, and a new stroke goes where it is drawn.
        s.execute("shape.move", &json!({"dx": 0, "dy": 200})).unwrap();
        s.set_tool(ToolKind::Ink { mode: "eraser".into(), color: deckcraft_color::Rgba::BLACK, width: 2.0 });
        drag(&mut s, &[(120.0, 110.0), (120.0, 110.0)]);
        assert_eq!(strokes(&s).iter().sum::<usize>(), 2, "nothing is left where it was");
        drag(&mut s, &[(120.0, 310.0), (120.0, 310.0)]);
        assert_eq!(strokes(&s).iter().sum::<usize>(), 1);
        pen(&mut s, &[(10.0, 10.0), (30.0, 30.0)]);
        assert_eq!(strokes(&s).iter().max(), Some(&2), "the pen goes on in the slide's own ink");
    }

    /// The eraser dragged from beside a stroke across it erases it, as a person rubs it out (Gemini, 25 Dec 2026).
    #[test]
    fn the_eraser_erases_what_it_is_dragged_across() {
        let mut s = slide();
        pen(&mut s, &[(100.0, 100.0), (100.0, 130.0), (100.0, 160.0)]);
        pen(&mut s, &[(400.0, 100.0), (400.0, 130.0), (400.0, 160.0)]);
        s.set_tool(ToolKind::Ink { mode: "eraser".into(), color: deckcraft_color::Rgba::BLACK, width: 2.0 });
        drag(&mut s, &[(60.0, 130.0), (80.0, 130.0), (100.0, 130.0), (120.0, 130.0), (140.0, 130.0)]);
        assert_eq!(strokes(&s).iter().sum::<usize>(), 1, "the crossed stroke is gone and the other stays");
    }

    #[test]
    fn handwriting_becomes_an_equation_and_undo_brings_it_back() {
        let mut s = slide();
        // 1 = 1
        pen(&mut s, &[(100.0, 100.0), (100.0, 115.0), (100.0, 130.0)]);
        pen(&mut s, &[(115.0, 110.0), (125.0, 110.0), (135.0, 110.0)]);
        pen(&mut s, &[(115.0, 118.0), (125.0, 118.0), (135.0, 118.0)]);
        pen(&mut s, &[(150.0, 100.0), (150.0, 115.0), (150.0, 130.0)]);
        let made = s.execute("draw.inkToMath", &json!({})).unwrap();
        assert_eq!(made["text"], "1=1");
        assert_eq!(strokes(&s), [0], "the ink gave way to a text box");
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(strokes(&s), [4]);
        s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
        assert!(s.execute("draw.inkToMath", &json!({})).is_err(), "no ink to read");
    }

    #[test]
    fn handwriting_becomes_a_text_box_in_its_place() {
        let mut s = slide();
        // Hi, with the dot of the i.
        pen(&mut s, &[(100.0, 100.0), (100.0, 120.0), (100.0, 140.0)]);
        pen(&mut s, &[(122.0, 100.0), (122.0, 120.0), (122.0, 140.0)]);
        pen(&mut s, &[(100.0, 120.0), (111.0, 120.0), (122.0, 120.0)]);
        pen(&mut s, &[(130.0, 116.0), (130.0, 128.0), (130.0, 140.0)]);
        pen(&mut s, &[(130.0, 106.0), (130.5, 107.0)]);
        let made = s.execute("draw.inkToText", &json!({})).unwrap();
        assert_eq!(made["text"], "Hi");
        assert_eq!(strokes(&s), [0]);
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(strokes(&s), [5]);
    }

    #[test]
    fn an_equation_is_written_on_one_line() {
        assert_eq!(one_line("x^(2)+1=5"), "x²+1=5");
        assert_eq!(one_line("(3)/(4)-a_(1)"), "3/4−a₁");
        assert_eq!(one_line("(x+1)/(2)"), "(x+1)/2");
        assert_eq!(one_line("√(2)"), "√(2)");
    }
}
