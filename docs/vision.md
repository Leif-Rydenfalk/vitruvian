# The vision

This is what Vitruvian is for, in the words of Leif Rydenfalk, who started it.
Here it is said plainly. His own words are kept in
[LEIF-SAYS.md](../LEIF-SAYS.md), because that is where the rules come from.

## What it says

1. **One generator for all architecture.** Inside, outside, houses, villas,
   towers, castles, cities, and buildings that nobody has thought of yet.
2. **Rules make the design.** People do not draw variants. They write rules,
   and the rules give the building. A rule has a reason and a source.
3. **Layout is variety. Colour is not.** Two buildings differ if you walk
   through them differently. Another colour on the same plan is the same
   building.
4. **Ideas shift and twist into each other.** Any two ideas can be mixed, by a
   part of each, storey by storey or room by room.
5. **A building may grow.** One storey at one end and ten at the other, wider
   and wider, like a staircase. A room of a villa becomes a bridge, the bridge
   becomes a skyscraper, and the skyscraper becomes a castle. It stays one
   building: one structure, one set of floors, one way through.
6. **It must stand, and it must make sense.** The laws of building and of
   engineering hold everywhere along the way. And somebody would really build
   it: the drive leads from the street to the garage, the kitchen is near the
   car, no way through the house is a hike.
7. **Dreams are rules too.** The pictures that we love (white cities on
   terraces, gates in the mountain, colonnades above the clouds, rooms in a
   cave with one great window) can be read as rules, and then built in endless
   ways.
8. **Start with the smallest part.** A swing, a wall, a step of a stair has its
   rules. Parts make a room, rooms a storey, storeys a building, buildings a
   park or a city. No part is a copy: every swing and every wall is new.
9. **Then stretch it.** Take the same rules and go to the edge: huge palaces,
   water parks for thousands, towers that grow out of villas. Still possible
   to build, still safe to be in, only bigger.
10. **Rooms have a shape in three dimensions.** They rise through storeys, look
   down into each other, open into each other, and have ceilings and floors
   of their own form.
11. **Billions of designs, each one right.** The number is easy. The hard part
   is that every one of them is good.

## How a wish becomes a rule

| Force | What it does | Example |
|---|---|---|
| Law | A plan that breaks it is thrown away | Two rooms never share floor |
| Test | Somebody who would live there asks it. It is graded, it steers the choice, and it is reported | The drive leads from the street to the garage |
| Need | The plan is drawn so that it holds | A hallway is at least 0.914 m wide |
| Wish | It gives points, and the best plan is built | The living room looks at the garden |

When something looks wrong in a picture, the answer is never to repair that
one building. The answer is a new rule, which then holds for all of them.

## How the rules are written in code

1. **Grammar.** A design is described by moves: small choices, each with a few
   options, that may be combined freely (`moves`, in `parti.rs`), or by a
   sentence of parts, such as `villa*5,bridge*4,tower*5:30,castle*8`
   (`grow.rs`). A seed or a person writes the sentence.
2. **Plan.** The moves become rooms with walls, doors and storeys. A search
   draws many plans, throws away those that break a law, gives points for the
   tests and wishes, and keeps the best.
3. **Building.** The plan is raised to walls, floors, columns, stairs, windows
   and roofs. A style is a row of numbers and materials, and that is why two
   styles can be mixed.
4. **Structure.** Every column and wall is calculated with the load above it.
   What is too weak is made stronger, and the building is drawn again.
5. **Measuring.** `m.check("corridor.width", measured, limit, ...)` compares
   the drawn building with the rule. The table in `rules.rs` holds each rule
   with its source, or says that it is only our own.
6. **Inspection.** A program that knows nothing of how the building was made
   walks through it and looks for faults.
7. **Many seeds.** The tests run over hundreds of random designs. A fault in
   one of them becomes a new rule or a better drawing.

What passes is still a concept. An engineer, an architect and the authority
have the last word on a real building.

## His own words

They stand word for word in [LEIF-SAYS.md](../LEIF-SAYS.md).
