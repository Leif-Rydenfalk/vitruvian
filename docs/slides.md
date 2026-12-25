# Water slides: the families, their real dimensions, and where the numbers come from

This is the reference table behind `core/src/flume.rs`. Every family the generator
can build is here with the figures it is built to. A figure marked **(est.)** is our
estimate from what the trade shows rather than a published number; a figure with a
source link was read off that source. Nothing here is a certification of anything,
and no trademarked ride name is used in the output of the generator: where the trade
has a brand name for a family, it is noted here only so a reader can find the source.

## The standard that sorts them

EN 1069-1 ("Water slides — Part 1: safety requirements and test methods") classifies
water slides by average inclination and by the speed the rider reaches. The ten types
below are quoted from the published classification clause (EN 1069-1:2010, clause 4,
as reproduced in the SIST national adoption); the 2017+A1:2019 and 2026 editions keep
the same scheme and moved the splashdown-depth table into a normative annex.

| Type | What it is | Average inclination | Average speed | Maximum speed |
|---|---|---|---|---|
| 1.1 | Straight children's slide, single or wide, to 1.0 m fall | ≤ 70 % | — | — |
| 1.2 | Straight single-track children's slide, 1.0–3.0 m fall | ≤ 70 % | — | — |
| 2.1 | Curved single-track children's slide, ≤ 3.0 m fall | ≤ 70 % | — | — |
| 2.2 | Helical children's slide, constant radius, ≤ 3.0 m fall | ≤ 70 % | — | — |
| 3 | Single-track slide | ≤ 13 % | ≤ 5 m/s | ≤ 8 m/s |
| 4 | Speed single-track slide | 13–20 % | ≤ 10 m/s | ≤ 14 m/s |
| 5 | High-speed single-track slide | ≥ 20 % | — | may exceed 14 m/s |
| 6.1 | Multi-track, parallel lanes | ≤ 13 % | ≤ 5 m/s | ≤ 8 m/s |
| 6.2 | Multi-track, parallel lanes | 13–20 % | ≤ 10 m/s | ≤ 14 m/s |
| 7 | Wide straight slide, ≤ 8 m above water and ≤ 7.7 m above ground | ≤ 35 % | — | ≤ 8 m/s |
| 8 | Single-track with descending **and ascending** gradients (rider slides uphill, sometimes helped by a water jet) | — | — | — |
| 9 | Wide straight single-track with a free transverse oscillating path | — | — | ≤ 14 m/s |
| 10 | Combination: the rider enters a circular bowl, descends in a spiral, then free-falls through a hole into the splashdown area or enters a further slide | — | — | — |

Source: [SIST EN 1069-1:2010 clause 4, published preview](https://cdn.standards.iteh.ai/samples/29001/3a546b4163f745c18db7604dd92c90c2/SIST-EN-1069-1-2010.pdf) ·
[EN 1069-1:2017+A1:2019 catalogue entry](https://standards.iteh.ai/catalog/standards/cen/67dd7804-42da-4a92-b376-daccdcc64c71/en-1069-1-2017a1-2019) ·
[BS EN 1069-1 scope: start, landing and splashdown areas, splashdown depth and clearance zones](https://knowledge.bsigroup.com/products/water-slides-part-1-safety-requirements-and-test-methods)

`Kindly::en_type` in `flume.rs` reports which of these each generated ride is, from its
own slope, fall and simulated speed. The speed ceiling the generator holds a ride to is
picked from the same table by `loosen`.

The American practice is ASTM F2376, *Standard Practice for Classification, Design,
Manufacture, Construction, and Operation of Water Slide Systems* (current edition
F2376-23), with ASTM F3493-23 giving the method for measuring what a rider actually
feels, using a 4-pole single-pass Butterworth low-pass filter at a 5 Hz cut-off, and
evaluating the result against F2376's acceleration limits. The numeric acceleration
limits themselves are behind the paywall and are **not** reproduced here; the force
limits the generator uses are therefore marked as ours.
Source: [ASTM newsroom on F3493 and the F2376 limits](https://newsroom.astm.org/node/7351/printable/print) ·
[ASTM F2376-23 store entry](https://store.astm.org/f2376-08.html) ·
[ASTM F3493-23 store entry](https://store.astm.org/f3493-23.html)

## The sections the trade moulds

| Figure | Value | Source |
|---|---|---|
| Closed tube inside diameter | 1000 mm and 1200 mm are the two standard sizes | [Pol-Glass tube slide catalogue](https://pdf.archiexpo.com/pdf/pol-glass/tube/10018-172261.html) |
| Closed tube inside diameter | 1200 mm, with curve radii of 3000, 4250 and 6000 mm | [Van Egdom Tube 1200](https://www.archiexpo.com/prod/van-egdom/product-94836-952606.html) |
| Body-slide sections | 825 mm and 1200 mm | [Aquarena tube slides](https://www.aquarena.com/en/?p=2722) |
| Inner-tube and raft sections | 1500 mm, 2000 mm, 3000 mm | [Aquarena tube slides](https://www.aquarena.com/en/?p=2722) |
| Tube slide length, 1000/1200 mm | optimal 60–100 m, average slope 10–13 % | [Pol-Glass](https://pdf.archiexpo.com/pdf/pol-glass/tube/10018-172261.html) |
| Body-slide length, 825/1200 mm | from about 10 m, typically 40–100 m | [Aquarena](https://www.aquarena.com/en/?p=2722) |
| 1500 mm slide length | roughly 80–200 m | [Aquarena](https://www.aquarena.com/en/?p=2722) |
| Start height, body slide | 1.5 m to over 15 m | [Aquarena](https://www.aquarena.com/en/?p=2722) |
| Start height, inner tube | about 6 m to over 15 m | [Aquarena](https://www.aquarena.com/en/?p=2722) |
| Gradient by type | 10–12 % for EN type 3, 13–20 % for type 4 | [Aquarena](https://www.aquarena.com/en/?p=2722) |
| Speed by type | up to 8 m/s (28.8 km/h) type 3, under 14 m/s type 4 | [Aquarena](https://www.aquarena.com/en/?p=2722) |
| Throughput, body slide | 150 riders an hour | [Aquarena](https://www.aquarena.com/en/?p=2722) |
| Throughput, inner tube | 250–1000 riders an hour | [Aquarena](https://www.aquarena.com/en/?p=2722) |
| Laminate thickness | 6–10 mm hand-laid GRP **(est.** from trade practice; no published figure found**)** | — |
| Moulding length between flanges | 2.0–3.0 m **(est.** from the flange rhythm visible in park photographs; no published figure found**)** | — |
| Rolled top edge of an open flume | about 50 mm **(est.** — this is what is seen, not the laminate thickness**)** | — |

The generator's own section constants are `SKIN = 8 mm`, `LIP = 48 mm` (the rolled edge),
`FLANGE = 72 mm` (how far the bolted ring stands out past the outside) and `REACH = 420 mm`
(how far a rider can put an arm out of an open flume). The last three are ours.

Landing options the trade offers, which is what `Ending` in `flume.rs` mirrors: a plop
exit straight into water (body slides only), a safety run-out, a safety landing pool, and
a shallow-water run-out. Source: [Aquarena](https://www.aquarena.com/en/?p=2722).

## The families

Lengths and falls are the window the generator designs inside, not a single ride.
"Vehicle" is what rides in the flume. "Ends in" is the landing it is built with.

| Family (`id`) | Real examples it is drawn from | Fall, m | Length, m | Average slope | Section | Flow, l/s | Riders/h | Min. height | Vehicle | Ends in |
|---|---|---|---|---|---|---|---|---|---|---|
| Open body flume (`body`) | the open flume of nearly every municipal pool; Aquarena 825/1200 | 6–17 | 55–190 | 9–13 % | open, 1200 mm invert, 117° arc | 26 | 160 | 110 cm | none | splash pool |
| Enclosed tube (`tube`) | Pol-Glass / Van Egdom / Aquarena 1200 mm tube | 7–20 | 70–230 | 9–13 % | closed, 1200 mm | 32 | 220 | 110 cm | none | splash pool |
| Long enclosed tube (`snake`) | Therme Erding Galaxy's 281 m tube, Europe's second longest | 12–26 | 160–330 | 8.5–11.5 % | closed, 1200 mm | 34 | 200 | 110 cm | none | splash pool |
| Lit tube (`lightline`) | translucent-shell tubes with lit rings, widely built | 8–22 | 90–250 | 9–13 % | closed, 1200 mm | 32 | 210 | 110 cm | none | splash pool |
| Tube through the building (`through`) | indoor halls where the flume leaves and re-enters the roof | 7–18 | 80–200 | 9–13 % | closed, 1200 mm | 30 | 200 | 110 cm | none | splash pool |
| Tube through a water tank (`aquarium`) | aquarium-tube slides (Siam Park type; Atlantis Dubai type) | 8–19 | 70–170 | 9–13 % | closed, 1200 mm | 32 | 190 | 110 cm | none | splash pool |
| Mat racer (`racer`) | multi-lane mat racers, 4–10 lanes, trade name *ProRacer* class | 9–23 | 50–125 | 14–19 % | open, 1000 mm, 76° | 19/lane | 720 | 120 cm | mat | trough |
| Open racing lanes (`spiral`) | open parallel family racers, 2–6 lanes | 8–20 | 55–140 | 12–17 % | open, 1240 mm, 103° | 24/lane | 520 | 110 cm | none | trough |
| Speed slide (`speed`) | Insano, Beach Park, 41 m; steep straight free-fall slides | 12–32 | 36–95 | 30–62 % | open, 1100 mm, 68° | 38 | 320 | 132 cm | none | trough |
| Drop capsule (`capsule`) | trap-door capsule slides; Skybox, Beach Park, 25 m transparent capsule | 13–30 | 32–72 | 45–80 % | closed, 1040 mm | 28 | 280 | 132 cm | none | trough |
| Inclined loop (`loop`) | looping speed slides with a capsule start | 14–26 | 40–80 | 40–74 % | closed, 1040 mm | 34 | 220 | 137 cm | none | trough |
| Inner tube slide (`tube2`) | Aquarena 1500 mm inner-tube slides | 8–19 | 80–220 | 8.5–12.5 % | open, 1560 mm, 112° | 90 | 320 | 100 cm | 1–2 tube | splash pool |
| Raft slide (`raft`) | 4-person raft slides, Aquarena 2000–3000 mm class | 8–20 | 90–250 | 7–11.5 % | open, 2300 mm, 110° | 150 | 420 | 100 cm | 4-person raft | splash pool |
| Family slide (`wide`) | wide gentle family troughs into a park pool | 5–12 | 36–110 | 7–12 % | open, 3400 mm, 70° | 120 | 500 | none | family float | park pool |
| Cone (`funnel`) | funnel slides, 15–21 m cones; *Tornado* class, 45° maximum vertical angle, 32 km/h, 720 riders/h, 2–6 riders on a round tube | 10–21 | 55–135 | 8.5–13.5 % | open, 2300 mm | 165 | 500 | 110 cm | 4-person raft | splash pool |
| Small cones in a row (`tantrum`) | strings of small cones, 7–11 m each | 9–18 | 50–120 | 9–14 % | open, 1600 mm | 95 | 340 | 110 cm | 1–2 tube | splash pool |
| Bowl (`bowl`) | bowl slides, 11–17 m bowls; EN type 10 | 7–17 | 45–120 | 9.5–15 % | open, 1560 mm | 85 | 380 | 110 cm | 1–2 tube | splash pool |
| Bowl with a hole (`dropout`) | drop-out bowls; BehemothBOWL 60 is about **18 m across**, up to 4 riders | 8–18 | 45–115 | 10–15.5 % | open, 1560 mm | 85 | 340 | 120 cm | 1–2 tube | free fall into deep water |
| Facing walls (`boomerang`) | two-wall swing slides for a raft | 8–18 | 48–110 | 7.5–12.5 % | open, 2400 mm, 108° | 165 | 440 | 110 cm | 4-person raft | splash pool |
| Half pipe (`halfpipe`) | single-wall half-pipes; EN type 9 | 7–15 | 40–95 | 7.5–12 % | open, 3100 mm, 89° | 150 | 400 | 110 cm | 2-person raft | splash pool |
| Pulsing tube (`constrictor`) | tubes that narrow and widen so the water pulses | 8–19 | 60–150 | 9.5–15 % | closed, 1240 mm | 44 | 200 | 110 cm | none | splash pool |
| Uphill tube (`coaster`) | water coasters; **EN type 8**, the rider slides uphill helped by a jet | 9–22 | 110–300 | 9–15 % | open, 1600 mm | 130 | 380 | 110 cm | 1–2 tube | splash pool |
| Zero g drop (`zerog`) | drops rounded so the rider is unloaded over the crest | 10–24 | 55–130 | 13–34 % | closed, 1200 mm | 36 | 200 | 120 cm | none | splash pool |
| Flat dish (`saucer`) | flat spinning dishes for a tube | 6–14 | 42–100 | 8.5–13 % | open, 1600 mm | 95 | 340 | 110 cm | 1–2 tube | splash pool |
| Slide over the rock (`rock`) | terrain-following slides down a rock face | 4–13 | 30–90 | 8–14 % | open, 1800 mm, 63° | 70 | 300 | none | none | park pool |
| Toddler slide (`toddler`) | **EN types 1 and 2**: ≤ 3 m fall, inclination ≤ 70 % | 0.8–2.6 | 4–15 | 14–34 % | open, 840 mm, 86° | 8 | 300 | none | none | park pool |
| Plunge chute (`plunge`) | short steep chutes ending over deep water | 4–13 | 14–45 | 26–48 % | open, 1100 mm, 72° | 30 | 240 | 120 cm | none | free fall into deep water |

Sources for the named examples:
[Tornado class: 32 km/h, 45° maximum vertical angle, 720 riders/h, 2–6 riders on a round tube](https://en.wikipedia.org/wiki/Tornado_(ProSlide_ride)) ·
[BehemothBOWL 60, about 18 m across, up to 4 riders](https://www.proslide.com/rides/behemothbowl-60) ·
[Beach Park: Insano 41 m, Skybox transparent capsule 25 m, Arrepius five slides over about 7000 m²](https://en.wikipedia.org/wiki/Beach_Park_(water_park)) ·
[Therme Erding: 20 slides in the Galaxy area, longest 281 m, 2012 expansion added 10 slides totalling over 2750 m, dome 25 m high](https://en.wikipedia.org/wiki/Therme_Erding)

## Parks, as sites

What a park is, in the numbers that matter to a layout: how many slides come off how many
towers, how long they are, and how much ground they take.

| Park | Slides | Lengths | Site | Source |
|---|---|---|---|---|
| Therme Erding, Galaxy | 20 | longest 281 m; 10 of them added in 2012 total over 2750 m | 43 ha complex, 145 000 m²; the slide dome is 25 m high | [Wikipedia](https://en.wikipedia.org/wiki/Therme_Erding) |
| Beach Park, Fortaleza | Insano 41 m, Skybox 25 m, Arrepius five slides | — | 170 000 m² park, 35 000 m² water park | [Wikipedia](https://en.wikipedia.org/wiki/Beach_Park_(water_park)) |

## The accident that set the ceiling

Verrückt, Kansas City, 2014–2016, is the clearest published case of a slide designed
past what the rider physics allows. Its figures, all published: 51.4 m to the platform
(the original design was 45 m and local zoning capped structures at 37 m, so it needed a
variance), 110 km/h, a maximum vertical angle of 60°, 264 steps, 3-rider boats of about
45 kg, a minimum rider height of 137 cm and a group weight window of 180–250 kg. During
development the second drop's angle was reduced from 45° to 22° and the uphill section
extended by 1.5 m, to shed speed — that is, the built ride was the result of taking speed
*out* of the design after testing, not of designing within a limit from the start. A rider
died on it in 2016 and it was demolished.
Source: [Wikipedia](https://en.wikipedia.org/wiki/Verr%C3%BCckt)

What the generator takes from it, and holds to:

- The rider is integrated down the line **as the line is built**, so a shape that cannot
  be ridden is never drawn in the first place. There is no stage at which a shape exists
  and is then "made safe" by flattening part of it.
- Both a 42 kg rider and a 112 kg rider must complete the same line within every limit.
  Verrückt's weight window is the published evidence that one mass is not enough.
- A rider lifted off an open shell (`nn < press · g`) or carried over the wall
  (`climb > wall − board`) fails the line, and the line is thrown away.
- A rise that the speed in hand cannot carry the rider over is clamped to one that can,
  rather than built and hoped for.

## The limits the generator holds a ride to

| Limit | Value | Source |
|---|---|---|
| Maximum speed, EN type 3 | 8 m/s | EN 1069-1 clause 4.3 |
| Maximum speed, EN type 4 | 14 m/s | EN 1069-1 clause 4.4 |
| Maximum speed, EN type 5 | no published ceiling; ours is 22 m/s | EN 1069-1 clause 4.5, ceiling ours |
| Maximum speed, EN type 7 | 8 m/s | EN 1069-1 clause 4.7 |
| Maximum speed, EN type 9 | 14 m/s | EN 1069-1 clause 4.9 |
| Average inclination, type 3 / 4 / 5 | ≤ 13 % / 13–20 % / ≥ 20 % | EN 1069-1 clause 4 |
| Maximum inclination, type 7 | 35 %, and ≤ 8 m above water, ≤ 7.7 m above ground | EN 1069-1 clause 4.7 |
| Children's slides, types 1 and 2 | ≤ 3 m fall, average inclination ≤ 70 % | EN 1069-1 clauses 4.1, 4.2 |
| Force on the rider | 2.6 g | **ours.** ASTM F2376 sets real limits but they are paywalled |
| Sideways force after banking | 1.5 g | **ours** |
| Least force pressing a rider into an open shell | 0.12 g | **ours** |
| Most the rider may be unloaded | −0.20 g | **ours** |
| Least speed before the brake | 1.1 m/s | **ours**, so that nobody stops in the flume |
| Clear height from rider to the top of the wall | 250 mm | **ours** |
| Clear air between one ride and anything else | 600 mm | **ours** |
| Greatest bank of an open shell | 1.05 rad (60°) | **ours** |
| Splash pool depth | 0.90 m at the mouth, held for 0.55 of the pool length | the 0.90 m floor matches the 3 ft minimum plunge depth some US state codes set; EN 1069-1 has a height-of-fall-against-depth graph in its normative annex which we do not have |
| Minimum rider height | 100–137 cm by family | the park figures in the family table above |

The structural limits, all ours but all computed rather than assumed:

| Limit | How it is worked out |
|---|---|
| Mast diameter | grade S275 yield with a factor of 1.5, and Euler buckling with a factor of 1.8 and an effective length of twice the mast, over a ladder of really rolled CHS sections from 88.9 to 457 mm |
| Arm diameter | bending at the root: the elastic section modulus must keep the stress under S275 yield with a factor of 1.5 |
| Footing size | the pad must not overturn under the moment the arms put on it, with a factor of 1.5; the resultant must stay inside the middle third; bearing pressure under 150 kPa; concrete at 24 kN/m³ |
| Support spacing | 4.6 to 9.0 m, from the section: `3.6 + 2.6 · r` metres, and every support sits under a flange joint because that is where the shell is stiff |
| Load per support | the laminate over the wetted arc at 1500 kg/m³, a 50 mm sheet of water over the invert, and a dispatch of heavy riders over the span, times 1.5 |

## What is still missing from this table

- The numeric acceleration limits of ASTM F2376-23 and the height-of-fall-against-depth
  graph of EN 1069-1's normative Annex A. Both are paywalled. Where they would govern,
  the table above says the figure is ours.
- Manufacturer spec sheets from ProSlide, WhiteWater West, Polin, Wiegand and Klarer.
  Their published pages were not reachable from this machine's network; what is here from
  that side came through search summaries and the Aquarena, Pol-Glass and Van Egdom
  catalogue pages, which were reachable.
- Per-slide lengths for the named parks beyond the few figures above.
- PWTAG guidance and DIN 19643 water treatment rates: the flow figures in the family
  table are per-flume pumping rates for the slide itself, not treatment turnover for the
  pool it lands in, which belongs to the park code, not to this file.

## Laid beside a real one

Every site reports a fact, "Beside a real one", that puts the slide it built next to a
published slide of the same family, figure by figure, and a check `slide.beside` that
fails when any published figure is more than 15 per cent out. The reference slides are
data in `REAL` in `core/src/flume.rs`, not special cases in code: a slide built "after"
one of them goes through the same forward march, the same rider simulation and the same
limits as a slide built from a seed. The entry only chooses the family and the fall the
search aims at.

| Reference | Family | Fall, m | Length, m | Average slope | Top speed | Riders/h | Inside, mm | What is published, and what is ours |
|---|---|---|---|---|---|---|---|---|
| a 1200 mm open body flume | `body` | 9.0 | 80 | 11 % | 8 m/s | 150 | 1200 | The makers publish ranges, not one slide: start height 1.5 m to over 15 m, length 40–100 m, gradient 10–12 % for this type, up to 8 m/s, 150 riders an hour. The middle of each range is used. Pol-Glass gives 60–100 m and 10–13 % for its 1000 and 1200 mm sections. |
| a 1200 mm enclosed tube | `tube` | 9.5 | 80 | 11.5 % | 8 m/s | 220 | 1200 | Length and slope as above. Van Egdom's Tube 1200 is 1200 mm inside with curves in 3000, 4250 and 6000 mm radii — those are the radii the generator's helix shelf starts from. |
| a 1500 mm inner tube slide | `tube2` | 11.0 | 140 | 10.5 % | — | 625 | 1500 | Length 80–200 m and 250–1000 riders an hour, middles used; start height about 6 m to over 15 m. |
| an 18 m cone for a round raft | `funnel` | 15.0 | — | — | 8.9 m/s | 720 | — | Published: 32 km/h, 720 riders an hour, 45° maximum vertical angle, 2–6 riders on a round tube. The fall is ours. |
| an 18 m bowl with a hole in the floor | `dropout` | 14.0 | — | — | — | — | — | Published: a bowl about 18 m across, up to 4 riders. Everything else is ours. |
| a 41 m speed slide | `speed` | 41.0 | — | — | — | — | — | Published: 135 ft, about 41 m, built 1997. Length, slope and speed are not published, so they are ours. |
| a 281 m enclosed tube | `snake` | 24.0 | 281 | — | — | — | — | The length is published. The fall is ours, from the slope the family is built to. |

Sources, in the order of the table:
[Aquarena](https://www.aquarena.com/en/?p=2722) ·
[Pol-Glass](https://pdf.archiexpo.com/pdf/pol-glass/tube/10018-172261.html) ·
[Van Egdom Tube 1200](https://www.archiexpo.com/prod/van-egdom/product-94836-952606.html) ·
[Tornado class figures](https://en.wikipedia.org/wiki/Tornado_(ProSlide_ride)) ·
[BehemothBOWL 60](https://www.proslide.com/rides/behemothbowl-60) ·
[Beach Park, Insano](https://en.wikipedia.org/wiki/Beach_Park_(water_park)) ·
[Therme Erding](https://en.wikipedia.org/wiki/Therme_Erding)

A blank in the table is a blank in the source. Where nothing is published the generator
reports its own figure and says so, and `slide.beside` does not count it: a figure
nobody published cannot be 15 per cent wrong.

## What is calculated, and what is only drawn

Nothing in this file says a slide meets a rule that was not run. What is really
calculated, every time, from the load it carries:

- **The mast.** Grade S275 yield with a factor of 1.5, and Euler buckling with a factor
  of 1.8 at an effective length of twice the mast, over a ladder of circular hollow
  sections that are really rolled: 88.9, 114.3, 139.7, 168.3, 193.7, 219.1, 273.1,
  323.9, 406.4, 457 mm outside diameter at a wall of a thirty-second of the diameter.
- **The arm.** The elastic section modulus of a circular hollow section against the
  bending moment of its load at its reach, same yield, same factor.
- **The pad.** Overturning with a factor of 1.5 against the moment of every arm on that
  mast added as vectors in plan; the resultant kept inside the middle third so no corner
  lifts; bearing pressure under 150 kPa; concrete at 24 kN/m³.
- **The load.** The laminate over the wetted arc at 1500 kg/m³, a 50 mm sheet of water
  over the invert, and a dispatch of 112 kg riders over the span, times 1.5, times the
  number of lanes.
- **The tower.** Its columns carry a full landing at 4 people a square metre on every
  level, and are sized by the same two checks as a mast.

What is **not** calculated and is only drawn: the saddle band and its two legs, the
bolts in a flange, the base-plate stiffeners, the tie from a long arm back to its mast,
and the bracing of a tall one. They are drawn at sizes that look right beside the
members that were calculated. They are not sized, and nothing here claims they are.

## Two things the references taught that no standard says

**A flume is two colours.** Every moulded slide in the reference photographs is
pale on the face the rider is on and saturated on the outside: a white or
near-white gel coat inside the shell, the ride's own colour outside, and the
bolted flange rings a lighter band again. A slide drawn in one colour inside
and out is the clearest sign that nobody looked at a real one, because it
loses the thing the eye reads first, which is the bright edge of the lip
against the dark inside of the bend. `section` therefore returns its strips
with a tag saying which face they are, and `shell` gives them different
materials.

**An arm that reaches far is not a cantilever.** Where the shell sits well to
one side of the mast, the real answer everywhere is an A frame: a raking leg
from under the flume down to its own pad, so the arm is propped rather than
bent. The generator now stands that leg whenever the reach is more than about
four tenths of the height, and sizes it for six tenths of the arm's load. A
mast carrying more than one arm at nearly the same level gets a head beam
across it and the arms spring from the head, not from the shaft.

## A fault worth writing down

For a long time every line the search made was thrown away, all sixty tries,
with the same reason: too much force on the rider. The numbers said 7.95 g at
6.2 m/s, right at the end of the line. No real line does that at 6 m/s.

The curvature at a point is found from the point before and the point after.
At the last point there is no point after, so the window had been folded onto
itself: the step to the next point became a step of zero length. The unit of a
vector of zero length is, by the convention in `math.rs`, straight up. So the
last metre of every line appeared to bend violently upwards, and the search
duly rejected it. Nothing was wrong with any of the lines. The three point
rule had been asked for an answer at a point with two.

The window is now slid inwards at both ends instead of folded. The lesson is
general: when a measurement says something impossible, suspect the
measurement before the thing measured.

## What decides a mast under a water slide

Not its weight. A 1200 mm open flume with its water and a dispatch of riders
weighs about 3 kN a metre, so a mast at 6 m centres carries something like
18 kN. Sized on that alone a ten metre mast comes out at 114 mm, which is a
scaffold pole, and it looks like one.

What really decides it is what pushes it sideways:

- **Wind** at 0.6 kN per square metre on the face the shell presents. A
  1200 mm flume over a 6 m span presents about 7.5 square metres, so about
  4.5 kN at the top of the mast. On a 10 m mast that is 45 kNm at the foot.
- **The bend.** A banked turn throws the rider and the water outward, and
  the shell hands that to whatever is holding it. The generator takes the
  worst sideways acceleration the ride actually produces, from the same
  physics that judged the line, and applies a share of it at the support.

Both are added as a bending moment, the bending stress is taken off the
yield before the axial stress is checked against what is left, and buckling
is checked as before. The same reasoning sizes the tower: wind on the whole
face of it is a couple between the windward and leeward pairs of columns,
and that couple is of the same order as the weight of a full queue.

This is the engine's own arithmetic, not a code of practice, and nothing
here is certified. What it does mean is that the sections in the picture
follow from numbers rather than from taste.
