//! Our house laid beside real published houses of the same kind.
//!
//! A rule book can agree with itself and still be wrong. The only honest test
//! is the measured world: six ordinary family houses that were actually built,
//! in six countries and six decades, each with its figures and where they come
//! from. Where ours is more than a seventh away from the middle of them, the
//! table says so and a reason has to be written here, not hidden.
//!
//! Numbers marked "published" were read from the source named. Numbers marked
//! "recalled" are from memory of the type and were not re-read for this table:
//! they are estimates and are marked as such wherever they are shown.

use crate::math::*;
use crate::works::*;

/// How sure a number is.
#[derive(Clone, Copy, PartialEq)]
pub enum Sure {
    /// Read from the source named.
    Published,
    /// From memory of the type, not re-read. An estimate.
    Recalled,
    /// Worked out from other figures in the same source.
    Derived,
}

impl Sure {
    pub fn mark(self) -> &'static str {
        match self {
            Sure::Published => "published",
            Sure::Recalled => "recalled, not re-read",
            Sure::Derived => "derived from the figures given",
        }
    }
}

/// One real house.
pub struct Real {
    pub name: &'static str,
    pub place: &'static str,
    pub year: &'static str,
    pub source: &'static str,
    /// Floor area of the whole house, m2.
    pub area: (f64, Sure),
    pub storeys: (f64, Sure),
    /// Clear height of the ground storey and of the upper one, m.
    pub low: (f64, Sure),
    pub high: (f64, Sure),
    /// Thickness of the outside wall, m.
    pub wall: (f64, Sure),
    /// Window area as a share of the floor area.
    pub glass: (f64, Sure),
    /// Halls, landings and corridors as a share of the floor area.
    pub pass: (f64, Sure),
    /// Roof pitch in degrees. Zero for a flat roof.
    pub pitch: (f64, Sure),
}

pub const HOUSES: &[Real] = &[
    Real {
        name: "British post war semi",
        place: "England and Wales, public housing",
        year: "1961",
        source: "Parker Morris, Homes for Today and Tomorrow, 1961: five person two storey semi or end of terrace, 880 sq ft, usually quoted as 81.6 to 81.8 m2",
        area: (81.7, Sure::Published),
        storeys: (2.0, Sure::Published),
        low: (2.4, Sure::Recalled),
        high: (2.4, Sure::Recalled),
        wall: (0.26, Sure::Recalled),
        glass: (0.14, Sure::Recalled),
        pass: (0.13, Sure::Recalled),
        pitch: (32.0, Sure::Recalled),
    },
    Real {
        name: "American foursquare",
        place: "United States, speculative and catalogue built",
        year: "1900 to 1930",
        source: "Dallas preservation guide to the foursquare: a square plan of 28 by 28, 29 by 29 or 30 by 30 feet, four rooms over four rooms, low hipped roof; 1,570 to 1,800 sq ft over two storeys follows from the footprint",
        area: (155.0, Sure::Derived),
        storeys: (2.0, Sure::Published),
        low: (2.74, Sure::Recalled),
        high: (2.44, Sure::Recalled),
        wall: (0.2, Sure::Recalled),
        glass: (0.12, Sure::Recalled),
        pass: (0.11, Sure::Recalled),
        pitch: (26.0, Sure::Recalled),
    },
    Real {
        name: "Case Study House 8, the Eames House",
        place: "Pacific Palisades, California",
        year: "1949",
        source: "National Register nomination and the Eames Foundation: the residence is about 1,500 sq ft, the studio a further 1,000; bays of 20 feet by 7 feet 4 inches rising to 17 feet; four inch H columns; twelve inch web joists over; a flat roof",
        area: (139.0, Sure::Published),
        storeys: (2.0, Sure::Published),
        low: (2.44, Sure::Derived),
        high: (2.44, Sure::Derived),
        wall: (0.1, Sure::Published),
        glass: (0.45, Sure::Recalled),
        pass: (0.05, Sure::Recalled),
        pitch: (0.0, Sure::Published),
    },
    Real {
        name: "Swedish catalogue house, two storeys",
        place: "Sweden, a maker's standard plan",
        year: "1975 to 2005",
        source: "The common Swedish two storey catalogue plan, with the clear height that BBR asks for in a dwelling (2.4 m in the living rooms) and the glass area it asks for (at least a tenth of the floor area)",
        area: (140.0, Sure::Recalled),
        storeys: (2.0, Sure::Recalled),
        low: (2.5, Sure::Recalled),
        high: (2.5, Sure::Recalled),
        wall: (0.3, Sure::Recalled),
        glass: (0.15, Sure::Recalled),
        pass: (0.12, Sure::Recalled),
        pitch: (27.0, Sure::Recalled),
    },
    Real {
        name: "Danish brick longhouse",
        place: "Denmark, a master mason's villa",
        year: "1920 to 1940",
        source: "The Danish murermestervilla: solid brick of one and a half bricks, a tiled roof of about 45 degrees, a storey and a half to two storeys",
        area: (130.0, Sure::Recalled),
        storeys: (2.0, Sure::Recalled),
        low: (2.6, Sure::Recalled),
        high: (2.4, Sure::Recalled),
        wall: (0.36, Sure::Recalled),
        glass: (0.13, Sure::Recalled),
        pass: (0.12, Sure::Recalled),
        pitch: (45.0, Sure::Recalled),
    },
    Real {
        name: "German Siedlungshaus",
        place: "Germany, a settlement of small holdings",
        year: "1930 to 1950",
        source: "The Reichsheimstaette and the settlement houses that followed it: a small two storey brick house with a steep tiled roof and a room in it",
        area: (85.0, Sure::Recalled),
        storeys: (2.0, Sure::Recalled),
        low: (2.5, Sure::Recalled),
        high: (2.3, Sure::Recalled),
        wall: (0.3, Sure::Recalled),
        glass: (0.11, Sure::Recalled),
        pass: (0.1, Sure::Recalled),
        pitch: (45.0, Sure::Recalled),
    },
];

/// What is being compared, and how to measure it on our own house.
pub struct Measure {
    pub what: &'static str,
    pub unit: &'static str,
    pub ours: fn(&Works) -> f64,
    pub theirs: fn(&Real) -> (f64, Sure),
    /// Why ours may differ from the middle of them by more than a seventh.
    pub why: &'static str,
}

fn glass_share(w: &Works) -> f64 {
    let g: f64 = w.holes.iter().filter(|h| h.glazed).map(|h| h.glass()).sum();
    let a = w.floor_area();
    if a <= 0.0 {
        0.0
    } else {
        g / a
    }
}

fn pitch_degrees(w: &Works) -> f64 {
    angle(w.roof.pitch, 1.0) * 180.0 / PI
}

pub const MEASURES: &[Measure] = &[
    Measure {
        what: "floor area",
        unit: "m2",
        ours: |w| w.floor_area(),
        theirs: |r| r.area,
        why: "",
    },
    Measure {
        what: "storeys",
        unit: "",
        ours: |w| w.levels.len() as f64,
        theirs: |r| r.storeys,
        why: "",
    },
    Measure {
        what: "clear height, ground",
        unit: "m",
        ours: |w| w.levels.first().map(|l| l.clear).unwrap_or(0.0),
        theirs: |r| r.low,
        why: "",
    },
    Measure {
        what: "clear height, upper",
        unit: "m",
        ours: |w| w.levels.get(1).map(|l| l.clear).unwrap_or(0.0),
        theirs: |r| r.high,
        why: "",
    },
    Measure {
        what: "outside wall, thickness",
        unit: "m",
        ours: |w| w.walls.iter().find(|x| x.outer).map(|x| x.t()).unwrap_or(0.0),
        theirs: |r| r.wall,
        why: "Ours is a cavity wall with 100 mm of insulation in it, built to a modern energy standard. Every house in the table but the Swedish one was built before such insulation existed, so a thicker wall than theirs is expected and a thinner one would be the fault.",
    },
    Measure {
        what: "window area over floor area",
        unit: "",
        ours: glass_share,
        theirs: |r| r.glass,
        why: "The Eames House is a steel and glass experiment and pulls the middle of the table up. Ours is set against the ordinary houses, where a tenth to a sixth is the band.",
    },
    Measure {
        what: "halls and landings over floor area",
        unit: "",
        ours: |w| w.passing(),
        theirs: |r| r.pass,
        why: "",
    },
    Measure {
        what: "roof pitch",
        unit: "degrees",
        ours: pitch_degrees,
        theirs: |r| r.pitch,
        why: "The flat roof of the Eames House pulls the middle down. Against the five pitched houses the band is 26 to 45 degrees.",
    },
];

/// One line of the comparison.
pub struct Row {
    pub what: &'static str,
    pub unit: &'static str,
    pub ours: f64,
    pub theirs: Vec<(f64, Sure)>,
    /// The middle of the real houses.
    pub middle: f64,
    /// How far ours is from that middle, as a share of it.
    pub off: f64,
    pub far: bool,
    pub why: &'static str,
}

pub fn rows(w: &Works) -> Vec<Row> {
    let mut out = Vec::new();
    for m in MEASURES.iter() {
        let theirs: Vec<(f64, Sure)> = HOUSES.iter().map(|r| (m.theirs)(r)).collect();
        let sum: f64 = theirs.iter().map(|t| t.0).sum();
        let middle = sum / theirs.len() as f64;
        let ours = (m.ours)(w);
        let d = ours - middle;
        let d = if d < 0.0 { -d } else { d };
        let off = if middle.abs_or_zero() < 1e-9 { 0.0 } else { d / middle };
        out.push(Row { what: m.what, unit: m.unit, ours, theirs, middle, off, far: off > 0.15, why: m.why });
    }
    out
}

trait AbsOr {
    fn abs_or_zero(self) -> f64;
}
impl AbsOr for f64 {
    fn abs_or_zero(self) -> f64 {
        if self < 0.0 {
            -self
        } else {
            self
        }
    }
}

fn num(v: f64) -> String {
    if v >= 20.0 {
        format!("{:.0}", v)
    } else if v >= 1.0 {
        format!("{:.2}", v)
    } else {
        format!("{:.3}", v)
    }
}

/// The table as plain text, for the log.
pub fn text(w: &Works) -> String {
    let mut s = String::new();
    s.push_str("Our house beside six real ones\n\n");
    s.push_str(&format!("{:<34}{:>9}", "measure", "ours"));
    for h in HOUSES.iter() {
        s.push_str(&format!("{:>10}", short(h.name)));
    }
    s.push_str(&format!("{:>10}{:>9}\n", "middle", "off"));
    for r in rows(w).iter() {
        s.push_str(&format!("{:<34}{:>9}", format!("{} {}", r.what, r.unit), num(r.ours)));
        for t in r.theirs.iter() {
            s.push_str(&format!("{:>10}", num(t.0)));
        }
        s.push_str(&format!("{:>10}{:>8}%{}\n", num(r.middle), (r.off * 100.0) as i64, if r.far { "  FAR" } else { "" }));
    }
    s.push('\n');
    for r in rows(w).iter() {
        if r.far {
            s.push_str(&format!(
                "{}: ours {} against a middle of {}, {} per cent off. {}\n",
                r.what,
                num(r.ours),
                num(r.middle),
                (r.off * 100.0) as i64,
                if r.why.is_empty() { "NO REASON WRITTEN. This is a fault in our house, not in the table." } else { r.why }
            ));
        }
    }
    s.push_str("\nWhere each figure comes from\n");
    for h in HOUSES.iter() {
        s.push_str(&format!("{} ({}, {}): {}\n", h.name, h.place, h.year, h.source));
    }
    s
}

fn short(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if out.len() >= 9 {
            break;
        }
        out.push(c);
    }
    out
}

/// The same table as a piece of the rule book page.
pub fn html(w: &Works) -> String {
    let mut s = String::new();
    s.push_str("<h2 id=\"beside\">Beside six real houses</h2>\n");
    s.push_str("<p class=\"lede\">A rule book can agree with itself and still be wrong. These are six ordinary family houses that were really built. Where ours is more than a seventh from the middle of them the line is marked, and a reason has to stand beside it.</p>\n");
    s.push_str("<table class=\"beside\"><thead><tr><th>measure</th><th>ours</th>");
    for h in HOUSES.iter() {
        s.push_str(&format!("<th>{}<br><span class=\"small\">{}</span></th>", esc(h.name), esc(h.year)));
    }
    s.push_str("<th>middle</th><th>off</th></tr></thead><tbody>\n");
    for r in rows(w).iter() {
        s.push_str(&format!("<tr class=\"{}\"><td>{} <span class=\"small\">{}</span></td><td class=\"ours\">{}</td>", if r.far { "far" } else { "" }, esc(r.what), esc(r.unit), num(r.ours)));
        for t in r.theirs.iter() {
            s.push_str(&format!("<td title=\"{}\">{}{}</td>", t.1.mark(), num(t.0), if t.1 == Sure::Recalled { "<span class=\"est\">*</span>" } else { "" }));
        }
        s.push_str(&format!("<td>{}</td><td>{} %</td></tr>\n", num(r.middle), (r.off * 100.0) as i64));
    }
    s.push_str("</tbody></table>\n<p class=\"small\">* an estimate from memory of the type, not re-read for this table.</p>\n");
    for r in rows(w).iter() {
        if r.far {
            let why = if r.why.is_empty() { String::from("No reason is written. This is a fault in our house, not in the table.") } else { esc(r.why) };
            s.push_str(&format!("<p class=\"reason\"><b>{}</b>: ours {} against a middle of {}. {}</p>\n", esc(r.what), num(r.ours), num(r.middle), why));
        }
    }
    s.push_str("<h3>Where each figure comes from</h3><ul class=\"sources\">\n");
    for h in HOUSES.iter() {
        s.push_str(&format!("<li><b>{}</b> ({}, {}). {}</li>\n", esc(h.name), esc(h.place), esc(h.year), esc(h.source)));
    }
    s.push_str("</ul>\n");
    s
}

fn esc(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}
