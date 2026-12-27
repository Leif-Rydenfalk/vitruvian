//! The headless command line.

mod arcology;
mod audit;
mod asks;
mod bridge;
mod burg;
mod catalogue;
mod cave;
mod chamber;
mod looks;
mod city;
mod compose;
mod court;
mod crag;
mod croft;
mod decor;
mod dread;
mod dream;
mod dwell;
mod estate;
mod examples;
mod exchange;
mod export;
mod folk;
mod furnish;
mod frame;
mod fuse;
mod gothic;
mod grand;
mod memories;
mod pieces;
mod terraces;
mod scifi;
mod showroom;
mod grow;
mod grammar;
mod hall;
mod harbour;
mod lagoon;
mod aqua;
mod complex;
mod within;
mod dials;
mod memory;
mod weave;
mod things;
mod landmark;
mod historic;
mod inspect;
mod home;
mod keep;
mod kit;
mod layout;
mod living;
mod lodge;
mod math;
mod metro;
mod model;
mod moves;
mod modern;
mod art;
mod blend;
mod bloom;
mod bones;
mod book;
mod newcast;
mod parcel;
mod parti;
mod villa;
mod planned;
mod quarter;
mod real;
mod plaza;
mod plants;
mod region;
mod rules;
mod services;
mod settle;
mod shell;
mod site;
mod slides;
mod flume;
mod space;
mod tower;
mod canon;
mod parkbook;
mod park;

const HELP: &str = "vitruvian list
vitruvian rules
vitruvian moves
vitruvian prints [seed=N]                 a fingerprint of every type
vitruvian build KIND [style=S] [seed=N] [floors=N] [width=N]
          [obj=FILE] [mtl=FILE] [ifc=FILE] [json=FILE] [svg=FILE] [storey=N]
vitruvian inspect KIND [style=S] [seed=N] [floors=N] [width=N] [json=FILE]
          measures the finished model again, without trusting the generator
";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let what = if args.len() > 1 { args[1].clone() } else { String::new() };
    if what == "list" {
        for e in catalogue::ENTRIES.iter() {
            println!("{}\t{}\t{}\t{}", e.id, e.group, e.name, e.place);
        }
    } else if what == "rules" {
        print!("{}", export::rules_md());
    } else if what == "moves" {
        print!("{}", export::moves_md());
    } else if what == "prints" {
        let seed = if args.len() > 2 { args[2].clone() } else { "seed=1".to_string() };
        for e in catalogue::ENTRIES.iter() {
            let spec = catalogue::parse(&format!("kind={};{}", e.id, seed));
            if let Some(m) = catalogue::build(&spec) {
                let mut failed = String::new();
                let mut tested = 0;
                for c in m.checks.iter() {
                    tested += c.tested;
                    if c.failed > 0 {
                        failed.push_str(&format!(" {}:{}", c.rule, c.failed));
                    }
                }
                println!("{} {} triangles={} elements={} checks={} failed={}", e.id, export::fingerprint(&m), m.triangles(), m.elems.len(), tested, if failed.is_empty() { " none" } else { &failed });
            }
        }
    } else if what == "inspect" && args.len() > 2 {
        let mut text = format!("kind={}", args[2]);
        for a in args[3..].iter() {
            text.push(';');
            text.push_str(a);
        }
        let model = match catalogue::build(&catalogue::parse(&text)) {
            Some(m) => m,
            None => {
                println!("no such kind: {}", args[2]);
                std::process::exit(2);
            }
        };
        let found = inspect::inspect(&model);
        println!("{}: {} triangles, {} elements, {} rooms", model.title, model.triangles(), model.elems.len(), model.spaces.len());
        print!("{}", found.text());
        for a in args[3..].iter() {
            if let Some(path) = a.strip_prefix("json=") {
                if std::fs::write(path, found.json().into_bytes()).is_err() {
                    println!("could not write {}", path);
                    std::process::exit(1);
                }
            }
        }
    } else if what == "build" && args.len() > 2 {
        let mut text = format!("kind={}", args[2]);
        for a in args[3..].iter() {
            text.push(';');
            text.push_str(a);
        }
        let spec = catalogue::parse(&text);
        let mut model = match catalogue::build(&spec) {
            Some(m) => m,
            None => {
                println!("no such kind: {}", args[2]);
                std::process::exit(2);
            }
        };
        catalogue::inspected(&mut model);
        let mut storey = 0;
        for a in args[3..].iter() {
            if let Some(v) = a.strip_prefix("storey=") {
                storey = v.parse::<i32>().unwrap_or(0);
            }
        }
        for a in args[3..].iter() {
            let mut it = a.splitn(2, '=');
            let key = it.next().unwrap_or("").to_string();
            let path = it.next().unwrap_or("").to_string();
            let body = match key.as_str() {
                "obj" => export::obj(&model),
                "mtl" => export::mtl(),
                "ifc" => export::ifc(&model),
                "json" => export::meta_json(&model),
                "svg" => export::plan_svg(&model, storey),
                "dxf" => exchange::dxf(&model),
                "stl" => String::new(),
                "usda" => exchange::usda(&model),
                "gbxml" => exchange::gbxml(&model),
                "cityjson" => exchange::cityjson(&model),
                "rooms.csv" => exchange::rooms_csv(&model),
                "bill.csv" => exchange::bill_csv(&model),
                "structure.csv" => exchange::structure_csv(&model),
                "services.csv" => exchange::services_csv(&model),
                "report" => exchange::report(&model),
                "living" => exchange::living_json(&model),
                _ => continue,
            };
            let bytes = if key == "stl" { exchange::stl(&model) } else { body.into_bytes() };
            if std::fs::write(&path, &bytes).is_err() {
                println!("could not write {}", path);
                std::process::exit(1);
            }
        }
        println!("{}: {} triangles, {} elements, {} rooms, {}", model.title, model.triangles(), model.elems.len(), model.spaces.len(), export::fingerprint(&model));
        if args[3..].iter().any(|a| a == "weigh") {
            let mut list: Vec<(usize, String)> = Vec::new();
            for e in model.elems.iter() {
                let mut n = 0;
                for r in e.ranges.iter() {
                    n += r.count / 3;
                }
                match list.iter().position(|l| l.1 == e.name) {
                    Some(i) => list[i].0 += n,
                    None => list.push((n, e.name.clone())),
                }
            }
            list.sort_by(|a, b| b.0.cmp(&a.0));
            for l in list.iter().take(14) {
                println!("{:>9} {}", l.0, l.1);
            }
        }
        for c in model.checks.iter() {
            let r = rules::rule(c.rule);
            println!("{} {}: {} tested, {} failed", if c.failed == 0 { "ok  " } else { "FAIL" }, r.text, c.tested, c.failed);
        }
    } else {
        print!("{}", HELP);
    }
}
