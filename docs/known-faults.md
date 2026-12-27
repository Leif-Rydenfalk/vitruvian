# Known faults

The inspector in `core/src/inspect.rs` measures a finished model and reports
what it finds there, whatever the generator said about itself. This file
lists what it still finds, by rule and by type. It is written from the sweep
in CI run 51880946397 on branch `parti-ground-grand`, and it is a ratchet: the same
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
number of findings. Counts are from CI run 51880946397 on this branch.

### `room.reach`, a room with no way in from open air (2 types, 11 findings)

`tower-organic` 9, `water-baths` 2.

In `water-baths` it is the two upper start platforms of one bath in six (CI
run 51886936156). They are open decks on an open stair. Why the inspector does
not join them to that stair is not known yet.

The big one here was `city-quarter`, at 2 541 findings: the homes and offices
above the mall were reached by stairs standing on the mall roof, with nothing
carrying them down to the street. The shafts of the mall cores are now built
on up past the roof, one storey at a time, with a bridge over the court into
the corridor of each wing, so a flat on the top floor walks to a lift or a
stair, down through the mall and out of its doors. The wings above the mall
no longer build stairs of their own where those shafts serve them, and a
tower over a wing stands on it and comes down its own stair into the corridor
below, which is how the rooms in a tower reach the street. What is left is
nine rooms in `tower-organic`.

### `door.wall`, a door that sits in no opening (23 types, 642 findings)

`dark-cathedral` 108, `art-town` 74, `merged` 45, `tower-joined` 44,
`fusion` 36, `estate` 34, `new-castle` 30, `tower` 28, then each of the other
grown towers 24, `crag` 12, `art-tower` 12, `farmhouse` 7, `luxury` 6,
`city-quarter` 6, `student-house` 5, `house` 3.

A door is recorded at a point, and no opening is drawn in the plan of that
storey within half a metre of it. Four causes were mended in this branch: the
four quadrants of a tower floor are one open plate and now say so in the
plan, a door in a dwelling is recorded where the wall between the two rooms
now runs, the pieces of a corridor that follows a bend are joined by open
lines, and the ways into a hotel room, a parking bay and a riad arcade are in
the plan. The quarter went from 1 485 to 6 with six more: a shopfront draws
a way in at each of the doors recorded in it, instead of one in the middle
for all of them; the two ends of the mall have the glazed screens their main
doors stand in; a shop on the street has a front on the street; the service
corridor behind the shops has its two long walls, with the doors the shop and
the stock room are recorded with; a passage through the block has a screen at
the mall and another on the street; and the toilets off the mall are recorded
at the door that is drawn, not 3.85 m from it. What is left is mostly doors into rooms whose wall is drawn as
geometry but not as a plan line: a lift front, a lobby screen, a curtain
wall.

### `room.overlap`, two rooms sharing floor (6 types, 78 findings)

`school` 45, `dark-cathedral` 12, `estate` 9, `crag` 8, `luxury` 2,
`house` 2.

In a house the overlap is 0.3 m2, the width of a partition along a shared
wall. In the quarter and the cathedral it is whole square metres, where two
plans are laid over each other: a service corridor that runs behind a shop
and into the goods lobby, and an ambulatory that the radiating chapels reach
into. Five causes were mended, and `city-quarter` left this list with the
last two of them: the galleries of a citadel no longer run into each other at
the corner towers, a corridor on a bent axis is recorded bay by bay instead
of as one chord, a parking bay is laid in the length of wall between the
stairs that come down into the cellar, every floor of a tower is a storey of
its own instead of all of them sharing the last one, and a run of rooms
begins clear of the lift lobby beside a stair and not only of the stair.

### `part.stands`, a part that floats (12 types, 470 findings)

`dark-citadel` 212, `composed` 122, `village-japanese` 48,
`village-chinese` 48, `modern-villa` 11, `metropolis` 9, `farmhouse` 9,
`house` 4, `city-quarter` 3, `luxury` 2, `interior-library` 1, `interior` 1.
In `house`, `luxury` and `modern-villa` it is the upper roof of a guest house
in the garden; all three use the same house builder. A
roof, a fascia or a landing deck whose box touches nothing below it. The
counts are a floor, not a ceiling: parts are compared by their boxes, so this
rule misses more than it invents.

### `stair.ends`, a flight that reaches no floor (19 types, 223 findings)

`abbey-mount` 46, `palace-hill` 30, `step-pyramid` 24, `castle-hill` 22,
`castle-japan` 18, `castle-ridge` 15, `walled-city` 9, `dark-cathedral` 8,
`castle-moat` 7, and 10 types with 6 or fewer.

Castles and hill towns held most of it. A wall stair now beds its first step
in the ward, a ward stair its steps in the ground, a newel stair gets a
landing at its head where no tower floor is within 0.55 m, and the part of a
hill stair below the rock is a footing and not a flight: `walled-city`,
`castle-ridge`, `castle-moat`, `keep`, `chateau` and `mosque-court` left this
list. The footbridge of the city around the slab buildings held the rest of
it: its handrails were drawn in the same element as its treads, so the head
of the flight was read a metre above the deck, where there is no floor. The
rails are now a railing of their own, and the deck widens into a landing over
the head of the flight. Eighteen types left this list with that one change:
`school`, `hotel`, `hospital`, `apartments`, `office`, `city`, `shenzhen`,
`fusion`, `tower` and every grown tower.

### `floor.guard`, an open floor with no guard at its edge (2 types, 309 findings)

`dark-citadel` 305, `tower-organic` 4. Galleries and voids with a floor
beside them and no railing. Shafts, which are not holes to fall into, were
taken out of this rule in this branch, and `fusion` left the list.

### `door.between`, a door that does not touch the rooms it names (10 types, 321 findings)

`dark-citadel` 68, `art-town` 66, `school` 62, `dark-cathedral` 48,
`fusion` 24, `crag` 22, `apartments` 17, `hospital` 10, `city-quarter` 3,
`castle-grown` 1.
One door in `city-quarter` names the same room on both sides. `hotel`,
`office` and `riad` left this list with the corridor and arcade work. The
quarter went from 853 to 3: the door of a bedroom in a flat is recorded
between the living room and the bedroom, which is the wall it is drawn in;
the chain of doors down a core names the room each flight lands in; a link
from one storey to the next is recorded at the door of the stair and not in
the middle of it, so it lies in the room below as well; and the spare depth
of a block goes to its corridor instead of a strip of store rooms between the
corridor and the rooms that open off it.

### `room.inside`, a room outside the walls of its storey (14 types, 68 findings)

`fusion` 22, `art-town` 8, `new-castle` 6, `dark-cathedral` 6,
`interior-garden` 5, `interior-concert` 5, `interior-museum` 4,
`interior-atrium` 4, and six types with 2 or fewer, `within` with 1
among them: one slide hall in six insides reaches 17 m past the outline that
is read from its wall lines, cause not known yet. `city-quarter` left this
list: the goods lobby behind a mall core is measured from the edge of the
mall, as the shops beside it are, and no longer runs out through the back
wall of the block.

This was the largest group in this branch after `door.wall`, at 3 299
findings over 21 types, and almost all of it was the inspector's own fault,
not the generators'. The outline of a storey is walked round the ends of its
plan lines, and a tower draws thousands of lines whose ends share a few
hundred places; two points on top of each other stopped the walk from
stepping anywhere, so it ran out of its step budget and left a broken chain
that called rooms inside the building outside it. The walk now takes one
point per millimetre of place and says so if it does not come back to where
it started. Two faults of the generators were mended as well: a podium storey
is now as wide in the plan as it is built, and the cellar of a city block has
the retaining wall it always needed, so the rooms in it lie inside something.

## Forty-four grown castles

The sweep builds six castles of `castle-grown`. The job `plans` of the same CI
run builds 44, seeds 1 to 44, and they still fail these rules:

| Rule | Severity | Castles of 44 | What is wrong |
| --- | --- | --- | --- |
| `door.between` | FAULT | 16 | A door between two rooms stands 0.9 to 1.2 m from one of them, mostly between the screens passage and the buttery |
| `part.stands` | FAULT | 2 | Seeds 5 and 32 have an added column that floats 0.04 to 0.07 m over its floor |
| `room.reach`, `exit.connected` | FAULT | 1 | Seed 43 has a garderobe that no door leads to |
| `struct.beam` | rule | 4 | Seeds 11, 13, 18 and 32: one long wall on storey 1 in each hangs over a gap of 3.1 to 4.8 m in what bears below it, and carries 1.5 to 2.5 times what it may |
| `struct.floor`, `struct.roof` | rule | 1 | Seed 18: the floors over a stack of armouries rest on one side only and cannot be built as drawn |

Before the stair turrets were rebuilt only seed 13 failed a structural rule.
We do not know why the others fail. Seed 32 is new since the rows of arches
in wide rooms are open, and seed 13 went from 3 percent too much to 2.3 times
too much. Before that each arch was drawn as a whole wall that closed the
other arches, and the calculation took it for solid. We believe that this is
the cause for these two, but the calculation names only the wall that hangs,
not what is missing under it, so nobody has proven it.

The walls of the enceinte ran on through the rooms of towers and gatehouses.
They are now cut out where a room lies, and only the stretches that still
stand on storey 0 are taken to carry. That looks from 0.2 to 3.0 m over the
ground of the ward, so under a room that starts higher the wall still counts
whole. The example `inside` names the
masonry that stands inside rooms:
`cargo run --release -p vitruvian --example inside 1 25`. What it still finds
is mostly piers, and in some guard rooms and armouries a wall of the great
tower or a window.

Two limits of the calculation here. The thin stone linings that close a room
over a lower wall, and the ones that close a side its neighbour left open, are
not counted as bearing, and their weight is not counted either: about 20 kN a
metre for a wall 3 m high. And where a room rises above the masonry it leans
on, the plan still shows that masonry as its wall.

Of 6 030 rooms planned in these castles 5 596 are built. The other 434, one
in fourteen, are left out because no stair can reach them. Each castle says
how many in its fact "Castle rooms". The great tower is not the tallest
thing on the rock in 20 castles, and 4 lack one of the rooms a household
needs.

## Warnings and notes

These do not fail the sweep. They are real all the same, and the counts are
in the sweep output, `out/sweep-N.txt`, under the per-rule tally.

| Rule | Severity | Types | Findings | Where it mostly is |
| --- | --- | --- | --- | --- |
| `face.flicker` | note | 79 | 99 147 | Two level faces of different parts at one height: a floor laid on a deck, a roof on a wall top. Counted at up to 400 a building |
| `furnish.clash` | warn | 76 | 25 504 | Furniture cutting a wall or another piece, mostly by 0.1 to 0.4 m |
| `door.clear` | warn | 53 | 22 075 | A column, a pew or a fitting standing in the floor kept clear at a door |
| `stair.head` | warn | 52 | 1 355 | Headroom under a slab edge or a terrace over a flight |
| `wall.closed` | warn | 31 | 3 959 | A wall end on the outline of a storey with no other wall at it |
| `furnish.floor` | warn | 44 | 1 568 | A piece standing on neither floor nor furniture |
| `furnish.room` | warn | 24 | 1 076 | A piece inside the building but outside every room |
| `slab.bears` | note | 29 | 653 | A slab with nothing under its edges or middle. Reported only |
| `window.wall` | warn | 14 | 463 | A window with a room on both sides. `city-quarter` left this list: the wall of a wing that faces the court is cut where a bridge crosses it |
| `say.door` | warn | 10 | 454 | A door width recorded that is not the opening drawn. `dark-cathedral` 238 of it: two arches side by side read as one opening |
| `window.air` | warn | 23 | 1 030 | A window with a wall within 1.5 m in front of it |
| `room.area` | warn | 9 | 185 | An area recorded that is not the area of the corners. The interiors and `crag` write a measured area over a rectangle |
| `say.stair` | warn | 17 | 62 | A riser recorded that is a centimetre from the treads |
| `roof.over` | warn | 2 | 11 | `dark-citadel` 9, `dark-cathedral` 2: a room with open sky over most of it |
| `say.corridor` | warn | 5 | 7 | A corridor width recorded that is not the width between the corners |
| `say.height` | warn | 2 | 6 | `tower` and `tower-joined`: a storey height that is not the step to the storey above |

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
