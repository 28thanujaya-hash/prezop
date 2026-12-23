//! Handwritten equations read into the linear equation format (Draw › Ink to Math, Equation › Ink
//! Equation). Each mark is matched on this computer against the shapes of digits, common letters
//! and signs; where marks stand makes powers, indexes, fractions and roots of them.

/// A pen stroke, page points, y down.
pub type Stroke = Vec<[f32; 2]>;

/// Points a mark is compared by.
const CLOUD: usize = 48;
/// Most strokes read as one equation.
pub const MAX_STROKES: usize = 200;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Frame {
    pub fn of<'a>(points: impl Iterator<Item = &'a [f32; 2]>) -> Frame {
        let none = Frame { x0: f32::INFINITY, y0: f32::INFINITY, x1: f32::NEG_INFINITY, y1: f32::NEG_INFINITY };
        points.fold(none, |f, [x, y]| Frame { x0: f.x0.min(*x), y0: f.y0.min(*y), x1: f.x1.max(*x), y1: f.y1.max(*y) })
    }
    pub fn w(&self) -> f32 {
        self.x1 - self.x0
    }
    pub fn h(&self) -> f32 {
        self.y1 - self.y0
    }
    pub fn cx(&self) -> f32 {
        (self.x0 + self.x1) / 2.0
    }
    pub fn cy(&self) -> f32 {
        (self.y0 + self.y1) / 2.0
    }
}

#[derive(Clone, Debug)]
struct Mark {
    strokes: Vec<Stroke>,
    frame: Frame,
}

impl Mark {
    fn new(strokes: Vec<Stroke>) -> Mark {
        let frame = Frame::of(strokes.iter().flatten());
        Mark { strokes, frame }
    }
    /// A line drawn across: a minus, or the bar of a fraction.
    fn flat(&self) -> bool {
        self.strokes.len() == 1 && self.frame.w() > 6.0 && self.frame.h() < 0.22 * self.frame.w()
    }
}

/// The shapes known, each a sign and its strokes as `x,y` points from 0 to 100, y down. A sign has
/// a line for each way it is commonly written.
const SHAPES: &str = "\
0|50,0 15,20 5,50 15,80 50,100 85,80 95,50 85,20 50,0
1|50,0 50,100
1|25,25 50,0 50,100
1|25,25 50,0 50,100;20,100 80,100
2|8,25 20,5 50,0 80,10 85,30 70,55 35,80 5,100 95,100
3|10,10 45,0 80,10 80,35 45,48 85,60 90,82 50,100 8,90
4|65,0 5,65 95,65;68,35 68,100
4|15,0 10,50 85,50;75,0 72,100
4|70,100 70,0 5,68 98,68
5|85,0 20,0 15,42 50,36 88,55 85,85 45,100 8,90
5|20,0 15,42 50,36 88,55 85,85 45,100 8,90;20,0 88,0
6|75,0 35,25 10,60 15,88 45,100 80,88 85,65 55,52 15,65
7|5,0 95,0 45,100
7|5,0 95,0 45,100;25,50 75,50
8|80,15 50,0 20,15 25,38 75,62 85,85 50,100 15,85 25,62 72,38 80,15
9|85,20 50,0 15,15 15,42 48,52 85,35 85,20 80,100
9|85,20 50,0 15,15 15,42 48,52 85,35 85,20 85,60 60,95 25,100
+|50,0 50,100;0,50 100,50
=|0,0 100,0;0,40 100,40
x|0,0 100,100;100,0 0,100
x|0,10 20,0 45,30 55,70 80,100 100,90;95,5 70,10 50,50 25,90 0,95
y|0,0 45,50;100,0 15,100
y|5,0 10,40 45,52 85,35;90,0 85,70 60,100 20,90
z|0,0 100,0 0,100 100,100
a|85,15 45,0 10,25 10,75 40,95 75,75 85,10 85,75 100,100
a|85,10 45,0 5,30 8,75 40,100 80,80 85,10;85,0 88,80 100,100
b|10,0 10,100 60,100 90,75 60,45 10,60
c|90,15 50,0 10,25 5,60 25,92 60,100 95,85
n|10,0 10,100;10,30 45,0 80,15 85,100
n|5,0 10,100 15,35 50,2 82,18 88,100
(|80,0 25,25 10,50 25,75 80,100
)|20,0 75,25 90,50 75,75 20,100
/|100,0 0,100
π|0,12 100,0;32,8 22,100;70,4 75,90 92,96
π|0,5 100,5;30,5 30,100;70,5 70,100
√|0,62 12,55 28,100 48,0 100,0
±|50,0 50,60;10,30 90,30;10,90 90,90
";

/// A mark as [`CLOUD`] points spread evenly along its strokes, fitted about its middle.
pub(crate) fn cloud(strokes: &[Stroke]) -> Vec<[f32; 2]> {
    let length = |s: &Stroke| s.windows(2).map(|w| distance(w[0], w[1])).sum::<f32>();
    let total: f32 = strokes.iter().map(length).sum();
    let mut out = Vec::with_capacity(CLOUD);
    if total > 0.0 {
        let step = total / (CLOUD - 1) as f32;
        let mut due = 0.0;
        for s in strokes {
            for w in s.windows(2) {
                let d = distance(w[0], w[1]);
                while due <= d && out.len() < CLOUD {
                    let t = if d > 0.0 { due / d } else { 0.0 };
                    out.push([w[0][0] + t * (w[1][0] - w[0][0]), w[0][1] + t * (w[1][1] - w[0][1])]);
                    due += step;
                }
                due -= d;
            }
        }
    }
    let last = out.last().copied().or_else(|| strokes.iter().flatten().last().copied()).unwrap_or([0.0; 2]);
    out.resize(CLOUD, last);
    let f = Frame::of(out.iter());
    let size = f.w().max(f.h()).max(1e-3);
    // Wide and narrow hands write one shape: both sides are stretched to fit, but a mark that is
    // only a line (1) stays one.
    let (sx, sy) = (f.w().max(0.4 * size), f.h().max(0.4 * size));
    out.iter().map(|[x, y]| [(x - f.cx()) / sx, (y - f.cy()) / sy]).collect()
}

/// A mark's width against its height, as a logarithm, within what handwriting gives.
pub(crate) fn slant(f: &Frame) -> f32 {
    ((f.w() + 1e-3) / (f.h() + 1e-3)).ln().clamp(-1.8, 1.8)
}

/// How wide `sign` is usually written for its height.
fn usual_width(sign: char) -> f32 {
    match sign {
        '(' | ')' => 0.25,
        '/' | '8' | '5' | '3' | '6' | '9' | '0' | '4' | '7' | '2' => 0.6,
        'π' | '√' | '=' => 1.6,
        _ => 1.0,
    }
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// How far `a`'s points are from `b`'s, each matched to the nearest one still free, whichever way
/// and in whichever order the strokes were drawn.
pub(crate) fn apart(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
    let one_way = |a: &[[f32; 2]], b: &[[f32; 2]], start: usize| {
        let mut free = vec![true; b.len()];
        let mut sum = 0.0;
        for k in 0..a.len() {
            let Some(p) = a.get((start + k) % a.len()) else { continue };
            let near = b
                .iter()
                .enumerate()
                .filter(|(i, _)| free.get(*i) == Some(&true))
                .map(|(i, q)| (distance(*p, *q), i))
                .min_by(|x, y| x.0.total_cmp(&y.0));
            if let Some((d, i)) = near {
                if let Some(slot) = free.get_mut(i) {
                    *slot = false;
                }
                sum += d * (1.0 - k as f32 / a.len() as f32);
            }
        }
        sum
    };
    (0..a.len()).step_by(8).map(|s| one_way(a, b, s).min(one_way(b, a, s))).fold(f32::INFINITY, f32::min)
}

struct Shape {
    sign: char,
    strokes: usize,
    slant: f32,
    cloud: Vec<[f32; 2]>,
}

struct Shapes(Vec<Shape>);

impl Shapes {
    fn load() -> Shapes {
        let read = |line: &str| -> Option<Shape> {
            let (sign, drawn) = line.split_once('|')?;
            let sign = sign.chars().next()?;
            let wide = usual_width(sign);
            let point = |p: &str| -> Option<[f32; 2]> {
                let (x, y) = p.split_once(',')?;
                Some([x.parse::<f32>().ok()? * wide, y.parse().ok()?])
            };
            let strokes: Vec<Stroke> = drawn.split(';').map(|s| s.split(' ').filter_map(point).collect()).collect();
            Some(Shape { sign, strokes: strokes.len(), slant: slant(&Frame::of(strokes.iter().flatten())), cloud: cloud(&strokes) })
        };
        Shapes(SHAPES.lines().filter_map(read).collect())
    }

    /// The sign `mark` looks most like.
    fn sign(&self, mark: &Mark) -> Option<char> {
        if mark.flat() {
            return Some('-');
        }
        // Two lines across, one under the other.
        if mark.strokes.len() == 2 && mark.strokes.iter().all(|s| Mark::new(vec![s.clone()]).flat()) {
            return Some('=');
        }
        let drawn = cloud(&mark.strokes);
        self.0
            .iter()
            // A stroke more or fewer than the shape's is common, and counts a little against it.
            .map(|s| {
                let strokes = 1.0 + 0.12 * s.strokes.abs_diff(mark.strokes.len()) as f32;
                (apart(&drawn, &s.cloud) * strokes + 0.8 * (s.slant - slant(&mark.frame)).abs(), s.sign)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|(d, _)| *d < 7.0)
            .map(|(_, sign)| sign)
    }
}

/// The equation the strokes write, in the linear format; `None` when they aren't one.
pub fn read(strokes: &[Stroke]) -> Option<String> {
    let strokes: Vec<Stroke> = strokes
        .iter()
        .take(MAX_STROKES)
        .map(|s| s.iter().copied().filter(|p| p[0].is_finite() && p[1].is_finite()).collect::<Stroke>())
        .filter(|s| !s.is_empty())
        .collect();
    let shapes = Shapes::load();
    let text = line(&shapes, strokes.into_iter().map(|s| Mark::new(vec![s])).collect(), 0)?;
    (!text.is_empty()).then_some(text)
}

/// Deepest fraction or root inside another.
const MAX_DEPTH: usize = 6;

/// One line of marks, read from left to right.
fn line(shapes: &Shapes, marks: Vec<Mark>, depth: usize) -> Option<String> {
    if depth > MAX_DEPTH {
        return None;
    }
    // A fraction: the longest line across with something written both above and below it.
    let within = |m: &Mark, bar: &Frame| m.frame.cx() > bar.x0 - 2.0 && m.frame.cx() < bar.x1 + 2.0;
    let bar = marks
        .iter()
        .enumerate()
        .filter(|(i, b)| {
            let others = || marks.iter().enumerate().filter(|(j, _)| j != i).map(|(_, m)| m).filter(|m| within(m, &b.frame));
            // The two lines of an equals sign, and the cross of a plus over a line, aren't one.
            b.flat()
                && others().any(|m| m.frame.y1 < b.frame.cy() + 1.0 && !m.flat())
                && others().any(|m| m.frame.y0 > b.frame.cy() - 1.0 && !m.flat())
        })
        .max_by(|a, b| a.1.frame.w().total_cmp(&b.1.frame.w()))
        .map(|(i, b)| (i, b.frame));
    if let Some((at, bar)) = bar {
        let (mut left, mut over, mut under, mut right) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (i, m) in marks.into_iter().enumerate() {
            if i == at {
                continue;
            }
            let part = if m.frame.cx() <= bar.x0 - 2.0 {
                &mut left
            } else if m.frame.cx() >= bar.x1 + 2.0 {
                &mut right
            } else if m.frame.cy() < bar.cy() {
                &mut over
            } else {
                &mut under
            };
            part.push(m);
        }
        let (over, under) = (line(shapes, over, depth + 1)?, line(shapes, under, depth + 1)?);
        let (left, right) = (line(shapes, left, depth)?, line(shapes, right, depth)?);
        return Some(format!("{left}({over})/({under}){right}"));
    }
    let mut marks = joined(marks);
    marks.sort_by(|a, b| a.frame.x0.total_cmp(&b.frame.x0));
    // A root covers the marks under its line.
    if let Some(at) = marks.iter().position(|m| m.strokes.len() == 1 && !m.flat() && shapes.sign(m) == Some('√')) {
        let root = marks.remove(at).frame;
        let (mut left, mut inner, mut right) = (Vec::new(), Vec::new(), Vec::new());
        for m in marks {
            let part = if m.frame.cx() < root.x0 + 0.2 * root.w() {
                &mut left
            } else if m.frame.cx() <= root.x1 {
                &mut inner
            } else {
                &mut right
            };
            part.push(m);
        }
        let inner = line(shapes, inner, depth + 1)?;
        return Some(format!("{}√({inner}){}", line(shapes, left, depth)?, line(shapes, right, depth)?));
    }
    let mut out = String::new();
    let mut base: Option<Frame> = None;
    // The marks of the power (+1) or index (-1) being read.
    let mut raised: (i8, String) = (0, String::new());
    let flush = |out: &mut String, raised: &mut (i8, String)| {
        let (side, text) = std::mem::take(raised);
        if side != 0 {
            out.push_str(&format!("{}({text})", if side > 0 { '^' } else { '_' }));
        }
    };
    for m in &marks {
        let f = m.frame;
        let size = f.w().max(f.h());
        // A dot: a decimal point by the foot of a number, else a multiplication dot.
        let sign = if base.is_some_and(|b| size < 0.16 * b.h().max(b.w())) {
            if base.is_some_and(|b| f.cy() > b.cy() + 0.2 * b.h()) { '.' } else { '⋅' }
        } else {
            shapes.sign(m)?
        };
        let side = match base {
            Some(b) if sign != '.' && sign != '⋅' && b.h() > 0.0 => {
                let small = f.h() < 0.8 * b.h();
                if small && f.y1 < b.y0 + 0.55 * b.h() {
                    1
                } else if small && f.y0 > b.y0 + 0.5 * b.h() && !m.flat() {
                    -1
                } else {
                    0
                }
            }
            _ => 0,
        };
        if side != raised.0 {
            flush(&mut out, &mut raised);
            raised.0 = side;
        }
        if side == 0 {
            out.push(sign);
            // Powers stand on letters, digits and closing brackets.
            let stands = sign.is_alphanumeric() || sign == ')';
            base = if stands {
                Some(f)
            } else if matches!(sign, '.' | '⋅') {
                base
            } else {
                None
            };
        } else {
            raised.1.push(sign);
        }
    }
    flush(&mut out, &mut raised);
    Some(out)
}

/// Strokes that cross or stand over one another put together as one mark.
fn joined(marks: Vec<Mark>) -> Vec<Mark> {
    let mut out: Vec<Mark> = Vec::new();
    for m in marks {
        let mut mark = m;
        // What was joined can reach another mark, so it starts again until nothing is near.
        while let Some(i) = out.iter().position(|o| one_mark(o, &mark)) {
            let o = out.swap_remove(i);
            mark = Mark::new(o.strokes.into_iter().chain(mark.strokes).collect());
        }
        out.push(mark);
    }
    out
}

fn one_mark(a: &Mark, b: &Mark) -> bool {
    let (f, g) = (a.frame, b.frame);
    let across = f.x1.min(g.x1) - f.x0.max(g.x0);
    let down = f.y1.min(g.y1) - f.y0.max(g.y0);
    if a.flat() && b.flat() {
        // An equals sign: two lines of about one length, close together.
        let (short, long) = (f.w().min(g.w()), f.w().max(g.w()));
        return across > 0.6 * short && short > 0.5 * long && (f.cy() - g.cy()).abs() < 0.8 * long;
    }
    // A root's line passes over what it covers: that isn't part of it.
    let covers = |big: &Frame, small: &Frame| {
        big.w() > 1.6 * small.w() && small.x0 > big.x0 + 0.2 * big.w() && small.x1 < big.x1 + 0.1 * big.w() && big.h() > 0.9 * small.h()
    };
    let touch = a.strokes.iter().any(|s| b.strokes.iter().any(|t| crosses(s, t)));
    if !touch && (covers(&f, &g) && a.strokes.len() == 1 && !a.flat() || covers(&g, &f) && b.strokes.len() == 1 && !b.flat()) {
        return false;
    }
    touch || (down > 0.0 && across > 0.6 * f.w().min(g.w()).max(1.0) && f.w().min(g.w()) > 0.3 * f.h().min(g.h()))
}

/// Whether two strokes cross or meet.
fn crosses(a: &Stroke, b: &Stroke) -> bool {
    let turn = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    a.windows(2).any(|p| {
        b.windows(2).any(|q| {
            turn(p[0], p[1], q[0]) * turn(p[0], p[1], q[1]) <= 0.0 && turn(q[0], q[1], p[0]) * turn(q[0], q[1], p[1]) <= 0.0 && {
                let (f, g) = (Frame::of(p.iter()), Frame::of(q.iter()));
                f.x0 <= g.x1 && g.x0 <= f.x1 && f.y0 <= g.y1 && g.y0 <= f.y1
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `sign` written in the box `x, y, w, h`, unevenly, as by hand.
    fn written(sign: char, nth: usize, [x, y, w, h]: [f32; 4]) -> Vec<Stroke> {
        if sign == '-' {
            return vec![vec![[x, y], [x + w / 2.0, y + 1.0], [x + w, y]]];
        }
        let line = SHAPES.lines().filter(|l| l.starts_with(sign) && l[sign.len_utf8()..].starts_with('|')).nth(nth).unwrap();
        let mut wobble = 0.0f32;
        line.split_once('|')
            .unwrap()
            .1
            .split(';')
            .map(|s| {
                s.split(' ')
                    .map(|p| {
                        let (a, b) = p.split_once(',').unwrap();
                        wobble += 1.7;
                        [
                            x + a.parse::<f32>().unwrap() / 100.0 * w + wobble.sin() * 0.03 * w,
                            y + b.parse::<f32>().unwrap() / 100.0 * h + wobble.cos() * 0.03 * h,
                        ]
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn each_sign_is_read_as_itself() {
        let shapes = Shapes::load();
        for l in SHAPES.lines() {
            let sign = l.chars().next().unwrap();
            let n = SHAPES.lines().filter(|x| x.starts_with(sign)).count();
            for nth in 0..n {
                let w = if matches!(sign, '1' | '(' | ')') { 8.0 } else { 20.0 };
                let mark = Mark::new(written(sign, nth, [10.0, 10.0, w, 30.0]));
                assert_eq!(shapes.sign(&mark), Some(sign), "way {nth} to write {sign}");
            }
        }
    }

    #[test]
    fn places_make_powers_fractions_and_roots() {
        // x² + 1 = 5
        let mut ink = written('x', 0, [0.0, 20.0, 20.0, 24.0]);
        ink.extend(written('2', 0, [23.0, 8.0, 9.0, 14.0]));
        ink.extend(written('+', 0, [42.0, 24.0, 18.0, 18.0]));
        ink.extend(written('1', 0, [70.0, 18.0, 2.0, 27.0]));
        ink.extend(vec![vec![[84.0, 28.0], [102.0, 28.0]], vec![[84.0, 36.0], [102.0, 36.0]]]);
        ink.extend(written('5', 0, [112.0, 18.0, 16.0, 27.0]));
        assert_eq!(read(&ink).as_deref(), Some("x^(2)+1=5"));
        // 3 over 4, then minus a
        let mut ink = written('3', 0, [10.0, 0.0, 14.0, 22.0]);
        ink.extend(vec![vec![[4.0, 30.0], [32.0, 31.0]]]);
        ink.extend(written('4', 0, [10.0, 38.0, 14.0, 22.0]));
        ink.extend(vec![vec![[42.0, 30.0], [56.0, 30.0]]]);
        ink.extend(written('a', 0, [64.0, 20.0, 18.0, 20.0]));
        assert_eq!(read(&ink).as_deref(), Some("(3)/(4)-a"));
        // the root of 2
        let mut ink = written('√', 0, [0.0, 0.0, 60.0, 34.0]);
        ink.extend(written('2', 0, [36.0, 8.0, 14.0, 24.0]));
        assert_eq!(read(&ink).as_deref(), Some("√(2)"));
        assert_eq!(read(&[]), None);
    }
}
