//! 3D models as pictures (Insert › 3D Models): STL, Wavefront OBJ and binary glTF files read into
//! triangles and drawn once, from the side the person picks, into a picture with a clear background.

/// Three corners, x right, y up, z towards the viewer.
pub type Triangle = [[f32; 3]; 3];

/// Most triangles read from a file.
const MAX_TRIANGLES: usize = 2_000_000;
/// The picture's longer side, pixels.
const SIDE: u32 = 1200;

/// Where the model is seen from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Isometric,
    Front,
    Back,
    Left,
    Right,
    Top,
}

impl View {
    pub fn from_id(id: &str) -> Option<View> {
        Some(match id {
            "isometric" => View::Isometric,
            "front" => View::Front,
            "back" => View::Back,
            "left" => View::Left,
            "right" => View::Right,
            "top" => View::Top,
            _ => return None,
        })
    }

    /// Degrees the model turns about its upright, then tips towards the viewer.
    fn turn(self) -> (f32, f32) {
        match self {
            View::Isometric => (-35.0, 25.0),
            View::Front => (0.0, 0.0),
            View::Back => (180.0, 0.0),
            View::Left => (90.0, 0.0),
            View::Right => (-90.0, 0.0),
            View::Top => (0.0, 90.0),
        }
    }
}

/// The triangles of the model file `bytes`, called `name`.
pub fn read(bytes: &[u8], name: &str) -> Result<Vec<Triangle>, String> {
    let lower = name.to_ascii_lowercase();
    let found = if bytes.starts_with(b"glTF") {
        glb(bytes)?
    } else if lower.ends_with(".obj") {
        obj(&String::from_utf8_lossy(bytes))
    } else if lower.ends_with(".stl") {
        // STL and most printing models stand on z; here y is up.
        stl(bytes).into_iter().map(|t| t.map(|[x, y, z]| [x, z, -y])).collect()
    } else {
        return Err("PrezoP reads 3D models in .stl, .obj and .glb files.".into());
    };
    let found: Vec<Triangle> = found.into_iter().filter(|t| t.iter().flatten().all(|v| v.is_finite())).take(MAX_TRIANGLES).collect();
    if found.is_empty() { Err("There is no 3D shape in that file.".into()) } else { Ok(found) }
}

fn f32_at(b: &[u8], at: usize) -> Option<f32> {
    Some(f32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize)
}

fn point_at(b: &[u8], at: usize) -> Option<[f32; 3]> {
    Some([f32_at(b, at)?, f32_at(b, at.checked_add(4)?)?, f32_at(b, at.checked_add(8)?)?])
}

fn stl(bytes: &[u8]) -> Vec<Triangle> {
    // A binary file's length follows from its count; a text one starts with `solid`.
    if let Some(n) = u32_at(bytes, 80)
        && n.checked_mul(50).and_then(|x| x.checked_add(84)).is_some_and(|len| len <= bytes.len())
        && n > 0
    {
        return bytes
            .get(84..)
            .unwrap_or_default()
            .as_chunks::<50>()
            .0
            .iter()
            .take(n.min(MAX_TRIANGLES))
            .filter_map(|c| Some([point_at(c, 12)?, point_at(c, 24)?, point_at(c, 36)?]))
            .collect();
    }
    let text = String::from_utf8_lossy(bytes);
    let corners: Vec<[f32; 3]> = text.lines().filter_map(|l| three(l.trim().strip_prefix("vertex")?)).collect();
    corners.as_chunks::<3>().0.to_vec()
}

fn three(text: &str) -> Option<[f32; 3]> {
    let mut n = text.split_whitespace().map(|x| x.parse::<f32>());
    Some([n.next()?.ok()?, n.next()?.ok()?, n.next()?.ok()?])
}

fn obj(text: &str) -> Vec<Triangle> {
    let mut points: Vec<[f32; 3]> = Vec::new();
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("v ") {
            points.extend(three(rest));
        } else if let Some(rest) = line.strip_prefix("f ") {
            // `7/1/3`: the point's number from 1, or back from the last one when negative.
            let corner = |w: &str| -> Option<[f32; 3]> {
                let n: i64 = w.split('/').next()?.parse().ok()?;
                let i = if n < 0 { i64::try_from(points.len()).ok()?.checked_add(n)? } else { n.checked_sub(1)? };
                points.get(usize::try_from(i).ok()?).copied()
            };
            let face: Vec<[f32; 3]> = rest.split_whitespace().filter_map(corner).collect();
            if let Some((first, others)) = face.split_first() {
                out.extend(others.windows(2).filter_map(|w| Some([*first, *w.first()?, *w.get(1)?])));
            }
        }
        if out.len() >= MAX_TRIANGLES {
            break;
        }
    }
    out
}

type Matrix = [[f32; 4]; 4];

const IDENTITY: Matrix = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// The product `a` × `b`, rows first.
fn times(a: &Matrix, b: &Matrix) -> Matrix {
    let mut out = [[0.0; 4]; 4];
    for (row, from) in out.iter_mut().zip(a) {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = from.iter().zip(b).map(|(x, r)| x * r.get(c).copied().unwrap_or(0.0)).sum();
        }
    }
    out
}

fn moved(m: &Matrix, [x, y, z]: [f32; 3]) -> [f32; 3] {
    let row = |r: &[f32; 4]| r[0] * x + r[1] * y + r[2] * z + r[3];
    [row(&m[0]), row(&m[1]), row(&m[2])]
}

/// A binary glTF file: its JSON part says where the points and corners are in its data part.
fn glb(bytes: &[u8]) -> Result<Vec<Triangle>, String> {
    use serde_json::Value;
    let damaged = || "That 3D model file is damaged.".to_string();
    let json_len = u32_at(bytes, 12).ok_or_else(damaged)?;
    let json_end = json_len.checked_add(20).ok_or_else(damaged)?;
    let root: Value = serde_json::from_slice(bytes.get(20..json_end).ok_or_else(damaged)?).map_err(|_| damaged())?;
    let data = bytes.get(json_end.checked_add(8).ok_or_else(damaged)?..).unwrap_or_default();
    let list = |key: &str| root.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let number = |v: &Value, key: &str| v.get(key).and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok());
    // (bytes from the accessor's start, its step, its count, its number type)
    let accessor = |i: usize, size: usize| -> Option<(&[u8], usize, usize, usize)> {
        let a = list("accessors").get(i)?;
        let view = list("bufferViews").get(number(a, "bufferView")?)?;
        let start = number(view, "byteOffset").unwrap_or(0).checked_add(number(a, "byteOffset").unwrap_or(0))?;
        Some((
            data.get(start..)?,
            number(view, "byteStride").unwrap_or(size),
            number(a, "count")?.min(MAX_TRIANGLES * 3),
            number(a, "componentType")?,
        ))
    };
    let mesh = |i: usize, m: &Matrix, out: &mut Vec<Triangle>| -> Option<()> {
        for part in list("meshes").get(i)?.get("primitives")?.as_array()? {
            if number(part, "mode").unwrap_or(4) != 4 {
                continue;
            }
            let Some((b, step, n, 5126)) = accessor(number(part.get("attributes")?, "POSITION")?, 12) else { continue };
            let points: Vec<[f32; 3]> = (0..n).map_while(|i| point_at(b, i.checked_mul(step)?)).map(|p| moved(m, p)).collect();
            let corners: Vec<usize> = match number(part, "indices") {
                None => (0..points.len()).collect(),
                Some(i) => {
                    let kind = number(list("accessors").get(i)?, "componentType")?;
                    let size = match kind {
                        5121 => 1,
                        5123 => 2,
                        _ => 4,
                    };
                    let (b, step, n, _) = accessor(i, size)?;
                    (0..n)
                        .map_while(|i| {
                            let at = i.checked_mul(step)?;
                            match size {
                                1 => b.get(at).map(|x| usize::from(*x)),
                                2 => Some(usize::from(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))),
                                _ => u32_at(b, at),
                            }
                        })
                        .collect()
                }
            };
            for [a, b, c] in corners.as_chunks::<3>().0 {
                if let (Some(a), Some(b), Some(c)) = (points.get(*a), points.get(*b), points.get(*c))
                    && out.len() < MAX_TRIANGLES
                {
                    out.push([*a, *b, *c]);
                }
            }
        }
        Some(())
    };
    let floats =
        |v: &Value, key: &str| -> Option<Vec<f32>> { Some(v.get(key)?.as_array()?.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect()) };
    let placed = |node: &Value| -> Matrix {
        // glTF writes a matrix column by column.
        if let Some(m) = floats(node, "matrix").filter(|m| m.len() == 16) {
            let mut out = IDENTITY;
            for (i, v) in m.iter().enumerate() {
                if let Some(cell) = out.get_mut(i % 4).and_then(|r| r.get_mut(i / 4)) {
                    *cell = *v;
                }
            }
            return out;
        }
        let three = |key: &str, none: f32| -> [f32; 3] { floats(node, key).and_then(|v| v.try_into().ok()).unwrap_or([none; 3]) };
        let ([tx, ty, tz], [sx, sy, sz]) = (three("translation", 0.0), three("scale", 1.0));
        let [x, y, z, w]: [f32; 4] = floats(node, "rotation").and_then(|v| v.try_into().ok()).unwrap_or([0.0, 0.0, 0.0, 1.0]);
        [
            [(1.0 - 2.0 * (y * y + z * z)) * sx, 2.0 * (x * y - z * w) * sy, 2.0 * (x * z + y * w) * sz, tx],
            [2.0 * (x * y + z * w) * sx, (1.0 - 2.0 * (x * x + z * z)) * sy, 2.0 * (y * z - x * w) * sz, ty],
            [2.0 * (x * z - y * w) * sx, 2.0 * (y * z + x * w) * sy, (1.0 - 2.0 * (x * x + y * y)) * sz, tz],
            [0.0, 0.0, 0.0, 1.0],
        ]
    };
    let nodes = list("nodes");
    let child = |v: &Value| v.as_u64().and_then(|n| usize::try_from(n).ok());
    let children =
        |n: &Value| -> Vec<usize> { n.get("children").and_then(Value::as_array).map(|a| a.iter().filter_map(child).collect()).unwrap_or_default() };
    let inner: std::collections::BTreeSet<usize> = nodes.iter().flat_map(children).collect();
    let mut todo: Vec<(usize, Matrix)> = (0..nodes.len()).filter(|i| !inner.contains(i)).map(|i| (i, IDENTITY)).collect();
    let mut out = Vec::new();
    // Each node is drawn at most once, so a file whose nodes hold each other still ends.
    let mut seen = std::collections::BTreeSet::new();
    while let Some((i, above)) = todo.pop() {
        let Some(node) = nodes.get(i).filter(|_| seen.insert(i)) else { continue };
        let m = times(&above, &placed(node));
        if let Some(k) = number(node, "mesh") {
            let _ = mesh(k, &m, &mut out);
        }
        todo.extend(children(node).into_iter().map(|c| (c, m)));
    }
    if nodes.is_empty() {
        for i in 0..list("meshes").len() {
            let _ = mesh(i, &IDENTITY, &mut out);
        }
    }
    Ok(out)
}

/// The model drawn in `color`, lit from the upper left, on a clear background.
pub fn picture(model: &[Triangle], view: View, color: [u8; 3]) -> Result<image::RgbaImage, String> {
    let (turn, tip) = view.turn();
    let ((st, ct), (sp, cp)) = (turn.to_radians().sin_cos(), tip.to_radians().sin_cos());
    let turned = |[x, y, z]: [f32; 3]| {
        let (x, z) = (x * ct + z * st, z * ct - x * st);
        [x, y * cp - z * sp, y * sp + z * cp]
    };
    let faces: Vec<Triangle> = model.iter().map(|t| t.map(turned)).collect();
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for [x, y, _] in faces.iter().flatten() {
        lo = [lo[0].min(*x), lo[1].min(*y)];
        hi = [hi[0].max(*x), hi[1].max(*y)];
    }
    let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]);
    let longest = w.max(h);
    if !longest.is_finite() || longest <= 0.0 {
        return Err("That 3D model has no size.".into());
    }
    // Drawn twice as large, then halved, so its edges are smooth.
    let scale = (SIDE * 2 - 16) as f32 / longest;
    let (pw, ph) = (((w * scale) as u32 + 16).max(32), ((h * scale) as u32 + 16).max(32));
    let mut depth = vec![f32::NEG_INFINITY; pw as usize * ph as usize];
    let mut big = image::RgbaImage::new(pw, ph);
    for face in &faces {
        let [a, b, c] = face.map(|[x, y, z]| [(x - lo[0]) * scale + 8.0, (hi[1] - y) * scale + 8.0, z * scale]);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if area.abs() < 1e-6 {
            continue;
        }
        // The face's own direction, towards the viewer whichever way its corners run.
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let size = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(f32::MIN_POSITIVE) * n[2].signum();
        let light = ((-0.4 * n[0] - 0.6 * n[1] + 0.7 * n[2]) / size).max(0.0);
        let shade = color.map(|k| (f32::from(k) * (0.4 + 0.65 * light)).clamp(0.0, 255.0) as u8);
        let span = |p: f32, q: f32, r: f32, end: u32| {
            (p.min(q).min(r).floor().max(0.0) as u32, (p.max(q).max(r).ceil().max(0.0) as u32).min(end.saturating_sub(1)))
        };
        let ((x0, x1), (y0, y1)) = (span(a[0], b[0], c[0], pw), span(a[1], b[1], c[1], ph));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let wa = ((b[0] - px) * (c[1] - py) - (c[0] - px) * (b[1] - py)) / area;
                let wb = ((c[0] - px) * (a[1] - py) - (a[0] - px) * (c[1] - py)) / area;
                let wc = 1.0 - wa - wb;
                if wa < -1e-4 || wb < -1e-4 || wc < -1e-4 {
                    continue;
                }
                let z = wa * a[2] + wb * b[2] + wc * c[2];
                if let Some(d) = depth.get_mut(y as usize * pw as usize + x as usize)
                    && z > *d
                {
                    *d = z;
                    big.put_pixel(x, y, image::Rgba([shade[0], shade[1], shade[2], 255]));
                }
            }
        }
    }
    Ok(image::imageops::thumbnail(&big, (pw / 2).max(1), (ph / 2).max(1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUBE: &str = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nv 0 0 1\nv 1 0 1\nv 1 1 1\nv 0 1 1\nf 1 2 3 4\nf 5 6 7 8\nf 1 2 6 5\nf 2 3 7 6\nf 3 4 8 7\nf -4 -1 -5 -8\n";

    #[test]
    fn a_cube_is_read_and_drawn_from_each_side() {
        let cube = read(CUBE.as_bytes(), "cube.obj").unwrap();
        assert_eq!(cube.len(), 12);
        for view in ["isometric", "front", "back", "left", "right", "top"] {
            let img = picture(&cube, View::from_id(view).unwrap(), [100, 150, 200]).unwrap();
            let middle = img.get_pixel(img.width() / 2, img.height() / 2);
            assert_eq!(middle.0[3], 255, "{view} shows the cube");
            assert_eq!(img.get_pixel(0, 0).0[3], 0, "{view} has a clear background");
        }
    }

    #[test]
    fn stl_files_are_read_as_text_and_binary() {
        let text = "solid a\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid a";
        assert_eq!(read(text.as_bytes(), "A.STL").unwrap(), vec![[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]]]);
        let mut bin = vec![0u8; 80];
        bin.extend(1u32.to_le_bytes());
        for v in [0.0f32, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0] {
            bin.extend(v.to_le_bytes());
        }
        bin.extend([0, 0]);
        assert_eq!(read(&bin, "a.stl").unwrap().len(), 1);
    }

    #[test]
    fn glb_files_are_read_with_their_places() {
        let json = r#"{"nodes":[{"mesh":0,"translation":[5,0,0]}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"count":3,"componentType":5126}],"bufferViews":[{}]}"#;
        let mut b = b"glTF\x02\0\0\0\0\0\0\0".to_vec();
        b.extend((json.len() as u32).to_le_bytes());
        b.extend(b"JSON");
        b.extend(json.as_bytes());
        b.extend(36u32.to_le_bytes());
        b.extend(b"BIN\0");
        for v in [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0] {
            b.extend(v.to_le_bytes());
        }
        assert_eq!(read(&b, "a.glb").unwrap(), vec![[[5.0, 0.0, 0.0], [6.0, 0.0, 0.0], [5.0, 1.0, 0.0]]]);
    }

    #[test]
    fn damaged_files_are_refused_without_a_crash() {
        for (bytes, name) in [
            (&b"glTF\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff"[..], "a.glb"),
            (b"f 1 2 9\nf 0 0 0", "a.obj"),
            (b"", "a.stl"),
            (b"hello", "a.txt"),
        ] {
            assert!(read(bytes, name).is_err(), "{name}");
        }
    }
}
