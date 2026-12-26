# An inside without an outside

`kind=within` starts in a hallway. Every door leads on, and what is behind it
is decided when the door is asked for. The code is in `core/src/within.rs`.

## A space is three functions

- how far a point lies inside the walls
- how high the floor is there
- how high the ceiling is there

Walls, floors, pools, bowls, galleries, vaults and the light are all read from
these three. That is why a space can have any plan. Fourteen sorts of plan are
drawn from now: box, wings, stone, wedge, bent way, spiral, crescent, drop,
star, cells, shards, ring, stairway of boxes, comb. Some have a block standing
in the middle.

## How it grows

1. A door asks for a space. After a narrow way comes a hall, after a hall
   comes a narrow way, more often than not. The same kind never follows itself.
2. The new space is turned so that its door meets the door it came from. It
   has to keep half a metre of wall to every other space, over, under and
   beside it. If it cannot, a smaller one or another kind is tried.
3. Walls that come to lie close to each other get a door, so that there are
   ways round.
4. A door that leads nowhere is never built.
5. Stairs to the street are added where the way out is longest, until every
   corner is within 76.2 m of one or no more fit. Each has its shaft free up
   to the street.

## The kinds

Hallway, stair, slideway (a water slide and steps side by side in a winding
tunnel), pool rooms, flooded hall, wood under lamps, hall of columns, slide
hall, court with galleries, room from childhood, village of houses, skate
park, sunken hall, grotto, library, winter garden, arena, exit stair.

## Light

Each space has a net of points in the air. At every point the light of the
lamps that can be seen from there is added up for six directions. The floor,
the walls and the ceiling throw it back twice, and every door is a lamp to the
room behind it. The result is written to each corner of each triangle.

## Sliders

All dials are in `WITHIN` in `core/src/dials.rs`: how many spaces, how large
and high, how often each kind comes, how much water, how many slides, how
bright and how warm the light is, and more.

## One park engine for every hall

`core/src/aqua.rs` fills a hall of any outline with a whole water park. The
arched hall (`water-hall`), the outdoor parks (`water-park`) and the park rooms
of an inside (`within`) are all filled by it. A hall hands over only:

- how far a point lies inside the walls, and how high the ceiling is there,
- where the doors are,
- how high the galleries lie and how wide they are,
- what already stands on the floor.

Then, each step in the space that the steps before it have left:

1. Banks along the walls are kept free, for slides to come out on. A river
   along the walls gives way if it would take more than half of them.
2. One theme leads: a lagoon, a garden with a river, pools to play in, slide
   towers, a river round the hall, a fair, a mountain or many small parts.
3. Terraces, hanging paths, towers and rides are set down.
4. Every tower deck, terrace edge and gallery is a place where a slide may
   start. A line is searched from there past everything that stands, and it
   may join another slide. It is kept only if a light and a heavy rider get
   through it within the limits.
5. Guards, plants, huts and furniture fill the rest.

If a park still breaks a measured rule it is drawn again, up to three times,
and the one with the fewest breaks is kept. The fact "Drawn again" says so.

## What it does not do yet

- The structure is not calculated. Walls, slabs and beams are drawn, but no
  span or section has been checked here. The masts of the slides are sized.
- Ventilation is not drawn.
- The number of people is not limited by the size of each way out.
- It is not a statement that any of it meets a code. The rules that are
  measured, and the ones that fail, are listed with each design.
