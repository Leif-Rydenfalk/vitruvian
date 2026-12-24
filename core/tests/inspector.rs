//! The inspector, tested on models built by hand: one that is sound, and
//! then the same one broken on purpose in one way at a time. A test that
//! only ever reads real buildings cannot tell silence from blindness.

use vitruvian::inspect::{inspect, FAILED, PASSED, SKIP};
use vitruvian::math::*;
use vitruvian::model::*;

/// A sound two-room cottage: ground, a floor, four outside walls with a front
/// door, one wall between the rooms with a door in it, and a roof.
fn cottage() -> Model {
    let mut m = Model::new();
    m.storeys.push(Storey { level: 0.0, height: 3.0 });
    m.storey = 0;
    m.stand_on(0.0);
    m.el(Kind::Terrain, "ground");
    // The ground stops a little below the floor, as it does in the engine,
    // so that the two surfaces do not lie in one plane.
    m.cube(Mat::Grass, -12.0, -12.0, -0.4, 12.0, 12.0, -0.05);
    m.el(Kind::Slab, "floor");
    m.cube(Mat::FloorWood, -4.0, -3.0, -0.12, 4.0, 3.0, 0.0);
    m.el(Kind::Wall, "wall");
    let t = 0.3;
    // South, with a gap for the front door, then the other three sides.
    m.cube(Mat::Brick, -4.0, -3.0 - t / 2.0, 0.0, -2.5, -3.0 + t / 2.0, 2.8);
    m.cube(Mat::Brick, -1.5, -3.0 - t / 2.0, 0.0, 4.0, -3.0 + t / 2.0, 2.8);
    m.cube(Mat::Brick, 4.0 - t / 2.0, -3.0, 0.0, 4.0 + t / 2.0, 3.0, 2.8);
    m.cube(Mat::Brick, -4.0, 3.0 - t / 2.0, 0.0, 4.0, 3.0 + t / 2.0, 2.8);
    m.cube(Mat::Brick, -4.0 - t / 2.0, -3.0, 0.0, -4.0 + t / 2.0, 3.0, 2.8);
    m.el(Kind::Partition, "partition");
    m.cube(Mat::Partition, -0.05, -3.0, 0.0, 0.05, -0.45, 2.6);
    m.cube(Mat::Partition, -0.05, 0.45, 0.0, 0.05, 3.0, 2.6);
    let a = m.space("hall", -4.0, -3.0, 0.0, 3.0, 2.6, 0.0, true);
    let b = m.space("room", 0.0, -3.0, 4.0, 3.0, 2.6, 0.0, true);
    m.link(a, b, 0.0, 0.0, 0.9);
    m.link(a, OUTSIDE, -2.0, -3.0, 1.0);
    // The plan: the outline with its door, and the wall between the rooms.
    m.line(0, p2(-4.0, -3.0), p2(-2.5, -3.0), t);
    m.line(2, p2(-2.5, -3.0), p2(-1.5, -3.0), t);
    m.line(0, p2(-1.5, -3.0), p2(4.0, -3.0), t);
    m.line(0, p2(4.0, -3.0), p2(4.0, 3.0), t);
    m.line(0, p2(4.0, 3.0), p2(-4.0, 3.0), t);
    m.line(0, p2(-4.0, 3.0), p2(-4.0, -3.0), t);
    m.line(0, p2(0.0, -3.0), p2(0.0, -0.45), 0.1);
    m.line(2, p2(0.0, -0.45), p2(0.0, 0.45), 0.1);
    m.line(0, p2(0.0, 0.45), p2(0.0, 3.0), 0.1);
    m.el(Kind::Roof, "roof");
    m.cube(Mat::ClayTile, -4.3, -3.3, 2.8, 4.3, 3.3, 3.1);
    m.close();
    m
}

#[test]
fn a_sound_cottage_has_no_faults() {
    let m = cottage();
    let found = inspect(&m);
    assert_eq!(found.faults(), 0, "the inspector invented faults:\n{}", found.text());
    for id in ["room.overlap", "room.inside", "room.area", "wall.closed", "door.wall", "door.between", "room.reach", "part.stands"] {
        assert_eq!(found.state(id), PASSED, "{} did not pass:\n{}", id, found.text());
    }
    // Nothing to say about stairs or furniture in a cottage without them.
    for id in ["stair.ends", "furnish.floor", "say.stair"] {
        assert_eq!(found.state(id), SKIP, "{} should not apply:\n{}", id, found.text());
    }
}

#[test]
fn a_shifted_door_is_found() {
    let mut m = cottage();
    // The door between the rooms is moved two metres off its opening.
    m.doors[0].at = p2(2.0, 0.0);
    let found = inspect(&m);
    assert_eq!(found.state("door.wall"), FAILED, "a door away from its wall was not found:\n{}", found.text());
    let mut said = false;
    for f in found.findings.iter() {
        if f.id == "door.wall" && f.size > 1.0 {
            said = true;
        }
    }
    assert!(said, "the finding gives no size:\n{}", found.text());
}

#[test]
fn a_floating_slab_is_found() {
    let mut m = cottage();
    m.el(Kind::Slab, "floating slab");
    m.cube(Mat::Concrete, 7.0, -2.0, 6.0, 11.0, 2.0, 6.2);
    m.close();
    let found = inspect(&m);
    assert_eq!(found.state("part.stands"), FAILED, "a slab in the air was not found:\n{}", found.text());
    let mut high = 0.0;
    for f in found.findings.iter() {
        if f.id == "part.stands" && f.size > high {
            high = f.size;
        }
    }
    assert!(high > 5.0, "the drop was measured as {} m:\n{}", high, found.text());
}

#[test]
fn overlapping_rooms_are_found() {
    let mut m = cottage();
    // A third room laid over the hall, on the same storey and level.
    m.space("study", -3.0, -2.0, -0.5, 2.0, 2.6, 0.0, true);
    let found = inspect(&m);
    assert_eq!(found.state("room.overlap"), FAILED, "two rooms in one place were not found:\n{}", found.text());
    let mut area = 0.0;
    for f in found.findings.iter() {
        if f.id == "room.overlap" && f.size > area {
            area = f.size;
        }
    }
    assert!(area > 9.0, "the shared floor was measured as {} m2:\n{}", area, found.text());
}

#[test]
fn a_room_outside_the_walls_is_found() {
    let mut m = cottage();
    m.space("shed", 9.0, -2.0, 12.0, 1.0, 2.4, 0.0, true);
    let found = inspect(&m);
    assert_eq!(found.state("room.inside"), FAILED, "a room outside the building was not found:\n{}", found.text());
}

#[test]
fn a_wall_that_does_not_close_is_found() {
    let mut m = cottage();
    // The north wall is pulled a metre short of the corner.
    for l in m.plan.iter_mut() {
        if l.a.y > 2.9 && l.b.x < -3.9 && l.b.y > 2.9 {
            l.b = p2(-3.0, 3.0);
        }
    }
    let found = inspect(&m);
    assert_eq!(found.state("wall.closed"), FAILED, "a gap in the outside walls was not found:\n{}", found.text());
}

#[test]
fn a_room_with_no_way_in_is_found() {
    let mut m = cottage();
    // The door between the two rooms is taken away, so the far room is shut.
    m.doors.remove(0);
    let found = inspect(&m);
    assert_eq!(found.state("room.reach"), FAILED, "a room with no way in was not found:\n{}", found.text());
}

#[test]
fn a_door_width_that_does_not_match_is_found() {
    let mut m = cottage();
    m.doors[0].width = 1.8;
    let found = inspect(&m);
    assert_eq!(found.state("say.door"), FAILED, "a door wider than its opening was not found:\n{}", found.text());
}

#[test]
fn furniture_in_the_air_is_found() {
    let mut m = cottage();
    m.el(Kind::Furniture, "table");
    m.cube(Mat::Oak, -2.0, -1.0, 1.6, -1.0, 0.0, 2.0);
    m.close();
    let found = inspect(&m);
    assert_eq!(found.state("furnish.floor"), FAILED, "a table in the air was not found:\n{}", found.text());
}

#[test]
fn furniture_in_a_wall_is_found() {
    let mut m = cottage();
    m.el(Kind::Furniture, "bed");
    // Half of it is inside the west wall.
    m.cube(Mat::Linen, -4.3, -1.0, 0.0, -3.0, 1.0, 0.5);
    m.close();
    let found = inspect(&m);
    assert_eq!(found.state("furnish.clash"), FAILED, "furniture inside a wall was not found:\n{}", found.text());
}

#[test]
fn a_storey_height_that_does_not_match_is_found() {
    let mut m = cottage();
    m.storeys.push(Storey { level: 4.5, height: 3.0 });
    let found = inspect(&m);
    assert_eq!(found.state("say.height"), FAILED, "a storey height that is not the step between levels was not found:\n{}", found.text());
}
