//! The rule book, as code.
//!
//! A rule is not a sentence in a document. It is an id, a plain sentence, a
//! number or a range with its unit, a source, how binding it is, which
//! buildings and which eras it speaks about, a function that measures it on
//! the finished design, often a function that mends a draft so that it holds
//! in the first place, and always a function that spoils a good design in the
//! one way this rule exists to catch. The spoiler is the test: a rule that
//! does not fail on its own bad example is not a rule, it is a decoration.
//!
//! Sources are given as they were read. Where no authority was found the rule
//! is marked `Convention` (a habit of this generator) or `Taste` (a judgement
//! about whether somebody would want it), and says so. Numbers recalled rather
//! than read are marked in the source text. Nothing here is a certificate.

use crate::math::*;
use crate::works::*;

/// Stands for no bound on that side.
pub const UP: f64 = 1.0e15;
pub const DOWN: f64 = -1.0e15;

/// How binding a rule is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bind {
    /// A code, a statute or a regulation. Breaking it is not a design choice.
    Law,
    /// Physics and material strength. Breaking it means it falls down, leaks
    /// or rots.
    Engineering,
    /// Long practice, published guidance, trade habit. Buildings that break
    /// it look wrong or work badly, but no authority forbids it.
    Convention,
    /// A judgement about whether somebody would want it.
    Taste,
}

impl Bind {
    pub fn name(self) -> &'static str {
        match self {
            Bind::Law => "law",
            Bind::Engineering => "engineering",
            Bind::Convention => "convention",
            Bind::Taste => "taste",
        }
    }
}

pub struct Canon {
    pub id: &'static str,
    pub topic: &'static str,
    pub says: &'static str,
    pub lo: f64,
    pub hi: f64,
    pub unit: &'static str,
    pub source: &'static str,
    pub bind: Bind,
    pub kinds: u32,
    pub eras: u32,
    /// Everything this rule measures on a finished design. Each value is held
    /// to the band. An empty list means the rule does not apply here.
    pub seen: fn(&Works) -> Vec<f64>,
    /// Mends a draft so that the rule holds. The planner runs these before it
    /// draws anything.
    pub mend: Option<fn(&mut Works)>,
    /// Spoils a good design in the one way this rule catches.
    pub spoil: fn(&mut Works),
}

/// What a rule found.
#[derive(Clone, Debug)]
pub struct Found {
    pub tested: usize,
    pub failed: usize,
    /// The value furthest outside the band, or the nearest one if all hold.
    pub worst: f64,
    pub ok: bool,
}

pub fn inside(c: &Canon, v: f64) -> bool {
    v >= c.lo - 1e-9 && v <= c.hi + 1e-9
}

/// Measures one rule on one design.
pub fn test(c: &Canon, w: &Works) -> Found {
    let vals = (c.seen)(w);
    let mut failed = 0;
    let mut worst = 0.0;
    let mut gap = -1.0;
    for v in vals.iter() {
        let d = max(c.lo - *v, *v - c.hi);
        if d > 1e-9 {
            failed += 1;
        }
        if d > gap {
            gap = d;
            worst = *v;
        }
    }
    Found { tested: vals.len(), failed, worst, ok: failed == 0 }
}

/// Writes rules into the book, with a topic and a scope that it keeps.
pub struct Pen<'a> {
    pub book: &'a mut Vec<Canon>,
    pub topic: &'static str,
    pub kinds: u32,
    pub eras: u32,
}

impl<'a> Pen<'a> {
    pub fn new(book: &'a mut Vec<Canon>, topic: &'static str) -> Pen<'a> {
        Pen { book, topic, kinds: ALL_KINDS, eras: ALL_ERAS }
    }
    fn put(
        &mut self,
        bind: Bind,
        id: &'static str,
        says: &'static str,
        lo: f64,
        hi: f64,
        unit: &'static str,
        source: &'static str,
        seen: fn(&Works) -> Vec<f64>,
        spoil: fn(&mut Works),
    ) {
        self.book.push(Canon {
            id,
            topic: self.topic,
            says,
            lo,
            hi,
            unit,
            source,
            bind,
            kinds: self.kinds,
            eras: self.eras,
            seen,
            mend: None,
            spoil,
        });
    }
    /// A rule from a code or a statute.
    pub fn law(&mut self, id: &'static str, says: &'static str, lo: f64, hi: f64, unit: &'static str, source: &'static str, seen: fn(&Works) -> Vec<f64>, spoil: fn(&mut Works)) {
        self.put(Bind::Law, id, says, lo, hi, unit, source, seen, spoil);
    }
    /// A rule that physics or strength decides.
    pub fn eng(&mut self, id: &'static str, says: &'static str, lo: f64, hi: f64, unit: &'static str, source: &'static str, seen: fn(&Works) -> Vec<f64>, spoil: fn(&mut Works)) {
        self.put(Bind::Engineering, id, says, lo, hi, unit, source, seen, spoil);
    }
    /// Long practice or published guidance, with no authority behind it.
    pub fn habit(&mut self, id: &'static str, says: &'static str, lo: f64, hi: f64, unit: &'static str, source: &'static str, seen: fn(&Works) -> Vec<f64>, spoil: fn(&mut Works)) {
        self.put(Bind::Convention, id, says, lo, hi, unit, source, seen, spoil);
    }
    /// Whether somebody would want it.
    pub fn taste(&mut self, id: &'static str, says: &'static str, lo: f64, hi: f64, unit: &'static str, source: &'static str, seen: fn(&Works) -> Vec<f64>, spoil: fn(&mut Works)) {
        self.put(Bind::Taste, id, says, lo, hi, unit, source, seen, spoil);
    }
    /// Gives the rule just written a way to mend a draft.
    pub fn mend(&mut self, f: fn(&mut Works)) {
        if let Some(c) = self.book.last_mut() {
            c.mend = Some(f);
        }
    }
    /// Narrows the rule just written to some buildings and eras.
    pub fn only(&mut self, kinds: u32, eras: u32) {
        if let Some(c) = self.book.last_mut() {
            c.kinds = kinds;
            c.eras = eras;
        }
    }
}

/// The whole book, in the order the topics are read.
pub fn book() -> Vec<Canon> {
    let mut v: Vec<Canon> = Vec::new();
    crate::canonsite::add(&mut v);
    crate::canonplan::add(&mut v);
    crate::canoncut::add(&mut v);
    crate::canonskin::add(&mut v);
    crate::canonmake::add(&mut v);
    crate::canonlive::add(&mut v);
    v
}

/// Mends a draft with every rule that knows how, until nothing changes or the
/// rounds run out. This is the planner side: it chooses right rather than
/// checking afterwards.
pub fn mend_all(w: &mut Works, rounds: usize) {
    let b = book();
    for _ in 0..rounds {
        let mut moved = false;
        for c in b.iter() {
            if w.kind & c.kinds == 0 || w.era & c.eras == 0 {
                continue;
            }
            if let Some(f) = c.mend {
                let before = test(c, w);
                if !before.ok {
                    f(w);
                    moved = true;
                }
            }
        }
        if !moved {
            return;
        }
    }
}

/// One line of a report.
pub struct Line {
    pub id: &'static str,
    pub topic: &'static str,
    pub bind: Bind,
    pub found: Found,
}

pub fn run(w: &Works) -> Vec<Line> {
    let b = book();
    let mut out = Vec::new();
    for c in b.iter() {
        if w.kind & c.kinds == 0 || w.era & c.eras == 0 {
            continue;
        }
        let f = test(c, w);
        out.push(Line { id: c.id, topic: c.topic, bind: c.bind, found: f });
    }
    out
}

/// Rules that failed, worst first by how many measurements broke.
pub fn broken(w: &Works) -> Vec<String> {
    let b = book();
    let mut out = Vec::new();
    for c in b.iter() {
        if w.kind & c.kinds == 0 || w.era & c.eras == 0 {
            continue;
        }
        let f = test(c, w);
        if f.failed > 0 {
            out.push(format!(
                "{} ({}): {} of {} measured at {:.3} {}, wanted {}",
                c.id,
                c.bind.name(),
                f.failed,
                f.tested,
                f.worst,
                c.unit,
                band(c)
            ));
        }
    }
    out
}

pub fn band(c: &Canon) -> String {
    if c.lo <= DOWN + 1.0 {
        format!("at most {:.3}", c.hi)
    } else if c.hi >= UP - 1.0 {
        format!("at least {:.3}", c.lo)
    } else if (c.hi - c.lo) < 1e-9 {
        format!("exactly {:.3}", c.lo)
    } else {
        format!("{:.3} to {:.3}", c.lo, c.hi)
    }
}

/// Every rule, tried on a good design and then on its own bad example. A rule
/// that passes the bad example has no teeth and is reported.
pub struct Teeth {
    pub id: &'static str,
    /// It holds on the good design.
    pub good: bool,
    /// It catches its own bad example.
    pub catches: bool,
    /// It was measured at all on the good design.
    pub measured: usize,
    /// Its mend puts a spoiled design right again.
    pub mends: Option<bool>,
}

pub fn teeth(good: &Works) -> Vec<Teeth> {
    let b = book();
    let mut out = Vec::new();
    for c in b.iter() {
        if good.kind & c.kinds == 0 || good.era & c.eras == 0 {
            continue;
        }
        let f = test(c, good);
        let mut bad = good.clone();
        (c.spoil)(&mut bad);
        let g = test(c, &bad);
        let mends = c.mend.map(|m| {
            let mut fix = bad.clone();
            m(&mut fix);
            test(c, &fix).ok
        });
        out.push(Teeth { id: c.id, good: f.ok, catches: g.failed > 0, measured: f.tested, mends });
    }
    out
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for ch in s.chars() {
        match ch {
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '&' => o.push_str("&amp;"),
            _ => o.push(ch),
        }
    }
    o
}

/// A number line: the band shaded, the house's value in green, the bad
/// example's in red. Drawn by the program from the measurements themselves.
fn picture(c: &Canon, good: f64, bad: f64, has_good: bool, has_bad: bool) -> String {
    let (mut lo, mut hi) = (c.lo, c.hi);
    if lo <= DOWN + 1.0 {
        lo = min(min(good, bad), hi) - (max(hi - min(good, bad), 1.0)) * 0.6;
    }
    if hi >= UP - 1.0 {
        hi = max(max(good, bad), lo) + (max(max(good, bad) - lo, 1.0)) * 0.6;
    }
    let mut a = min(min(lo, good), bad);
    let mut b = max(max(hi, good), bad);
    let pad = max((b - a) * 0.15, 1e-6);
    a -= pad;
    b += pad;
    let x = |v: f64| 14.0 + (v - a) / max(b - a, 1e-9) * 232.0;
    let mut s = String::from("<svg viewBox=\"0 0 260 54\" width=\"260\" height=\"54\">");
    s.push_str(&format!(
        "<rect x=\"{:.1}\" y=\"18\" width=\"{:.1}\" height=\"14\" fill=\"#cde8cd\"/>",
        x(max(lo, a)),
        max(x(min(hi, b)) - x(max(lo, a)), 1.0)
    ));
    s.push_str("<line x1=\"14\" y1=\"32\" x2=\"246\" y2=\"32\" stroke=\"#555\" stroke-width=\"1\"/>");
    if has_good {
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"12\" x2=\"{:.1}\" y2=\"38\" stroke=\"#1a7f37\" stroke-width=\"2.5\"/><text x=\"{:.1}\" y=\"10\" font-size=\"8\" text-anchor=\"middle\" fill=\"#1a7f37\">{:.3}</text>",
            x(good), x(good), limit(x(good), 20.0, 240.0), good
        ));
    }
    if has_bad {
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"20\" x2=\"{:.1}\" y2=\"46\" stroke=\"#b4252a\" stroke-width=\"2.5\" stroke-dasharray=\"3 2\"/><text x=\"{:.1}\" y=\"53\" font-size=\"8\" text-anchor=\"middle\" fill=\"#b4252a\">{:.3}</text>",
            x(bad), x(bad), limit(x(bad), 20.0, 240.0), bad
        ));
    }
    s.push_str("</svg>");
    s
}

/// The whole book as one page: every rule with its sentence, number, source,
/// a drawing of right and wrong, and whether this house meets it.
pub fn page(w: &Works, title: &str) -> String {
    let b = book();
    let mut s = String::new();
    s.push_str("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n");
    s.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    s.push_str("<title>Vitruvian rule book</title>\n<style>\n");
    s.push_str("body{font:15px/1.5 Georgia,serif;margin:0;background:#f7f5f1;color:#1d1b18}\n");
    s.push_str("header{padding:32px 24px 12px;max-width:1080px;margin:0 auto}\n");
    s.push_str("h1{font-size:30px;margin:0 0 6px}\n");
    s.push_str("main{max-width:1080px;margin:0 auto;padding:0 24px 64px}\n");
    s.push_str("h2{font-size:21px;margin:34px 0 10px;border-bottom:1px solid #d6d0c6;padding-bottom:5px}\n");
    s.push_str(".r{display:grid;grid-template-columns:1fr 272px;gap:14px;padding:12px 0;border-bottom:1px solid #e6e1d8}\n");
    s.push_str(".id{font-family:ui-monospace,Menlo,monospace;font-size:12px;color:#6a645b}\n");
    s.push_str(".says{margin:3px 0 5px}\n");
    s.push_str(".src{font-size:12px;color:#6a645b}\n");
    s.push_str(".tag{display:inline-block;font-size:11px;padding:1px 6px;border-radius:9px;margin-right:5px}\n");
    s.push_str(".law{background:#e7d7d7}.engineering{background:#d9e2ef}.convention{background:#e6e3d6}.taste{background:#e9dfe9}\n");
    s.push_str(".ok{color:#1a7f37;font-weight:bold}.no{color:#b4252a;font-weight:bold}.na{color:#6a645b}\n");
    s.push_str("table{border-collapse:collapse;font-size:13px;margin:10px 0}td,th{padding:3px 10px 3px 0;text-align:left}\n");
    s.push_str(".beside td,.beside th{padding:4px 12px 4px 0;border-bottom:1px solid #e6e1d8;text-align:right}\n");
    s.push_str(".beside td:first-child,.beside th:first-child{text-align:left}\n");
    s.push_str(".beside tr.far td{background:#f6e7e7}.beside .ours{font-weight:bold}\n");
    s.push_str(".small{font-size:11px;color:#6a645b}.est{color:#b4252a}\n");
    s.push_str(".reason{font-size:13px;background:#f6e7e7;padding:8px 10px;margin:6px 0}\n");
    s.push_str(".sources{font-size:12px;color:#3a362f}.sources li{margin-bottom:5px}\n");
    s.push_str(".lede{font-size:14px;color:#3a362f}\n");
    s.push_str("</style></head><body>\n<header>\n");
    s.push_str(&format!("<h1>Rule book</h1><p>{} rules, measured on <b>{}</b>.</p>\n", b.len(), esc(title)));
    // The score board.
    let mut pass = 0;
    let mut fail = 0;
    let mut idle = 0;
    for c in b.iter() {
        if w.kind & c.kinds == 0 || w.era & c.eras == 0 {
            idle += 1;
            continue;
        }
        let f = test(c, w);
        if f.tested == 0 {
            idle += 1;
        } else if f.ok {
            pass += 1;
        } else {
            fail += 1;
        }
    }
    s.push_str(&format!(
        "<p><span class=\"ok\">{} hold</span>, <span class=\"no\">{} fail</span>, <span class=\"na\">{} do not apply to this building</span>. Green is this house, red dashed is the bad example the rule must catch.</p>\n",
        pass, fail, idle
    ));
    s.push_str("</header>\n<main>\n");
    let mut topic = "";
    for c in b.iter() {
        if c.topic != topic {
            topic = c.topic;
            s.push_str(&format!("<h2>{}</h2>\n", esc(topic)));
        }
        let applies = w.kind & c.kinds != 0 && w.era & c.eras != 0;
        let f = test(c, w);
        let mut bad = w.clone();
        (c.spoil)(&mut bad);
        let g = test(c, &bad);
        let mark = if !applies || f.tested == 0 {
            String::from("<span class=\"na\">not measured here</span>")
        } else if f.ok {
            format!("<span class=\"ok\">holds</span> <span class=\"src\">({} measured, worst {:.3} {})</span>", f.tested, f.worst, c.unit)
        } else {
            format!("<span class=\"no\">fails</span> <span class=\"src\">({} of {} at {:.3} {})</span>", f.failed, f.tested, f.worst, c.unit)
        };
        s.push_str("<div class=\"r\"><div>");
        s.push_str(&format!("<span class=\"tag {}\">{}</span><span class=\"id\">{}</span>", c.bind.name(), c.bind.name(), esc(c.id)));
        s.push_str(&format!("<div class=\"says\">{} <b>{} {}</b></div>", esc(c.says), esc(&band(c)), esc(c.unit)));
        s.push_str(&format!("<div>{}</div>", mark));
        s.push_str(&format!("<div class=\"src\">Source: {}</div>", esc(c.source)));
        s.push_str("</div><div>");
        s.push_str(&picture(c, f.worst, g.worst, f.tested > 0, g.tested > 0));
        s.push_str("</div></div>\n");
    }
    s.push_str(&crate::beside::html(w));
    s.push_str("</main></body></html>\n");
    s
}
