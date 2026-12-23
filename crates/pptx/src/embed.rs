//! Files embedded in a slide as objects (Insert ▸ Object): the frame and the part a `.pptx` keeps
//! them in, and the file taken back out. An Office document is its own part; any other file is
//! wrapped in an OLE package ([MS-OLEDS] 2.3.6, `Ole10Native`).

use craft_cfb::{CompoundFile, Version, Writer as Cfb};
use craft_xml::{Local, Writer};

const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NATIVE: &str = "\u{1}Ole10Native";
/// The class of a packaged file, {0003000C-0000-0000-C000-000000000046}.
const PACKAGE_CLASS: [u8; 16] = [0x0C, 0x00, 0x03, 0x00, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];
/// The relationship ids the frame's XML names, for the file and for its picture.
pub const FILE_REL: &str = "rId1";
pub const PICTURE_REL: &str = "rId2";

/// How a file is kept in the package.
pub struct Part {
    pub prog_id: &'static str,
    /// The relationship type from the slide to the part.
    pub rel_type: String,
    pub content_type: &'static str,
    /// Extension of the part's name.
    pub ext: String,
    pub data: Vec<u8>,
}

/// The relationship type of the frame's picture.
pub fn picture_rel_type() -> String {
    format!("{REL}/image")
}

/// The part that holds the file `name`; `None` when it can't be wrapped.
pub fn part(name: &str, bytes: &[u8]) -> Option<Part> {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    let office = match ext.as_str() {
        "docx" => Some(("Word.Document.12", "application/vnd.openxmlformats-officedocument.wordprocessingml.document")),
        "xlsx" => Some(("Excel.Sheet.12", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")),
        "pptx" => Some(("PowerPoint.Show.12", "application/vnd.openxmlformats-officedocument.presentationml.presentation")),
        _ => None,
    };
    if let Some((prog_id, content_type)) = office.filter(|_| bytes.starts_with(b"PK")) {
        return Some(Part { prog_id, rel_type: format!("{REL}/package"), content_type, ext, data: bytes.to_vec() });
    }
    let mut file = Cfb::new(Version::V3);
    file.set_clsid(Cfb::ROOT, PACKAGE_CLASS);
    file.stream(Cfb::ROOT, NATIVE, native(name, bytes)?).ok()?;
    Some(Part {
        prog_id: "Package",
        rel_type: format!("{REL}/oleObject"),
        content_type: "application/vnd.openxmlformats-officedocument.oleObject",
        ext: "bin".into(),
        data: file.finish(),
    })
}

/// The `Ole10Native` stream: the name three times over, in ANSI, the bytes, then the names again in UTF-16.
fn native(name: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    let mut ansi: Vec<u8> = name.chars().map(|c| if c.is_ascii() && c != '\0' { c as u8 } else { b'_' }).collect();
    ansi.push(0);
    let mut out = vec![2, 0];
    out.extend_from_slice(&ansi);
    out.extend_from_slice(&ansi);
    out.extend_from_slice(&[0, 0, 3, 0]);
    out.extend_from_slice(&u32::try_from(ansi.len()).ok()?.to_le_bytes());
    out.extend_from_slice(&ansi);
    out.extend_from_slice(&u32::try_from(bytes.len()).ok()?.to_le_bytes());
    out.extend_from_slice(bytes);
    let wide: Vec<u16> = name.encode_utf16().collect();
    for _ in 0..3 {
        out.extend_from_slice(&u32::try_from(wide.len()).ok()?.to_le_bytes());
        out.extend(wide.iter().flat_map(|c| c.to_le_bytes()));
    }
    let mut whole = u32::try_from(out.len()).ok()?.to_le_bytes().to_vec();
    whole.extend(out);
    Some(whole)
}

/// The slide's frame for an embedded file called `name`, its box in EMU.
pub fn frame_xml(name: &str, prog_id: &str, [x, y, cx, cy]: [i64; 4]) -> String {
    let mut w = Writer::new();
    w.tag("p:graphicFrame")
        .attr("xmlns:p", "http://schemas.openxmlformats.org/presentationml/2006/main")
        .attr("xmlns:a", "http://schemas.openxmlformats.org/drawingml/2006/main")
        .attr("xmlns:r", REL)
        .open();
    w.open("p:nvGraphicFramePr", &[]);
    w.tag("p:cNvPr").attr("id", 1).attr("name", name).empty();
    w.open("p:cNvGraphicFramePr", &[]);
    w.tag("a:graphicFrameLocks").attr("noChangeAspect", 1).empty();
    w.close();
    w.empty("p:nvPr", &[]);
    w.close();
    let place = |w: &mut Writer| {
        w.tag("a:off").attr("x", x).attr("y", y).empty();
        w.tag("a:ext").attr("cx", cx).attr("cy", cy).empty();
        w.close();
    };
    w.open("p:xfrm", &[]);
    place(&mut w);
    w.open("a:graphic", &[]);
    w.tag("a:graphicData").attr("uri", "http://schemas.openxmlformats.org/presentationml/2006/ole").open();
    w.tag("p:oleObj")
        .attr("name", name)
        .attr("showAsIcon", 1)
        .attr("r:id", FILE_REL)
        .attr("imgW", cx)
        .attr("imgH", cy)
        .attr("progId", prog_id)
        .open();
    w.empty("p:embed", &[]);
    w.open("p:pic", &[]);
    w.open("p:nvPicPr", &[]);
    w.tag("p:cNvPr").attr("id", 0).attr("name", "").empty();
    w.empty("p:cNvPicPr", &[]);
    w.empty("p:nvPr", &[]);
    w.close();
    w.open("p:blipFill", &[]);
    w.tag("a:blip").attr("r:embed", PICTURE_REL).empty();
    w.open("a:stretch", &[]);
    w.empty("a:fillRect", &[]);
    w.close();
    w.close();
    w.open("p:spPr", &[]);
    w.open("a:xfrm", &[]);
    place(&mut w);
    w.tag("a:prstGeom").attr("prst", "rect").open();
    w.empty("a:avLst", &[]);
    for _ in 0..7 {
        w.close();
    }
    String::from_utf8(w.into_bytes()).unwrap_or_default()
}

/// A kept frame's XML with its box where the shape is now; `None` when it already is, or when it isn't a frame.
pub(crate) fn placed(xml: &str, x: &deckcraft_geom::Xfrm) -> Option<String> {
    let mut root = craft_drawingml::xmlx::parse(xml.as_bytes()).ok()?;
    if root.local() != "graphicFrame" {
        return None;
    }
    let emu = |v: f64| (v * 12_700.0).round() as i64;
    let set = |place: &mut craft_xml::El| {
        let mut moved = false;
        for (part, a, b) in [("off", ("x", emu(x.x)), ("y", emu(x.y))), ("ext", ("cx", emu(x.w)), ("cy", emu(x.h)))] {
            let Some(el) = place.child_mut(Local(part)) else { continue };
            for (name, now) in [a, b] {
                if el.attr_i64(name).is_none_or(|old| (old - now).abs() > 1) {
                    el.set_attr(name, now);
                    moved = true;
                }
            }
        }
        moved
    };
    if !root.child_mut(Local("xfrm")).is_some_and(set) {
        return None;
    }
    // An object's own picture has the same box.
    let inner = ["graphic", "graphicData", "oleObj", "pic", "spPr", "xfrm"];
    if let Some(picture) = inner.iter().try_fold(&mut root, |el, name| el.child_mut(Local(name))) {
        set(picture);
    }
    Some(root.to_xml())
}

/// What a frame's XML says of the file it holds: the relationship id of its part, its name and its program.
pub struct Embedded {
    pub rel: String,
    pub name: String,
    pub prog_id: String,
}

/// The file an object's frame embeds; `None` when it holds none (a linked file, SmartArt).
pub fn embedded(xml: &str) -> Option<Embedded> {
    let root = craft_drawingml::xmlx::parse(xml.as_bytes()).ok()?;
    let ole = root.find(Local("oleObj"))?;
    ole.child(Local("embed"))?;
    let text = |name: &str| ole.attr_local(name).unwrap_or_default().to_string();
    let rel = ole.attr("r:id").map(str::to_string).or_else(|| ole.attr_local("r:id").map(str::to_string))?;
    Some(Embedded { rel, name: text("name"), prog_id: text("progId") })
}

/// The file in an embedded part: its name, when the part keeps one, and its bytes.
pub fn unwrap(data: &[u8]) -> Option<(Option<String>, Vec<u8>)> {
    if !craft_cfb::sniff(data) {
        return Some((None, data.to_vec()));
    }
    let file = CompoundFile::open(data).ok()?;
    if !file.has_stream(NATIVE) {
        // An old Office document (.doc, .xls, .ppt) is a compound file itself.
        return Some((None, data.to_vec()));
    }
    let stream = file.read_path(NATIVE).ok()?;
    let mut at = Reader(stream.get(6..)?);
    let label = at.text()?;
    at.text()?;
    at.take(4)?;
    let n = at.length()?;
    at.take(n)?;
    let n = at.length()?;
    let bytes = at.take(n)?.to_vec();
    let wide = (|| {
        let n = at.length()?;
        at.take(n.checked_mul(2)?)?;
        let n = at.length()?;
        let label = at.take(n.checked_mul(2)?)?;
        String::from_utf16(&label.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>()).ok()
    })();
    Some((wide.filter(|n| !n.is_empty()).or(Some(label).filter(|n| !n.is_empty())), bytes))
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }
    fn length(&mut self) -> Option<usize> {
        usize::try_from(u32::from_le_bytes(self.take(4)?.try_into().ok()?)).ok()
    }
    /// A string up to its zero.
    fn text(&mut self) -> Option<String> {
        let n = self.0.iter().position(|b| *b == 0)?;
        let text = self.take(n)?;
        self.take(1)?;
        Some(text.iter().map(|b| char::from(*b)).collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_packaged_file_comes_back_with_its_name() {
        for name in ["notes.txt", "සටහන්.pdf", "no extension"] {
            let made = part(name, b"what it says").unwrap();
            assert!(craft_cfb::sniff(&made.data));
            assert_eq!(unwrap(&made.data), Some((Some(name.to_string()), b"what it says".to_vec())));
        }
    }

    #[test]
    fn damaged_packages_are_refused_or_cut_but_never_panic() {
        let good = part("a.txt", &[7; 5000]).unwrap().data;
        for cut in (0..good.len()).step_by(61) {
            let _ = unwrap(&good[..cut]);
            let mut bent = good.clone();
            bent[cut] = 0xFF;
            let _ = unwrap(&bent);
        }
    }

    #[test]
    fn the_frame_names_its_file() {
        let xml = frame_xml("a \"b\" & c.txt", "Package", [1, 2, 3, 4]);
        let e = embedded(&xml).unwrap();
        assert_eq!((e.rel.as_str(), e.name.as_str(), e.prog_id.as_str()), (FILE_REL, "a \"b\" & c.txt", "Package"));
        assert!(embedded("<p:graphicFrame/>").is_none());
    }
}
