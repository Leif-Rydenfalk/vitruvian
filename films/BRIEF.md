# Films about merging the rules of buildings

## This branch (film-lab): loops for the web pages
The films here are not ads. They play muted, looping and inline on the demo
pages of ce-net.com and rydenfalk.com, beside HTML text, so: 16:9, 1600 x 900,
30 fps, 10 to 14 s, and the last frame leads back into the first. Little text,
nothing under 40 px, and it has to read at 600 px wide. No sound. The look is
the ce-net design system, dark theme: ground `#070807`, ink `#f2f3ef`, second
ink `#8a8f87`, amber `#f5a524` as the only accent, Michroma for display, Geist
for text, JetBrains Mono for figures. `lib/look.js` holds the tokens, the
easing, the type and the core's plan read back as drawable lines. The film job
encodes H.264 (yuv420p, faststart, crf 23, no audio) and cuts a poster from the
frame the film names in `window.film.poster`. Where the rest of this brief
speaks of upright films, end cards or sound, that is the old ad work.

The films, and what each page gets:
- `vitruvian` (14 s) rules become a building: two books of rules meet over a
  drafting table, the plan draws itself, the walls rise out of it, the engine's
  own count of the merge is read off, four other buildings follow from the same
  rules, and the table starts again.
- `lab` (9 s) the Lab page: one line, and six different things growing out of
  it one at a time, back into the line, ending calm under the headline.
- `ceml` (12 s) the ce-ml page: a prompt is typed, cut into tokens, attention
  draws what each token looks back at, the cache fills and is squeezed, and the
  next word lands.
- `stills` is not a film: one 1920 x 1280 frame per second, each a picture for
  the page, encoded separately by the stills job as `still-<name>.jpg`.

Vitruvian is an open source engine that designs whole buildings from rules. Its newest idea: a building type is not a shape, it is a **book of rules with reasons**. A castle wants thick walls and one gate; a modern villa wants glass from wall to wall. Merge the two *books*, not the two buildings, and a new kind of building comes out.

How two rules merge (this is the thing the films explain):
- **Agree**: both can be true. "Water around it" (castle: a moat that keeps ladders away) and "a pool that mirrors the sky" (villa) become one body of water.
- **Add**: only one book has the rule, so it is kept. Four corner towers.
- **Move**: they clash here, but one can be met elsewhere. Glass near the ground: the castle says no, so the villa gets its glass high up and towards the court.
- **Meet**: they clash everywhere, so they meet in between, by weight. Thickness of walls.
- **Law**: the building code has the last word. The way in may rise 0.7 m at most, so everybody can enter.
- Rooms merge by purpose: great hall + salon = one room for both.
Real facts for this design (kind merged, seed 3): 33 decisions, 42 rooms, 249 rule checks and all pass, built in under a second.

Honest limits: it is a design study, not a permit check, and has no structural calculation. Never claim more. No prices, no testimonials, no invented numbers.

## What you write
Each film is a folder `films/<name>/` with `index.html` and `main.js` (an ES module built by vite; import three, the fonts in `films/package.json`, and `../lib/engine.js`). It sets:

```js
window.film = { width, height, fps: 30, duration /* seconds */, ready: Promise, async seek(t) {} }
```
`seek(t)` must draw the exact picture for time `t` from nothing but `t`: no CSS animation, no timers, no Math.random without a fixed seed. Frames are taken out of order on several machines.
Set `preserveDrawingBuffer: true`, `localClippingEnabled` as needed, and call `renderer.render` inside `seek`. Drawing is done in software (no GPU): keep a frame under about 1 second, use one shadow map of 2048 at most, and no post-processing chains. Build every building once, in `ready`.
Useful specs: `{kind:'merged',seed:3,parts:'castle*1,villa*1~make*4~light*3'}`, `{kind:'merged',seed:3,parts:'castle'}`, `{kind:'merged',seed:3,parts:'villa'}`, `{kind:'merged',seed:5,parts:'school,castle'}`, `{kind:'merged',seed:2,parts:'monastery,villa'}`, `{kind:'crag',seed:5,floors:9,width:112}`, `{kind:'tower',seed:7}`. `lib/engine.js` explains the rest.

Sound: optional `sound.mjs` in the folder, which exports `rate` (44100) and `render(duration)` returning `[left, right]` Float32Arrays, written in code. No samples, no copied melodies.
Voice (long films only): optional `voice.json`: `[{"at": seconds, "say": "text"}]`. A calm public domain voice reads it at about 2.4 words a second; leave room.

## Taste
Motion graphics with real craft: kinetic type that is cut to the beat, rules that fly out of a drawn book, collide, argue and settle; line drawings that turn into solid buildings; camera moves with weight (ease in and out, overshoot, follow-through, staggering); one clear idea per shot; match cuts. The first second must stop a thumb. Readable on a phone: no text under 44 px on a 1080 wide film, and 150 px of safe space at the top and bottom of upright films. No purple gradients, no glowing particles for their own sake, no stock phrases. Plain words and sentence case. Never a wall of text.
End on the building and the line: "Vitruvian. Free and open source." with `leif-rydenfalk.github.io/vitruvian`.
