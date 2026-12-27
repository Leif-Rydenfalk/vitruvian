//! narrow : which slides can be threaded down a round hall of a given width
//! and height, and what stops the ones that cannot.
use vitruvian::flume::{self, Family};
use vitruvian::math::*;
use vitruvian::slides::Claim;

fn main() {
    use Family::*;
    let kinds = [Funnel, Loop, Raft, Tube, Boomerang, Bowl, Racer, Halfpipe, Snake, Tantrum, Tube2, Body, Coaster, Dropout, Lightline, Speed, Spiral, Zerog, Saucer, Constrictor, Wide, Capsule];
    for (wide, high) in [(13.0, 12.0), (13.0, 28.0), (17.0, 12.0), (17.0, 28.0), (22.0, 20.0), (22.0, 40.0), (30.0, 30.0)] {
        let mut claim = Claim::new(wide + 4.0, -2.0, high + 8.0, 1.0);
        claim.exact = true;
        let mut x = -wide - 4.0;
        while x < wide + 4.0 {
            let mut y = -wide - 4.0;
            while y < wide + 4.0 {
                if x * x + y * y > wide * wide {
                    claim.block(p3(x, y, -1.0), p3(x, y, high + 6.0), 90);
                } else {
                    claim.block(p3(x, y, high + 5.0), p3(x, y, high + 6.0), 90);
                }
                y += 1.0;
            }
            x += 1.0;
        }
        for kind in kinds {
            let mut line = String::new();
            for lean in [0.0, 0.7] {
                let (mut good, mut why, mut tries) = (0, String::new(), 0);
                for seed in 0..6u64 {
                    let mut rng = Rng::new(seed * 77 + 5);
                    let ask = flume::Ask {
                        family: kind, from: p3(-wide + 2.7 * cos(lean), 2.7 * sin(lean), high + 0.22), head: lean, ground: 0.0, room: 900.0, hold: 3.4,
                        walls: Some((wide, wide)), aim: None, lanes: 0, docks: Vec::new(), land: None, pads: Vec::new(), field: Some(&|p, _| wide - (p.x * p.x + p.y * p.y).sqrt()), deep: wide, tight: true,
                    };
                    let (got, lost) = flume::design(&ask, &claim, 100, &mut rng, 60);
                    tries += 1;
                    if got.is_some() { good += 1 } else { why = format!("{} {}", lost.words.join(" "), lost.losses()) }
                }
                line += &format!("  lean {lean}: {good}/{tries} {}", if good == tries { String::new() } else { why });
            }
            println!("R {wide} H {high} {kind:?}{line}");
        }
    }
}
