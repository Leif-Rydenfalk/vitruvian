# The structure library

`core/src/frame.rs` and the four workshops behind it are the thing every
generator has to ask before it places anything. Where the answer is no, the
**plan** changes: a shorter span, a pier, a thicker wall, another roof. The
check is never changed to suit the drawing.

Before this existed, shapes were drawn first and checked afterwards, and a
building with no calculation at all still said "Meets all rules". Both of
those are now impossible: see *Three things a model may say* below.

## How a generator asks

Everything returns `Result<Build, Why>`.

```rust
use vitruvian::frame::*;

let mut ask = RoofAsk::new(9.0, 45.0);
ask.of = Stuff::Oak;
ask.tie_allowed = false;          // a hall open to the roof
match roof(&ask) {
    Ok(b) => {
        raise(m, &b, left, right, wall_head);   // real members, drawn
        wall_ask.thrust = b.thrust;             // and the wall must take the push
    }
    Err(w) => {
        // w.what     what fails
        // w.instead  what the plan has to become
        // w.got, w.limit, w.unit, w.source
        // w.line()   all of it in one sentence
    }
}
```

`Build` carries `what` (words a drawing can use), `parts` (the real members,
in a local frame where x runs along the span, y across it and z up from the
bearing), `depth`, `weight`, `thrust` (the sideways push at each bearing),
`bearing`, `spacing`, `used` (worst demand as a share of one), `cracks` (the
thrust line is outside the middle third, so joints open) and `source`.

`Why` never only says no. `instead` always names the change: *"bring the span
under 8.2 m, or put a wall or a beam under it at that spacing"*.

## What is in it

| workshop | what it answers |
| --- | --- |
| `sizing.rs` | materials and their numbers, the checks every piece goes through, the stock a yard keeps, the longest single piece obtainable, live loads, snow |
| `stonework.rs` | wall thickness from height, load, eccentricity and slenderness; walls that step in per storey; buttresses; openings with their piers, lintels, relieving and segmental arches and reveals; rubble and ashlar castle walls; round towers; arches, barrel vaults and domes by thrust line; arcades; spiral and straight stone stairs; chimneys; retaining walls and terraces |
| `woodwork.rs` | timber floors with joists, trimmers round stairs and hearths, principal beams and braced posts; roof carpentry by span, from a couple to a hammerbeam; conical and pyramidal tower roofs with their eaves ring; purlins, eaves and wind bracing; glulam arches |
| `steelwork.rs` | reinforced concrete slabs, beams, columns, walls and cores; steel beams and columns; composite floors; long span trusses; cantilevers with the back span that holds them down |
| `groundwork.rs` | strip, pad and stepped footings by soil; rafts; piles; and whether the building has a lateral system at all, against wind and earthquake, including the twist of a lopsided plan |

## The rules that change a drawing most

1. **An untied roof pushes the walls out, and a collar does not stop it.**
   Only a tie at the feet does. `Couple`, `Collar`, `Scissor`, `ArchBrace`
   and `Hammerbeam` all come back with `thrust` above zero; `CrownPost`,
   `KingPost` and `QueenPost` come back with zero. The wall under a thrusting
   roof has to be asked again with that thrust in it, and it usually gets
   thicker or gets buttresses.
2. **A square hole punched in a thick wall is the most cartoon-like thing in
   a drawing.** An opening needs a pier beside it that carries half of each
   opening either side, a lintel that stone can actually span (about 1.8 m in
   a 600 mm wall, not 12 m), a relieving arch over anything wider than a
   metre, and a reveal a quarter of the wall deep.
3. **The numbers can work and the timber still not exist.** A 15.6 m rafter
   passes every stress check and cannot be got out of an oak. The library
   refuses single pieces longer than about 10 m in oak, 13 m in sawn
   softwood, 18 m in rolled steel.
4. **A cantilever lifts its far support.** The back span has to hold it down
   with nine tenths of its dead load, and the library works the length out
   rather than assuming the usual one and a half times.
5. **Masonry cracks, and that is not a failure.** See the next section.

## Middle third, or inside the stone

Two different conditions are in use and the library keeps them apart.

* **Rankine's middle third.** The thrust line stays within t/6 of the
  middle, so no joint opens anywhere. This is what an elastic section wants.
* **Heyman's condition.** The thrust line stays inside the masonry, within
  t/2. By the safe theorem of *The stone skeleton* (1966), if any line of
  thrust fits inside the structure, it stands.

Almost every great masonry building fails the first and keeps the second.
The Pantheon's drum is cracked. St Peter's needed chains. Heyman's whole
point is that this is how masonry works.

So: **arches, vaults, domes, buttresses, castle walls and arcades are refused
when the thrust line leaves the stone, and marked `cracks: true` when it
leaves the middle third.** Walls follow EN 1996-1-1 section 6.1.2.2 instead,
which allows the thrust up to 0.45 of the thickness off the middle and simply
takes the load on what is left; the middle third still marks where the bed
joints open.

## Where the numbers come from

Every limit names its source, and where a value is remembered rather than
read, the source line says so and the word *estimated* appears in it.
Nothing here is invented and then given a clause number.

| subject | source |
| --- | --- |
| concrete slabs, beams, columns, walls, shear | ACI 318-19 tables 7.3.1.1, 9.3.1.1, 21.2.2, sections 11.5.3.1, 22.2, 22.4.2, 22.5, equation 5.3.1b |
| steel beams and columns | AISC 360 chapters D, E and F, section B3.2; W shapes from the AISC Steel Construction Manual part 1 |
| sawn softwood | Hem-Fir No. 2, NDS Supplement table 4A, and the NDS column formula of section 3.7.1 |
| oak and glulam | EN 338 class D30 and EN 14080 GL24h, with kmod 0.8 and the material factors of EN 1995-1-1 table 2.3 — class values remembered, so **estimated** |
| timber bending, shear, deflection | EN 1995-1-1 sections 6.1.6 and 6.1.7, table 7.2; IBC table 1604.3 |
| masonry walls | EN 1996-1-1 sections 5.5.1.2, 5.5.1.4 and 6.1.2.2, annex G (form of the annex remembered, so **estimated**); TMS 402 / ACI 530 allowable stress as set out in Brick Industry Association Technical Note 42 |
| masonry working stresses in lime mortar | **ours, estimated** — 0.7 MPa brick in lime, 2.0 MPa ashlar, 0.5 MPa rubble, 0.8 MPa in bending for a stone lintel or a cantilevered step. No standard was read for any of these. |
| arches, vaults, domes | Heyman, *The stone skeleton* (1966), *The masonry arch* (1982), *On shell solutions for masonry domes* (1967): t/R of 0.1075 for a semicircular arch after Couplet 1730, 0.042 for a hemispherical dome, hoop tension below 51.8 degrees from the crown |
| dome thrust | the lune taken as an independent arch, giving half gamma t R per metre of the base ring. An upper bound, because the shell above the crack still carries hoop compression. **Ours, estimated** |
| earth pressure, retaining walls | Rankine's active pressure; overturning at a factor of 2, sliding at 1.5 with a friction of 0.5, as the masonry handbooks ask |
| ground bearing | IBC 2021 table 1806.2 presumptive values; frost depth from section 1809.5, with the local depths **estimated** |
| piles | end bearing at three times the presumptive value plus shaft friction, at a factor of safety of 2.5 — **ours, estimated** |
| wind | ASCE 7-16 chapter 27, through the same routine the rest of the program uses; NYC Building Code 2022 equation 16-19 for overturning |
| earthquake | ASCE 7-16 section 12.8, the equivalent lateral force method, with New York map values on site class D; torsional irregularity after section 12.8.4.3 |
| snow and live loads | EN 1991-1-3 section 5.2 and table 5.2; EN 1991-1-1 table 6.2 |
| stairs | IBC 2021 sections 1011.5.2 and 1011.10 |
| chimneys | Approved Document J of the Building Regulations of England and Wales; IBC 2021 section 2113.9 — both **remembered, estimated** |
| roof carpentry spans | Cecil Hewett, *English Historic Carpentry* (1980); L. F. Salzman, *Building in England down to 1540* (1952) — ranges **remembered, estimated**; the sizing itself is what decides |
| longest single piece of timber or steel | **ours, estimated**, after the carpentry literature and the practice of timber yards and rolling mills |

## What this library does NOT cover

It is a first sizing for a design study. It does not replace a structural
engineer. It knows nothing about:

fire, and everything that follows from it; the detailing of reinforcement
(laps, anchorage, bar spacing, cover beyond a flat allowance, punching shear
at a flat slab column head); connections in steel, of any kind; joints in
timber except the pegged mortice and tenon and plain bearing; lateral
torsional buckling of a beam whose top nothing holds; second order effects;
progressive collapse, blast and impact; fatigue and whether a floor feels
lively underfoot; settlement, consolidation, heave, groundwater, slopes that
slide; any dynamic analysis of an earthquake; creep and shrinkage beyond the
flat factors in the codes; durability, damp, frost and time; temperature and
movement joints; the national annex of any one country; and buildability
beyond the length of a single piece — whether a crane reaches, whether the
piece fits on a lorry, and whether anybody still knows how to cut the joint.

## Three things a model may say

Every model now carries a fact **Structure verdict** with exactly one of:

* `Calculated and stands: N places measured, every one inside its limit`
* `Calculated and fails: wall in 3 of 44 places, worst 1.8 times its limit. Where: ...`
* `Not calculated, therefore a picture and not a building: <why>`

and the **Status** text follows from it. `Meets all ... rules` is written only
in the first case. The third case reads *"A picture, not a building: the
structure was not calculated (...), so nothing here is known to stand."*
The viewer's stamp says `a picture, not calculated`.

When this was first switched on, over 134 types at two seeds each:

| verdict | builds |
| --- | --- |
| calculated and stands | 87 |
| calculated and fails | 1 (modern-villa, struct.path) |
| not calculated, a picture | 180 |

Two thirds of the catalogue had never been calculated at all, because those
generators register no rooms, so `bones::stand` had nothing to load. Every
one of them had been saying "Meets all N rules". The list is in
`cargo run --release -p vitruvian --example verdicts`.

## Proof

`core/tests/frame.rs` holds three kinds of test.

1. **Twenty six hand calculated examples.** Each works the number out in the
   test itself, from the published formula or the published table, and the
   library has to agree: bending w L²/8, deflection 5 w L⁴/384 E I, shear at
   1.5 times the mean in a rectangle, arch thrust W L²/8r, the middle third,
   Heyman's 0.1075 R and 0.042 R, the ACI least depths and load factors and
   column and wall strengths, Euler and the AISC 0.658 rule, the NDS column
   formula, the EN 1996 slenderness limit of 27, Rankine's Ka, the IBC
   presumptive soil values, the EN 1991 snow shape factor and live loads, a
   cantilever counted twice, the IBC riser and tread, the 4.5 to 1 chimney,
   the truss chord force M/d, and the weakness of a pegged joint.
2. **Fifteen bad examples that must be refused**, each one a thing that gets
   drawn all the time: a 20 m cone roof on timber, six storeys of one brick
   wall, a 9 m timber joist, a flat 12 m stone lintel, a dome on a thin drum,
   a tower with no lateral system, a tower whose stiffness is all on one
   side, a segmental arch flatter than an eighth, a cantilever that lifts its
   own support, anything founded on peat, a 6 m stone spiral stair, a 40 m
   timber hall, an 8 m rubble retaining wall, a glulam arch that is too flat,
   and windows so wide that no pier is left between them.
3. **Fifteen real measured buildings**, laid beside what the library gives
   for the same job. More than fifteen percent off needs a reason written
   into the table, or the test fails.

### Real against ours

The measured figures below are from the published literature on each
building. They are remembered rather than read off a survey, so **every one
of them is an estimate** and is here to be argued with and corrected.

| building | what | real | ours | off | note |
| --- | --- | --- | --- | --- | --- |
| White Tower, London, c. 1078 | wall thickness at the base | 4.6 m | *see run* | | |
| Hedingham keep, c. 1140 | wall thickness | 3.3 m | *see run* | | |
| Hedingham hall arch | span | 8.5 m | 8.5 m | 0 | the widest Norman arch in England; the library builds it |
| Bodiam curtain, 1385 | wall thickness | 2.0 m | *see run* | | |
| Bodiam drum tower | wall thickness | 1.8 m | *see run* | | a castle tower is thick against the sap and the mine, not against the weight |
| Westminster Hall, 1393 | longest single oak timber | 7.9 m | 10.0 m | | ours is the longest a yard could get, not the longest in that roof |
| Pantheon, Rome, c. 126 | drum thickness under the dome | 6.0 m | *see run* | | |
| Florence dome, 1436 | shell thickness | 2.0 m | 0.88 m | | Heyman's least thickness is for a single hemispherical shell; Florence is pointed and double with ribs between |
| Georgian terrace, c. 1780 | wall at the ground storey | 337 mm | *see run* | | |
| Georgian terrace floor | joist depth over 4.6 m | 225 mm | *see run* | | |
| Swedish timber house | floor beam depth over 5 m | 200 mm | *see run* | | ours is sized at L/300, stricter than the house was built to |
| Villa Savoye, 1931 | piloti diameter | 280 mm | *see run* | | ours is square and by ACI; the real one is round and by a French code of 1930 |
| Farnsworth House, 1951 | floor beam depth | 380 mm | *see run* | | |
| Fallingwater, 1937 | reach of the cantilever | 4.6 m | 4.6 m | 0 | the library builds it, with its 5.5 m back span |
| Seagram Building, 1958 | floor depth over an 8.5 m bay | 750 mm | *see run* | | |

The live table is printed by
`cargo test --release -p vitruvian --test frame -- --nocapture`, under
`real_buildings_against_ours`. Where a row is more than fifteen percent off
with no reason beside it, that test fails, so the table cannot quietly drift.
