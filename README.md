# Vitruvian

An engine that designs architecture. It works out the rooms, doors, stairs and lifts of a building, then its form, structure, skin, roof, garden and street, and it measures the result against sourced architectural rules. Nothing in it is a stored model: every house, tower and city comes from rules and a seed.

**[Open it in the browser](https://leif-rydenfalk.github.io/vitruvian/)**, or [let your AI system use it](https://ce-net.com/vitruvian/mcp)

![Eight towers that the engine designed: curling, twisting, braided and joined](docs/towers.jpg)

![Nine houses that the engine designed](docs/houses.jpg)

## Merging rules, not buildings

A castle can be put next to a villa, or on top of it. This engine can also merge the **rules** of a castle with the rules of a villa, and then build what the merged rules ask for.

A type is written as a [book of rules](core/src/book.rs): a list of wishes, each with a range, a strength and a reason. A castle wants almost no glass near the ground, because nobody should climb in. A villa wants a lot of it, because the garden should come in. When books are merged, each wish ends in one of these ways:

| | What happens | Castle with a modern villa |
|---|---|---|
| Agree | One value satisfies both | A closed court: a ward to defend, and a sheltered terrace |
| Add | Only one type has the wish | Four towers, which also hold the exit stairs |
| Move | The stronger wish keeps the place, and the other is met elsewhere | Flat garden roofs win, and the steep roofs move to the towers |
| Meet | A value in between, by strength | The top storey reaches out 1.6 m, between a battlement and a cantilever |
| One room | Rooms with the same purpose become one | The great hall and the salon, the armoury and the garage |
| Law | The building code has the last word | The floor is at most 0.7 m up, so that one ramp can reach it |

[The builder](core/src/blend.rs) reads only the merged values. It has no code for a castle or a villa. There are books for a house, castle, villa, school, monastery and hospital, and a test merges every pair. Each book has a weight, and so has each chapter of it: `kind=merged parts=castle,villa~make*4~light*3` is a castle in its plan and form, with the villa's materials and glass.

The books are my own reading of these types, not a standard. Hybrid shape grammars are [earlier work on the same idea](https://vbn.aau.dk/en/publications/shape-grammars-for-innovative-hybrid-typological-design).

## What merging can mean

Rules can meet in more than one way, and each gives another building.

| Way | What happens | Try |
|---|---|---|
| Rules | Every wish of every book is argued out, then one building is made | [Castle and villa](https://leif-rydenfalk.github.io/vitruvian/#kind=merged&seed=3&parts=castle*1,villa*1~make*4~light*3) |
| Outside and inside | One book decides the form, another the rooms | [A castle outside, a school inside](https://leif-rydenfalk.github.io/vitruvian/#kind=merged&seed=4&parts=castle*4~plan*0.02,school*0.2~plan*60) |
| Together | The numbers of two forms are blended everywhere | [Two real towers](https://leif-rydenfalk.github.io/vitruvian/#kind=art-tower&seed=4&parts=gherkin,turning-torso&moves=together) |
| Rise | One turns into the other on the way up | [The same two](https://leif-rydenfalk.github.io/vitruvian/#kind=art-tower&seed=4&parts=gherkin,turning-torso&moves=rise) |
| Sides, strands, patches | They share the skin: half each, wound together, or grown in patches | [Strands](https://leif-rydenfalk.github.io/vitruvian/#kind=art-tower&seed=4&parts=great-wave,arabesque&moves=strands) |
| Around | One becomes a skeleton around the other | [Around](https://leif-rydenfalk.github.io/vitruvian/#kind=art-tower&seed=4&parts=absolute-world,rose-window&moves=around) |
| Graft | One grows out of the other | [Graft](https://leif-rydenfalk.github.io/vitruvian/#kind=art-tower&seed=4&parts=starry-night,bones&moves=graft) |
| Inside, settled | Two styles argue over the walls, the ceiling, the timber and the carving of one room | [Gothic and high tech](https://leif-rydenfalk.github.io/vitruvian/#kind=room-merge&seed=3&parts=as-gothic*1,as-hightech*1&moves=in-library,settle) |
| Inside, filled | The room of one style, the furniture of another | [A Gothic hall lived in today](https://leif-rydenfalk.github.io/vitruvian/#kind=room-merge&seed=3&parts=as-gothic*1,as-minimal*1&moves=in-living,fill) |
| Fusion | Whole buildings are set into and onto each other, and share stairs and exits | [Fusion](https://leif-rydenfalk.github.io/vitruvian/#kind=fusion&seed=7) |

A whole city block works the same way. [Utopia in Umeå](https://leif-rydenfalk.github.io/vitruvian/#kind=city-quarter&seed=1&moves=like:utopia-umea) is one recipe of a type that lays out a mall, shops, offices, homes and a hotel, and checks them against thirteen Swedish rules. Its outline, history and architects come from public sources; the inside of the mall, the shop plans and the heights are assumptions.

[Books of art](core/src/art.rs) hold the rules of twelve works and movements as wishes about form: how deep a wave is, how much it turns, how pointed an arch, how the ribs cross. No picture is copied. A [whole town](https://leif-rydenfalk.github.io/vitruvian/#kind=art-town&seed=1) can be grown from them, with towers, cafés, a railway and a glass dome. In the town, the cafés and the tallest tower have every room planned; the other buildings have skins and floors.

[Real buildings beside the rules](https://leif-rydenfalk.github.io/vitruvian/pairs/) compares over a hundred photos with what the engine makes, and shows the merges.

## Tested on real land

[`data/`](data) holds the outlines, zoning districts and street widths of 9,654 real lots in 18 parts of New York City, from the city's public MapPLUTO data, without owners. The engine designs a new residential building for each lot and measures the finished geometry against the lot lines, yards, height, setback, coverage, floor area and number of homes in the zoning text, and against the exit and room rules.

| Result on 23 December 2026 | Lots |
|---|---|
| A building that passes every check | 7,648 |
| No building: the yards leave too little width or depth for the engine's plans | 1,429 |
| No building: too little floor area or coverage is allowed for the engine's plans | 341 |
| No building: no street side in the data, or a district whose rules are not in the engine | 186 |
| A building that breaks a check, mostly the rear yard | 50 |

That is about 149,000 homes and 4.3 million measurements. Run it with `node scripts/land.mjs`.

It leaves out special districts, split zones, historic districts, parking, shops, bonuses and structure. It is a test of the engine and not advice about any of these lots.

## What it does

- **Towers**: [100 design moves](docs/moves.md) in seven families, from trefoil plans and spiral canyons to braided towers and honeycomb skins. They combine into **5,486,745,600 numbered designs**. Type a number to get that tower.
- **Houses**: 76 moves in ten families, with wave, vault, butterfly, folded and shell roofs that fit any floor plan. They combine into **262,440,000 numbered designs**.
- **Estates**: a planned villa with guest houses, pool, gates, walls or fences, paths, gardens, courts and energy or water systems. Eight families of grounds combine with every house into **about 800 trillion numbered designs**.
- **Fusions**: one building out of many traditions. A tower keeps its core, lifts, stairs and rooms while its walls change as they rise, from Roman arcades to glass to pagoda eaves. Any other type can be planted on the roof, on a deck in the sky or at the foot, for example `castle@sky,temple-ionic@roof`. There are 14 kinds of wall, 8 feet, 9 tops and 8 kinds of company, on top of every tower design.
- **Merged rules**: one building from the rules of several types, as described above.
- **Castle and cliff villa**: a castle, a mountain villa and a curved cliff house grown into one rock, with a road, bridges and waterfalls. The castle and both villas have rooms, doors, stairs and exits.
- **Interiors**: halls, atriums, libraries, stations, chapels and living rooms, from eight families of moves. You start inside.
- **Composed scenes**: any parts together on shared streets, from a recipe such as `estate*2,tower-twist:5,house/thatch+chalk`. Each part is a full design of its own, cut to its lot.
- **Megastructures**: suspension, arch and garden bridges, joined skyscrapers, arcologies, a space elevator, orbital stations, and bases on the Moon and Mars.
- **[100 recreations](core/src/examples.rs)** of famous ideas as recipes, which can be crossed with each other.
- **Real plans**: you ask for bedrooms, bathrooms, extra rooms, an outline, a structure and a climate. The engine searches for a plan with daylight in every living room, sensible doors and no bedroom that you have to walk through. You can furnish, cut and walk through the result.
- **Cities**: a Shenzhen district with viaducts, traffic lights, footbridges, urban villages and parks. There are also villages, a walled town and a modern city.
- **Other types**: apartments, offices, hotels, schools, hospitals, medieval, Roman and Chinese houses, temples, a cathedral, castles, yurts, domes and a stadium. Seven types come in any of 20 historical styles.
- **Rules**: [rules with their sources](docs/rules.md), measured on the finished model. A few are marked as conventions, because I found no primary source.
- **A second opinion**: [the inspector](docs/inspect.md) does not trust the generator. It reads the finished model alone and measures the plan, the solid and every number the generator reported about itself, with a place and a size for each finding: `vitruvian inspect house seed=1`. What it still finds is listed, by name and count, in [known faults](docs/known-faults.md).
- **Living**: a simulated day in a house. People sleep, cook, work and swim, and walk between rooms through the doors and stairs of the plan. Their habits are assumed.
- **Ideas**: a wall of variations that keeps whatever you have fixed.
- **Photo mode**: when the view rests, a path tracer renders it with real light. It needs a browser with WebGPU.
- **Exports**: IFC 4 with rooms and areas, DXF, gbXML, CityJSON, USD, STL, OBJ, GLB, SVG plans, room and quantity schedules, and a report with every rule to print. Revit opens IFC and AutoCAD opens DXF. RVT, DWG and SKP are closed formats, so it doesn't write them.
- **Repeatable**: the same request always gives the same geometry.

![A generated district after Shenzhen](docs/shenzhen.jpg)

![A generated floor plan](docs/plan.jpg)

## How it is built

| Part | Language | Job |
|---|---|---|
| [`core/`](core/src) | The Rust dialect of [Rattle](https://github.com/anthropics/rattle) | Everything about architecture. It has no dependencies, no graphics and no file access outside its command line. |
| [`wasm/`](wasm/src/lib.rs) | Rust | Opens the core to JavaScript. |
| [`viewer/`](viewer/src) | JavaScript, three.js | Draws what the core returns. |
| [`edge/`](edge/worker.js) | JavaScript | Serves the viewer, and gives AI systems the same core as tools over MCP. |
| [`proofs/stairs/`](proofs/stairs/src/main.rt) | Rattle, with contracts | The stair and exit rules, proved. |

Rattle is Anthropic's research language with proofs, released in December 2026. It only compiles for x86-64 Linux, so it can't make the browser build. Files in its Rust dialect also compile with `rustc`, and this project uses that:

- [CI](.github/workflows/ci.yml) builds the headless core with Rattle and with `rustc`, and builds the WebAssembly with `rustc`. It fails unless all three give the same geometry for every type.
- The core is compiled by Rattle **without proofs**. Only `proofs/stairs` is proved: that the risers it returns are enough for the climb, and that more than 49 people get at least two exits. A test compares its stair rule with the core's.
- A proved build of the whole core fails today, because the packaged compiler can't yet evaluate constant tables that hold strings.
- CI used rattleup, an unofficial package of the compiler, which has since gone from GitHub. Until there is another way to install Rattle on a CI machine that job fails, and the newest code has only been compiled with `rustc`.

## Use it from an AI system

The generator is a public MCP server that needs no account:

```sh
claude mcp add --transport http vitruvian https://ce-net.com/vitruvian/mcp
```

It has four tools: `catalogue`, `design`, `ideas` and `living`. The same tools answer to plain addresses, such as [this estate](https://ce-net.com/vitruvian/api/design?kind=estate&seed=3).

## Link houses and halls in 3D

Select **Linked houses and halls** in the viewer’s **Space** catalogue. The
**Structures** control sets the count from 12 to 60. The CLI uses the same
catalogue and calls this control `floors`.

```sh
cargo run --release -p vitruvian -- build any-house-3d floors=20 seed=987 json=houses.json obj=houses.obj
```

Leif Rydenfalk put the design problem in [his own words on 2026-12-29](LEIF-SAYS.md).

> we need ore control and systems to grow out from indibvidual points and make joins plausible

> it needs to be organic in 3d the actual design and palcement of the rooms

> 3d graph of rooms and sturcutes of any size any house shoudl bea ble to be linked to any hosue in 3d and rules.

The preset starts with three streets sized to their largest buildings. The
villa’s upper terrace meets the pool mezzanine at 5 m. From the cafeteria a
stair leads to the play atrium, where the top deck has a downhill chute to the
cistern. The chute opens only after a two-way return path exists. Additional
branches grow from free facades and roofs. At 16 buildings the scene includes
all [16 archetypes](blood/vitruvian-core/README.md#structure-rules).

For a custom layout, place individual buildings and join a specific pair of
openings. The library uses metres and positive Z up. Levels start at index
zero and include the basement.

```rust
use vitruvian::graph3d::{Dir, structures::{Archetype, LinkRule, StructureGraph}};
use vitruvian::math::p3;

let mut graph = StructureGraph::default();
let villa = graph.place(Archetype::ModernVilla, p3(0., 0., -2.)).unwrap();
let pool = graph.place(Archetype::PoolHall, p3(48., 0., 0.)).unwrap();
let from = graph.structures()[villa].socket(Dir::East, 3).unwrap();
let to = graph.structures()[pool].socket(Dir::West, 2).unwrap();
graph.link_portals(from, to, LinkRule::default()).unwrap();
let model = graph.to_model();
```

Use `place_custom` for a world-space bounding box and a list of finished floor
elevations. Allow at least 4 m in each plan dimension, 200 mm below the first
floor and 3.2 m between decks and below the roof. Coordinates need enough
precision in the viewer’s 32-bit mesh to distinguish a ladder rung.
Use `connect` to search opposing sockets, `branch` to grow from a chosen node,
or `LinkRule::require` to restrict the transition. A blocked route leaves both
sockets available. Each route reserves a conservative box around the entire
assembly, so some tight layouts need another socket or an intermediate building.

The JSON contains `structures`, `portals`, `links`, `rules_applied`, `cycles`,
`reachable` and sorted `elevations`. Link endpoints refer to stable portal IDs.
Bounds use `[x0, y0, z0, x1, y1, z1]`. Reachability excludes one-way slides.
The [Blood rules](blood/vitruvian-core/README.md) accept viewer coordinates
with Y up. Pass the displacement between landings in that order.
The geometry is an architectural study. Structural loads and code compliance
require separate engineering review.

## Use it without a screen

```sh
cargo run --release -p vitruvian -- list
cargo run --release -p vitruvian -- build tower moves=curl,honeycomb seed=4 ifc=tower.ifc obj=tower.obj
cargo run --release -p vitruvian -- build tower moves=2637131930 obj=tower.obj
cargo run --release -p vitruvian -- build house beds=4 moves=wave,turf svg=plan.svg storey=1
cargo run --release -p vitruvian -- build estate seed=3 report=report.html dxf=plans.dxf gbxml=energy.xml
```

Rattle takes one crate root. Run this from the repository root to combine the library's module declarations with the CLI in a temporary file. The game and Cargo CLI use the library directly.

```sh
(
  set -eu
  root=$(mktemp core/src/rattle_XXXXXXXX.rs)
  trap 'rm -f "$root"' EXIT
  cat core/src/lib.rs > "$root"
  printf '\n' >> "$root"
  sed -e 's|^//!|//|' -e '/^use vitruvian::{.*};$/d' core/src/main.rs >> "$root"
  rattle-run --release --build-only --name vitruvian -o vitruvian-rattle "$root"
)
```

To run the viewer:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release -p vitruvian-wasm --target wasm32-unknown-unknown
mkdir -p viewer/public && cp target/wasm32-unknown-unknown/release/vitruvian_wasm.wasm viewer/public/core.wasm
cd viewer && npm ci && npm run dev
```

## Limits

- This is for design studies, games and worlds. **It is not a permit check.** It covers a small part of any building code. The International Building Code rules were read in Seattle's 2021 edition, and your city differs.
- **Nothing here may be built without a licensed engineer, a licensed architect and the approval of the local authority.** Every design says about itself whether it meets the rules that were measured on it, or is a concept only.
- The structure is a first sizing: gravity loads followed from the roof to the ground, floors, beams, walls, columns and footings chosen by strength and bending, and wind on the whole building. It leaves out earthquakes, joints, vibration, fire resistance of members, uplift, second-order effects, the sideways push of leaning columns and the real ground, which is assumed to be medium dense sand. New York's loads are used everywhere. A few formulas are from memory and named as such in [the rules](docs/rules.md).
- Where a calculation fails, the design is drawn again with thicker walls and columns or with more columns. Extreme mixes can still fail, and then say so.
- Fire, water, air, energy and access are measured on types that count as new buildings. Historic types and studies are not checked as new. Some sources were read second-hand, and the rules say which.
- An inspector that shares no code with the generators walks through every type. What it still finds is listed in [known faults](docs/known-faults.md).
- The exports follow their public schemas, and only the IFC has been read by a second program. Check them in yours before you rely on them.
- Old and vernacular types follow proportions and well-known examples. They are typical buildings, and not surveys of real ones.
- Buildings in settlements are drawn from outside only. Streets are generated, and real plots, slopes and zoning maps are not read.
- IFC elements are triangle meshes with the right classes and storeys, and without parametric profiles.

## Add a type

Write a function in `core/src` that draws with the parts in [`kit.rs`](core/src/kit.rs), then add a line to the table in [`catalogue.rs`](core/src/catalogue.rs). The viewer, command line and tests pick it up from there.

Licensed under [Apache 2.0](LICENSE).
