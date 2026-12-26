# vitruvian-deck

Vitruvian's rules for places seen from above: ships, stations, factories and yards. Plain JavaScript, no dependencies, runs in the browser and in Node.

Rules come first and shapes after. The main room leads, a walk goes round it, rooms lean on the walk, others hang like pearls on a spine that may part and close again, and the hull is grown round what is inside. Rooms are distance fields, so a round room is round.

```js
import { ship, fabric } from './deck/index.js';
const plan = ship({ seed: 7, trade: 'home' });   // { cells: [{ kind, grp, p, dir }], facts, faults }
```

- `p` is the outline of a part in metres: `[x0, y0, x1, y1, ...]`. The same seed always gives the same plan.
- `trade` says what the place is for, `form` picks a skeleton, and two forms can be joined: `form: 'villa+whale'`. The lists are `TRADES` in `books.js` and `SKELETONS` in `index.js`.
- `mix` merges books of rules by weight: `mix: { manta: 1, lance: 0.4 }`.
- `faults` lists the rules a plan could not keep. Six tries are made and the best one is returned.
- `fabric(parts)` works out how it is built: the thickness of every wall, the posts, and the way of every duct, pipe and cable.

Test: `node deck/test.mjs` (add a number for more seeds of each form)

## Ways, and what is not solved yet

People reach every room they live and work in without walking through a reactor or a magazine; `test.mjs` measures this from the
outlines. Two limits are known:

- **Stores that fill gaps** (`hold`, `air`) may lie behind a reactor or a magazine: 26 of 7,439 rooms in 87 plans.
- **Dropped parts.** What holds on to nothing is left out and listed by kind in `facts.lost`. The test allows only a loose crate there:
  a mount is set only where the hull carries it, and is moved if it would cut a prong off. A ship too narrow for a mount goes without.
