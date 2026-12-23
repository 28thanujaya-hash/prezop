//! Handwriting read into text (Draw › Ink to Text), on this computer. It reads letters written
//! apart, as in printing: strokes are put into lines, each line is cut into the letters that fit
//! best, and the spelling dictionary settles between letters that look alike.

use crate::ink_math::{Frame, Stroke, apart, cloud, slant};
use crate::spell::Dictionary;

/// Most strokes read at once.
pub const MAX_STROKES: usize = 600;

/// The shapes known: a letter, its width for its height, and its strokes as `x,y` points from 0
/// to 100, y down. A letter has a line for each way it is commonly written. Dots (i, !) are left
/// out: [`dot_of`] has them.
const SHAPES: &str = "\
a|.85|85,15 45,0 10,25 10,75 40,95 75,75 85,10 85,75 100,100
a|.85|85,10 45,0 5,30 8,75 40,100 80,80 85,10;85,0 88,80 100,100
a|.8|10,20 45,0 85,20 88,100;88,45 40,45 8,70 30,98 60,90 88,70
b|.6|5,0 5,100;5,55 45,40 90,60 90,85 50,100 5,90
b|.6|10,0 10,100 60,100 90,75 60,45 10,60
c|.8|90,15 50,0 10,25 5,60 25,92 60,100 95,85
d|.6|85,45 45,38 10,60 12,88 45,100 85,80;90,0 90,100
d|.6|88,50 45,38 8,65 30,98 88,80 90,0 90,100
e|.9|8,50 90,48 75,8 40,0 8,30 8,72 40,100 90,85
f|.5|95,8 65,0 40,18 38,100;5,42 85,42
g|.6|85,10 45,0 8,20 15,45 50,52 85,35;88,2 88,80 55,100 12,90
g|.6|85,10 45,0 8,20 15,45 50,52 85,12 88,80 55,100 12,90
h|.55|8,0 8,100 12,60 50,42 85,60 88,100
h|.55|8,0 8,100;8,62 50,42 85,60 88,100
i|.05|50,0 50,100
i|.35|10,0 10,80 45,100 90,90
j|.35|80,0 80,80 50,100 10,92
k|.6|8,0 8,100;85,38 10,70 88,100
k|.6|8,0 8,100;85,38 10,70;25,62 88,100
l|.05|50,0 50,100
l|.25|10,0 10,85 40,100 90,92
m|1.4|3,0 3,100 8,30 30,2 48,25 50,100 55,30 78,2 95,25 97,100
m|1.4|3,0 3,100;5,25 30,2 48,25 50,100;52,30 78,2 95,25 97,100
n|.85|10,0 10,100;10,30 45,0 80,15 85,100
n|.85|5,0 10,100 15,35 50,2 82,18 88,100
o|.95|50,0 15,20 5,50 15,80 50,100 85,80 95,50 85,20 50,0
p|.6|8,0 8,100;8,10 50,0 90,20 85,45 45,55 8,45
p|.6|8,0 8,100 8,15 50,0 90,20 85,45 45,55 8,45
q|.6|88,0 88,100;88,10 45,0 8,20 15,45 50,55 88,40
q|.6|85,10 45,0 8,20 15,45 50,52 85,12 88,100
r|.6|8,0 8,100;8,35 40,5 90,8
r|.6|8,0 8,100 10,40 45,5 92,10
s|.75|88,15 50,0 12,18 25,42 75,58 90,82 50,100 8,88
t|.6|45,0 45,100;5,30 95,30
t|.6|40,0 40,85 60,100 92,92;5,30 90,30
u|.9|5,0 8,70 35,98 75,80 90,0 92,100
u|.9|5,0 8,70 35,100 75,80 90,0;90,0 92,100
u|.9|5,0 10,75 50,100 90,75 95,0
v|.85|5,0 50,100 95,0
w|1.3|3,0 27,100 50,20 73,100 97,0
w|1.3|3,0 10,80 28,100 48,75 50,20 52,75 72,100 90,80 97,0
x|.85|0,0 100,100;100,0 0,100
y|.7|0,0 45,50;100,0 15,100
y|.7|5,0 10,40 45,52 85,35;90,0 85,70 60,100 20,90
z|.85|0,0 100,0 0,100 100,100
A|.85|50,0 3,100;50,0 97,100;22,65 78,65
A|.85|3,100 50,0 97,100;22,65 78,65
B|.65|5,0 5,100;5,0 65,5 75,25 50,46 5,48 70,52 92,75 65,97 5,100
C|.8|92,15 55,0 15,20 3,50 15,80 55,100 95,85
D|.75|5,0 5,100;5,0 60,10 95,45 70,88 5,100
E|.65|5,0 5,100;5,0 95,0;5,50 80,50;5,100 95,100
E|.65|95,0 5,0 5,100 95,100;5,50 80,50
F|.6|5,0 5,100;5,0 95,0;5,48 80,48
G|.85|92,15 55,0 12,20 3,55 20,90 60,100 92,80 92,55 60,55
H|.75|5,0 5,100;95,0 95,100;5,50 95,50
I|.05|50,0 50,100
I|.55|50,0 50,100;5,0 95,0;5,100 95,100
J|.55|88,0 88,75 60,100 20,95 5,75
K|.7|5,0 5,100;92,0 8,55 95,100
K|.7|5,0 5,100;92,0 8,55;20,48 95,100
L|.6|5,0 5,100 95,100
L|.6|5,0 5,100;5,100 95,100
M|1|3,100 8,0 50,70 92,0 97,100
N|.8|5,100 5,0 95,100 95,0
O|.95|50,0 15,20 5,50 15,80 50,100 85,80 95,50 85,20 50,0
P|.6|5,0 5,100;5,0 65,2 92,22 70,48 5,52
Q|.95|50,0 10,20 3,50 15,85 50,97 85,85 97,50 85,15 50,0;65,70 97,100
R|.65|5,0 5,100;5,0 65,2 90,22 65,48 5,50 95,100
R|.65|5,0 5,100;5,0 65,2 90,22 65,48 5,50;30,50 95,100
S|.65|88,15 50,0 12,18 25,42 75,58 90,82 50,100 8,88
T|.85|50,0 50,100;0,0 100,0
U|.8|5,0 10,75 50,100 90,75 95,0
V|.85|5,0 50,100 95,0
W|1.3|3,0 27,100 50,20 73,100 97,0
X|.8|0,0 100,100;100,0 0,100
Y|.8|5,0 50,50;95,0 50,50 50,100
Y|.8|5,0 50,50 95,0;50,50 50,100
Z|.8|0,0 100,0 0,100 100,100
0|.6|50,0 15,20 5,50 15,80 50,100 85,80 95,50 85,20 50,0
1|.05|50,0 50,100
1|.3|0,25 90,0 90,100
1|.5|10,25 50,0 50,100;5,100 95,100
2|.65|8,25 20,5 50,0 80,10 85,30 70,55 35,80 5,100 95,100
3|.6|10,10 45,0 80,10 80,35 45,48 85,60 90,82 50,100 8,90
4|.65|65,0 5,65 95,65;68,35 68,100
4|.65|15,0 10,50 85,50;75,0 72,100
4|.65|70,100 70,0 5,68 98,68
5|.65|85,0 20,0 15,42 50,36 88,55 85,85 45,100 8,90
5|.65|20,0 15,42 50,36 88,55 85,85 45,100 8,90;20,0 88,0
6|.6|75,0 35,25 10,60 15,88 45,100 80,88 85,65 55,52 15,65
7|.65|5,0 95,0 45,100
7|.65|5,0 95,0 45,100;25,50 75,50
8|.6|80,15 50,0 20,15 25,38 75,62 85,85 50,100 15,85 25,62 72,38 80,15
9|.6|85,20 50,0 15,15 15,42 48,52 85,35 85,20 80,100
9|.6|85,20 50,0 15,15 15,42 48,52 85,35 85,20 85,60 60,95 25,100
!|.05|50,0 50,100
?|.8|5,25 45,0 90,22 80,55 50,75 50,100
(|.3|80,0 25,25 10,50 25,75 80,100
)|.3|20,0 75,25 90,50 75,75 20,100
/|.45|100,0 0,100
&|.85|95,100 20,20 45,0 65,18 10,70 35,100 95,60
";

/// Common words, for a computer without a dictionary: what the letters l, I, 1 and o, O, 0 are
/// can only be told from the word.
const WORDS: &str = "a about after all also an and any are as ask at back be because been before best big but by call can \
change check city close cold come cost could data day days deal did do does done down each early end even every example few file \
fill final find first five follow food for four free friday from full get girl give go goal goals good great had half has have \
he hello help her here high hill him his hold home hot how i idea ideas if ill in into is it its job just keep kind last late \
learn less let life like line list little live local long look lot low made mail main make many may me meeting mile milk mind \
monday money more most much must my name need new next no not note notes now of off office oil ok old on once one only open or \
other our out over people pill plan plans play please point project question read really result results right sale sales same \
school see sell she should show simple slide slides small so solution some still sunday tell ten test than thank thanks that \
the their them then there these they thing think this three thursday till time title to today together told tomorrow too two \
under until up us use very want was water way we week well were what when where which while who why will wish with without \
word words work world would write year yes you your";

/// Heights a letter stands between, in capitals above the line it is written on.
fn zone(sign: char) -> (f32, f32) {
    match sign {
        'a' | 'c' | 'e' | 'm' | 'n' | 'o' | 'r' | 's' | 'u' | 'v' | 'w' | 'x' | 'z' | 'i' => (0.6, 0.0),
        'g' | 'j' | 'p' | 'q' | 'y' => (0.6, -0.4),
        't' => (0.9, 0.0),
        '(' | ')' | '/' => (1.0, -0.1),
        _ => (1.0, 0.0),
    }
}

/// Where a dot goes with `sign`: -1 above it, 1 under it, 0 no dot.
fn dot_of(sign: char) -> i8 {
    match sign {
        'i' | 'j' => -1,
        '!' | '?' => 1,
        _ => 0,
    }
}

/// A letter tried for a mark, and how badly it fits.
type Guess = (char, f32);

struct Shape {
    sign: char,
    strokes: usize,
    slant: f32,
    cloud: Vec<[f32; 2]>,
}

fn shapes() -> Vec<Shape> {
    let read = |line: &str| -> Option<Shape> {
        let mut parts = line.split('|');
        let sign = parts.next()?.chars().next()?;
        let wide: f32 = parts.next()?.parse().ok()?;
        let point = |p: &str| -> Option<[f32; 2]> {
            let (x, y) = p.split_once(',')?;
            Some([x.parse::<f32>().ok()? * wide, y.parse().ok()?])
        };
        let strokes: Vec<Stroke> = parts.next()?.split(';').map(|s| s.split(' ').filter_map(point).collect()).collect();
        Some(Shape { sign, strokes: strokes.len(), slant: slant(&Frame::of(strokes.iter().flatten())), cloud: cloud(&strokes) })
    };
    SHAPES.lines().filter_map(read).collect()
}

/// Strokes that may be one letter, without its dot.
struct Mark {
    frame: Frame,
    dot: i8,
    /// The best fits by shape alone.
    looks: Vec<Guess>,
}

/// Fits kept for each mark.
const GUESSES: usize = 14;
/// Shapes compared closely, of those that fit roughly.
const CLOSE: usize = 26;

fn look(shapes: &[Shape], strokes: &[&Stroke], frame: &Frame) -> Vec<Guess> {
    let strokes: Vec<Stroke> = strokes.iter().map(|s| (*s).clone()).collect();
    let drawn = cloud(&strokes);
    let wide = slant(frame);
    // How far each fourth point is from the nearest of the other, both ways.
    let rough = |a: &[[f32; 2]], b: &[[f32; 2]]| -> f32 {
        let near = |p: &[f32; 2]| b.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f32::INFINITY, f32::min);
        a.iter().step_by(4).map(near).sum()
    };
    let mut fits: Vec<(f32, f32, &Shape)> = shapes
        .iter()
        .map(|s| {
            let aside = 1.2 * (s.slant - wide).abs() + 0.35 * s.strokes.abs_diff(strokes.len()) as f32;
            (rough(&drawn, &s.cloud) + rough(&s.cloud, &drawn) + aside, aside, s)
        })
        .collect();
    fits.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Guess> = Vec::new();
    for (_, aside, s) in fits.into_iter().take(CLOSE) {
        let cost = apart(&drawn, &s.cloud) + aside;
        match out.iter_mut().find(|(c, _)| *c == s.sign) {
            Some(known) => known.1 = known.1.min(cost),
            None => out.push((s.sign, cost)),
        }
    }
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out.truncate(GUESSES);
    out
}

/// A piece of a line that is never cut: strokes over one another.
struct Piece<'a> {
    strokes: Vec<&'a Stroke>,
    dots: Vec<Frame>,
    frame: Frame,
}

fn union(a: &Frame, b: &Frame) -> Frame {
    Frame { x0: a.x0.min(b.x0), y0: a.y0.min(b.y0), x1: a.x1.max(b.x1), y1: a.y1.max(b.y1) }
}

fn frame(s: &Stroke) -> Frame {
    Frame::of(s.iter())
}

/// Text read, and the height of a capital in it, points.
pub struct Read {
    pub text: String,
    pub capital: f32,
}

/// The text the strokes write, a line for each line of it; `None` when it can't be read.
pub fn read(strokes: &[Stroke], dictionary: Option<&Dictionary>) -> Option<Read> {
    let strokes: Vec<Stroke> = strokes
        .iter()
        .take(MAX_STROKES)
        .map(|s| s.iter().copied().filter(|p| p[0].is_finite() && p[1].is_finite()).collect::<Stroke>())
        .filter(|s| !s.is_empty())
        .collect();
    let strokes = upright(strokes);
    let shapes = shapes();
    let mut text = Vec::new();
    let mut capital = 0.0f32;
    for line in lines(&strokes) {
        let (words, size) = read_line(&shapes, &line, dictionary)?;
        capital = capital.max(size);
        text.push(words);
    }
    let text = text.join("\n");
    (!text.trim().is_empty()).then_some(Read { text, capital })
}

/// Sloping handwriting stood upright: by as much as its steep strokes lean on the whole.
fn upright(mut strokes: Vec<Stroke>) -> Vec<Stroke> {
    let (mut across, mut up) = (0.0f32, 0.0f32);
    for [a, b] in strokes.iter().flat_map(|s| s.array_windows::<2>()) {
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        if y.abs() > 1.5 * x.abs() {
            across += x * y.signum();
            up += y.abs();
        }
    }
    let lean = if up > 0.0 { (across / up).clamp(-0.5, 0.5) } else { 0.0 };
    for p in strokes.iter_mut().flatten() {
        p[0] -= lean * p[1];
    }
    strokes
}

/// The strokes of each line of writing, from the top.
fn lines(strokes: &[Stroke]) -> Vec<Vec<&Stroke>> {
    let mut heights: Vec<f32> = strokes.iter().map(|s| frame(s).h()).collect();
    heights.sort_by(f32::total_cmp);
    // The height of a tall letter: dots and the lines across a t or H count for nothing.
    let tall = heights.get(heights.len() * 4 / 5).copied().unwrap_or(0.0).max(1.0);
    let (mut letters, small): (Vec<&Stroke>, Vec<&Stroke>) = strokes.iter().partition(|s| frame(s).h() >= 0.3 * tall);
    letters.sort_by(|a, b| frame(a).cy().total_cmp(&frame(b).cy()));
    let mut out: Vec<(Vec<&Stroke>, Frame)> = Vec::new();
    for s in letters {
        let f = frame(s);
        match out.last_mut() {
            Some((line, whole)) if f.cy() - line.iter().map(|x| frame(x).cy()).sum::<f32>() / line.len() as f32 <= 0.7 * tall => {
                *whole = union(whole, &f);
                line.push(s);
            }
            _ => out.push((vec![s], f)),
        }
    }
    if out.is_empty() {
        return if small.is_empty() { vec![] } else { vec![small] };
    }
    for s in small {
        let y = frame(s).cy();
        let off = |f: &Frame| (f.y0 - y).max(y - f.y1).max(0.0);
        if let Some((line, _)) = out.iter_mut().min_by(|a, b| off(&a.1).total_cmp(&off(&b.1))) {
            line.push(s);
        }
    }
    out.into_iter().map(|(line, _)| line).collect()
}

/// Strokes put together where they stand over one another, from left to right.
fn pieces<'a>(line: &[&'a Stroke], tall: f32) -> Vec<Piece<'a>> {
    let is_dot = |f: &Frame| f.w().max(f.h()) < 0.2 * tall;
    let mut out: Vec<Piece> = Vec::new();
    let mut sorted: Vec<&'a Stroke> = line.to_vec();
    sorted.sort_by(|a, b| frame(a).x0.total_cmp(&frame(b).x0));
    let (dots, letters): (Vec<&Stroke>, Vec<&Stroke>) = sorted.into_iter().partition(|s| is_dot(&frame(s)));
    for s in letters {
        let mut new = Piece { strokes: vec![s], dots: vec![], frame: frame(s) };
        // A stroke may join two that were apart, as the line across an H does.
        while let Some(at) = out.iter().position(|p| {
            let shared = p.frame.x1.min(new.frame.x1) - p.frame.x0.max(new.frame.x0);
            // A narrow stroke inside a wide one: the stem of a t and the line across it.
            let (narrow, wide) = if p.frame.w() < new.frame.w() { (&p.frame, &new.frame) } else { (&new.frame, &p.frame) };
            let crossed = narrow.cx() > wide.x0 + 0.12 * wide.w() && narrow.cx() < wide.x1 - 0.12 * wide.w();
            crossed || shared > 0.35 * narrow.w().max(0.15 * tall)
        }) {
            let old = out.remove(at);
            new.frame = union(&new.frame, &old.frame);
            new.strokes.splice(0..0, old.strokes);
        }
        out.push(new);
    }
    for d in dots {
        let f = frame(d);
        // Over or under a letter it is that letter's; beside one it is a full stop or a comma.
        let near = |p: &&mut Piece| (p.frame.x0 - f.cx()).max(f.cx() - p.frame.x1).max(0.0);
        let over = out
            .iter_mut()
            .filter(|p| !p.strokes.is_empty())
            .filter(|p| near(p) < 0.18 * tall && (f.y1 < p.frame.y0 + 0.05 * tall || f.y0 > p.frame.y1 + 0.02 * tall))
            .min_by(|a, b| near(a).total_cmp(&near(b)));
        match over {
            Some(p) => p.dots.push(f),
            None => out.push(Piece { strokes: vec![], dots: vec![f], frame: f }),
        }
    }
    out.sort_by(|a, b| a.frame.cx().total_cmp(&b.frame.cx()));
    out
}

/// Pieces one letter may be made of.
const MOST: usize = 4;

/// The strokes from one place in the line to another, as one letter.
struct Span {
    len: usize,
    mark: Mark,
    /// What joining its pieces costs: a letter's strokes nearly touch.
    joining: f32,
}

/// A sign for dots on their own; `None` when the piece has strokes.
fn stop(p: &Piece, base: f32, tall: f32) -> Option<char> {
    if !p.strokes.is_empty() {
        return None;
    }
    let low = |f: &Frame| f.cy() > base - 0.3 * tall;
    Some(match p.dots.as_slice() {
        [one] if low(one) => {
            if one.y1 > base + 0.06 * tall {
                ','
            } else {
                '.'
            }
        }
        [one] if one.cy() < base - 0.6 * tall => '\'',
        _ => '-',
    })
}

/// How badly `mark` fits as `sign`, on a line at `base` with capitals `tall` high.
fn cost(mark: &Mark, (sign, looks): Guess, base: f32, tall: f32) -> f32 {
    let (top, foot) = zone(sign);
    let place = ((base - mark.frame.y0) / tall - top).abs() + ((base - mark.frame.y1) / tall - foot).abs();
    let dot = match (dot_of(sign), mark.dot) {
        (a, b) if a == b => 0.0,
        // An i is often left without its dot.
        (-1, 0) => 1.2,
        _ => 5.0,
    };
    looks + 4.0 * place + dot
}

fn read_line(shapes: &[Shape], line: &[&Stroke], dictionary: Option<&Dictionary>) -> Option<(String, f32)> {
    let whole = line.iter().map(|s| frame(s)).reduce(|a, b| union(&a, &b))?;
    let tallest = line.iter().map(|s| frame(s).h()).fold(0.0f32, f32::max).max(1.0);
    let pieces = pieces(line, tallest);
    // Every way to take one to four pieces together as a letter.
    let spans: Vec<Vec<Span>> = (0..pieces.len())
        .map(|at| {
            let mut out: Vec<Span> = Vec::new();
            let mut taken: Vec<&Piece> = Vec::new();
            let mut joining = 0.0;
            for p in pieces.iter().skip(at).take(MOST) {
                if p.strokes.is_empty() {
                    break;
                }
                if let Some(last) = taken.last() {
                    let gap = (p.frame.x0 - last.frame.x1) / tallest;
                    if gap > 0.12 {
                        break;
                    }
                    joining += 0.4 + 14.0 * gap.max(0.0);
                }
                taken.push(p);
                let strokes: Vec<&Stroke> = taken.iter().flat_map(|p| p.strokes.iter().copied()).collect();
                let Some(f) = taken.iter().map(|p| p.frame).reduce(|a, b| union(&a, &b)) else { break };
                if f.w() > 2.2 * tallest {
                    break;
                }
                let dot = taken.iter().flat_map(|p| &p.dots).map(|d| if d.cy() < f.cy() { -1 } else { 1 }).next().unwrap_or(0);
                let looks = if f.h() < 0.25 * tallest { vec![] } else { look(shapes, &strokes, &f) };
                out.push(Span { len: taken.len(), mark: Mark { frame: f, dot, looks }, joining });
            }
            out
        })
        .collect();
    // Where the line and its capitals are is not known: a line of small letters only has none.
    let mut feet: Vec<f32> = pieces.iter().filter(|p| p.frame.h() > 0.3 * tallest).map(|p| p.frame.y1).collect();
    feet.sort_by(f32::total_cmp);
    let foot = feet.get(feet.len() / 2).copied().unwrap_or(whole.y1);
    let head = pieces.iter().filter(|p| !p.strokes.is_empty()).map(|p| p.frame.y0).fold(f32::INFINITY, f32::min).min(foot - 1.0);
    let mut best: Option<(f32, String, f32)> = None;
    for (base, tall) in [
        (foot, foot - head),
        (foot, (foot - head) / 0.6),
        (foot, (foot - head) / 0.8),
        (foot - 0.28 * (foot - head), 0.72 * (foot - head)),
        (foot - 0.4 * (foot - head), foot - head),
    ] {
        let tall = tall.max(1.0);
        let Some((cost, cuts)) = cut(&pieces, &spans, base, tall) else { continue };
        let (more, text) = words(&pieces, &spans, &cuts, base, tall, dictionary);
        let total = cost + more;
        if best.as_ref().is_none_or(|b| total < b.0) {
            best = Some((total, text, tall));
        }
    }
    best.map(|(_, text, tall)| (text, tall))
}

/// Cuts the line into the letters that fit best. → the cost, and how many pieces each letter takes
fn cut(pieces: &[Piece], spans: &[Vec<Span>], base: f32, tall: f32) -> Option<(f32, Vec<usize>)> {
    let mut best: Vec<Option<(f32, usize)>> = vec![None; pieces.len() + 1];
    *best.last_mut()? = Some((0.0, 0));
    for at in (0..pieces.len()).rev() {
        let mut here: Option<(f32, usize)> = None;
        let mut offer = |cost: f32, len: usize| {
            if let Some(Some((rest, _))) = best.get(at + len)
                && here.is_none_or(|h| cost + rest < h.0)
            {
                here = Some((cost + rest, len));
            }
        };
        let own = pieces.get(at)?;
        if own.strokes.is_empty() || own.frame.h() < 0.25 * tall {
            // A line across by itself is a dash or an underscore; one that touches its neighbour is part of a letter (L).
            let beside = [at.checked_sub(1), Some(at + 1)].into_iter().flatten().filter_map(|i| pieces.get(i));
            let touches = beside.filter(|p| !p.strokes.is_empty()).any(|p| {
                let gap = (p.frame.x0 - own.frame.x1).max(own.frame.x0 - p.frame.x1);
                gap < 0.06 * tall
            });
            offer(if touches && !own.strokes.is_empty() { 5.0 } else { 1.0 }, 1);
        }
        for s in spans.get(at)? {
            let fit = s.mark.looks.iter().map(|g| cost(&s.mark, *g, base, tall)).fold(f32::INFINITY, f32::min);
            if fit.is_finite() {
                // The 1 keeps a letter from being cut into lines and arcs that each fit well.
                offer(fit + s.joining + 1.0, s.len);
            }
        }
        *best.get_mut(at)? = here;
    }
    let total = best.first().copied().flatten()?.0;
    let mut cuts = Vec::new();
    let mut at = 0;
    while at < pieces.len() {
        let len = best.get(at).copied().flatten()?.1.max(1);
        cuts.push(len);
        at += len;
    }
    Some((total, cuts))
}

/// The words the cut letters make, and what they add to the cost: less for a word that is known.
fn words(pieces: &[Piece], spans: &[Vec<Span>], cuts: &[usize], base: f32, tall: f32, dictionary: Option<&Dictionary>) -> (f32, String) {
    let mut letters: Vec<(Frame, Vec<Guess>)> = Vec::new();
    let mut at = 0;
    for len in cuts {
        let Some(own) = pieces.get(at) else { break };
        let span = spans.get(at).and_then(|s| s.iter().find(|s| s.len == *len));
        let mut guesses: Vec<Guess> = match (stop(own, base, tall), span) {
            (Some(sign), _) => vec![(sign, 0.0)],
            (None, Some(s)) if !s.mark.looks.is_empty() => s.mark.looks.iter().map(|g| (g.0, cost(&s.mark, *g, base, tall))).collect(),
            _ => vec![(if own.frame.cy() > base - 0.1 * tall { '_' } else { '-' }, 0.0)],
        };
        guesses.sort_by(|a, b| a.1.total_cmp(&b.1));
        let least = guesses.first().map_or(0.0, |g| g.1);
        guesses.retain(|g| g.1 < least + 4.0);
        guesses.truncate(7);
        for g in &mut guesses {
            g.1 -= least;
        }
        letters.push((span.map_or(own.frame, |s| s.mark.frame), guesses));
        at += len;
    }
    // Between words there is more room than between most letters of the line.
    let gaps: Vec<f32> = letters.windows(2).map(|w| if let [a, b] = w { (b.0.x0 - a.0.x1) / tall } else { 0.0 }).collect();
    let mut sorted = gaps.clone();
    sorted.sort_by(f32::total_cmp);
    let usual = sorted.get(sorted.len() / 3).copied().unwrap_or(0.0).max(0.0);
    let room = (usual * 1.6 + 0.16).clamp(0.28, 0.75);
    let (mut total, mut text) = (0.0, String::new());
    let mut word: Vec<Vec<Guess>> = Vec::new();
    for (i, (_, guesses)) in letters.into_iter().enumerate() {
        if i > 0 && gaps.get(i - 1).is_some_and(|g| *g > room) {
            let (cost, best) = settle(&std::mem::take(&mut word), dictionary);
            total += cost;
            text.push_str(&best);
            text.push(' ');
        }
        word.push(guesses);
    }
    let (cost, best) = settle(&word, dictionary);
    text.push_str(&best);
    (total + cost, text)
}

/// Spellings of a word weighed at once.
const BEAM: usize = 400;

/// The likeliest spelling of a word from the guesses for each of its letters.
fn settle(word: &[Vec<Guess>], dictionary: Option<&Dictionary>) -> (f32, String) {
    let mut beam: Vec<(f32, String)> = vec![(0.0, String::new())];
    for guesses in word {
        let mut next: Vec<(f32, String)> = beam
            .iter()
            .flat_map(|(cost, text)| {
                guesses.iter().map(move |(sign, more)| {
                    let mut longer = text.clone();
                    longer.push(*sign);
                    let odd = strange(&longer);
                    (cost + more + odd, longer)
                })
            })
            .collect();
        next.sort_by(|a, b| a.0.total_cmp(&b.0));
        next.truncate(BEAM);
        beam = next;
    }
    beam.into_iter()
        .map(|(cost, text)| (cost - known(&text, dictionary) + if text.ends_with('q') { 1.0 } else { 0.0 }, text))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or_default()
}

/// What the last letter costs for where it is: digits among letters, a capital after a small letter.
fn strange(text: &str) -> f32 {
    let mut back = text.chars().rev();
    let (Some(last), Some(before)) = (back.next(), back.next()) else { return 0.0 };
    if (last.is_ascii_digit() && before.is_alphabetic()) || (last.is_alphabetic() && before.is_ascii_digit()) {
        2.5
    } else if before == 'q' && last != 'u' {
        1.5
    } else if last.is_uppercase() && before.is_lowercase() {
        2.0
    } else if last.is_lowercase() && before.is_uppercase() && text.chars().count() > 2 {
        // Aa is a word's start; AAa is not.
        1.0
    } else {
        0.0
    }
}

/// What a word being known takes off its cost.
fn known(text: &str, dictionary: Option<&Dictionary>) -> f32 {
    let word = text.trim_matches(|c: char| !c.is_alphanumeric());
    let n = word.chars().count() as f32;
    if n == 0.0 {
        return 0.0;
    }
    if word.chars().all(|c| c.is_ascii_digit()) {
        return if n > 1.0 { 0.6 * n } else { 0.0 };
    }
    let small = word.to_lowercase();
    let mut letters = word.chars();
    letters.next();
    let shaped = letters.clone().all(char::is_lowercase) || word.chars().all(char::is_uppercase);
    if !shaped || (word.chars().count() == 1 && !matches!(word, "a" | "A" | "I")) {
        return 0.0;
    }
    if WORDS.split_whitespace().any(|w| w == small) {
        0.4 + 0.35 * n
    } else if dictionary.is_some_and(|d| d.check(word)) {
        0.3 + 0.3 * n
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` in a shaky hand that leans by `lean`, its capitals `tall` points, from [40, 60].
    fn hand(text: &str, tall: f32, way: usize, lean: f32) -> Vec<Stroke> {
        let mut out = Vec::new();
        let mut wobble = way as f32 * 2.3;
        for (row, line) in text.lines().enumerate() {
            let base = 60.0 + tall + row as f32 * 1.9 * tall;
            let mut x = 40.0;
            for sign in line.chars() {
                if sign == ' ' {
                    x += 0.55 * tall;
                    continue;
                }
                let ways: Vec<&str> = SHAPES.lines().filter(|l| l.starts_with(sign)).collect();
                if ways.is_empty() {
                    let y = if sign == ',' { base + 0.12 * tall } else { base };
                    out.push(vec![[x, base - 0.05 * tall], [x + 0.02 * tall, y]]);
                    x += 0.2 * tall;
                    continue;
                }
                let mut parts = ways[way % ways.len()].split('|').skip(1);
                let (top, foot) = zone(sign);
                let h = (top - foot) * tall;
                let w = parts.next().unwrap().parse::<f32>().unwrap() * h;
                for s in parts.next().unwrap().split(';') {
                    let stroke = s
                        .split(' ')
                        .map(|p| {
                            let (a, b) = p.split_once(',').unwrap();
                            let (a, b) = (a.parse::<f32>().unwrap() / 100.0, b.parse::<f32>().unwrap() / 100.0);
                            wobble += 1.7;
                            [
                                x + a * w + (1.0 - b) * lean * h + wobble.sin() * 0.03 * tall,
                                base - top * tall + b * h + (wobble * 1.3).cos() * 0.03 * tall,
                            ]
                        })
                        .collect();
                    out.push(stroke);
                }
                let mid = x + w / 2.0;
                match dot_of(sign) {
                    -1 => out.push(vec![[mid + lean * h, base - 0.85 * tall], [mid + lean * h + 0.5, base - 0.83 * tall]]),
                    1 => out.push(vec![[mid, base + 0.12 * tall], [mid + 0.5, base + 0.13 * tall]]),
                    _ => {}
                }
                x += w + 0.16 * tall;
            }
        }
        out
    }

    #[test]
    fn printed_words_are_read() {
        let mut wrong = Vec::new();
        for text in [
            "Hello world",
            "Our plan for next week",
            "Sales grew 25 percent",
            "THANK YOU",
            "FULL DETAILS",
            "sun",
            "10 big ideas, 3 days",
            "Why not?",
            "quick brown fox\njumps over the lazy dog",
        ] {
            for way in 0..3 {
                for lean in [0.0, 0.12] {
                    let got = read(&hand(text, 40.0, way, lean), None).map(|r| r.text).unwrap_or_default();
                    if got != text {
                        wrong.push(format!("{text:?} way {way} lean {lean}: {got:?}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn scribbles_and_odd_input_do_not_panic() {
        assert!(read(&[], None).is_none());
        assert!(read(&[vec![[f32::NAN, 1.0]]], None).is_none());
        for ink in [vec![vec![[5.0, 5.0]]], vec![vec![[0.0, 0.0], [1e30, 1e30]], vec![[-1e30, 4.0]]], vec![vec![[1.0, 1.0]; 50]; 30]] {
            let _ = read(&ink, None);
        }
    }
}
