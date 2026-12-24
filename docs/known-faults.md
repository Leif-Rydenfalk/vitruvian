# Known faults

The inspector in `core/src/inspect.rs` measures a finished model and reports
what it finds there, whatever the generator said about itself. This file
lists what it still finds, by rule and by type. It is written from the sweep
in CI run 51586110949 on branch `work-inspect`, and it is a ratchet: the same
list stands in `core/examples/sweep.rs` as `KNOWN`, and a type that fails a
rule of severity FAULT without being listed there makes the sweep fail.
Entries leave this file when the fault is mended. Nothing is added to it to
make a run pass.

The numbers are findings, not buildings: the sweep builds six variations of
each type (three for the slowest), so a count of 24 can be four findings in
each of six buildings.

This is a design study. A licensed engineer or architect and the local
authority have to review anything built from it.

## How to look at one of these

    cargo run --release -p vitruvian -- inspect tower-box seed=1
    cargo run --release -p vitruvian -- inspect house seed=1 json=out/house.json

Every finding carries the storey, the room or part, the coordinates and the
size of the fault, so it can be found in the model.

## The faults

Eight rules have severity FAULT. These are the types that fail them, with the
number of findings. Counts are from CI run 51586110949 on this branch.

### `door.wall`, a door that sits in no opening (27 types, 20 019 findings)

The largest group. A door is recorded at a point, and no opening is drawn in
the plan of that storey within half a metre of it. Towers hold most of it:
`tower` 1940, `tower-joined` 2556, `tower-taper` 1224, `tower-setback` 1128,
`tower-twist` 1112, `tower-organic` 1088, `tower-triangle` 1016, `tower-round`
968, `tower-homes` 944, `tower-box` 920, `tower-diagrid` 908. Then
`city-quarter` 1622, `hotel` 1146, `dark-citadel` 994, `fusion` 724,
`art-town` 570, `art-tower` 532, `new-castle` 370, `dark-cathedral` 108,
`merged` 45, `riad` 36, `estate` 34, `crag` 12, `farmhouse` 7, `luxury` 6,
`student-house` 6, `house` 3.

Most of these are doors into rooms whose wall is drawn as geometry but not as
a plan line: a lift front, a lobby screen, a curtain wall. One cause was
mended in this branch: the opening in the corridor wall of a slab block was
drawn beyond the end of the wall when the lift bank split that wall in two.

### `room.inside`, a room outside the walls of its storey (22 types, 3069)

`tower-box` 1762, `tower-diagrid` 793, `dark-citadel` 202, `tower-joined` 99,
`fusion` 92, `tower-organic` 27, `tower-taper` 20, `city-quarter` 12,
`new-castle` 10, `art-town` 9, `dark-cathedral` 6, `tower-round` 6,
`interior-concert` 5, `interior-garden` 5, `interior-museum` 4,
`interior-atrium` 4, `luxury` 4, `tower-twist` 4, `interior-station` 2,
`interior` 1, `interior-chapel` 1, `interior-library` 1.

In the grown towers the four rooms of a floor are a rectangle fitted inside
the floor plate, and on the podium storeys the rectangle reaches about 1.7 m
past the plate. The rooms of the other towers were held to the plate in this
branch, which is why `tower` and `tower-homes` have left this list.

### `stair.ends`, a flight that reaches no floor (39 types, 691)

`walled-city` 96, `palace-hill` 84, `abbey-mount` 63, `castle-ridge` 45,
`castle-hill` 42, `castle-moat` 41, `castle-japan` 26, `step-pyramid` 24,
`keep` 23, `hotel` 23, `office` 21, `hospital` 21, `apartments` 20,
`tomb-garden` 20, `school` 18, `fort-star` 15, `city` 9, `dark-cathedral` 8,
`tower` 7, `tower-taper` 7, and 19 types with 6 or fewer.

Castles and hill towns hold most of it: a flight drawn in a tower or against a
wall whose floors are not drawn as slabs, so the flight ends in air. A
stepped plinth whose top step is its own landing is no longer counted, which
took the temples and `crepidoma` out of this list.

### `room.overlap`, two rooms sharing floor (14 types, 1268)

`dark-citadel` 483, `city-quarter` 477, `hotel` 80, `school` 75, `office` 42,
`apartments` 35, `hospital` 35, `dark-cathedral` 12, `estate` 9, `crag` 7,
`student-house` 6, `tower-joined` 3, `house` 2, `luxury` 2.

In a house the overlap is 0.3 m2, the width of a partition along a shared
wall. In the citadel and the quarter it is whole square metres, where two
plans are laid over each other.

### `room.reach`, a room with no way in from open air (8 types, 2433)

`city-quarter` 1878, `interior-atrium` 251, `interior-library` 105,
`interior` 100, `riad` 36, `interior-garden` 30, `interior-museum` 26,
`tower-organic` 7. The interiors are single rooms built without a front door
recorded. The quarter records rooms on storeys it does not link.

### `door.between`, a door that does not touch the rooms it names (12 types, 1161)

`city-quarter` 793, `school` 79, `dark-citadel` 68, `art-town` 66,
`dark-cathedral` 48, `hotel` 24, `crag` 22, `fusion` 22, `hospital` 15,
`riad` 12, `apartments` 6, `office` 6. One door in `city-quarter` names the
same room on both sides.

### `part.stands`, a part that floats (11 types, 292)

`composed` 122, `village-chinese` 48, `village-japanese` 48, `dark-citadel`
34, `student-house` 13, `farmhouse` 9, `metropolis` 9, `house` 4,
`city-quarter` 3, `interior` 1, `interior-library` 1. A roof, a fascia or a
landing deck whose box touches nothing below it. The counts are a floor, not
a ceiling: parts are compared by their boxes, so this rule misses more than
it invents.

### `floor.guard`, an open floor with no guard at its edge (3 types, 278)

`dark-citadel` 270, `fusion` 4, `tower-organic` 4. Galleries and voids with a
floor beside them and no railing. Shafts, which are not holes to fall into,
were taken out of this rule in this branch.

## Warnings and notes

These do not fail the sweep. They are real all the same, and the counts are
in the sweep output, `out/sweep-N.txt`, under the per-rule tally.

| Rule | Severity | Types | Findings | Where it mostly is |
| --- | --- | --- | --- | --- |
| `face.flicker` | note | 73 | 86 232 | Two level faces of different parts at one height: a floor laid on a deck, a roof on a wall top. Counted at up to 400 a building |
| `furnish.clash` | warn | 63 | 24 125 | Furniture cutting a wall or another piece, mostly by 0.1 to 0.4 m |
| `door.clear` | warn | 45 | 20 147 | A column, a pew or a fitting standing in the floor kept clear at a door |
| `stair.head` | warn | 49 | 1 345 | Headroom under a slab edge or a terrace over a flight |
| `furnish.floor` | warn | 40 | 948 | A piece standing on neither floor nor furniture |
| `wall.closed` | warn | 31 | 1 134 | A wall end on the outline of a storey with no other wall at it |
| `slab.bears` | note | 27 | 566 | A slab with nothing under its edges or middle. Reported only |
| `furnish.room` | warn | 19 | 557 | A piece inside the building but outside every room |
| `window.wall` | warn | 10 | 424 | A window with a room on both sides |
| `say.door` | warn | 11 | 388 | A door width recorded that is not the opening drawn |
| `window.air` | warn | 12 | 264 | A window with a wall within 1.5 m in front of it |
| `room.area` | warn | 9 | 185 | An area recorded that is not the area of the corners. The interiors and `crag` write a measured area over a rectangle |
| `say.stair` | warn | 10 | 41 | A riser recorded that is a centimetre from the treads |
| `say.height` | warn | 2 | 6 | `tower` and `tower-joined`: a storey height that is not the step to the storey above |
| `say.corridor` | warn | 1 | 3 | `crag`: 2.4 m recorded, 1.15 m between the corners |
| `roof.over` | warn | 1 | 2 | `dark-cathedral`: a chapel with open sky over most of it |

## Gaps in the record, which are not faults of the building

Some types tell the inspector too little for a test to say anything. The
report says so rather than passing or failing:

- **No openings in the plan.** A generator records its doors but draws no
  door or arch lines, so `door.wall` and `say.door` cannot measure them.
- **A plan that does not cover its rooms.** Where the wall lines of a storey
  enclose less than half the area of its rooms, `room.inside` says nothing,
  because measuring a room against a plan that is not there would fail every
  room of the storey.
- **Too many surfaces.** Above 500 000 candidate triangles the index of what
  lies above and below a point is not built, and the tests that need it are
  reported as never checked.

## What the inspector cannot see

- Parts are compared by their boxes, so `part.stands` and `slab.bears` miss
  more than they invent. A part that leans over another is held to touch it.
- The ground is read on a grid whose cell grows with the model. A coarse cell
  takes the highest ground in it, so a part counts as standing more easily
  than it should.
- Curved and folded walls have large boxes. `window.air` leaves out any part
  whose box holds the window itself, which is why a round tower does not
  report every window as looking at its own wall; the cost is that a wall
  that really stands in front of such a window may be missed.
- Nothing here is a structural sum. `slab.bears` only says that a slab has
  nothing under its edges or middle. Whether a part carries its load is for
  another lane.
