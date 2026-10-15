# gaea-terrain-core

Pure Rust graph data, command dispatch, validation, scalar terrain evaluation,
and heightmap interchange for the native application. There are no GUI or GPU
dependencies. Public types and helpers are reexported from the crate root.

`Session::new()` starts with a Perlin node matching the captured inspector's
parameter defaults. `project.demo` loads Mountain → Erosion2. Commands take a
JSON object and return `Result<serde_json::Value, String>`; `COMMANDS` lists the
registry. `project.open` accepts `{ "project": { ... } }` or `{ "json": "..." }`;
`project.save` returns the JSON project value. These commands perform no file I/O.

Project JSON carries `format: "gaea-node-system"` and `version: 1`. Missing
format/version fields default to this version for early Rust snapshots. Other
explicit formats or versions are rejected. This is not a parser for Gaea `.tor`
documents or the earlier TypeScript prototype's separate graph schema.

Edits are transactional and undoable; selection copying does not enter history.
Validation permits disconnected nodes during editing but rejects cycles,
duplicate input connections, invalid ports, color/scalar mismatches, bad bounds,
unknown parameters, fractional integer controls, and dangling entity references.
Heightfields and masks are compatible scalar channels. Moving a grouped node to
another tab removes it from its old group; cross-tab edges use portal routing.

`TerrainEngine::default().evaluate(&project, node_id, "Out")` evaluates only the
selected dependency branch. Position, naming, notes, grouping, and tab layout do
not invalidate a cached field. Parameters, modifiers, dependencies, bypass, and
project settings do. The cache retains up to 64 MiB of field entries; branch
evaluation has a conservative 128 MiB field estimate and a depth limit. These
are field budgets, not a bound on the whole application's resident memory.

Current independent scalar kernels are Perlin (FBM/Ridged/Billowy), Mountain,
Constant, Combine, Warp, Terrace, Height, Slope, Erosion, Erosion2, Output, and
Chokepoint. Perlin's Warp/Transform controls all affect sample coordinates. Its
optional input amplitude-modulates the generated field by a connected scalar
field; this is an explicit project convention, not a recovered Gaea input rule.
Modifier operations are Clamp, Invert, Autolevel, Blur, Height offset, and Shaper.

The node category colors follow the resource and attribute findings recorded in
[the visual measurements](../../../docs/research/gaea-visual-tokens.json). Metadata similarity does not mean the
terrain algorithms match the vendor's implementation.

Material limitations:

- Erosion and Erosion2 currently use the same deterministic CPU droplet solver.
  Neither implements Gaea's proprietary erosion algorithms. All carried
  sediment is deposited before a droplet stops, giving a closed material boundary.
  Wear and Deposits accumulate actual transfers; Flow is a normalized visitation
  visualization rather than a physical discharge measurement.
- Terrain fields use normalized height and a finite domain with endpoint
  samples. There is no arbitrary world origin, tile exchange, layered material
  solver, or guaranteed preview/final erosion parity yet.
- SatMap exists as typed metadata for the node palette. RGB evaluation returns
  an explicit unsupported-operation error because `Evaluation` currently holds
  one scalar `Heightfield`.
- RAW16 and PGM16 exports are heightmap interchange, not Minecraft world files.
  `encode_raw16` returns little-endian samples; `encode_pgm16` returns a P5 header
  and big-endian samples. Both are fallible and reject malformed/non-finite
  fields. Out-of-range finite heights clamp at export.
- `Settings.max_y` is exclusive. Defaults are -64 through 319, with max_y=320.

Run the crate's invariant and numerical checks with:

```sh
cargo test -p gaea-terrain-core
```
