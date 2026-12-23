# Vitruvian

An engine that designs architecture. It works out the rooms, doors, stairs and lifts of a building, then its form, structure, skin, roof, garden and street, and it measures the result against sourced architectural rules. Nothing in it is a stored model: every house, tower and city comes from rules and a seed.

**[Open it in the browser](https://leif-rydenfalk.github.io/vitruvian/)**, or [let your AI system use it](https://ce-net.com/vitruvian/mcp)

![Eight towers that the engine designed: curling, twisting, braided and joined](docs/towers.jpg)

![Nine houses that the engine designed](docs/houses.jpg)

## What it does

- **Towers**: [100 design moves](docs/moves.md) in seven families, from trefoil plans and spiral canyons to braided towers and honeycomb skins. They combine into **5,486,745,600 numbered designs**. Type a number to get that tower.
- **Houses**: 76 moves in ten families, with wave, vault, butterfly, folded and shell roofs that fit any floor plan. They combine into **262,440,000 numbered designs**.
- **Estates**: a planned villa with guest houses, pool, gates, walls or fences, paths, gardens, courts and energy or water systems. Eight families of grounds combine with every house into **about 800 trillion numbered designs**.
- **Fusions**: one building out of many traditions. A tower keeps its core, lifts, stairs and rooms while its walls change as they rise, from Roman arcades to glass to pagoda eaves. Any other type can be planted on the roof, on a deck in the sky or at the foot, for example `castle@sky,temple-ionic@roof`. There are 14 kinds of wall, 8 feet, 9 tops and 8 kinds of company, on top of every tower design.
- **Castle and cliff villa**: a castle, a mountain villa and a curved cliff house grown into one rock, with a road, bridges and waterfalls. The castle and both villas have rooms, doors, stairs and exits.
- **Interiors**: halls, atriums, libraries, stations, chapels and living rooms, from eight families of moves. You start inside.
- **Composed scenes**: any parts together on shared streets, from a recipe such as `estate*2,tower-twist:5,house/thatch+chalk`. Each part is a full design of its own, cut to its lot.
- **Megastructures**: suspension, arch and garden bridges, joined skyscrapers, arcologies, a space elevator, orbital stations, and bases on the Moon and Mars.
- **[100 recreations](core/src/examples.rs)** of famous ideas as recipes, which can be crossed with each other.
- **Real plans**: you ask for bedrooms, bathrooms, extra rooms, an outline, a structure and a climate. The engine searches for a plan with daylight in every living room, sensible doors and no bedroom that you have to walk through. You can furnish, cut and walk through the result.
- **Cities**: a Shenzhen district with viaducts, traffic lights, footbridges, urban villages and parks. There are also villages, a walled town and a modern city.
- **Other types**: apartments, offices, hotels, schools, hospitals, medieval, Roman and Chinese houses, temples, a cathedral, castles, yurts, domes and a stadium. Seven types come in any of 20 historical styles.
- **Rules**: [rules with their sources](docs/rules.md), measured on the finished model. A few are marked as conventions, because I found no primary source.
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
- CI uses [rattleup](https://github.com/mikamika06/rattleup), an unofficial package of the compiler.

## Use it from an AI system

The generator is a public MCP server that needs no account:

```sh
claude mcp add --transport http vitruvian https://ce-net.com/vitruvian/mcp
```

It has four tools: `catalogue`, `design`, `ideas` and `living`. The same tools answer to plain addresses, such as [this estate](https://ce-net.com/vitruvian/api/design?kind=estate&seed=3).

## Use it without a screen

```sh
cargo run --release -p vitruvian -- list
cargo run --release -p vitruvian -- build tower moves=curl,honeycomb seed=4 ifc=tower.ifc obj=tower.obj
cargo run --release -p vitruvian -- build tower moves=2637131930 obj=tower.obj
cargo run --release -p vitruvian -- build house beds=4 moves=wave,turf svg=plan.svg storey=1
cargo run --release -p vitruvian -- build estate seed=3 report=report.html dxf=plans.dxf gbxml=energy.xml
```

With a Rattle compiler, `rattle-run --release --build-only --name vitruvian -o vitruvian core` builds the same program.

To run the viewer:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release -p vitruvian-wasm --target wasm32-unknown-unknown
mkdir -p viewer/public && cp target/wasm32-unknown-unknown/release/vitruvian_wasm.wasm viewer/public/core.wasm
cd viewer && npm ci && npm run dev
```

## Limits

- This is for design studies, games and worlds. **It is not a permit check.** It covers a small part of any building code. The International Building Code rules were read in Seattle's 2021 edition, and your city differs.
- There is no structural calculation. The gbXML uses assumed insulation values.
- The exports follow their public schemas, and only the IFC has been read by a second program. Check them in yours before you rely on them.
- Old and vernacular types follow proportions and well-known examples. They are typical buildings, and not surveys of real ones.
- Buildings in settlements are drawn from outside only. Streets are generated, and real plots, slopes and zoning maps are not read.
- IFC elements are triangle meshes with the right classes and storeys, and without parametric profiles.

## Add a type

Write a function in `core/src` that draws with the parts in [`kit.rs`](core/src/kit.rs), then add a line to the table in [`catalogue.rs`](core/src/catalogue.rs). The viewer, command line and tests pick it up from there.

Licensed under [Apache 2.0](LICENSE).
