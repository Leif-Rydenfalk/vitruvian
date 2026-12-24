//! Builds every type in the catalogue over many seeds, sizes, styles and
//! numbers of storeys, inspects each finished model, and prints a matrix of
//! type against rule: passed, failed, not applicable, never checked.
//!
//! The matrix is the point. It shows at a glance which types are barely
//! looked at, because a column of dashes and question marks is a type whose
//! rooms, doors or surfaces the inspector could not read at all.
//!
//! `sweep 1 8` takes the second of eight shares of the work, so that one
//! share runs in about a minute in the CI matrix.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use vitruvian::inspect::{FAILED, FAULT, NEVER, PASSED, SKIP, TESTS, WARN};
use vitruvian::planned::STYLES;
use vitruvian::{catalogue, inspect};

/// Pairs of type and rule that are known to fail, with the reason given in
/// `docs/known-faults.md`. A fault outside this list fails the sweep, so the
/// list is a ratchet: it only ever shrinks.
const KNOWN: &[(&str, &str)] = &[
    ("abbey-mount", "stair.ends"),
    ("apartments", "door.between"),
    ("apartments", "stair.ends"),
    ("art-tower", "door.wall"),
    ("art-town", "door.between"),
    ("art-town", "door.wall"),
    ("art-town", "room.inside"),
    ("art-town", "stair.ends"),
    ("castle-hill", "stair.ends"),
    ("castle-japan", "stair.ends"),
    ("castle-moat", "stair.ends"),
    ("castle-ridge", "stair.ends"),
    ("cathedral", "stair.ends"),
    ("city", "stair.ends"),
    ("city-quarter", "door.between"),
    ("city-quarter", "door.wall"),
    ("city-quarter", "part.stands"),
    ("city-quarter", "room.inside"),
    ("city-quarter", "room.overlap"),
    ("city-quarter", "stair.ends"),
    ("composed", "part.stands"),
    ("crag", "door.between"),
    ("crag", "door.wall"),
    ("crag", "room.overlap"),
    ("dark-cathedral", "door.between"),
    ("dark-cathedral", "door.wall"),
    ("dark-cathedral", "room.inside"),
    ("dark-cathedral", "room.overlap"),
    ("dark-cathedral", "stair.ends"),
    ("dark-citadel", "door.between"),
    ("dark-citadel", "floor.guard"),
    ("dark-citadel", "part.stands"),
    ("estate", "door.wall"),
    ("estate", "room.overlap"),
    ("farmhouse", "door.wall"),
    ("farmhouse", "part.stands"),
    ("fort-star", "stair.ends"),
    ("fusion", "door.between"),
    ("fusion", "door.wall"),
    ("fusion", "room.inside"),
    ("fusion", "stair.ends"),
    ("hospital", "door.between"),
    ("hospital", "stair.ends"),
    ("hotel", "stair.ends"),
    ("house", "door.wall"),
    ("house", "part.stands"),
    ("house", "room.overlap"),
    ("interior", "part.stands"),
    ("interior", "room.inside"),
    ("interior-atrium", "room.inside"),
    ("interior-chapel", "room.inside"),
    ("interior-concert", "room.inside"),
    ("interior-concert", "stair.ends"),
    ("interior-garden", "room.inside"),
    ("interior-library", "part.stands"),
    ("interior-library", "room.inside"),
    ("interior-museum", "room.inside"),
    ("interior-station", "room.inside"),
    ("keep", "stair.ends"),
    ("landmark", "stair.ends"),
    ("luxury", "door.wall"),
    ("luxury", "room.overlap"),
    ("merged", "door.wall"),
    ("metropolis", "part.stands"),
    ("new-castle", "door.wall"),
    ("new-castle", "room.inside"),
    ("office", "stair.ends"),
    ("palace-hill", "stair.ends"),
    ("sails", "stair.ends"),
    ("school", "door.between"),
    ("school", "room.overlap"),
    ("school", "stair.ends"),
    ("shenzhen", "stair.ends"),
    ("step-pyramid", "stair.ends"),
    ("student-house", "door.wall"),
    ("student-house", "part.stands"),
    ("tomb-garden", "stair.ends"),
    ("tower", "door.wall"),
    ("tower", "stair.ends"),
    ("tower-box", "door.wall"),
    ("tower-box", "stair.ends"),
    ("tower-diagrid", "door.wall"),
    ("tower-diagrid", "stair.ends"),
    ("tower-homes", "door.wall"),
    ("tower-homes", "stair.ends"),
    ("tower-joined", "door.wall"),
    ("tower-joined", "stair.ends"),
    ("tower-organic", "door.wall"),
    ("tower-organic", "floor.guard"),
    ("tower-organic", "room.inside"),
    ("tower-organic", "room.reach"),
    ("tower-organic", "stair.ends"),
    ("tower-round", "door.wall"),
    ("tower-round", "stair.ends"),
    ("tower-taper", "door.wall"),
    ("tower-taper", "stair.ends"),
    ("tower-triangle", "door.wall"),
    ("tower-triangle", "stair.ends"),
    ("tower-twist", "door.wall"),
    ("tower-twist", "stair.ends"),
    ("village-chinese", "part.stands"),
    ("village-japanese", "part.stands"),
    ("walled-city", "stair.ends"),
    ("ziggurat", "stair.ends"),
];

/// Types that take a long time to build get fewer variations.
fn heavy(group: &str, id: &str) -> bool {
    group == "Settlements" || group == "Megastructures" || group == "Composed" || group == "Space"
        || id == "metropolis" || id == "city-quarter" || id == "arcology"
}

struct Job {
    id: &'static str,
    /// The place of the type in the catalogue. The work is split over the
    /// shares by type, so that every row of the matrix is whole: a row that
    /// holds a dash or a question mark then means that nothing in the type
    /// answered the rule, and not that this share only built it once.
    place: usize,
    name: String,
    text: String,
}

fn jobs() -> Vec<Job> {
    let mut out = Vec::new();
    for (n, e) in catalogue::ENTRIES.iter().enumerate() {
        let (f, w) = (e.floors, e.width);
        // Least, usual and most of whatever the type calls its two numbers.
        let mut set: Vec<(u32, i32, i32, &str)> = vec![(1, 0, 0, ""), (2, f.1, w.1, ""), (3, f.2, w.2, "")];
        if !heavy(e.group, e.id) {
            let alt = if e.style.is_empty() { "" } else { STYLES[n % STYLES.len()].name };
            set.push((4, 0, 0, alt));
            set.push((5, f.3, w.1, ""));
            set.push((6, f.1, w.2, ""));
        }
        for (seed, floors, width, style) in set.iter() {
            let mut text = format!("kind={};seed={}", e.id, seed);
            if *floors > 0 {
                text.push_str(&format!(";floors={}", floors));
            }
            if *width > 0 {
                text.push_str(&format!(";width={}", width));
            }
            if !style.is_empty() {
                text.push_str(&format!(";style={}", style));
            }
            out.push(Job { id: e.id, place: n, name: text.clone(), text });
        }
    }
    out
}

/// The worse of two states wins, so that one failure in twenty seeds shows.
fn rank(s: u8) -> u8 {
    if s == FAILED {
        3
    } else if s == PASSED {
        2
    } else if s == SKIP {
        1
    } else {
        0
    }
}

fn mark(state: u8, severity: u8) -> char {
    if state == FAILED {
        if severity == FAULT {
            'F'
        } else if severity == WARN {
            'w'
        } else {
            'n'
        }
    } else if state == PASSED {
        '.'
    } else if state == SKIP {
        '-'
    } else {
        '?'
    }
}

fn main() {
    std::fs::create_dir_all("out").expect("out/ can be made");
    let mut all = jobs();
    let args: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let share = *args.first().unwrap_or(&0);
    if let [s, of] = args[..] {
        all = all.into_iter().filter(|j| j.place % of == s).collect();
    }
    let jobs = all;
    let (next, lines, bad) = (AtomicUsize::new(0), Mutex::new(Vec::new()), AtomicUsize::new(0));
    // Per job: the type, the request, the state of every test, and the first
    // findings, so that the log says what went wrong and where.
    // The last two are the milliseconds spent building and inspecting.
    let rows: Mutex<Vec<(&'static str, String, Vec<u8>, Vec<usize>, String, u128, u128)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| loop {
                let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                let start = Instant::now();
                let made = std::panic::catch_unwind(|| catalogue::build(&catalogue::parse(&job.text)).expect("known type"));
                let ms = start.elapsed().as_millis();
                match made {
                    Err(_) => {
                        bad.fetch_add(1, Ordering::Relaxed);
                        lines.lock().expect("no panic while held").push(format!("{} PANIC", job.name));
                    }
                    Ok(m) => {
                        let look = Instant::now();
                        let found = inspect::inspect(&m);
                        let look = look.elapsed().as_millis();
                        let mut state = Vec::new();
                        let mut failed = Vec::new();
                        for sc in found.scores.iter() {
                            state.push(sc.state);
                            failed.push(sc.failed);
                        }
                        // Up to two findings of each rule, so that the log
                        // shows every rule that fired and not only the first.
                        let mut say = String::new();
                        let mut shown: Vec<(&'static str, usize)> = Vec::new();
                        for f in found.findings.iter() {
                            let mut seen = 0;
                            let mut known = false;
                            for t in shown.iter_mut() {
                                if t.0 == f.id {
                                    seen = t.1;
                                    t.1 += 1;
                                    known = true;
                                }
                            }
                            if !known {
                                shown.push((f.id, 1));
                            }
                            if seen >= 2 {
                                continue;
                            }
                            say.push_str(&format!("    {} {} storey {} {}: {} ({} {}) at {} {} {}\n",
                                inspect::severity_word(f.severity), f.id, f.storey, f.place, f.text, inspect::n2(f.size), f.unit,
                                inspect::n2(f.at.x), inspect::n2(f.at.y), inspect::n2(f.at.z)));
                        }
                        // Two findings of a rule do not say whether a fault
                        // is in one place or in a thousand, so each rule that
                        // fired more than twice also gets a tally of the
                        // places its findings name.
                        let mut tally: Vec<(&'static str, String, usize)> = Vec::new();
                        for f in found.findings.iter() {
                            let mut hit = false;
                            for t in tally.iter_mut() {
                                if t.0 == f.id && t.1 == f.place {
                                    t.2 += 1;
                                    hit = true;
                                }
                            }
                            if !hit {
                                tally.push((f.id, f.place.clone(), 1));
                            }
                        }
                        tally.sort_by(|a, b| b.2.cmp(&a.2));
                        for t in shown.iter() {
                            if t.1 < 3 {
                                continue;
                            }
                            let mut line = format!("    where {} ({}):", t.0, t.1);
                            let mut n = 0;
                            for p in tally.iter() {
                                if p.0 != t.0 || n >= 5 {
                                    continue;
                                }
                                line.push_str(&format!(" {} x{},", p.1, p.2));
                                n += 1;
                            }
                            say.push_str(&format!("{}\n", line));
                        }
                        // The sweep is about the inspector, but a build
                        // that breaks a rule of its own should say so in the
                        // same place, with the room the worst way out is
                        // measured from.
                        for c in m.checks.iter() {
                            if c.failed > 0 {
                                say.push_str(&format!("    rule {} breaks {} of {}, worst {}\n", c.rule, c.failed, c.tested, inspect::n2(c.worst)));
                            }
                        }
                        for f in m.facts.iter() {
                            if f.0 == "Longest way out" {
                                say.push_str(&format!("    longest way out: {}\n", f.1));
                            }
                        }
                        for note in found.notes.iter() {
                            say.push_str(&format!("    note: {}\n", note));
                        }
                        rows.lock().expect("no panic while held").push((job.id, job.name.clone(), state, failed, say, ms, look));
                    }
                }
            });
        }
    });

    let rows = rows.into_inner().expect("threads are done");
    // One line per type, worst state of all its variations.
    let mut types: Vec<&'static str> = Vec::new();
    for r in rows.iter() {
        if !types.contains(&r.0) {
            types.push(r.0);
        }
    }
    let mut grid: Vec<Vec<u8>> = Vec::new();
    let mut counts: Vec<Vec<usize>> = Vec::new();
    let mut spent: Vec<u128> = Vec::new();
    // What the inspector itself took on each build, to say how much the
    // measuring costs beside the designing.
    let mut looks: Vec<u128> = Vec::new();
    let mut every: Vec<u128> = Vec::new();
    for t in types.iter() {
        let mut state = vec![NEVER; TESTS.len()];
        let mut count = vec![0; TESTS.len()];
        let mut ms = 0;
        let mut look = 0;
        for r in rows.iter() {
            if r.0 != *t {
                continue;
            }
            if r.5 > ms {
                ms = r.5;
            }
            if r.6 > look {
                look = r.6;
            }
            every.push(r.6);
            for i in 0..TESTS.len() {
                if rank(r.2[i]) > rank(state[i]) {
                    state[i] = r.2[i];
                }
                count[i] += r.3[i];
            }
        }
        grid.push(state);
        counts.push(count);
        spent.push(ms);
        looks.push(look);
    }

    let mut o = String::new();
    o.push_str(&format!("Share {} of the sweep: {} builds over {} types\n\n", share, rows.len(), types.len()));
    o.push_str("Rules, by their number in the matrix:\n");
    for (i, t) in TESTS.iter().enumerate() {
        o.push_str(&format!("  {:>2} {:16} {}\n", i, t.id, t.text));
    }
    o.push_str("\n. passed   F failed, a fault   w failed, a warning   n failed, a note\n");
    o.push_str("- not applicable   ? never checked   'ran' counts the rules that said anything\n\n");
    let mut head1 = String::from("                      ");
    let mut head2 = String::from("                      ");
    for i in 0..TESTS.len() {
        head1.push(if i >= 10 { (b'0' + (i / 10) as u8) as char } else { ' ' });
        head2.push((b'0' + (i % 10) as u8) as char);
    }
    o.push_str(&format!("{}  ran\n{}\n", head1, head2));
    for (n, t) in types.iter().enumerate() {
        let mut row = format!("{:22}", t);
        let mut ran = 0;
        for i in 0..TESTS.len() {
            row.push(mark(grid[n][i], TESTS[i].severity));
            if grid[n][i] == PASSED || grid[n][i] == FAILED {
                ran += 1;
            }
        }
        o.push_str(&format!("{} {:>4}  {} ms built, {} ms measured\n", row, ran, spent[n], looks[n]));
    }

    // What the measuring cost: the middle and the worst of every build.
    for x in 1..every.len() {
        let mut y = x;
        while y > 0 && every[y - 1] > every[y] {
            let keep = every[y - 1];
            every[y - 1] = every[y];
            every[y] = keep;
            y -= 1;
        }
    }
    if !every.is_empty() {
        let mid = every[every.len() / 2];
        let worst = every[every.len() - 1];
        let mut whole = 0;
        for v in every.iter() {
            whole += *v;
        }
        o.push_str(&format!("\nThe inspector took {} ms in the middle and {} ms at worst, {} ms over {} builds\n",
            mid, worst, whole, every.len()));
    }

    // How much each rule was looked at, over the types of this share.
    o.push_str("\nRule                 types passed  failed  not applicable  never checked  findings\n");
    for i in 0..TESTS.len() {
        let (mut pass, mut fail, mut skip, mut never, mut found) = (0, 0, 0, 0, 0);
        for n in 0..types.len() {
            if grid[n][i] == PASSED {
                pass += 1;
            } else if grid[n][i] == FAILED {
                fail += 1;
            } else if grid[n][i] == SKIP {
                skip += 1;
            } else {
                never += 1;
            }
            found += counts[n][i];
        }
        o.push_str(&format!("{:16} {:>12} {:>7} {:>15} {:>14} {:>9}\n", TESTS[i].id, pass, fail, skip, never, found));
    }

    // Every failure, by type, so that the log names the place.
    o.push_str("\nFindings:\n");
    let mut say: Vec<String> = Vec::new();
    for r in rows.iter() {
        if !r.4.is_empty() {
            say.push(format!("  {}\n{}", r.1, r.4));
        }
    }
    say.sort();
    for s in say.iter() {
        o.push_str(s);
    }

    let mut lines = lines.into_inner().expect("threads are done");
    lines.sort();
    if !lines.is_empty() {
        o.push_str("\nBuilds that panicked:\n");
        for l in lines.iter() {
            o.push_str(&format!("  {}\n", l));
        }
    }

    // A row for each type and rule, which a later job can merge.
    let mut tsv = String::from("type\trule\tstate\tfindings\n");
    for (n, t) in types.iter().enumerate() {
        for i in 0..TESTS.len() {
            tsv.push_str(&format!("{}\t{}\t{}\t{}\n", t, TESTS[i].id, inspect::state_word(grid[n][i]), counts[n][i]));
        }
    }
    std::fs::write(format!("out/sweep-{}.tsv", share), tsv).expect("rows are written");
    std::fs::write(format!("out/sweep-{}.txt", share), &o).expect("matrix is written");
    print!("{}", o);

    // What the sweep calls a failure of its own.
    let mut news: Vec<String> = Vec::new();
    for (n, t) in types.iter().enumerate() {
        for i in 0..TESTS.len() {
            if grid[n][i] != FAILED || TESTS[i].severity != FAULT {
                continue;
            }
            let mut known = false;
            for k in KNOWN.iter() {
                if k.0 == *t && k.1 == TESTS[i].id {
                    known = true;
                }
            }
            if !known {
                news.push(format!("{} fails {} ({} findings)", t, TESTS[i].id, counts[n][i]));
            }
        }
    }
    if !news.is_empty() {
        println!("\nFaults that docs/known-faults.md does not list:");
        for s in news.iter() {
            println!("  {}", s);
        }
    }
    // Entries that have been mended. The list is meant to shrink, so they are
    // named here for the next hand to take out of it.
    let mut gone: Vec<String> = Vec::new();
    for k in KNOWN.iter() {
        for (n, t) in types.iter().enumerate() {
            if k.0 != *t {
                continue;
            }
            for i in 0..TESTS.len() {
                if TESTS[i].id == k.1 && grid[n][i] != FAILED {
                    gone.push(format!("(\"{}\", \"{}\"), now {}", k.0, k.1, inspect::state_word(grid[n][i])));
                }
            }
        }
    }
    if !gone.is_empty() {
        println!("\nListed faults that this share no longer finds, to take out of the list:");
        for s in gone.iter() {
            println!("  {}", s);
        }
    }
    if bad.into_inner() > 0 || !news.is_empty() {
        std::process::exit(1);
    }
}
