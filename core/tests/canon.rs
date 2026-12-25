//! The rule book tests itself.
//!
//! Every rule is tried twice: on a house that was designed by the book, and
//! on a copy of that house spoiled in the one way the rule exists to catch.
//! A rule that does not fail on its own bad example has no teeth, and the
//! test says so by name.

use vitruvian::canon;
use vitruvian::math::*;
use vitruvian::plain;
use vitruvian::works::*;

#[test]
fn every_rule_catches_its_own_bad_example() {
    let w = plain::design(7);
    let t = canon::teeth(&w);
    let blunt: Vec<&str> = t.iter().filter(|r| r.measured > 0 && !r.catches).map(|r| r.id).collect();
    assert!(blunt.is_empty(), "rules that do not catch their own bad example: {:?}", blunt);
}

#[test]
fn every_mend_puts_a_spoiled_house_right() {
    let w = plain::design(7);
    let t = canon::teeth(&w);
    let weak: Vec<&str> = t.iter().filter(|r| r.mends == Some(false)).map(|r| r.id).collect();
    assert!(weak.is_empty(), "mends that do not put their own bad example right: {:?}", weak);
}

#[test]
fn the_book_is_whole() {
    let b = canon::book();
    assert!(b.len() >= 200, "only {} rules", b.len());
    for c in b.iter() {
        assert!(!c.says.is_empty(), "{} says nothing", c.id);
        assert!(!c.source.is_empty(), "{} has no source", c.id);
        assert!(c.hi >= c.lo, "{} has a band the wrong way round", c.id);
        assert!(!c.id.is_empty());
    }
    // No two rules share an id.
    for i in 0..b.len() {
        for j in i + 1..b.len() {
            assert!(b[i].id != b[j].id, "two rules called {}", b[i].id);
        }
    }
}

#[test]
fn the_plain_house_is_the_size_it_says() {
    for s in 1..40u64 {
        let w = plain::design(s);
        let a = w.floor_area();
        assert!(a > 100.0 && a < 200.0, "seed {} has {:.0} m2", s, a);
        assert_eq!(w.levels.len(), 2);
        assert!(w.all(Job::Bed).len() >= 2, "seed {} has {} bedrooms", s, w.all(Job::Bed).len());
    }
}

#[test]
fn no_upper_room_floats() {
    // The fault the brief names, and the one the villa planner is failing on
    // five seeds in a hundred and sixty: a floor with no way to the ground.
    for s in 1..60u64 {
        let w = plain::design(s);
        for i in 0..w.rooms.len() {
            let r = &w.rooms[i];
            if r.storey == 0 || !r.job.inside() {
                continue;
            }
            let mid = r.mid();
            let held = w.carried(r.storey, p2(r.r[0], mid.y)) || w.carried(r.storey, p2(r.r[2], mid.y));
            assert!(held, "seed {}: {} on storey {} stands on nothing", s, r.tag, r.storey);
        }
    }
}

#[test]
fn the_stair_that_is_drawn_is_the_stair_that_is_recorded() {
    for s in 1..60u64 {
        let w = plain::design(s);
        let d = w.stair.risers as f64 * w.stair.riser - w.stair.rise;
        let d = if d < 0.0 { -d } else { d };
        assert!(d < 0.002, "seed {}: the stair misses the floor above by {:.3} m", s, d);
    }
}
