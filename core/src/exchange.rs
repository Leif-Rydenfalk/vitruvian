//! Files for other programs: DXF, STL, USD, gbXML, CityJSON, schedules and a
//! report that a reviewer can print.

use crate::export::{num, plan_svg};
use crate::living;
use crate::math::*;
use crate::model::*;
use crate::rules::{self, Use, RULES};

/// Thermal transmittance where the services module has worked none out, in
/// W/m2K: a guess, and said to be one.
const WALL_U: f64 = 0.28;
const ROOF_U: f64 = 0.18;
const FLOOR_U: f64 = 0.22;
const GLASS_U: f64 = 1.4;

/// Wall, glass, roof and floor of the model, from its stated assemblies where
/// it has them, and otherwise from the guesses above.
pub fn shell_u(m: &Model) -> ([f64; 4], bool) {
    let u = m.shell_u;
    if u[0] > 0.0 && u[1] > 0.0 && u[2] > 0.0 && u[3] > 0.0 {
        (u, true)
    } else {
        ([WALL_U, GLASS_U, ROOF_U, FLOOR_U], false)
    }
}

/// A stretch of wall of a room, and the room behind it.
struct Side {
    space: usize,
    other: Option<usize>,
    a: V2,
    b: V2,
}

fn inside(c: &[V2; 4], p: V2) -> bool {
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        if (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) < 0.0 {
            return false;
        }
    }
    true
}

fn storeys(m: &Model) -> Vec<Vec<usize>> {
    let mut on: Vec<Vec<usize>> = Vec::new();
    for (i, s) in m.spaces.iter().enumerate() {
        let f = if s.storey < 0 { 0 } else { s.storey as usize };
        while on.len() <= f {
            on.push(Vec::new());
        }
        on[f].push(i);
    }
    on
}

fn sides(m: &Model) -> Vec<Side> {
    let mut out: Vec<Side> = Vec::new();
    for list in storeys(m).iter() {
        for s in list.iter() {
            let c = &m.spaces[*s].corners;
            for i in 0..4 {
                let (a, b) = (c[i], c[(i + 1) % 4]);
                let l = dist2(a, b);
                if l < 0.05 {
                    continue;
                }
                let (nx, ny) = ((b.y - a.y) / l, (a.x - b.x) / l);
                let n = max(1.0, ceil(l / 0.4)) as usize;
                let at = |t: f64| p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
                let mut last: Option<Option<usize>> = None;
                for k in 0..n {
                    let q = at((k as f64 + 0.5) / n as f64);
                    let q = p2(q.x + nx * 0.25, q.y + ny * 0.25);
                    let mut other = None;
                    for o in list.iter() {
                        if o != s && inside(&m.spaces[*o].corners, q) {
                            other = Some(*o);
                            break;
                        }
                    }
                    let end = at((k + 1) as f64 / n as f64);
                    if last == Some(other) {
                        let z = out.len() - 1;
                        out[z].b = end;
                    } else {
                        out.push(Side { space: *s, other, a: at(k as f64 / n as f64), b: end });
                        last = Some(other);
                    }
                }
            }
        }
    }
    out
}

/// The room over the middle of another, if there is one.
fn over(m: &Model, on: &Vec<Vec<usize>>, s: usize) -> Option<usize> {
    let c = &m.spaces[s].corners;
    let f = m.spaces[s].storey + 1;
    if f < 1 || f as usize >= on.len() {
        return None;
    }
    let q = p2((c[0].x + c[2].x) / 2.0, (c[0].y + c[2].y) / 2.0);
    for o in on[f as usize].iter() {
        if inside(&m.spaces[*o].corners, q) {
            return Some(*o);
        }
    }
    None
}

fn level(_: &Model, s: &Space) -> f64 {
    s.level
}

/// Outside areas: walls without windows, windows, roof and ground floor.
pub fn envelope(m: &Model) -> [f64; 4] {
    let on = storeys(m);
    let mut e = [0.0; 4];
    for s in sides(m).iter() {
        if s.other.is_none() && !open_air(&m.spaces[s.space]) {
            e[0] += dist2(s.a, s.b) * m.spaces[s.space].height;
        }
    }
    for (i, s) in m.spaces.iter().enumerate() {
        if open_air(s) {
            continue;
        }
        e[1] += s.glazing;
        if s.storey == 0 {
            e[3] += s.area;
        }
        if over(m, &on, i).is_none() {
            e[2] += s.area;
        }
    }
    e[0] = max(0.0, e[0] - e[1]);
    e
}

fn open_air(s: &Space) -> bool {
    s.name == "court" || s.name == "garden" || s.name == "terrace"
}

fn safe(s: &str) -> String {
    s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;")
}

fn pair(o: &mut String, code: i32, v: &str) {
    o.push_str(&format!("{}\n{}\n", code, v));
}
fn real(o: &mut String, code: i32, x: f64) {
    o.push_str(&format!("{}\n", code));
    num(o, x);
    o.push('\n');
}

/// Every storey as a drawing in metres, side by side, in the DXF of release 12.
pub fn dxf(m: &Model) -> String {
    let mut o = String::from("0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n0\nENDSEC\n0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLAYER\n70\n6\n");
    for (name, color) in [("A-WALL", 7), ("A-GLAZ", 4), ("A-DOOR", 3), ("A-STAIR", 8), ("A-AREA", 9), ("A-TEXT", 2)] {
        pair(&mut o, 0, "LAYER");
        pair(&mut o, 2, name);
        pair(&mut o, 70, "0");
        pair(&mut o, 62, &color.to_string());
        pair(&mut o, 6, "CONTINUOUS");
    }
    o.push_str("0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
    let (mut x0, mut x1, mut y0) = (1.0e9, -1.0e9, 1.0e9);
    let mut top = 0;
    for l in m.plan.iter() {
        for p in [l.a, l.b] {
            x0 = min(x0, p.x);
            x1 = max(x1, p.x);
            y0 = min(y0, p.y);
        }
        top = top.max(l.storey);
    }
    let step = x1 - x0 + 8.0;
    let line = |o: &mut String, layer: &str, a: V2, b: V2| {
        pair(o, 0, "LINE");
        pair(o, 8, layer);
        real(o, 10, a.x);
        real(o, 20, a.y);
        real(o, 11, b.x);
        real(o, 21, b.y);
    };
    let ring = |o: &mut String, layer: &str, c: &[V2]| {
        pair(o, 0, "POLYLINE");
        pair(o, 8, layer);
        pair(o, 66, "1");
        pair(o, 70, "1");
        for p in c.iter() {
            pair(o, 0, "VERTEX");
            pair(o, 8, layer);
            real(o, 10, p.x);
            real(o, 20, p.y);
        }
        pair(o, 0, "SEQEND");
    };
    let label = |o: &mut String, p: V2, h: f64, t: &str| {
        pair(o, 0, "TEXT");
        pair(o, 8, "A-TEXT");
        real(o, 10, p.x);
        real(o, 20, p.y);
        real(o, 40, h);
        pair(o, 1, t);
        pair(o, 72, "1");
        real(o, 11, p.x);
        real(o, 21, p.y);
    };
    for l in m.plan.iter() {
        let off = step * l.storey as f64;
        let (a, b) = (p2(l.a.x + off, l.a.y), p2(l.b.x + off, l.b.y));
        let w = max(dist2(a, b), 1.0e-6);
        let (nx, ny) = ((a.y - b.y) / w * l.t / 2.0, (b.x - a.x) / w * l.t / 2.0);
        let c = [p2(a.x + nx, a.y + ny), p2(b.x + nx, b.y + ny), p2(b.x - nx, b.y - ny), p2(a.x - nx, a.y - ny)];
        match l.kind {
            0 => ring(&mut o, "A-WALL", &c),
            1 => {
                ring(&mut o, "A-GLAZ", &c);
                line(&mut o, "A-GLAZ", a, b);
            }
            2 => {
                let k = w / max(l.t / 2.0, 1.0e-6);
                line(&mut o, "A-DOOR", a, p2(a.x + nx * k, a.y + ny * k));
                line(&mut o, "A-DOOR", p2(a.x + nx * k, a.y + ny * k), b);
            }
            _ => line(&mut o, "A-STAIR", a, b),
        }
    }
    for s in m.spaces.iter() {
        let off = step * s.storey as f64;
        let c: Vec<V2> = s.corners.iter().map(|p| p2(p.x + off, p.y)).collect();
        ring(&mut o, "A-AREA", &c);
        let p = p2((c[0].x + c[2].x) / 2.0, (c[0].y + c[2].y) / 2.0);
        label(&mut o, p, 0.2, &s.name);
        let mut a = String::new();
        num(&mut a, (s.area * 10.0 + 0.5).floor() / 10.0);
        a.push_str(" m2");
        label(&mut o, p2(p.x, p.y - 0.32), 0.16, &a);
    }
    if x1 > x0 {
        for f in 0..top + 1 {
            label(&mut o, p2((x0 + x1) / 2.0 + step * f as f64, y0 - 2.0), 0.5, &format!("Storey {}", f));
        }
    }
    o.push_str("0\nENDSEC\n0\nEOF\n");
    o
}

/// Binary STL, in metres.
pub fn stl(m: &Model) -> Vec<u8> {
    let mut o: Vec<u8> = Vec::new();
    let head = b"Vitruvian, metres, z up";
    for i in 0..80 {
        o.push(if i < head.len() { head[i] } else { 0 });
    }
    let put = |o: &mut Vec<u8>, n: u32| {
        for k in 0..4 {
            o.push(((n >> (8 * k)) & 255) as u8);
        }
    };
    put(&mut o, m.triangles() as u32);
    for b in m.bufs.iter() {
        for t in 0..b.pos.len() / 9 {
            let p = |i: usize| p3(b.pos[t * 9 + i * 3] as f64, b.pos[t * 9 + i * 3 + 1] as f64, b.pos[t * 9 + i * 3 + 2] as f64);
            let c = cross(sub(p(1), p(0)), sub(p(2), p(0)));
            let l = max(root(dot(c, c)), 1.0e-12);
            for v in [c.x / l, c.y / l, c.z / l] {
                put(&mut o, (v as f32).to_bits());
            }
            for i in 0..9 {
                put(&mut o, b.pos[t * 9 + i].to_bits());
            }
            o.push(0);
            o.push(0);
        }
    }
    o
}

/// USD as text: one mesh for each material, with its colour.
pub fn usda(m: &Model) -> String {
    let mut o = String::from("#usda 1.0\n(\n    defaultPrim = \"Building\"\n    metersPerUnit = 1\n    upAxis = \"Z\"\n)\n\ndef Xform \"Building\" (kind = \"component\")\n{\n");
    for (i, b) in m.bufs.iter().enumerate() {
        let n = b.pos.len() / 3;
        if n == 0 {
            continue;
        }
        let name = MATS[i].1.replace(" ", "_").replace("-", "_");
        let mut rgb = String::new();
        for k in [16, 8, 0] {
            // Colours are stored as they look, and USD wants them linear.
            let c = ((MATS[i].2 >> k) & 255) as f64 / 255.0;
            num(&mut rgb, c * c * (0.24 + 0.76 * c));
            if k > 0 {
                rgb.push_str(", ");
            }
        }
        o.push_str(&format!("    def Material \"m_{}\"\n    {{\n        token outputs:surface.connect = </Building/m_{}/s.outputs:surface>\n        def Shader \"s\"\n        {{\n            uniform token info:id = \"UsdPreviewSurface\"\n            color3f inputs:diffuseColor = ({})\n            float inputs:roughness = 0.6\n            float inputs:opacity = {}\n            token outputs:surface\n        }}\n    }}\n", name, name, rgb, if MATS[i].1 == "glass" { "0.35" } else { "1" }));
        o.push_str(&format!("    def Mesh \"{}\" (prepend apiSchemas = [\"MaterialBindingAPI\"])\n    {{\n        rel material:binding = </Building/m_{}>\n        uniform bool doubleSided = 1\n        uniform token subdivisionScheme = \"none\"\n        color3f[] primvars:displayColor = [({})]\n        point3f[] points = [", name, name, rgb));
        for v in 0..n {
            o.push_str(if v > 0 { ",(" } else { "(" });
            for k in 0..3 {
                num(&mut o, b.pos[v * 3 + k] as f64);
                o.push(if k < 2 { ',' } else { ')' });
            }
        }
        o.push_str("]\n        int[] faceVertexCounts = [");
        for t in 0..n / 3 {
            o.push_str(if t > 0 { ",3" } else { "3" });
        }
        o.push_str("]\n        int[] faceVertexIndices = [");
        for v in 0..n {
            if v > 0 {
                o.push(',');
            }
            o.push_str(&v.to_string());
        }
        o.push_str("]\n    }\n");
    }
    o.push_str("}\n");
    o
}

fn wall_loop(o: &mut String, a: V2, b: V2, z0: f64, z1: f64) {
    face(o, &[p3(a.x, a.y, z0), p3(b.x, b.y, z0), p3(b.x, b.y, z1), p3(a.x, a.y, z1)]);
}
fn face(o: &mut String, c: &[V3]) {
    o.push_str("<PlanarGeometry><PolyLoop>");
    for p in c.iter() {
        o.push_str("<CartesianPoint>");
        for v in [p.x, p.y, p.z] {
            o.push_str("<Coordinate>");
            num(o, v);
            o.push_str("</Coordinate>");
        }
        o.push_str("</CartesianPoint>");
    }
    o.push_str("</PolyLoop></PlanarGeometry>");
}

/// Rooms and the surfaces between them, for energy analysis.
pub fn gbxml(m: &Model) -> String {
    let on = storeys(m);
    let mut area = 0.0;
    for s in m.spaces.iter() {
        area += s.area;
    }
    let mut o = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gbXML xmlns=\"http://www.gbxml.org/schema\" version=\"6.01\" temperatureUnit=\"C\" lengthUnit=\"Meters\" areaUnit=\"SquareMeters\" volumeUnit=\"CubicMeters\" useSIUnitsForResults=\"true\">\n<Campus id=\"campus\"><Location><ZipcodeOrPostalCode>00000</ZipcodeOrPostalCode></Location>\n");
    o.push_str(&format!("<Building id=\"building\" buildingType=\"SingleFamily\"><Name>{}</Name><Area>", safe(&m.title)));
    num(&mut o, area);
    o.push_str("</Area>\n");
    for f in 0..on.len() {
        o.push_str(&format!("<BuildingStorey id=\"storey{}\"><Name>Storey {}</Name><Level>", f, f));
        num(&mut o, if f < m.storeys.len() { m.storeys[f].level } else { 0.0 });
        o.push_str("</Level></BuildingStorey>\n");
    }
    for (i, s) in m.spaces.iter().enumerate() {
        o.push_str(&format!("<Space id=\"space{}\" buildingStoreyIdRef=\"storey{}\"><Name>{}</Name><Area>", i, max(0.0, s.storey as f64) as i32, safe(&s.name)));
        num(&mut o, s.area);
        o.push_str("</Area><Volume>");
        num(&mut o, s.area * s.height);
        o.push_str("</Volume></Space>\n");
    }
    o.push_str("</Building>\n");
    let list = sides(m);
    // Windows are shared out over the outside walls of their room.
    let mut long: Vec<f64> = vec![0.0; m.spaces.len()];
    for s in list.iter() {
        if s.other.is_none() {
            long[s.space] += dist2(s.a, s.b);
        }
    }
    let mut id = 0;
    for s in list.iter() {
        let r = &m.spaces[s.space];
        let z = level(m, r);
        let l = dist2(s.a, s.b);
        if let Some(q) = s.other {
            // Each inside wall is written once, by the room with the lower number.
            if q < s.space {
                continue;
            }
            o.push_str(&format!("<Surface id=\"surface{}\" surfaceType=\"InteriorWall\"><AdjacentSpaceId spaceIdRef=\"space{}\"/><AdjacentSpaceId spaceIdRef=\"space{}\"/>", id, s.space, q));
        } else {
            o.push_str(&format!("<Surface id=\"surface{}\" surfaceType=\"ExteriorWall\" exposedToSun=\"true\" constructionIdRef=\"c-wall\"><AdjacentSpaceId spaceIdRef=\"space{}\"/>", id, s.space));
        }
        wall_loop(&mut o, s.a, s.b, z, z + r.height);
        let glass = r.glazing * l / max(long[s.space], 0.01);
        if s.other.is_none() && glass > 0.1 && l > 0.5 {
            let h = min(r.height * 0.92, max(1.2, glass / (l * 0.92)));
            let w = min(glass / h, l * 0.94) / l;
            let at = |t: f64| p2(lerp(s.a.x, s.b.x, t), lerp(s.a.y, s.b.y, t));
            let low = max(0.04, min(0.9, r.height * 0.96 - h));
            o.push_str(&format!("<Opening id=\"opening{}\" openingType=\"FixedWindow\" windowTypeIdRef=\"w-glass\">", id));
            wall_loop(&mut o, at(0.5 - w / 2.0), at(0.5 + w / 2.0), z + low, z + low + h);
            o.push_str("</Opening>");
        }
        o.push_str("</Surface>\n");
        id += 1;
    }
    for (i, r) in m.spaces.iter().enumerate() {
        let (z, c) = (level(m, r), &r.corners);
        if r.storey == 0 {
            o.push_str(&format!("<Surface id=\"surface{}\" surfaceType=\"SlabOnGrade\" constructionIdRef=\"c-floor\"><AdjacentSpaceId spaceIdRef=\"space{}\"/>", id, i));
            face(&mut o, &[p3(c[3].x, c[3].y, z), p3(c[2].x, c[2].y, z), p3(c[1].x, c[1].y, z), p3(c[0].x, c[0].y, z)]);
            o.push_str("</Surface>\n");
            id += 1;
        }
        let up = over(m, &on, i);
        match up {
            Some(q) => o.push_str(&format!("<Surface id=\"surface{}\" surfaceType=\"Ceiling\"><AdjacentSpaceId spaceIdRef=\"space{}\"/><AdjacentSpaceId spaceIdRef=\"space{}\"/>", id, i, q)),
            None => o.push_str(&format!("<Surface id=\"surface{}\" surfaceType=\"Roof\" exposedToSun=\"true\" constructionIdRef=\"c-roof\"><AdjacentSpaceId spaceIdRef=\"space{}\"/>", id, i)),
        }
        let t = z + r.height;
        face(&mut o, &[p3(c[0].x, c[0].y, t), p3(c[1].x, c[1].y, t), p3(c[2].x, c[2].y, t), p3(c[3].x, c[3].y, t)]);
        o.push_str("</Surface>\n");
        id += 1;
    }
    o.push_str("</Campus>\n");
    // The assemblies that the services module worked out, so that the program
    // at the other end uses them and not its own guess.
    let (u, stated) = shell_u(m);
    for (id, name, v) in [("c-wall", "Outside wall", u[0]), ("c-roof", "Roof", u[2]), ("c-floor", "Ground floor", u[3])] {
        o.push_str(&format!("<Construction id=\"{}\"><Name>{}</Name><U-value unit=\"WPerSquareMeterK\">", id, name));
        num(&mut o, v);
        o.push_str("</U-value></Construction>\n");
    }
    o.push_str("<WindowType id=\"w-glass\"><Name>Window</Name><U-value unit=\"WPerSquareMeterK\">");
    num(&mut o, u[1]);
    o.push_str("</U-value></WindowType>\n");
    o.push_str(&format!("<!-- U-values {} -->\n", if stated { "from the assemblies of this design" } else { "assumed, since no assembly was stated" }));
    o.push_str("</gbXML>\n");
    o
}

/// CityJSON 2.0: a building whose rooms are solids. It stands at the origin,
/// since a design has no place on the map yet.
pub fn cityjson(m: &Model) -> String {
    let mut o = String::from("{\"type\":\"CityJSON\",\"version\":\"2.0\",\"transform\":{\"scale\":[0.001,0.001,0.001],\"translate\":[0,0,0]},\"CityObjects\":{\"building\":{\"type\":\"Building\",\"attributes\":{");
    o.push_str(&format!("\"name\":\"{}\",\"storeysAboveGround\":{}}},\"children\":[", m.title.replace("\"", ""), m.storeys.len()));
    for i in 0..m.spaces.len() {
        o.push_str(&format!("{}\"room{}\"", if i > 0 { "," } else { "" }, i));
    }
    o.push_str("]}");
    let mut spots = String::new();
    for (i, s) in m.spaces.iter().enumerate() {
        let k = i * 8;
        o.push_str(&format!(",\"room{}\":{{\"type\":\"BuildingRoom\",\"parents\":[\"building\"],\"attributes\":{{\"name\":\"{}\",\"storey\":{},\"area\":", i, s.name, s.storey));
        num(&mut o, s.area);
        o.push_str("},\"geometry\":[{\"type\":\"Solid\",\"lod\":\"2\",\"boundaries\":[[");
        for (j, f) in [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]].iter().enumerate() {
            o.push_str(&format!("{}[[{},{},{},{}]]", if j > 0 { "," } else { "" }, k + f[0], k + f[1], k + f[2], k + f[3]));
        }
        o.push_str("]]}]}");
        let z = level(m, s);
        for h in [z, z + s.height] {
            for c in s.corners.iter() {
                let g = |v: f64| (v * 1000.0 + if v < 0.0 { -0.5 } else { 0.5 }) as i64;
                spots.push_str(&format!("{}[{},{},{}]", if spots.is_empty() { "" } else { "," }, g(c.x), g(c.y), g(h)));
            }
        }
    }
    o.push_str(&format!("}},\"vertices\":[{}]}}\n", spots));
    o
}

fn two(x: f64) -> String {
    let mut s = String::new();
    num(&mut s, (x * 100.0 + 0.5).floor() / 100.0);
    s
}

/// The services schedule: the outdoor air each room is given, the fixtures
/// the plumbing code asks for, and the heat the shell carries.
pub fn services_csv(m: &Model) -> String {
    let mut o = String::from("part,item,value,unit\r\n");
    let (name, g) = crate::services::use_name(m.occ);
    o.push_str(&format!("use,{},{},group\r\n", name, g));
    let mut flow = 0.0;
    for (i, s) in m.spaces.iter().enumerate() {
        let f = crate::services::room_flow(m.occ, s);
        flow += f;
        o.push_str(&format!("air,room {} {},{},litres a second\r\n", i + 1, s.name, two(f)));
    }
    o.push_str(&format!("air,whole building,{},litres a second\r\n", two(flow)));
    let w = crate::services::water(m, m.occ);
    for (k, v) in [("people", w.people), ("water closets", w.wc), ("lavatories", w.lav), ("drinking fountains", w.fountain)] {
        o.push_str(&format!("water,{},{},number\r\n", k, two(v)));
    }
    o.push_str(&format!("water,rooms with fixtures,{},number\r\n", w.wet));
    o.push_str(&format!("water,floor in those rooms,{},m2\r\n", two(w.area)));
    let (u, stated) = shell_u(m);
    for (k, v) in [("wall", u[0]), ("glass", u[1]), ("roof", u[2]), ("ground floor", u[3])] {
        o.push_str(&format!("energy,{},{},W/m2K\r\n", k, two(v)));
    }
    o.push_str(&format!("energy,values,{},source\r\n", if stated { "from the stated assemblies" } else { "assumed" }));
    let e = envelope(m);
    for (k, v) in [("wall", e[0]), ("glass", e[1]), ("roof", e[2]), ("ground floor", e[3])] {
        o.push_str(&format!("envelope,{},{},m2\r\n", k, two(v)));
    }
    o
}

/// The room schedule.
pub fn rooms_csv(m: &Model) -> String {
    let mut o = String::from("number,storey,room,area_m2,height_m,volume_m3,glazing_m2,glazing_share,doors\r\n");
    for (i, s) in m.spaces.iter().enumerate() {
        let doors = m.doors.iter().filter(|d| d.a == i || d.b == i).count();
        o.push_str(&format!("{},{},{},{},{},{},{},{},{}\r\n", i + 1, s.storey, s.name, two(s.area), two(s.height), two(s.area * s.height), two(s.glazing), two(s.glazing / max(s.area, 0.01)), doors));
    }
    o
}

/// The structural schedule: every floor, wall, column and footing with its size.
pub fn structure_csv(m: &Model) -> String {
    let mut o = String::from("storey,part,place,size,span_or_height_m,load_kn_or_kn_per_m2,share_used\r\n");
    for b in m.bones.iter() {
        o.push_str(&format!("{},{},\"{}\",\"{}\",{},{},{}\r\n", b.storey, b.part, b.place, b.size, two(b.span), two(b.load), two(b.used)));
    }
    o
}

/// Quantities: how many of each part there are, and their surface by material.
pub fn bill_csv(m: &Model) -> String {
    let mut rows: Vec<(String, usize, f64)> = Vec::new();
    for e in m.elems.iter() {
        for r in e.ranges.iter() {
            let key = format!("{},{},{}", kind_info(e.kind).0, e.name.replace(",", " "), MATS[r.mat].1);
            let p = &m.bufs[r.mat].pos;
            let mut a = 0.0;
            for t in 0..r.count / 3 {
                let q = |i: usize| {
                    let k = (r.start + t * 3 + i) * 3;
                    p3(p[k] as f64, p[k + 1] as f64, p[k + 2] as f64)
                };
                let c = cross(sub(q(1), q(0)), sub(q(2), q(0)));
                a += root(dot(c, c)) * 0.5;
            }
            let mut at = rows.len();
            for i in 0..rows.len() {
                if rows[i].0 == key {
                    at = i;
                    break;
                }
            }
            if at == rows.len() {
                rows.push((key, 0, 0.0));
            }
            rows[at].1 += 1;
            rows[at].2 += a;
        }
    }
    let mut o = String::from("class,part,material,count,total_surface_m2\r\n");
    for r in rows.iter() {
        o.push_str(&format!("{},{},{}\r\n", r.0, r.1, two(r.2)));
    }
    o
}

/// The day of the people who live here, for a user interface.
pub fn living_json(m: &Model) -> String {
    let mut o = String::from("[");
    for (i, p) in living::day(m).iter().enumerate() {
        o.push_str(&format!("{}{{\"name\":\"{}\",\"walked\":{},\"line\":[", if i > 0 { "," } else { "" }, p.name, p.far as i64));
        for (k, q) in p.line.iter().enumerate() {
            if k > 0 {
                o.push(',');
            }
            // Hours need more than three decimals, so they travel as seconds.
            num(&mut o, q[0] * 3600.0);
            for v in [q[1], q[2], q[3]] {
                o.push(',');
                num(&mut o, v);
            }
        }
        o.push_str("],\"acts\":[");
        for (k, a) in p.acts.iter().enumerate() {
            o.push_str(if k > 0 { ",[" } else { "[" });
            num(&mut o, a.0 * 3600.0);
            o.push_str(&format!(",\"{}\",\"{}\"]", a.1, a.2));
        }
        o.push_str("]}");
    }
    o.push(']');
    o
}

/// A page to print: what was designed, what was measured, against which rule,
/// and what nobody has looked at.
pub fn report(m: &Model) -> String {
    let mut o = String::from("<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>Design report</title><style>body{font:15px/1.5 Georgia,serif;max-width:60rem;margin:3rem auto;padding:0 1.5rem;color:#17262e}h1{font-size:2rem;margin:0}h2{margin:2.4rem 0 .6rem;font-size:1.25rem}table{border-collapse:collapse;width:100%;font:13px/1.4 system-ui,sans-serif}td,th{text-align:left;padding:.35rem .7rem .35rem 0;border-bottom:1px solid #cfd6d8;vertical-align:top}td.n{text-align:right;white-space:nowrap}.bad{color:#b3261e;font-weight:600}figure{margin:1rem 0;break-inside:avoid}figure svg{max-width:100%;max-height:44rem}@media print{body{margin:0}h2{break-after:avoid}tr{break-inside:avoid}}</style>");
    let (mut tested, mut failed) = (0, 0);
    for c in m.checks.iter() {
        tested += c.tested;
        failed += c.failed;
    }
    o.push_str(&format!("<h1>{}</h1><p>{} measurements against {} rules, of which {} fail. This is a report on a design study. It is not a permit application, and nobody licensed has reviewed it.</p>", safe(&m.title), tested, m.checks.len(), failed));
    o.push_str("<h2>The design</h2><table>");
    for f in m.facts.iter() {
        o.push_str(&format!("<tr><td>{}<td>{}", safe(&f.0), safe(&f.1)));
    }
    o.push_str("</table>");
    if !m.checks.is_empty() {
        o.push_str("<h2>Measured on the model</h2><table><tr><th>Rule<th>Limit<th>Worst case<th>Tested<th>Result<th>Source");
        for c in m.checks.iter() {
            let r = rules::rule(c.rule);
            let unit = if r.unit == "ratio" { "" } else { r.unit };
            o.push_str(&format!("<tr><td>{}<td class=\"n\">{} {} {}<td class=\"n\">{} {}<td class=\"n\">{}<td{}<td>{}", safe(r.text), if r.low { "at most" } else { "at least" }, two(r.bound), unit, two(c.worst), unit, c.tested, if c.failed > 0 { format!(" class=\"bad\">{} fail", c.failed) } else { ">Pass".to_string() }, safe(r.source)));
        }
        o.push_str("</table>");
    }
    if !m.spaces.is_empty() && m.spaces.len() < 1500 {
        let e = envelope(m);
        let (u, stated) = shell_u(m);
        let loss = e[0] * u[0] + e[1] * u[1] + e[2] * u[2] + e[3] * u[3];
        o.push_str("<h2>Outside surfaces and heat</h2><table><tr><th>Part<th>Area<th>U-value");
        for (n, a, v) in [("Walls", e[0], u[0]), ("Windows", e[1], u[1]), ("Roof", e[2], u[2]), ("Ground floor", e[3], u[3])] {
            o.push_str(&format!("<tr><td>{}<td class=\"n\">{} m\u{b2}<td class=\"n\">{} W/m\u{b2}K", n, a as i64, two(v)));
        }
        o.push_str(&format!("</table><p>These U-values {}. With them the shell loses about {} W for each degree between inside and outside. Air leaks, cold bridges and gains from sun and people are left out. Windows are {} percent of the outside walls.</p>", if stated { "come from the assemblies that this design states, layer by layer" } else { "are assumed, because this model states no assemblies" }, loss as i64, (100.0 * e[1] / max(e[0] + e[1], 1.0)) as i64));
    }
    let day = living::day(m);
    if !day.is_empty() {
        o.push_str("<h2>A simulated day</h2><p>Paths follow the doors and stairs of the plan. The habits are assumed.</p><table><tr><th>Person<th>Walks at home<th>Day");
        for p in day.iter() {
            o.push_str(&format!("<tr><td>{}<td class=\"n\">{} m<td>", p.name, p.far as i64));
            for (k, a) in p.acts.iter().enumerate().skip(1) {
                let minute = ((a.0 - (a.0).floor()) * 60.0) as i64;
                o.push_str(&format!("{}{}:{}{} {} ({})", if k > 1 { ", " } else { "" }, a.0 as i64, if minute < 10 { "0" } else { "" }, minute, a.1.to_lowercase(), a.2));
            }
        }
        o.push_str("</table>");
    }
    if !m.spaces.is_empty() {
        let mut top = 0;
        for l in m.plan.iter() {
            top = top.max(l.storey);
        }
        for f in 0..(top + 1).min(6) {
            o.push_str(&format!("<h2>Storey {}</h2><figure>{}</figure>", f, plan_svg(m, f)));
        }
        o.push_str("<h2>Rooms</h2><table><tr><th>Room<th>Storey<th>Area<th>Height<th>Windows");
        for s in m.spaces.iter().take(600) {
            o.push_str(&format!("<tr><td>{}<td class=\"n\">{}<td class=\"n\">{} m\u{b2}<td class=\"n\">{} m<td class=\"n\">{} m\u{b2}", s.name, s.storey, two(s.area), two(s.height), two(s.glazing)));
        }
        o.push_str("</table>");
    }
    if !m.bones.is_empty() {
        o.push_str("<h2>Structure</h2><p>A first sizing from the walls and columns as drawn, for New York loads on medium dense sand. An engineer has to design the joints and reinforcement, test the soil and check all of it.</p><table><tr><th>Part<th>Storey<th>Place<th>Size<th>Span or height<th>Used");
        for b in m.bones.iter().take(400) {
            o.push_str(&format!("<tr><td>{}<td class=\"n\">{}<td>{}<td>{}<td class=\"n\">{} m<td class=\"n\">{}", b.part, b.storey, safe(&b.place), safe(&b.size), two(b.span), two(b.used)));
        }
        o.push_str("</table>");
    }
    o.push_str("<h2>Not looked at</h2><p>Joints, reinforcement, uplift, vibration and progressive collapse, the real soil, fire resistance and smoke, plumbing, wiring and ventilation, sound, energy codes, flood and earthquake, the zoning and heritage rules of a real site, and any local amendment. Dimensions of furniture are not checked. A licensed professional has to do all of this before anything is built.</p><h2>Followed while drawing, and not measured afterwards</h2><table>");
    for r in RULES.iter() {
        if r.usage == Use::Built && !m.checks.iter().any(|c| c.rule == r.id) && !["Classical", "East Asia"].contains(&r.topic) {
            o.push_str(&format!("<tr><td>{}<td>{}", safe(r.text), safe(r.source)));
        }
    }
    o.push_str("</table></html>\n");
    o
}
