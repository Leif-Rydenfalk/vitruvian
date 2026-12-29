//! Writes a model as JSON, Wavefront OBJ, IFC 4 or an SVG floor plan.

use crate::examples;
use crate::catalogue::ENTRIES;
use crate::dwell;
use crate::math::*;
use crate::model::*;
use crate::moves::{count, first, FAMILIES, FRAMES, METALS, MOVES};
use crate::planned::STYLES;
use crate::rules::{Use, RULES};

/// A number with at most three decimals, the same on every compiler.
pub fn num(out: &mut String, x: f64) {
    let v = if x < 0.0 { -((-x * 1000.0 + 0.5) as i64) } else { (x * 1000.0 + 0.5) as i64 };
    let a = if v < 0 { -v } else { v };
    if v < 0 {
        out.push('-');
    }
    out.push_str(&(a / 1000).to_string());
    let r = a % 1000;
    if r > 0 {
        out.push('.');
        out.push((b'0' + (r / 100) as u8) as char);
        if r % 100 > 0 {
            out.push((b'0' + (r / 10 % 10) as u8) as char);
            if r % 10 > 0 {
                out.push((b'0' + (r % 10) as u8) as char);
            }
        }
    }
}

fn text(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
}

fn field(out: &mut String, k: &str, v: &str) {
    text(out, k);
    out.push(':');
    text(out, v);
    out.push(',');
}

/// The catalogue, styles, materials and rules, for a user interface.
pub fn catalogue_json() -> String {
    let mut o = String::from("{\"entries\":[");
    for (i, e) in ENTRIES.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push('{');
        field(&mut o, "id", e.id);
        field(&mut o, "name", e.name);
        field(&mut o, "group", e.group);
        field(&mut o, "place", e.place);
        field(&mut o, "style", e.style);
        for (k, r) in [("floors", e.floors), ("width", e.width)] {
            text(&mut o, k);
            o.push_str(":[");
            text(&mut o, r.0);
            o.push_str(&format!(",{},{},{}]", r.1, r.2, r.3));
            if k == "floors" {
                o.push(',');
            }
        }
        let dials = crate::dials::of(e.id);
        if !dials.is_empty() {
            o.push_str(",\"dials\":[");
            for (n, d) in dials.iter().enumerate() {
                o.push_str(if n > 0 { ",[" } else { "[" });
                for t in [d.id, d.group, d.label] {
                    text(&mut o, t);
                    o.push(',');
                }
                o.push_str(&format!("{},{},{}]", d.lo, d.hi, d.step));
            }
            o.push(']');
        }
        o.push('}');
    }
    o.push_str("],\"styles\":[\"invented\",");
    for (i, s) in STYLES.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        text(&mut o, s.name);
    }
    o.push_str("],\"house\":[");
    for f in 0..10 {
        o.push_str(if f > 0 { ",[" } else { "[" });
        text(&mut o, dwell::FAMILIES[f].0);
        for i in 0..dwell::FAMILIES[f].1 {
            let v = &dwell::MOVES[dwell::first(f) + i];
            o.push_str(",[");
            text(&mut o, v.0);
            o.push(',');
            text(&mut o, v.1);
            o.push(']');
        }
        o.push(']');
    }
    o.push_str("],\"grammars\":[");
    for (n, g) in examples::GRAMMARS.iter().enumerate() {
        o.push_str(if n > 0 { ",{" } else { "{" });
        field(&mut o, "id", g.id);
        o.push_str(&format!("\"count\":{},\"families\":[", g.count()));
        for (f, x) in g.families.iter().enumerate() {
            o.push_str(if f > 0 { ",[" } else { "[" });
            text(&mut o, x.0);
            for v in x.1.iter() {
                o.push_str(",[");
                text(&mut o, v.0);
                o.push(',');
                text(&mut o, v.1);
                o.push(']');
            }
            o.push(']');
        }
        o.push_str("]}");
    }
    o.push_str("],\"examples\":[");
    for (i, e) in examples::EXAMPLES.iter().enumerate() {
        o.push_str(if i > 0 { ",[" } else { "[" });
        for w in [e.0, e.1, e.2, e.3].iter() {
            text(&mut o, w);
            o.push(',');
        }
        o.push_str(&format!("{},{}]", e.4, e.5));
    }
    o.push_str("],\"families\":[");
    for f in 0..7 {
        if f > 0 {
            o.push(',');
        }
        o.push('[');
        text(&mut o, FAMILIES[f].0);
        for i in 0..FAMILIES[f].1 {
            let v = &MOVES[first(f) + i];
            o.push_str(",[");
            text(&mut o, v.id);
            o.push(',');
            text(&mut o, v.name);
            o.push(']');
        }
        o.push(']');
    }
    o.push_str(&format!("],\"designs\":{},\"metals\":{},\"frames\":[", count(), METALS.len()));
    for (i, f) in FRAMES.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        text(&mut o, mat_name(*f));
    }
    o.push_str("],\"materials\":[");
    for (i, s) in MATS.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push('[');
        text(&mut o, s.1);
        o.push_str(&format!(",{}]", s.2));
    }
    o.push_str("],\"measures\":[");
    for (i, x) in crate::asks::MEASURES.iter().enumerate() {
        o.push_str(if i > 0 { ",[" } else { "[" });
        text(&mut o, x.0);
        o.push(',');
        text(&mut o, x.1);
        o.push(',');
        text(&mut o, x.2);
        o.push(']');
    }
    o.push_str("],\"books\":[");
    for (i, b) in crate::book::BOOKS.iter().enumerate() {
        o.push_str(if i > 0 { ",[" } else { "[" });
        text(&mut o, b.id);
        o.push(',');
        text(&mut o, b.name);
        o.push(']');
    }
    o.push_str("],\"art\":[");
    for (i, p) in crate::art::PIECES.iter().enumerate() {
        o.push_str(if i > 0 { ",[" } else { "[" });
        text(&mut o, p.id);
        o.push(',');
        text(&mut o, p.name);
        o.push(']');
    }
    o.push_str("],\"ways\":[");
    for (i, w) in crate::art::WAYS.iter().enumerate() {
        o.push_str(if i > 0 { ",[" } else { "[" });
        text(&mut o, w.0);
        o.push(',');
        text(&mut o, w.1);
        o.push(',');
        text(&mut o, w.2);
        o.push(']');
    }
    o.push_str("],\"looks\":[");
    for (i, l) in crate::chamber::LOOKS.iter().enumerate() {
        o.push_str(if i > 0 { ",[" } else { "[" });
        text(&mut o, l.0);
        o.push(',');
        text(&mut o, l.1);
        o.push(']');
    }
    o.push_str("],\"mixes\":[");
    for (i, w) in crate::looks::WAYS.iter().enumerate() {
        o.push_str(if i > 0 { ",[" } else { "[" });
        text(&mut o, w.0);
        o.push(',');
        text(&mut o, w.1);
        o.push(',');
        text(&mut o, w.2);
        o.push(']');
    }
    o.push_str("],\"chapters\":[");
    for (i, c) in crate::book::CHAPTERS.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        text(&mut o, c);
    }
    o.push_str("],\"rules\":[");
    for (i, r) in RULES.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push('{');
        field(&mut o, "id", r.id);
        field(&mut o, "topic", r.topic);
        field(&mut o, "text", r.text);
        field(&mut o, "unit", r.unit);
        field(&mut o, "source", r.source);
        field(&mut o, "use", match r.usage {
            Use::Checked => "checked",
            Use::Built => "built",
            Use::Convention => "convention",
        });
        o.push_str("\"bound\":");
        num(&mut o, r.bound);
        o.push_str(if r.low { ",\"low\":true}" } else { ",\"low\":false}" });
    }
    o.push_str("]}");
    o
}

/// Keep full f64 precision for sockets. A rounded sill can make two adjacent
/// clearance envelopes appear to intersect when reloaded.
fn structure_metadata(o: &mut String, g: &crate::graph3d::structures::StructureGraph) {
    use crate::graph3d::structures::LinkKind;
    use crate::graph3d::Aabb3;
    use std::fmt::Write;
    let bounds = |b: Aabb3| [b.x0, b.y0, b.z0, b.x1, b.y1, b.z1];
    let elevations = g.elevations();
    o.push_str(",\"structures\":[");
    for n in g.structures() {
        if n.id != 0 { o.push(','); }
        write!(o, "{{\"id\":{},\"archetype\":\"{:?}\",\"archetype_id\":{},\"size_class\":\"{:?}\",\
            \"bounds\":{:?},\"ground\":{},\"levels\":{:?},\"portals\":{:?}}}",
            n.id, n.archetype, n.archetype as i32, n.archetype.size_class(), bounds(n.bounds),
            n.ground, n.levels, n.portals.iter().map(|p| p.id).collect::<Vec<_>>()).unwrap();
    }
    o.push_str("],\"portals\":[");
    for n in g.structures() {
        for p in &n.portals {
            if p.id != 0 { o.push(','); }
            let (v, d) = (p.position, p.normal);
            write!(o, "{{\"id\":{},\"structure\":{},\"kind\":\"{:?}\",\"level\":{},\
                \"position\":[{},{},{}],\"elevation\":{},\"normal\":[{},{},{}],\
                \"clear_width\":{},\"clear_height\":{},\"style_tags\":[\"{}\",\"{:?}\"],\
                \"used\":{},\"exit\":{}}}",
                p.id, n.id, p.kind, p.level, v.x, v.y, v.z, v.z, d.x, d.y, d.z,
                p.width, p.height, p.style, p.kind, p.used, n.is_exit(p)).unwrap();
        }
    }
    o.push_str("],\"links\":[");
    for l in g.links() {
        if l.id != 0 { o.push(','); }
        write!(o, "{{\"id\":{},\"structures\":{:?},\"portals\":{:?},\"kind\":\"{:?}\",\
            \"kind_id\":{},\"cycle\":{},\"one_way\":{},\"bounds\":{:?},\"clearance\":{},\
            \"rise\":{},\"slope\":{},\"risers\":{},\"guard_height\":{},\"caged\":{}}}",
            l.id, l.structures, l.portals, l.kind, l.kind as i32, l.cycle, l.kind == LinkKind::SlideChute,
            bounds(l.bounds), l.clearance, l.rise, l.slope, l.risers(), l.guard_height(),
            l.kind == LinkKind::CagedLadder).unwrap();
    }
    write!(o, "],\"cycles\":{},\"reachable\":{},\"elevations\":{:?},\"up_axis\":\"Z\",\
        \"rules_applied\":[\"clearance.aabb\",\"portal.single_use\",\"portal.opposing_normals\"",
        g.cycles(), g.reachable_from(0), elevations).unwrap();
    for (kind, rule) in [
        (LinkKind::GentleRamp, "ramp.max_1_in_8"),
        (LinkKind::GrandStair, "stair.riser_tread"),
        (LinkKind::DogLegStair, "stair.turn_landing"),
        (LinkKind::CagedLadder, "ladder.cage"),
        (LinkKind::SlideChute, "chute.downhill_with_return"),
        (LinkKind::GlazedSkybridge, "bridge.glazing"),
        (LinkKind::BulkheadCorridor, "corridor.bulkhead"),
    ] {
        if g.links().iter().any(|l| l.kind == kind) {
            o.push(',');
            text(o, rule);
        }
    }
    o.push(']');
}

/// Everything but the triangles.
pub fn meta_json(m: &Model) -> String {
    let mut o = String::from("{");
    field(&mut o, "title", &m.title);
    field(&mut o, "fingerprint", &fingerprint(m));
    o.push_str(&format!("\"triangles\":{},\"focus\":", m.triangles()));
    match &m.focus {
        Some(b) => {
            o.push('[');
            for (i, v) in b.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                num(&mut o, *v);
            }
            o.push(']');
        }
        None => o.push_str("null"),
    }
    o.push_str(",\"facts\":");
    o.push_str(&facts_json(m));
    if let Some(graph) = &m.structure_graph {
        structure_metadata(&mut o, graph);
    }
    if !m.station_connectors.is_empty() {
        o.push_str(",\"connectors\":[");
        for (i, c) in m.station_connectors.iter().enumerate() {
            if i != 0 { o.push(','); }
            o.push_str(&format!(
                "{{\"kind\":\"{:?}\",\"rooms\":[{},{}],\"cycle\":{},\"openByDefault\":true,\
                 \"railRuns\":{},\"railHeight\":{},\"cageHoops\":{},\"rungs\":{},\
                 \"risers\":{},\"slope\":{},\"landings\":{},\"ends\":[",
                c.kind, c.rooms[0], c.rooms[1], c.cycle, c.rail_runs, c.rail_height,
                c.hoops, c.rungs, c.risers, c.slope, c.landings,
            ));
            for (end, p) in c.ends.iter().enumerate() {
                if end != 0 { o.push(','); }
                o.push('[');
                num(&mut o, p.x);
                o.push(',');
                num(&mut o, p.y);
                o.push(',');
                num(&mut o, p.z);
                o.push(']');
            }
            o.push_str("]}");
        }
        o.push(']');
    }
    o.push_str(",\"checks\":[");
    for (i, c) in m.checks.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push('{');
        field(&mut o, "rule", c.rule);
        o.push_str(&format!("\"tested\":{},\"failed\":{},\"worst\":", c.tested, c.failed));
        num(&mut o, c.worst);
        o.push('}');
    }
    o.push_str("],\"asked\":[");
    for (i, a) in m.asked.iter().enumerate() {
        o.push_str(if i > 0 { ",{" } else { "{" });
        field(&mut o, "text", &a.text);
        field(&mut o, "measure", &a.measure);
        field(&mut o, "sign", a.sign);
        for (k, v) in [("value", a.value), ("bound", a.bound)] {
            o.push_str(&format!("\"{}\":", k));
            match v {
                Some(x) => num(&mut o, x),
                None => o.push_str("null"),
            }
            o.push(',');
        }
        o.push_str(if a.ok { "\"ok\":true}" } else { "\"ok\":false}" });
    }
    o.push_str("],\"merged\":[");
    for (i, d) in m.merged.iter().enumerate() {
        o.push_str(if i > 0 { ",{" } else { "{" });
        field(&mut o, "rule", &d.rule);
        field(&mut o, "kind", d.kind);
        field(&mut o, "result", &d.result);
        field(&mut o, "built", &d.built);
        o.push_str("\"sides\":[");
        for (k, s) in d.sides.iter().enumerate() {
            o.push_str(if k > 0 { ",[" } else { "[" });
            text(&mut o, &s.0);
            o.push(',');
            text(&mut o, &s.1);
            o.push(',');
            text(&mut o, &s.2);
            o.push(']');
        }
        o.push_str("]}");
    }
    o.push_str("],\"storeys\":[");
    for (i, s) in m.storeys.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push('[');
        num(&mut o, s.level);
        o.push(',');
        num(&mut o, s.height);
        o.push(']');
    }
    // Elements refer to a table of kinds and names, since most repeat.
    let mut names: Vec<(Kind, String)> = Vec::new();
    let mut rows = String::new();
    for (i, e) in m.elems.iter().enumerate() {
        let mut at = names.len();
        for k in 0..names.len() {
            if names[k].0 == e.kind && names[k].1 == e.name {
                at = k;
                break;
            }
        }
        if at == names.len() {
            names.push((e.kind, e.name.clone()));
        }
        if i > 0 {
            rows.push(',');
        }
        rows.push_str(&format!("[{},{}", at, e.storey));
        for r in e.ranges.iter() {
            rows.push_str(&format!(",{},{},{}", r.mat, r.start, r.count));
        }
        rows.push(']');
    }
    o.push_str("],\"names\":[");
    for (i, n) in names.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push('[');
        text(&mut o, kind_info(n.0).0);
        o.push(',');
        text(&mut o, &n.1);
        o.push(']');
    }
    o.push_str("],\"elements\":[");
    o.push_str(&rows);
    o.push_str("],\"spaces\":[");
    for (i, s) in m.spaces.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push('[');
        text(&mut o, &s.name);
        o.push_str(&format!(",{},", s.storey));
        num(&mut o, s.area);
        for c in s.corners.iter() {
            o.push(',');
            num(&mut o, c.x);
            o.push(',');
            num(&mut o, c.y);
        }
        o.push(',');
        num(&mut o, s.level);
        o.push(']');
    }
    o.push_str("]}");
    o
}

/// FNV-1a over every coordinate, so that two builds can be compared.
pub fn fingerprint(m: &Model) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in m.bufs.iter() {
        for p in b.pos.iter() {
            // Both zeros count as the same coordinate.
            let bits = if *p == 0.0 { 0 } else { p.to_bits() };
            h = (h ^ (bits as u64)).wrapping_mul(0x100000001b3);
        }
    }
    let digits = b"0123456789abcdef";
    let mut s = String::new();
    for i in 0..16 {
        s.push(digits[((h >> (60 - 4 * i)) & 15) as usize] as char);
    }
    s
}

pub fn obj(m: &Model) -> String {
    let mut o = String::from("# Vitruvian. Metres, z up.\nmtllib vitruvian.mtl\n");
    let mut n = 1;
    for (i, e) in m.elems.iter().enumerate() {
        o.push_str(&format!("o {}_{}\n", e.name.replace(" ", "_"), i));
        for r in e.ranges.iter() {
            o.push_str(&format!("usemtl {}\n", MATS[r.mat].1.replace(" ", "_")));
            let p = &m.bufs[r.mat].pos;
            for v in r.start..r.start + r.count {
                o.push_str("v ");
                for k in 0..3 {
                    num(&mut o, p[v * 3 + k] as f64);
                    o.push(if k < 2 { ' ' } else { '\n' });
                }
            }
            for t in 0..r.count / 3 {
                o.push_str(&format!("f {} {} {}\n", n + t * 3, n + t * 3 + 1, n + t * 3 + 2));
            }
            n += r.count;
        }
    }
    o
}

pub fn mtl() -> String {
    let mut o = String::new();
    for s in MATS.iter() {
        o.push_str(&format!("newmtl {}\nKd ", s.1.replace(" ", "_")));
        for k in [16, 8, 0] {
            num(&mut o, ((s.2 >> k) & 255) as f64 / 255.0);
            o.push(if k > 0 { ' ' } else { '\n' });
        }
        if s.1 == "glass" {
            o.push_str("d 0.4\n");
        }
    }
    o
}

fn guid(r: &mut Rng) -> String {
    let set = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";
    let mut s = String::new();
    s.push(set[r.below(4)] as char);
    for _ in 0..21 {
        s.push(set[r.below(64)] as char);
    }
    s
}

fn real(o: &mut String, x: f64) {
    let at = o.len();
    num(o, x);
    let mut dot = false;
    for b in o.as_bytes()[at..].iter() {
        if *b == b'.' {
            dot = true;
        }
    }
    if !dot {
        o.push('.');
    }
}

/// IFC 4, with one triangulated product per element, on its storey.
pub fn ifc(m: &Model) -> String {
    let mut r = Rng::new(m.elems.len() as u64 + 77);
    let mut o = String::from("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [ReferenceView]'),'2;1');\nFILE_NAME('model.ifc','2026-01-01T00:00:00',(''),(''),'Vitruvian','Vitruvian','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n");
    o.push_str("#1=IFCCARTESIANPOINT((0.,0.,0.));\n#2=IFCDIRECTION((0.,0.,1.));\n#3=IFCDIRECTION((1.,0.,0.));\n#4=IFCAXIS2PLACEMENT3D(#1,#2,#3);\n");
    o.push_str("#5=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#4,$);\n#6=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#7=IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.);\n#8=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);\n#16=IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.);\n#9=IFCUNITASSIGNMENT((#6,#7,#8,#16));\n");
    o.push_str(&format!("#10=IFCPROJECT('{}',$,'{}',$,$,$,$,(#5),#9);\n", guid(&mut r), m.title));
    o.push_str("#11=IFCLOCALPLACEMENT($,#4);\n");
    o.push_str(&format!("#12=IFCSITE('{}',$,'Site',$,$,#11,$,$,.ELEMENT.,$,$,$,$,$);\n", guid(&mut r)));
    o.push_str(&format!("#13=IFCBUILDING('{}',$,'{}',$,$,#11,$,$,.ELEMENT.,$,$,$);\n", guid(&mut r), m.title));
    o.push_str(&format!("#14=IFCRELAGGREGATES('{}',$,$,$,#10,(#12));\n#15=IFCRELAGGREGATES('{}',$,$,$,#12,(#13));\n", guid(&mut r), guid(&mut r)));
    let mut id = 20;
    // Styles.
    let mut looks = Vec::new();
    for s in MATS.iter() {
        o.push_str(&format!("#{}=IFCCOLOURRGB($,", id));
        for k in [16, 8, 0] {
            real(&mut o, ((s.2 >> k) & 255) as f64 / 255.0);
            o.push_str(if k > 0 { "," } else { ");\n" });
        }
        o.push_str(&format!("#{}=IFCSURFACESTYLESHADING(#{},{});\n", id + 1, id, if s.1 == "glass" { "0.6" } else { "0." }));
        o.push_str(&format!("#{}=IFCSURFACESTYLE('{}',.BOTH.,(#{}));\n", id + 2, s.1, id + 1));
        looks.push(id + 2);
        id += 3;
    }
    let mut floors = 1;
    for e in m.elems.iter() {
        if e.storey + 1 > floors {
            floors = e.storey + 1;
        }
    }
    let first = id;
    for f in 0..floors {
        let level = if (f as usize) < m.storeys.len() { m.storeys[f as usize].level } else { 0.0 };
        o.push_str(&format!("#{}=IFCBUILDINGSTOREY('{}',$,'Storey {}',$,$,#11,$,$,.ELEMENT.,", id, guid(&mut r), f));
        real(&mut o, level);
        o.push_str(");\n");
        id += 1;
    }
    o.push_str(&format!("#{}=IFCRELAGGREGATES('{}',$,$,$,#13,(", id, guid(&mut r)));
    for f in 0..floors {
        o.push_str(&format!("{}#{}", if f > 0 { "," } else { "" }, first + f));
    }
    o.push_str("));\n");
    id += 1;
    // Rooms, as solids with their area and volume.
    let mut held: Vec<Vec<i32>> = Vec::new();
    for _ in 0..floors {
        held.push(Vec::new());
    }
    for (i, s) in m.spaces.iter().enumerate() {
        let f = if s.storey < 0 { 0 } else { s.storey as usize };
        if f >= held.len() {
            continue;
        }
        let z = s.level;
        for (k, c) in s.corners.iter().enumerate() {
            o.push_str(&format!("#{}=IFCCARTESIANPOINT((", id + k as i32));
            real(&mut o, c.x);
            o.push(',');
            real(&mut o, c.y);
            o.push_str("));\n");
        }
        o.push_str(&format!("#{}=IFCPOLYLINE((#{},#{},#{},#{},#{}));\n#{}=IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,$,#{});\n#{}=IFCCARTESIANPOINT((0.,0.,", id + 4, id, id + 1, id + 2, id + 3, id, id + 5, id + 4, id + 6));
        real(&mut o, z);
        o.push_str(&format!("));\n#{}=IFCAXIS2PLACEMENT3D(#{},#2,#3);\n#{}=IFCEXTRUDEDAREASOLID(#{},#{},#2,", id + 7, id + 6, id + 8, id + 5, id + 7));
        real(&mut o, s.height);
        o.push_str(&format!(");\n#{}=IFCSHAPEREPRESENTATION(#5,'Body','SweptSolid',(#{}));\n#{}=IFCPRODUCTDEFINITIONSHAPE($,$,(#{}));\n", id + 9, id + 8, id + 10, id + 9));
        o.push_str(&format!("#{}=IFCSPACE('{}',$,'{}',$,$,#11,#{},'{}',.ELEMENT.,.INTERNAL.,$);\n", id + 11, guid(&mut r), i + 1, id + 10, s.name));
        o.push_str(&format!("#{}=IFCQUANTITYAREA('NetFloorArea',$,$,", id + 12));
        real(&mut o, s.area);
        o.push_str(&format!(",$);\n#{}=IFCQUANTITYVOLUME('NetVolume',$,$,", id + 13));
        real(&mut o, s.area * s.height);
        o.push_str(&format!(",$);\n#{}=IFCELEMENTQUANTITY('{}',$,'Qto_SpaceBaseQuantities',$,$,(#{},#{}));\n#{}=IFCRELDEFINESBYPROPERTIES('{}',$,$,$,(#{}),#{});\n", id + 14, guid(&mut r), id + 12, id + 13, id + 15, guid(&mut r), id + 11, id + 14));
        held[f].push(id + 11);
        id += 16;
    }
    for f in 0..held.len() {
        if held[f].is_empty() {
            continue;
        }
        o.push_str(&format!("#{}=IFCRELAGGREGATES('{}',$,$,$,#{},(", id, guid(&mut r), first + f as i32));
        for (i, x) in held[f].iter().enumerate() {
            o.push_str(&format!("{}#{}", if i > 0 { "," } else { "" }, x));
        }
        o.push_str("));\n");
        id += 1;
    }
    let mut on: Vec<Vec<i32>> = Vec::new();
    for _ in 0..floors {
        on.push(Vec::new());
    }
    for e in m.elems.iter() {
        let mut items = Vec::new();
        for g in e.ranges.iter() {
            let p = &m.bufs[g.mat].pos;
            o.push_str(&format!("#{}=IFCCARTESIANPOINTLIST3D((", id));
            for v in g.start..g.start + g.count {
                o.push_str(if v > g.start { ",(" } else { "(" });
                for k in 0..3 {
                    real(&mut o, p[v * 3 + k] as f64);
                    o.push(if k < 2 { ',' } else { ')' });
                }
            }
            o.push_str(&format!("));\n#{}=IFCTRIANGULATEDFACESET(#{},$,.F.,(", id + 1, id));
            for t in 0..g.count / 3 {
                o.push_str(&format!("{}({},{},{})", if t > 0 { "," } else { "" }, t * 3 + 1, t * 3 + 2, t * 3 + 3));
            }
            o.push_str(&format!("),$);\n#{}=IFCSTYLEDITEM(#{},(#{}),$);\n", id + 2, id + 1, looks[g.mat]));
            items.push(id + 1);
            id += 3;
        }
        o.push_str(&format!("#{}=IFCSHAPEREPRESENTATION(#5,'Body','Tessellation',(", id));
        for (i, x) in items.iter().enumerate() {
            o.push_str(&format!("{}#{}", if i > 0 { "," } else { "" }, x));
        }
        o.push_str(&format!("));\n#{}=IFCPRODUCTDEFINITIONSHAPE($,$,(#{}));\n", id + 1, id));
        let class = kind_info(e.kind).1;
        let tail = match class {
            "IFCDOOR" | "IFCWINDOW" => ",$,$,$,$,$",
            "IFCFURNISHINGELEMENT" => "",
            _ => ",$",
        };
        o.push_str(&format!("#{}={}('{}',$,'{}',$,$,#11,#{},${});\n", id + 2, class, guid(&mut r), e.name.replace("'", ""), id + 1, tail));
        on[if e.storey < 0 { 0 } else { e.storey as usize }].push(id + 2);
        id += 3;
    }
    for f in 0..on.len() {
        if on[f].is_empty() {
            continue;
        }
        o.push_str(&format!("#{}=IFCRELCONTAINEDINSPATIALSTRUCTURE('{}',$,$,$,(", id, guid(&mut r)));
        for (i, x) in on[f].iter().enumerate() {
            o.push_str(&format!("{}#{}", if i > 0 { "," } else { "" }, x));
        }
        o.push_str(&format!("),#{});\n", first + f as i32));
        id += 1;
    }
    o.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    o
}

/// One storey as a drawing, at 20 units to the metre.
pub fn plan_svg(m: &Model, storey: i32) -> String {
    let (mut x0, mut y0, mut x1, mut y1) = (1e9, 1e9, -1e9, -1e9);
    for l in m.plan.iter() {
        for p in [l.a, l.b] {
            x0 = min(x0, p.x);
            y0 = min(y0, p.y);
            x1 = max(x1, p.x);
            y1 = max(y1, p.y);
        }
    }
    if x1 < x0 {
        return String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"></svg>");
    }
    let k = 20.0;
    let pad = 2.5;
    let mut o = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" font-family=\"sans-serif\" viewBox=\"0 0 ");
    num(&mut o, (x1 - x0 + 2.0 * pad) * k);
    o.push(' ');
    num(&mut o, (y1 - y0 + 2.0 * pad + 1.5) * k);
    o.push_str("\"><rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>");
    let at = |p: V2| ((p.x - x0 + pad) * k, (y1 - p.y + pad) * k);
    let seg = |o: &mut String, a: (f64, f64), b: (f64, f64), w: f64, c: &str| {
        o.push_str("<path d=\"M");
        num(o, a.0);
        o.push(' ');
        num(o, a.1);
        o.push('L');
        num(o, b.0);
        o.push(' ');
        num(o, b.1);
        o.push_str("\" stroke-width=\"");
        num(o, w);
        o.push_str(&format!("\" stroke=\"{}\"/>", c));
    };
    for l in m.plan.iter() {
        if l.storey != storey {
            continue;
        }
        let (a, b) = (at(l.a), at(l.b));
        match l.kind {
            0 => seg(&mut o, a, b, l.t * k, "#1b2730"),
            3 => seg(&mut o, a, b, 0.7, "#7c8a92"),
            4 => {
                // An open arch is dashed, for it is overhead.
                for s in [-0.5, 0.5] {
                    let d = along_dir(l.a, l.b);
                    let q = |t: f64| p2(lerp(l.a.x, l.b.x, t) - d.y * l.t * s, lerp(l.a.y, l.b.y, t) + d.x * l.t * s);
                    for i in 0..5 {
                        seg(&mut o, at(q(i as f64 / 5.0)), at(q((i as f64 + 0.55) / 5.0)), 0.7, "#7c8a92");
                    }
                }
            }
            _ => {
                // The two faces of the opening, and the leaf of a door.
                let d = along_dir(l.a, l.b);
                for s in [-0.5, 0.5] {
                    let o1 = p2(l.a.x - d.y * l.t * s, l.a.y + d.x * l.t * s);
                    let o2 = p2(l.b.x - d.y * l.t * s, l.b.y + d.x * l.t * s);
                    if l.kind == 1 {
                        seg(&mut o, at(o1), at(o2), 1.0, "#1b2730");
                    }
                }
                if l.kind == 1 {
                    seg(&mut o, a, b, 1.0, "#3f7f9c");
                } else {
                    let w = dist2(l.a, l.b);
                    let tip = p2(l.a.x - d.y * w, l.a.y + d.x * w);
                    seg(&mut o, a, at(tip), 1.4, "#1b2730");
                    o.push_str("<path fill=\"none\" stroke=\"#7c8a92\" stroke-width=\"0.7\" d=\"M");
                    let q = at(tip);
                    num(&mut o, q.0);
                    o.push(' ');
                    num(&mut o, q.1);
                    o.push('A');
                    num(&mut o, w * k);
                    o.push(' ');
                    num(&mut o, w * k);
                    o.push_str(" 0 0 1 ");
                    num(&mut o, b.0);
                    o.push(' ');
                    num(&mut o, b.1);
                    o.push_str("\"/>");
                }
            }
        }
    }
    for s in m.spaces.iter() {
        if s.storey != storey {
            continue;
        }
        let c = at(p2((s.corners[0].x + s.corners[2].x) / 2.0, (s.corners[0].y + s.corners[2].y) / 2.0));
        let wide = dist2(s.corners[0], s.corners[1]) * k;
        let size = limit(wide / (s.name.chars().count() as f64 * 0.62), 4.0, 11.0);
        for (i, t) in [s.name.clone(), format!("{} m2", (s.area + 0.5) as i64)].iter().enumerate() {
            o.push_str("<text text-anchor=\"middle\" fill=\"#1b2730\" x=\"");
            num(&mut o, c.0);
            o.push_str("\" y=\"");
            num(&mut o, c.1 + i as f64 * size * 1.2);
            o.push_str("\" font-size=\"");
            num(&mut o, if i == 0 { size } else { size * 0.85 });
            o.push_str(&format!("\">{}</text>", t));
        }
    }
    // Scale bar, five metres.
    let yb = (y1 - y0 + 2.0 * pad + 0.6) * k;
    seg(&mut o, (pad * k, yb), ((pad + 5.0) * k, yb), 2.0, "#1b2730");
    o.push_str("<text font-size=\"9\" fill=\"#1b2730\" x=\"");
    num(&mut o, (pad + 5.3) * k);
    o.push_str("\" y=\"");
    num(&mut o, yb + 3.0);
    o.push_str(&format!("\">5 m. {}, storey {}</text></svg>", m.title, storey));
    o
}

fn along_dir(a: V2, b: V2) -> V2 {
    let l = max(dist2(a, b), 1e-9);
    p2((b.x - a.x) / l, (b.y - a.y) / l)
}

/// The rule book as a Markdown table.
/// A whole number with commas.
fn commas(n: u64) -> String {
    let s = format!("{}", n);
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(c);
    }
    o
}

/// The list of design moves, as a page.
pub fn moves_md() -> String {
    let mut o = format!("# Design moves\n\nThe engine designs with these moves. A design takes one from each family, so every combination is a building, and each has a number that you can type into the viewer. The seed then varies the proportions.\n\n## Towers: {} moves, {} designs\n", MOVES.len(), commas(count()));
    for f in 0..7 {
        o.push_str(&format!("\n**{}**\n\n", FAMILIES[f].0));
        for i in 0..FAMILIES[f].1 {
            let v = &MOVES[first(f) + i];
            o.push_str(&format!("{}. {} (`{}`)\n", first(f) + i + 1, v.name, v.id));
        }
    }
    o.push_str(&format!("\nEach comes in {} frame materials and {} metals.\n\n## Houses: {} moves, {} designs\n", FRAMES.len(), METALS.len(), dwell::MOVES.len(), commas(dwell::count())));
    for f in 0..10 {
        o.push_str(&format!("\n**{}**\n\n", dwell::FAMILIES[f].0));
        for i in 0..dwell::FAMILIES[f].1 {
            let v = &dwell::MOVES[dwell::first(f) + i];
            o.push_str(&format!("{}. {} (`{}`)\n", dwell::first(f) + i + 1, v.1, v.0));
        }
    }
    for g in examples::GRAMMARS.iter() {
        o.push_str(&format!("\n## {}: {} moves, {} designs\n", g.name, g.moves(), commas(g.count())));
        for f in g.families.iter() {
            o.push_str(&format!("\n**{}**\n\n", f.0));
            for (i, v) in f.1.iter().enumerate() {
                o.push_str(&format!("{}. {} (`{}`)\n", i + 1, v.1, v.0));
            }
        }
    }
    o.push_str("\n## Examples\n\nEach is a recipe of the moves above. They study the idea of a work and are not models of it. Write `moves=like:ID`, or cross two with `moves=like:ID,like:ID`.\n\n| Example | Place | Type | Word |\n|---|---|---|---|\n");
    for e in examples::EXAMPLES.iter() {
        o.push_str(&format!("| {} | {} | {} | `{}` |\n", e.1, e.2, e.3, e.0));
    }
    o
}

pub fn rules_md() -> String {
    let mut o = String::from("| Rule | Topic | Says | Use | Source |\n|---|---|---|---|---|\n");
    for r in RULES.iter() {
        let u = match r.usage {
            Use::Checked => "measured",
            Use::Built => "built in",
            Use::Convention => "convention",
        };
        o.push_str(&format!("| `{}` | {} | {} | {} | {} |\n", r.id, r.topic, r.text, u, r.source));
    }
    o
}

/// What a design says about itself, as pairs of a name and a text.
pub fn facts_json(m: &Model) -> String {
    let mut o = String::from("[");
    for (i, f) in m.facts.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push('[');
        text(&mut o, &f.0);
        o.push(',');
        text(&mut o, &f.1);
        o.push(']');
    }
    o.push(']');
    o
}
