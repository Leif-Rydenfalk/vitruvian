# Vitruvian

A generator of architecture, from round-house villages to skyscrapers. It makes 69 types of building and settlement, seven of them in any of 20 styles, with floor plans, stairs, lifts and furniture inside the planned ones. It measures what it makes against sourced architectural rules.

**[Open it in the browser](https://leif-rydenfalk.github.io/vitruvian/)**

![A walled town of 346 houses in the viewer](docs/town.jpg)

![Twelve of the types](docs/types.jpg)

## What it does

- **Types**: houses, terraces, apartments, offices, schools, hospitals, nine kinds of tower, temples, a cathedral, a mosque, pagodas, pyramids, castles, yurts, trulli, stilt houses, geodesic domes, thin shells, a stadium, a bridge, nine kinds of village, a walled town and a modern city.
- **Real plans**: homes, hotels, offices, schools, hospitals and towers have rooms, doors, corridors, exit stairs and lifts that are sized for their occupants. Drag the red line in the viewer to cut through any storey, or open its floor plan.
- **Rules**: [55 rules with their sources](docs/rules.md). 35 are measured on the finished model, 15 are built in, and 5 are marked as conventions because I found no primary source. A 48-storey tower gets about 3,500 measurements.
- **Exports**: IFC 4 for BIM, OBJ, GLB, and SVG floor plans.
- **Repeatable**: the same request always gives the same geometry.

![A generated floor plan](docs/plan.jpg)

## How it is built

| Part | Language | Job |
|---|---|---|
| [`core/`](core/src) | The Rust dialect of [Rattle](https://github.com/anthropics/rattle) | Everything about architecture. It has no dependencies, no graphics and no file access outside its command line. |
| [`wasm/`](wasm/src/lib.rs) | Rust | Opens the core to JavaScript. |
| [`viewer/`](viewer/src) | JavaScript, three.js | Draws what the core returns. |
| [`proofs/stairs/`](proofs/stairs/src/main.rt) | Rattle, with contracts | The stair and exit rules, proved. |

Rattle is Anthropic's research language with proofs, released in December 2026. It only compiles for x86-64 Linux, so it can't make the browser build. Files in its Rust dialect also compile with `rustc`, and this project uses that:

- [CI](.github/workflows/ci.yml) builds the headless core with Rattle and with `rustc`, and builds the WebAssembly with `rustc`. It fails unless all three give the same geometry for every type.
- The core is compiled by Rattle **without proofs**. Only `proofs/stairs` is proved: that the risers it returns are enough for the climb, and that more than 49 people get at least two exits. A test compares its stair rule with the core's.
- A proved build of the whole core fails today, because the packaged compiler can't yet evaluate constant tables that hold strings.
- CI uses [rattleup](https://github.com/mikamika06/rattleup), an unofficial package of the compiler.

## Use it without a screen

```sh
cargo run --release -p vitruvian -- list
cargo run --release -p vitruvian -- build tower-setback floors=60 seed=4 ifc=tower.ifc obj=tower.obj
cargo run --release -p vitruvian -- build house style=victorian svg=plan.svg storey=1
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
- There is no structural calculation.
- Old and vernacular types follow proportions and well-known examples. They are typical buildings, and not surveys of real ones.
- Buildings in settlements are drawn from outside only. Streets are generated, and real plots, slopes and zoning maps are not read.
- IFC elements are triangle meshes with the right classes and storeys, and without parametric profiles.

## Add a type

Write a function in `core/src` that draws with the parts in [`kit.rs`](core/src/kit.rs), then add a line to the table in [`catalogue.rs`](core/src/catalogue.rs). The viewer, command line and tests pick it up from there.

Licensed under [Apache 2.0](LICENSE).
