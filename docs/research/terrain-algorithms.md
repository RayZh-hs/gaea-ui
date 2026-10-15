# Terrain algorithm research and independent implementation blueprint

Research date: 2026-10-15. Scope: public QuadSpinner documentation and public primary algorithm references. This document contains **no recovered Gaea source, shader, assembly, or proprietary implementation**. It describes useful behavior contracts and independently implementable alternatives for a Minecraft landscape editor.

Evidence labels used below:

- **Documented**: the linked vendor documentation states the behavior. This is evidence of the public contract, not proof of an implementation detail or an observed run.
- **Reference**: an author or implementation maintainer describes a public algorithm. It does not establish that Gaea uses that algorithm.
- **Proposed**: a design choice for this project; requires implementation and validation.
- **Unknown**: neither documentation nor this investigation establishes the answer.

The source keys in the tables are local research identifiers, **not REA Evidence IDs**. This public-documentation pass did not analyze a Gaea executable or produce retained REA evidence.

## 1. Public behavior worth preserving

| Local source key | Documented Gaea behavior | Implication for an independent editor | Primary source |
| --- | --- | --- | --- |
| G-PERLIN | Perlin has FBM, Ridged, and Billowy variants; scale, octaves, gain, height, seed, and optional warp controls. QuadSpinner calls its base a terrain-oriented variant. | Offer familiar controls; define our own normalization and seed contract. The vendor's variant remains unknown. | [Perlin](https://docs.gaea.app/reference/nodes/primitive/perlin) |
| G-MOUNTAIN | Mountain uses a modulated Voronoi pattern with distortion. Its public controls include scale, height, style, bulk, seed, and offsets. | Cellular primitives are a useful second source of landforms alongside noise. | [Mountain](https://docs.gaea.app/reference/nodes/terrain/mountain) |
| G-WARP | Warp uses vector fields; controls include source, size, strength, complexity, roughness, seed, iteration mode, and edge behavior. | Treat displacement as a spatial operation with explicit sampling and boundary rules. | [Warp](https://docs.gaea.app/reference/nodes/modify/warp) |
| G-COMBINE | Combine accepts terrains, masks, and color maps; offers mathematical blend modes, ratio, masking, and output range processing. | Keep composition a small, predictable node with explicit type and range handling. | [Combine](https://docs.gaea.app/reference/nodes/utility/combine) |
| G-EROSION | Classic Erosion exposes duration, transport strength, rock softness, downcutting, scale, selective processing, and a deterministic option. It emits Wear, Deposits, and Flow. | Separate the terrain result from useful analysis maps; do not conflate transport capacity with material erodibility. | [Erosion](https://docs.gaea.app/reference/nodes/simulate/erosion) |
| G-EROSION2 | Erosion_2 has duration, downcutting, erosion scale, and distinct suspended, bed, and coarse sediment controls. | A future richer solver could distinguish material classes. This is unnecessary for a first editor. | [Understanding Erosion_2](https://docs.gaea.app/using/using-gaea/understanding-erosion/erosion_2/) |
| G-THERMAL | Thermal models talus/debris with duration, strength, a slope angle, settling, sediment removal, and scale controls. | Add a talus relaxation pass after hydraulic shaping. | [Thermal](https://docs.gaea.app/reference/nodes/simulate/thermal) |
| G-HEIGHT | Height selects an elevation range with soft boundaries. | A reusable elevation selector can drive terrain edits and block materials. | [Height](https://docs.gaea.app/reference/nodes/derive/height) |
| G-SLOPE | Slope selects an angle range with falloff and additional interpretation controls. | Compute physical slope from horizontal and vertical units. | [Slope](https://docs.gaea.app/reference/nodes/derive/slope) |
| G-CURVATURE | Curvature exposes horizontal, vertical, and averaged forms for selecting terrain structure. | A cheap curvature proxy is useful initially, but should be named as a proxy. | [Curvature](https://docs.gaea.app/reference/nodes/derive/curvature) |
| G-SCALE | Terrain Definition records physical width, maximum height, meters per pixel, and their relationship. | Resolution and physical scale must be independent project settings. | [Terrain Definition](https://docs.gaea.app/ui/interface/build-options/terrain.html) |
| G-TILES | Tiled export has overlap pixels, naming, and axis controls. | Store tile origin and orientation explicitly in exported metadata. | [Tiles](https://docs.gaea.app/ui/interface/build-options/tiles.html) |
| G-CACHE-LEGACY | Legacy Gaea documentation describes baked nodes as cut points that can avoid retaining upstream data. | Content-addressed cached outputs can make interactive evaluation practical. | [Legacy baking and caching](https://docs.quadspinner.com/Guide/Using-Gaea/Cache.html) |

Two details deserve explicit separation. In classic Gaea Erosion, a normal effect mask composites the processed terrain with the original, while selective processing changes a local simulation parameter; water and sediment can still affect other areas. Its documentation also describes approximate preservation of major erosion features between preview and final resolutions. Neither statement reveals the underlying solver. [Erosion documentation](https://docs.gaea.app/reference/nodes/simulate/erosion)

Current and legacy pages coexist, and terminology can refer to different node generations. These notes keep Classic Erosion and Erosion_2 separate and do not assume their determinism or execution models are interchangeable.

## 2. Proposed data and evaluation contract

Use a heightfield `h(x,z)` in floating point. Minecraft uses `y` for elevation, so keep `x,z` as the horizontal axes throughout the engine. A heightfield represents one surface elevation per horizontal position; caves, arches, and overhangs require a separate volume or signed-distance representation.

Each evaluated field should carry:

```text
width, depth                 number of samples
originX, originZ             world-space origin
spacingX, spacingZ           horizontal distance per sample
heightUnit                  world meters or blocks, explicitly named
samples                     Float32Array
rangePolicy                 raw | clamp01 | remap
channelMeaning              height | mask | water | wear | deposits | flow
algorithmVersion, seed      reproducibility and cache identity
```

For cell-centered samples, use `x = originX + (i + 0.5) * spacingX` and similarly for `z`. For a mesh with samples on its boundaries, use a separate vertex convention. Do not silently switch between `extent / N` and `extent / (N - 1)`.

Prefer physical heights internally. If an initial implementation uses normalized height, carry an explicit vertical scale and convert before slope, transport, or export. Masks belong to `[0,1]`; heightfields may validly exceed that range. Avoid rescaling a terrain because a small downstream edit changed its sampled extrema.

Cache keys should include node type/version, parameters, upstream result hashes, seed, world extent, sampling convention, resolution, and boundary conditions. Reproducibility should specify whether it means equal graph results on one backend or bitwise equality across CPU/GPU backends.

## 3. Noise, ridges, and cellular mountain bases

**Reference.** Gradient noise interpolates corner gradient contributions rather than independent random pixel values. Perlin's improved noise uses a quintic interpolation curve to make derivative behavior smoother. [Ken Perlin's reference](https://cs.nyu.edu/~perlin/noise/), [Perlin's explanation in GPU Gems](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-5-implementing-improved-perlin-noise)

**Proposed.** Start with deterministic seeded 2D gradient noise `N(p, seed)`, scaled to a documented bounded range. The fade curve is:

```text
fade(t) = 6*t^5 - 15*t^4 + 10*t^3
```

Build normalized fractional Brownian motion from octaves:

```text
F(p) = sum(i=0..octaves-1, gain^i * N(frequency * lacunarity^i * p, seed_i))
       / sum(i=0..octaves-1, gain^i)
height(p) = baseHeight + amplitude * (0.5 + 0.5 * F(p))
```

Here `frequency` is inverse world distance, `lacunarity` is the frequency multiplier, and `gain` is the amplitude multiplier. Changing preview resolution should not change those world-space inputs. Omit or filter frequencies above the sampling limit to reduce aliasing; document that high-resolution builds add fine detail.

An absolute value gives billowing forms; an inverted absolute value gives ridges. A stronger ridged variant weights later octaves using the previous ridge response, so fine detail follows larger structures. This feedback is a public multifractal technique described by libnoise. [libnoise RidgedMulti](https://libnoise.sourceforge.net/docs/classnoise_1_1module_1_1RidgedMulti.html)

**Proposed ridge recurrence:**

```text
weight = 1; sum = 0; bound = 0
for octave i:
    ridge = (1 - abs(N(p * frequency_i, seed_i)))^2
    signal = ridge * weight
    sum += amplitude_i * signal
    bound += amplitude_i
    weight = clamp(signal * feedback, 0, 1)
return sum / max(bound, epsilon)
```

This recurrence is our explicit design, not a reconstruction of Gaea's Ridged mode. Require bounded noise, positive amplitude weights, and a documented feedback range.

For a cellular base, hash integer world cells into feature points. Compute nearest and second-nearest distances `F1` and `F2` over enough neighboring cells for the chosen metric and jitter bound. A remapped `F2 - F1` can emphasize boundaries; distance to a point produces isolated peaks or depressions. Warp the coordinates and combine the result with a broad envelope. QuadSpinner documents a Voronoi contribution to Mountain, but its metric, point process, modulation, and remapping remain unknown. [Mountain source](https://docs.gaea.app/reference/nodes/terrain/mountain)

## 4. Domain warp and compositing

**Reference.** Displacing a source's sample coordinates using other noise fields is a public procedural technique. [libnoise Displace](https://libnoise.sourceforge.net/docs/classnoise_1_1module_1_1Displace.html), [libnoise Turbulence](https://libnoise.sourceforge.net/docs/classnoise_1_1module_1_1Turbulence.html)

**Proposed:**

```text
w(p) = (F(p * warpFrequency, seedX), F(p * warpFrequency, seedZ))
warped(p) = source(p + warpDistance * w(p))
```

Use independent seeds for the vector components. Warp distance is in world units. Evaluate procedural upstream fields at the displaced world position when possible; otherwise bilinearly sample the input raster. Clamp, mirror, repeat, and world-query boundaries are distinct policies. Mirroring a finite bitmap does not make independently generated world tiles continuous.

The maximum displacement determines the required input neighborhood. Iterative warping can increase that bound. Large displacements can fold features or exaggerate undersampling; a smaller preview cannot resolve every high-frequency warp.

For a small initial Combine implementation, define the following operations explicitly:

| Operation | Proposed field equation |
| --- | --- |
| Blend | `lerp(A, B, t)` |
| Add | `A + t * B` |
| Subtract | `A - t * B` |
| Multiply | `lerp(A, A * B, t)` |
| Min / Max | `lerp(A, min(A,B), t)` / `lerp(A, max(A,B), t)` |
| Difference | `lerp(A, abs(A-B), t)` |

For a mask `M`, use `t = opacity * clamp(M,0,1)` and document that white applies the operation. This is this project's convention; Gaea's port ordering and ratio behavior must not be inferred from these formulas. Clamp, preserve raw values, and explicit remap should be separate output choices. Public Gaea Combine documentation establishes mathematical blending and range choices, but some division and color blend variants have underspecified scaling. [Combine source](https://docs.gaea.app/reference/nodes/utility/combine)

## 5. Hydraulic erosion: practical first solver and later research path

**Reference.** A small CPU particle simulation is a practical starting point: droplets follow a height gradient, transport sediment, deposit material, and evaporate. A public implementation exposes inertia, carrying capacity, erosion/deposition rates, and particle lifetime. [Sebastian Lague's implementation](https://github.com/SebLague/Hydraulic-Erosion/blob/master/Assets/Scripts/Erosion.cs)

**Proposed initial outline** — mathematical sketch, not production code:

```text
for each deterministically seeded droplet:
    choose world position p from precipitation distribution
    sediment = 0; water = initialWater; speed = initialSpeed
    repeat for bounded lifetime:
        direction = normalize(inertia*direction - (1-inertia)*gradient(h,p))
        q = p + stepDistance*direction
        dh = sample(h,q) - sample(h,p)
        capacity = K * water * speed * max(-dh/stepDistance, minimumSlope)
        if dh > 0: deposit min(sediment, dh) at p
        else if sediment > capacity: deposit a fraction of the excess
        else: erode a limited amount, weighted by local softness
        update sediment by the actual material transferred
        speed = sqrt(max(0, speed*speed - 2*gravity*dh))
        water *= exp(-evaporationRate*stepTime)
        p = q
    account for remaining sediment and boundary export
```

This schematic shares the public particle model family; it deliberately defines its own energy sign and guards. Bilinear samples, normalized erosion brushes, bedrock constraints, and units still need implementation. Compare flat, ramp, cone, basin, and ridge inputs before judging appearance.

Project-specific requirements are more important than adding many sliders:

- Accumulate **wear** from actual removals and **deposits** from actual additions. A simple before/after difference loses the history when both occur in one cell.
- Define **flow** precisely, for example integrated water traversal per unit area. Do not present droplet visit count as a physical discharge measurement.
- Record sediment that leaves the domain. Deposited material, suspended material, eroded material, and exported material should approximately balance.
- Use a fixed PRNG and deterministic droplet order initially. Parallel writes to one heightfield need a deliberate reproducibility strategy.
- Give precipitation, softness, and carrying capacity separate scalar fields. A parameter mask can have downstream influence outside its original area; an output blend mask is a different operation.
- Keep particle spacing, brush radius, path length, and transport in physical units. A constant particle count and fixed pixel-radius brush do not provide resolution-independent erosion.

For a later GPU solver, Mei, Decaudin, and Hu (2007) is a useful primary research starting point: terrain/water fields, water velocity, erosion/deposition, and sediment transport form distinct stages. This is a research direction, not an identification of Gaea's implementation. The publication metadata page was accessible in search; fetching its full paper through the research browser was unsuccessful. [Author publication page](https://evasion.imag.fr/Publications/2007/MDH07/)

Šťava and colleagues' 2008 paper is directly available from a participating research group. It combines fast and slow water erosion, material layers, and gravity-driven bank slippage. That provides a stronger professional roadmap than adding detail noise to every stage, especially when different rock materials should weather differently. [Primary paper PDF](https://www.cs.purdue.edu/cgvlab/www/resources/papers/Stava-2008-Interactive_Terrain_Modeling_Using_Hydraulic_Erosion.pdf), [publication record](https://www.cs.purdue.edu/cgvlab/www/publications/Stava08SCA/)

## 6. Thermal erosion and masks

**Proposed talus relaxation.** For adjacent cells `i,j` separated by physical distance `d`, define excess slope height:

```text
excess(i,j) = max(0, h[i] - h[j] - tan(talusAngle) * d)
```

Transfer a bounded fraction of material from high cells to lower neighbors, accumulating into a separate delta buffer. Normalize outgoing transfers so one cell cannot export more loose material than it has. Apply all deltas simultaneously. A strict available-material constraint and explicit outflow accounting make this more useful than an unconstrained blur. The public Thermal node suggests the artist-facing control family; this formula does not claim to reproduce it. [Thermal source](https://docs.gaea.app/reference/nodes/simulate/thermal)

**Proposed selectors.** For height `h` in physical units, central differences give:

```text
dx = (h[x+1,z] - h[x-1,z]) / (2 * spacingX)
dz = (h[x,z+1] - h[x,z-1]) / (2 * spacingZ)
slopeAngle = atan(sqrt(dx*dx + dz*dz))
normal = normalize((-dx, 1, -dz))
```

With `smoothstep(a,b,v)` and feather width `f > 0`, a soft band is:

```text
band(v, low, high, f) = smoothstep(low-f, low, v)
                       * (1 - smoothstep(high, high+f, v))
```

Handle zero feather as a separate hard threshold. This supports height and slope bands. Multiply masks for intersection, use maximum for a permissive union, and `1-M` for inversion. These are explicit fuzzy-mask conventions, not probability calculations.

A discrete Laplacian can be an inexpensive convexity/concavity proxy. Name it accordingly; true planform and profile curvature require additional derivative definitions and sign conventions. Do not label that proxy as Gaea's Curvature implementation. Useful Minecraft material masks include high-altitude gentle surfaces for snow, steep surfaces for exposed rock, deposited low slopes for soil, and flow-adjacent lowlands for wet materials.

## 7. Minecraft mapping, precision, and tiles

Minecraft's official creator documentation defines chunks as 16 blocks across each horizontal axis. Export tiles should therefore have dimensions aligned to multiples of 16 blocks, while simulation tiles may be much larger. [Microsoft's chunk definition](https://learn.microsoft.com/en-us/minecraft/creator/documents/simulationrenderdistanceguide?view=minecraft-bedrock-stable)

**Proposed export mapping:**

```text
surfaceY(x,z) = clamp(round(baseY + heightScale * h(x,z)), minY, maxYExclusive-1)
```

Choose `heightScale = 1` when `h` already stores block heights. Otherwise record the conversion. The `round` policy is an editor choice; another exporter could use floor. Store both the chosen policy and world origin. A profile for a modern vanilla Overworld can use `minY = -64` and `maxYExclusive = 320`; verify the actual target edition, version, and dimension instead of hard-coding this everywhere. Official 1.18 release notes document the expanded height range. [Mojang's Bedrock 1.18 notes](https://feedback.minecraft.net/hc/en-us/articles/4414284658701-Minecraft-Caves-Cliffs-Part-II-1-18-0-Bedrock)

Keep the floating-point terrain until the last step; quantizing before erosion or slope estimation causes block stair artifacts. Export normalized 16-bit grayscale as `round(clamp(h01,0,1)*65535)` with a sidecar containing physical scale, origin, axis order, and range. The grayscale image alone is insufficient to recover world heights. A height image is an interchange artifact; it is not a Java region file, Bedrock world, schematic, or materialized block volume.

**Proposed seam rules:**

1. Sample all procedural sources in absolute world coordinates. A chunk's seed must not restart its noise pattern.
2. Use halo cells for local filters and derivatives, then crop the core. Compose halo requirements across the graph; a blur after a warp can need both neighborhoods.
3. Use floor division for negative chunk coordinates: `chunkX = floor(worldX/16)`, `localX = worldX - 16*chunkX`. Language remainder operators often need correction for negative inputs.
4. Avoid per-tile autolevel and histogram equalization. They give different mappings to neighboring parts of the same landscape. Use an explicit shared remap or one global range pass.
5. Solve hydraulic transport over a shared domain, or exchange water, sediment, and terrain boundary state between solver tiles. A small image overlap cannot generally repair independent river systems.
6. For a first large export, erode one shared raster and split afterward. This uses more memory but gives a clear correctness baseline before adding a distributed solver.

Rendering adjacent tiles without a visible gap is weaker than hydraulic continuity. A halo is sufficient for a known finite stencil footprint; long-running transport and drainage can have much larger dependencies. Preview-to-final visual consistency therefore needs deliberate multiscale design and measurement.

## 8. Suggested implementation order and meaningful checks

These are independent project proposals, not recovered Gaea architecture.

| Stage | Useful capability | Verification that establishes something material |
| --- | --- | --- |
| 1 | Noise, ridges, combine, transforms, warp, height/slope masks | Fixed seed repeatability; same world sample across tile boundaries; planar slope in physical units; explicit range behavior |
| 2 | Worker-based preview evaluation and immutable cached fields | Stale result cancellation; upstream edits invalidate affected descendants; versioned cache keys |
| 3 | CPU hydraulic erosion plus talus settling | Flat/ramp/cone/basin fixtures; finite samples; approximate sediment balance; documented boundary flux |
| 4 | Heightfield and material-mask interchange | Known heights round-trip with metadata; negative world origins map correctly; target dimension bounds enforced |
| 5 | Larger domains, GPU or native backend, layered materials | Comparison to CPU reference; seam tests; bounded memory use; measured preview/final feature drift |

## 9. Checklist, confidence, and open questions

| Research question | Status | Confidence and boundary |
| --- | --- | --- |
| What basic generation/composition/masking behavior is publicly documented? | Answered | High for the cited public contracts; no runtime verification. |
| What independently implementable algorithms can provide comparable categories of output? | Answered as a design outline | Established algorithm families; quality and performance remain unmeasured in this project. |
| What exact algorithms, constants, or data structures does Gaea use? | Unresolved | No binary analysis in this pass. Public descriptions do not establish them. |
| How does Gaea preserve erosion features across resolutions? | Unresolved | The goal is documented; the implementation is unknown. |
| Do Gaea's current and legacy erosion nodes have identical determinism, masks, or GPU behavior? | Unresolved | Different generations must be checked separately. |
| What does a professional Minecraft pipeline need beyond a heightfield? | Partially answered | Block/material rules, water, biomes, and volume features need independent design and target-format research. |
| Can independently eroded tiles be made consistent with simple overlap? | Answered negatively for the general case | Transport is nonlocal; the proposed shared-domain baseline still requires implementation. |

The cited documents are sufficient to define a useful initial node vocabulary and algorithm roadmap. They do not establish that a faithful Gaea solver or its frontend has been extracted. Keep this distinction in future implementation notes, benchmarks, and user-facing descriptions.
