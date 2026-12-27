# Design rules, and how they merge

Leif, 2026-12-25: "what are rules we care about? design rules and architecture rules. how to make something beautiful, and different designs have their own rules, and we can merge these design rules to create something new. that's the concept."

A design is not a shape. It is a book of rules. The same engine reads any book and builds from it. Two books merged give a third design that nobody drew.

## Four layers

| Layer | Question | When two books disagree |
|---|---|---|
| 1. Nature | Does it stand, does it drain, does the rider survive? | Never bent. The stricter one holds. |
| 2. Law and safety | Can people get out, not fall, not drown? | Never bent. The stricter one holds. |
| 3. Use | Can one find the way, see the child, change clothes, sit, eat? | Both needs are met, by more space if need be. |
| 4. Design | Is it beautiful, and is it itself? | This is what merges. |

Layers 1 to 3 decide what is allowed. Layer 4 decides what is chosen. Random numbers only choose among what is left.

## What makes it beautiful, in any design

Each of these can be measured on the finished model.

1. **One thing leads.** One main space or object is clearly the largest: at least 1.6 times the next one. Everything else answers to it.
2. **Three sizes.** Large, middle and small forms, each about a third to a fifth of the one before. A place with only large forms feels empty, with only small ones it feels like noise.
3. **A line that ties it together.** One continuous line (a shore, a path, a wall, a rib) touches most of the parts.
4. **Rhythm, and one break in it.** Things repeat at an even step, and the step is broken once, at the thing that leads.
5. **Few materials, unequal shares.** About 60, 30 and 10 percent. The strongest colour gets the smallest share and marks what one can do there.
6. **Closed and open.** From a low, dim entrance into the high, bright main space. The ceiling at least doubles.
7. **A back and a view.** Seats have something solid behind them and the water in front.
8. **Edges are alive.** Benches, steps, plants and doors along the edge, nothing blank for more than 8 m.
9. **Always something half hidden.** From any place one sees the main thing and the beginning of the next one, never all at once.
10. **It says how it stands.** The structure can be read: ribs, trusses, masts, not hidden behind a flat ceiling.
11. **The hand and the eye.** Within 3 m of a person there is detail smaller than 10 cm.
12. **Variation inside one family.** Parts of one kind share a rule and differ in size and turn, so that no two are the same and all belong together.

## The first books, read from Leif's pictures

Numbers marked ~ are read off the picture and are estimates. The sizes below that have a source were
looked up on 25 December 2026 and are now in `core/src/parkbook.rs` with that source written out, rule
by rule. Everything else is still an estimate and says so in the code.

### What was checked, and what was not

| Number | What was found | Source |
|---|---|---|
| The hall of the Lagoon dome | 360 m long, 210 m wide, 107 m high, about 66,000 m2 of floor | Wikipedia, Tropical Islands Resort, and the resort's own pages, read 25 December 2026 |
| Its water | lagoon about 1,200 m2; the sea about 4,400 m2 and 140 m long | the same. Together that is about 8.5 percent of the floor, which is why the book asks for 9 to 16 percent and not a third |
| Slope of a pool floor in shallow water | at most 1 in 12 | ISPSC 2024 section 611.3, read at up.codes (Utah ISPSC 2024, chapter 6): "In water depths of less than 5 feet (1524 mm), the floor slope shall be not greater than 1 unit vertical in 12 units horizontal". Chapter 4 gives 1 in 12 for a class B pool and 1 in 10 for a class C pool |
| Deck round the water | at least 4 ft wide | 77 Illinois Administrative Code 820, as quoted in public pool design checklists. The ISPSC does not set this width, and the Illinois text itself was not read |
| People in a water hall | pool 50 sq ft a person, pool deck 15 sq ft a person | IBC 2021 table 1004.5, as the state adoptions quote it (WAC 51-50-1004; the Utah fire marshal's table). The ICC text itself was not read. An earlier guess of 30 sq ft for the deck was wrong |
| Water a bather may have | 3 m2 | HSE HSG179 paragraph 203, as quoted by Sport England, Swimming Pools Design Guidance Note 2013 rev 004. This is an operating figure, not an egress figure, and the two must not be mixed |
| Clear height over water | 3.5 m under a flat roof, 4.5 to 6.0 m under a shaped one | Sport England, Swimming Pools Design Guidance Note 2013 rev 004 |
| Step between the great arches, the winding of the path, the fan of a wave pool, the size of the tile, the ankle depth of a children's water, every size of the Saga ship, the Harbour under glass, the Beach bowl and the Tiled dream | nothing published was found | read off the pictures; estimates, and marked as estimates in the code |

### Lagoon dome
Pictures 1 and 4: a tropical bath in a former airship hangar. The hall is 360 by 210 by 107 m.
- One huge clear hall. Arched steel trusses at an even step, with light membrane between them; the end is a dome of ribs that meet in one point.
- The shore is one long bow. Water on one side, land in bands that follow the same bow: shallow edge, sand, loungers in 5 to 8 rows, a raised path, plants.
- Behind the water stands a straight, painted sky wall, lit from below. It hides the end of the water.
- An island in the lagoon, off centre, reached by a wooden bridge.
- A planted hill in the middle of the hall. The path winds so tightly that the walk is ~5 times the straight way.
- Two small, free shaped warm pools on the far side of the planting, so that one meets them late.
- Shares: beach and land more than water; the building is quiet and nearly white, the colour is in the water and the people.

### Saga ship
Picture 2: a children's water hall round a Viking ship.
- One figure leads: a ship, and it is the play structure itself. Decks, nets, stairs and slides are its parts.
- Water is ankle deep and flat, with a free, round edge, and a wooden kerb that one can sit on.
- Many small things to touch stand alone in the water, 3 to 5 m apart: a mushroom, jets, tipping cups, sprays. Each has its own strong colour.
- Way up: wide steps, then deck, then bridge, then a rock with a second deck. Several short slides of different heights come down from the same decks.
- Walls are a painted landscape that carries on the real rocks and trees in front of it.
- No daylight: warm light on wood and rock, blue light on the walls.
- Low rocks and real trees hide railings, columns and doors.

### Harbour under glass
Picture 3: a pirate ship in a daylight hall.
- A plain white steel hall: columns on a grid, sloping glass roof, everything visible.
- The building is white, so the slide may be bright red. One closed tube leaves its tower, sweeps through the whole hall between the columns and is seen from everywhere.
- Play objects are sculptures standing in the water, bigger than a person and smaller than a house: ship, wave with a stair and a slide, treasure chest.
- Barrels, ropes and signs hang on the structure at head height and above.
- The deck around is quiet and has a fence of rope and posts.

### Beach bowl
Picture 5: a wave pool with a sand coloured beach.
- The wave pool opens like a fan: narrow and deep at the machine, ~3 times as wide at the beach.
- The floor rises without a step until it is dry land, in sand colour.
- Rock terraces close the back; a bowl or half pipe slide stands over them as the crown.
- Tubes in two colours change colour at every second joint and coil at the side, never in front of the water.
- Palms at an uneven step along the kerb.

### Tiled dream
Picture 6: a flooded, tiled passage that opens to a fairground.
- One small, plain tile covers everything: walls, floor, steps. Rounded inner corners.
- A narrow passage (~3 m) opens suddenly into a wide room. What waits there is strongly coloured and only half seen.
- Water is the floor. One walks down steps into it, along a steel rail.
- Two colours only: pale green against pink light. Round lamps in the ceiling at an even step.
- No furniture, no signs. The strangeness comes from repetition and from what is left out.

## How books merge

A rule in a book has: what it measures, the range it wants, how much the design depends on it (0 to 1), and where else it could be met.

1. **Layers 1 to 3 are joined**, not mixed. The stricter always holds.
2. **Every design has a heart**: two or three rules without which it is no longer itself. The bow of the shore; the ship as structure; the single tile. When books merge, the hearts of both are kept, or the merge is refused and says why.
3. **One leads.** The book with the most weight chooses the main space and the structure. The other chooses what happens inside, at the edges, or in one part.
4. **Numbers meet in between** by weight, where a value in between makes sense: step of the ribs, share of water, size of tile, light, winding of the path.
5. **Choices are never averaged.** Half a dome and half a flat roof is no roof. One side wins there, and the other gets another place.
6. **The change is gradual.** Across the building the weight goes from one book to the other over at least three bays, and a rule switches on where its weight passes a half.
7. **Shared rules get stronger.** What both books want (a bow shaped shore, a rising floor) becomes the thread through the new design.
8. **Then the twelve rules of beauty are measured again**, because a sum of two good things need not be good. If one leads no longer, the weaker one shrinks.

Example: *Lagoon dome* 60, *Tiled dream* 40. The dome, the bow of the shore and the hill stay. All built surfaces become one small tile with round corners. The way in is a flooded, low, green passage, and the dome opens at its end. The sky wall glows pink. Loungers stand on tiled steps that run down into the water. Nobody drew it, and every rule in it has a reason.

## Variation

Within one book the ranges, the site and the random numbers give endless designs of one family. Merging gives new families: 5 books give 10 pairs, 50 books give 1,225 pairs and 19,600 triples, each at any mix. A design counts as different only if its plan, section or structure differs, not its colours.
