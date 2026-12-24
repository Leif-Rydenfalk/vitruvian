# The inspector

The generators measure much of their own work while they draw. They call
`m.check` as they place a stair or a door, with the number they meant to
build. That is useful, and it is not evidence: a generator that reports a
constant is reporting its intention, not its building.

The inspector reads only the finished model. It takes the triangles grouped
by element, the rooms, the doors, the wall lines and the storeys, and
measures them again. It writes nothing back.

    vitruvian inspect house seed=3
    vitruvian inspect apartments floors=8 json=out/apartments.json

Each finding is named, carries a place (storey, room, coordinates) and a
size, and has a severity:

- **FAULT**, something that could not be built or used as drawn.
- **warn**, something a person would ask about.
- **note**, reported for information, with no claim that it is wrong.

A test that cannot say anything about a model says so. A type without rooms
gets only the tests of the solid, and the rest are reported as **not
applicable**. A test that could not run at all, for example because the model
holds more surfaces than the sweep will measure, is reported as **never
checked**. Neither is counted as a pass.

This is a design study. A licensed engineer or architect and the local
authority have to review anything built from it.

## What it measures

Of the plan:

| Rule | What it measures |
| --- | --- |
| `room.overlap` | No two rooms on one storey share floor, measured by clipping one room against the other |
| `room.inside` | Every corner of a room lies within the outline of the wall lines of its storey |
| `room.area` | The area recorded for a room is the area between its corners |
| `wall.closed` | A wall end on the outline of a storey meets another wall |
| `door.wall` | A door sits on an opening drawn in the plan of its storey |
| `door.between` | A door touches both of the rooms it names |
| `door.clear` | No furniture or column stands in the floor kept clear at a door |
| `room.reach` | Every room is reached from open air, through doors, stairs and lifts |
| `stair.ends` | A flight has floor at the level of its lowest and its highest tread |
| `stair.head` | The lowest thing above the treads is at least 2.032 m over them |
| `floor.guard` | A room whose floor is missing over most of its area has a guard at its edge |
| `window.wall` | A window does not have a room on both sides |
| `window.air` | A window has no wall within 1.5 m in front of it |
| `roof.over` | A room on the top storey has something above it |

Of the solid:

| Rule | What it measures |
| --- | --- |
| `part.stands` | Every part reaches the ground through a chain of parts that touch |
| `slab.bears` | A slab has something under its edges and its middle (reported only) |
| `furnish.floor` | Furniture that is not meant to hang stands on a floor |
| `furnish.room` | Furniture stands inside a room |
| `furnish.clash` | Furniture does not cut a wall or other furniture |
| `face.flicker` | No two large level faces of different parts lie at one height and overlap |

Of the agreement between the record and the building:

| Rule | What it measures |
| --- | --- |
| `say.door` | The width recorded for a door is the opening measured in the plan |
| `say.stair` | The riser recorded is the step measured between tread tops |
| `say.corridor` | The corridor width recorded is the short side of the corridor rooms |
| `say.height` | The height recorded for a storey is the step up to the next one |

## Tolerances

Every tolerance is written beside the test in `core/src/inspect.rs`, with its
reason. They exist because the model stores positions as 32-bit numbers and
because a drawing has thicknesses: a frame in a reveal, a nosing on a tread,
a skirting at a wall. None of them is there to make a run look clean. Where
a tolerance had to be widened, the reason says what real thickness it stands
for.

Two measurements are deliberately coarse, and under-report rather than
invent:

- The ground is read on a grid whose cell grows with the model, up to 8 m,
  and each cell holds the highest ground in it. A part then counts as
  standing more easily than it should.
- Parts are compared by their bounding boxes. A long wall drawn as one
  element has a large box, so it touches more than it really does, and
  `part.stands` misses more than it invents.

## The sweep

    cargo run --release -p vitruvian --example sweep 0 8

Builds every type over seeds, the least and the greatest size and number of
storeys that the type allows, and a second style where style applies; then
inspects each model and prints a matrix of type against rule. The CI runs it
in eight shares, each about a minute, and uploads `out/sweep-N.txt` and
`out/sweep-N.tsv`.

The matrix is there to show what is **not** being looked at. A row of dashes
and question marks is a type whose rooms, doors or surfaces the inspector
never saw, and the `ran` column counts the rules that said anything at all
about that type.

The sweep fails if a build panics, or if a type fails a rule of severity
FAULT that `docs/known-faults.md` does not list. That list only shrinks.

## How long it takes

The sweep times each build and each inspection, and prints the middle and the
worst of them. In CI run 51618907979 the inspector took 6 to 19 ms on the
middle build of each share, and 16 ms on the middle type against 42 ms to
build it. The worst are the towers and the citadel, where the index of what
lies above and below a point is built over hundreds of thousands of surfaces:
`tower` 2 496 ms, `tower-joined` 2 078 ms, `tower-box` 1 380 ms,
`tower-triangle` 1 357 ms, `crag` 1 035 ms. Measuring a model is cheaper than
building it for every type but `tower-box` and `tower-triangle`, where the
plain repeats make the build cheap and the surfaces stay. For a design's own
status the verdict on one model is a tenth of a second or less, except for a
tower, where it is a second or two.
