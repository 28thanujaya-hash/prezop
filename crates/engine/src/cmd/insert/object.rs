//! Insert › Object: any file kept inside the presentation, shown as an icon with its name, and
//! taken out again.

use deckcraft_color::Rgba;
use deckcraft_geom::Xfrm;
use deckcraft_model::text::{Align, Anchor, TextBody};
use deckcraft_model::{ColorRef, Fill, Geom, Line, Presentation, Shape, ShapeId, ShapeKind};
use deckcraft_pptx::embed;
use serde_json::{Value, json};

use super::picture::media_bytes;
use super::{NO_ID_SPACE, add_shape, bad, default_rect, rect_param, str_param};
use crate::{EngineError, Result, Session};

/// The largest file taken into a presentation.
const MAX_BYTES: usize = 100 * 1024 * 1024;
/// The icon's box, points.
const ICON: (f64, f64) = (110.0, 100.0);
const EMU: f64 = 12_700.0;

pub(super) fn insert_object(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "insert.object";
    let (name, bytes) = media_bytes(p, CMD)?;
    if bytes.len() > MAX_BYTES {
        return Err(bad(CMD, "that file is larger than 100 MB"));
    }
    let part = embed::part(&name, &bytes).ok_or_else(|| bad(CMD, "that file can't be embedded"))?;
    let icon = icon(&name).ok_or_else(|| bad(CMD, "the icon could not be drawn"))?;
    let rect = rect_param(p, "rect").unwrap_or_else(|| default_rect(s, ICON.0, ICON.1));
    let emu = |v: f64| (v * EMU).round() as i64;
    let xml = embed::frame_xml(&name, part.prog_id, [emu(rect.x), emu(rect.y), emu(rect.w), emu(rect.h)]);
    let (file, picture) = s.edit(|doc, _| {
        let picture = doc.add_media("object.png", "image/png", icon).ok_or_else(|| bad(CMD, NO_ID_SPACE))?;
        let file = doc.add_media(&format!("object.{}", part.ext), part.content_type, part.data).ok_or_else(|| bad(CMD, NO_ID_SPACE))?;
        Ok((file, picture))
    })?;
    let shape = Shape {
        name: name.clone(),
        descr: name.clone(),
        xfrm: Some(rect),
        kind: ShapeKind::Opaque {
            xml,
            preview: Some(picture),
            label: part.prog_id.into(),
            parts: vec![(embed::FILE_REL.into(), part.rel_type, file), (embed::PICTURE_REL.into(), embed::picture_rel_type(), picture)],
        },
        ..Default::default()
    };
    let id = add_shape(s, CMD, shape, true)?;
    Ok(json!({"id": id, "name": name}))
}

/// The name and bytes of the file `shape` holds.
pub fn file_in(doc: &Presentation, shape: &Shape) -> Option<(String, Vec<u8>)> {
    let ShapeKind::Opaque { xml, parts, .. } = &shape.kind else { return None };
    let object = embed::embedded(xml)?;
    let part = parts.iter().find(|(id, _, _)| *id == object.rel).and_then(|(_, _, m)| doc.media.iter().find(|x| x.id == *m))?;
    let (own_name, bytes) = embed::unwrap(&part.data)?;
    // Only a name: a file made elsewhere may give a whole path, or characters no file name takes.
    let clean = |n: &str| -> String {
        let last = n.rsplit(['/', '\\']).next().unwrap_or_default();
        last.chars().filter(|c| !c.is_control() && !"<>:\"|?*".contains(*c)).take(200).collect::<String>().trim_matches(['.', ' ']).to_string()
    };
    let ext = part.name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).filter(|e| e != "bin");
    let ext = ext.or_else(|| {
        let kind = object.prog_id.split('.').next().unwrap_or_default();
        Some(match kind {
            "Word" => "doc".to_string(),
            "Excel" => "xls".to_string(),
            "PowerPoint" => "ppt".to_string(),
            _ => return None,
        })
    });
    let mut name = own_name.map(|n| clean(&n)).filter(|n| !n.is_empty()).unwrap_or_else(|| clean(&object.name));
    if name.is_empty() {
        name = "Object".into();
    }
    if let Some(ext) = ext
        && !name.to_ascii_lowercase().ends_with(&format!(".{ext}"))
    {
        name = format!("{name}.{ext}");
    }
    Some((name, bytes))
}

pub(super) fn object_file(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "object.file";
    let st = s.doc()?;
    let shape = match p.get("id") {
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).and_then(|n| st.shape(ShapeId(n))),
        None => st.selected_shapes().first().copied(),
    };
    let (name, bytes) = shape.and_then(|x| file_in(&st.doc, x)).ok_or_else(|| bad(CMD, "that object holds no file"))?;
    if let Some(path) = str_param(p, "path") {
        crate::io::write_file(path, &bytes).map_err(EngineError::Other)?;
        return Ok(json!({"name": name, "path": path, "bytes": bytes.len()}));
    }
    Ok(json!({"name": name, "data": crate::cmd::base64_encode(&bytes)}))
}

/// A page with the file's extension on it, and its name below, as a PNG.
fn icon(name: &str) -> Option<Vec<u8>> {
    let mut deck = Presentation::default();
    let ext: String = name.rsplit_once('.').map(|(_, e)| e.to_uppercase().chars().take(5).collect()).unwrap_or_default();
    let short: String = if name.chars().count() > 40 { name.chars().take(37).chain("…".chars()).collect() } else { name.into() };
    let text = |t: &str, size: f64, bold: bool| {
        let mut body = TextBody::from_text(t);
        body.body.inset_l = Some(2.0);
        body.body.inset_r = Some(2.0);
        body.body.inset_t = Some(0.0);
        body.body.inset_b = Some(0.0);
        body.body.anchor = Some(Anchor::Middle);
        for par in &mut body.paragraphs {
            par.props.align = Some(Align::Center);
            for run in &mut par.runs {
                run.props.size = Some(size);
                run.props.bold = Some(bold);
                run.props.fill = Some(Fill::solid(ColorRef::rgb(Rgba::rgb(0x33, 0x33, 0x33))));
            }
        }
        body
    };
    let ids = [ShapeId(deck.alloc_id()?), ShapeId(deck.alloc_id()?)];
    let page = Shape {
        id: ids[0],
        xfrm: Some(Xfrm::new(ICON.0 / 2.0 - 24.0, 4.0, 48.0, 60.0)),
        geom: Geom::preset("foldedCorner"),
        fill: Some(Fill::solid(ColorRef::rgb(Rgba::rgb(0xFF, 0xFF, 0xFF)))),
        line: Some(Line { width: Some(1.5), fill: Some(Fill::solid(ColorRef::rgb(Rgba::rgb(0x70, 0x70, 0x70)))), ..Default::default() }),
        text: Some(text(&ext, 13.0, true)),
        ..Default::default()
    };
    let label = Shape {
        id: ids[1],
        xfrm: Some(Xfrm::new(0.0, 68.0, ICON.0, ICON.1 - 68.0)),
        geom: Geom::preset("rect"),
        fill: Some(Fill::None),
        line: Some(Line { fill: Some(Fill::None), ..Default::default() }),
        text: Some(text(&short, 10.0, false)),
        ..Default::default()
    };
    let slide = deck.slides.first_mut()?;
    let slide = std::sync::Arc::make_mut(slide);
    slide.shapes = vec![page, label];
    let slide = slide.clone();
    // Drawn large, to stay sharp when the object is made bigger.
    let shown = deckcraft_render::render_shapes(&deck, &slide, &ids, 4.0)?;
    Some(shown.to_png())
}

#[cfg(test)]
mod tests {
    use deckcraft_model::ShapeKind;
    use serde_json::json;

    use crate::Session;
    use crate::cmd::{base64_decode, base64_encode};

    #[test]
    fn a_file_goes_in_and_comes_out_through_a_pptx() {
        for (name, bytes) in [("plan.txt", b"first, second".to_vec()), ("report.docx", b"PK\x03\x04 a document".to_vec())] {
            let mut s = Session::with_new();
            let made = s.execute("insert.object", &json!({"name": name, "data": base64_encode(&bytes)})).unwrap();
            s.execute("shape.move", &json!({"dx": 50, "dy": 20})).unwrap();
            let at = s.doc().unwrap().selected_shapes()[0].xfrm.unwrap();
            assert_eq!(s.execute("object.file", &json!({})).unwrap()["name"], name);

            let saved = s.execute("file.saveBytes", &json!({"format": "pptx"})).unwrap()["data"].clone();
            let mut back = Session::new();
            back.execute("file.openBytes", &json!({"name": "a.pptx", "data": saved})).unwrap();
            let shape = back.doc().unwrap().shapes().iter().find(|x| matches!(x.kind, ShapeKind::Opaque { .. })).unwrap().clone();
            let now = shape.xfrm.unwrap();
            assert!((now.x - at.x).abs() < 0.1 && (now.y - at.y).abs() < 0.1, "{name} stays where it was moved: {now:?}, {at:?}");
            let file = back.execute("object.file", &json!({"id": shape.id})).unwrap();
            assert_eq!(file["name"], name);
            assert_eq!(base64_decode(file["data"].as_str().unwrap()).unwrap(), bytes);
            assert!(made["id"].is_number());
        }
    }

    #[test]
    fn only_objects_hold_files() {
        let mut s = Session::with_new();
        s.execute("shape.insert", &json!({"preset": "rect"})).unwrap();
        assert!(s.execute("object.file", &json!({})).is_err());
    }
}
