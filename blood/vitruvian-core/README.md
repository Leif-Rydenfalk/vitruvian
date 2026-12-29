# Vitruvian station and structure solver

The browser can import `loadVitruvianBlood` from `viewer/public/vitruvian-blood.js`.
Calling it with no arguments fetches the adjacent Wasm file. Passing Wasm bytes
also works in Node and workers. The returned object exposes these scalar functions.
Lengths are metres. Kinds, seeds, counts and flags use `i32`. Other inputs and
outputs use `f64`.

| Export | Result |
| --- | --- |
| `vit_abi_version()` | Integer ABI version `0x00010000` |
| `vit_room_height(kind, seed)` | Ceiling height sampled within the room rule |
| `vit_mezzanine_offset(kind, seed)` | First deck above the main floor, or zero when absent |
| `vit_pick_connector(dx, dy, dz, kind)` | Connector ID for the displacement **between landing ends**, with Z up |
| `vit_stair_risers(dz)` | Equal riser count for either travel direction, zero for no rise or invalid input |
| `vit_stair_tread(dz)` | Preferred tread depth before fitting the flight to the available span |
| `vit_stair_landing(width)` | Turning platform depth for the given flight width |
| `vit_ramp_slope_ok(dz, run)` | 1 for a positive horizontal run with absolute slope at most 1 in 8, else 0 |
| `vit_loop_score(distance, dz, hops, cross_branch, leaf_count, alignment)` | Higher ranks first. Use 3D distance, signed rise, current path length in edges, a branch flag, 0–2 dead ends and the sum of both facing dot products. |
| `vit_struct_size_class(archetype)` | 0 room, 1 house or wing, 2 monumental structure, −1 unknown |
| `vit_struct_compatible(a, b, dy)` | 1 for any two valid structure archetypes and a finite vertical offset, else 0 |
| `vit_struct_link_kind(dx, dy, dz, a, b)` | Connector ID for the clear span between landings with **Y up**, −1 for invalid IDs, a nonfinite span or coincident endpoints |
| `vit_struct_clearance_ok(ax0, ay0, az0, ax1, ay1, az1, bx0, by0, bz0, bx1, by1, bz1)` | 1 if both axis-aligned boxes have finite positive dimensions and disjoint interiors, else 0 |

Room IDs in order from 0 to 9 are Atrium, DockingConcourse, MezzanineGallery,
ReactorBay, HydroponicVault, AirlockHub, FloodedCistern, ControlDeck, CatwalkBridge
and ServiceConduit. Unknown IDs use the service room's height range.

Connector IDs in order from 0 to 6 are bulkhead corridor, gentle ramp,
grand stair, dog-leg stair, catwalk stair, caged ladder and skybridge.
The host graph checks both sockets and clearance against neighboring geometry.
Supply a distinct seed per room. The sampler is stateless and independent of
the Rust graph's order of random draws.

## Structure rules

> 3d graph of rooms and sturcutes of any size any house shoudl bea ble to be linked to any hosue in 3d and rules.

Leif Rydenfalk, [2026-12-29](../../LEIF-SAYS.md)

Structure IDs are separate from room IDs. Within each row they increase from left to right.

| IDs | Archetypes |
| --- | --- |
| 0–4 | Airlock, Stairwell, Cafeteria, Study, ServiceConduit |
| 5–9 | ModernVilla, TerraceHouse, CourtyardHouse, OfficeWing, ObservatoryDeck |
| 10–15 | PoolHall, PlaygroundAtrium, CastleKeep, StationConcourse, HydroponicVault, SunkenCistern |

Use the displacement from A to B in viewer coordinates. For Z-up model
coordinates, pass `(dx, dz, dy, a, b)` to `vit_struct_link_kind`.
Level links use skybridges at 4.5 m and above except for airlocks and service
conduits. A downhill PlaygroundAtrium to SunkenCistern route with at least
1 m drop and 20–80% grade selects a slide chute (ID 7). Other changes in
elevation favor a ramp with at least 1.8 m of run and a grade at most 1 in 8,
then use the stair and ladder rules. Test the actual route against its
neighbors with clearance envelopes expanded by the required margins. Face
contact is allowed for flush landings.

## Rebuild and verify

Run from this package directory with Blood 0.0.26 and Node.

```sh
blood --db /tmp/blood-db-vitruvian test --engine vm
blood --db /tmp/blood-db-vitruvian check
blood --db /tmp/blood-db-vitruvian lint
blood --db /tmp/blood-db-vitruvian build --release --opt 3 --lto full --target wasm32-unknown-unknown --emit cdylib -o ../../viewer/public/vitruvian-blood-core.wasm
node --test wasm.test.mjs
```
