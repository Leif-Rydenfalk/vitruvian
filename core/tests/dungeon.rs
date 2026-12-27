//! Exercise the game and showroom APIs from one Vitruvian dependency.
use vitruvian::{catalogue, flume, math::Rng, model::MATS};

#[test]
fn material_ids_are_buffer_indices() {
    for (index, (mat, name, _)) in MATS.iter().enumerate() {
        assert_eq!(*mat as usize, index, "wrong buffer for {name}");
    }
}

#[test]
fn grid_slide_has_a_finite_descent() {
    let mut rng = Rng::new(25);
    let mood = flume::mood(&mut rng);
    let course = flume::course(mood, 8, 8.0, 10.0, &mut rng);
    assert!(!course.fall.is_empty());
    assert!(course.fall.iter().all(|v| v.is_finite()));
    assert!(course.down(1.0) > course.down(0.0));
}

#[test]
fn five_dungeon_rooms_have_finite_geometry() {
    for (kind, seed) in [
        ("cave_home", 2),
        ("garden_hall", 2),
        ("star_house", 2),
        ("cave_home", 1),
        ("brass_house", 1),
    ] {
        let request = format!("kind=showroom;moves={kind};width=1250;seed={seed}");
        let m = catalogue::build(&catalogue::parse(&request)).expect(&request);
        assert_eq!(m.bufs.len(), MATS.len(), "{request}");
        assert!(m.bufs.iter().any(|b| !b.pos.is_empty()), "{request}");
        for buf in &m.bufs {
            assert_eq!(buf.pos.len() % 9, 0, "{request}");
            assert!(buf.pos.iter().all(|v| v.is_finite()), "{request}");
        }
    }
}
