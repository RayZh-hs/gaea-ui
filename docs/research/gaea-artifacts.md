# Static findings from Gaea 2.3.1.0

This investigation reads the official Windows portable distribution and its saved examples. It establishes useful editor and graph contracts, but it does **not** extract a portable, reusable frontend. The shipped editor is a .NET 8 application with WPF dependencies. Recreating its workflow in this repository requires an original cross-platform editor and terrain engine.

No Gaea assembly was loaded into a CLR, executed, patched, or decompiled into copied implementation code. No vendor assets or example projects are included in the tracked repository. The observations below come from static PE/CLI metadata, CIL call relationships, and saved JSON fields. Suggested implementation choices are labeled separately.

## Artifact identity and reproducibility

Analyzed distribution: [official portable release](https://get.gaea.app/Release/Gaea-2.3.1.0.7z), archive SHA-256 `419ccf1ab3e9a61d9ac86c26825a3e26ccb190c7cfe54ab9a6011198943a6700`. The archive name and the assemblies identify version 2.3.1.0; this is a version-specific investigation, not a claim about every Gaea release.

| Artifact | SHA-256 | Module MVID |
| --- | --- | --- |
| Gaea.dll | `80d1fdfaafdcfdc764205c4914cbc7ad5f665a3ee9c48194ca494c792042a0dd` | `1e89416a-fdd2-2d50-b88d-a2c5ff98a5fd` |
| Gaea.Engine.dll | `5e3facd728157afa7cd445f64b65531762e819c0df5d7f3594f410adb800dd6f` | `1c2688c4-d162-2c72-9f7d-b58199709741` |
| Gaea.Nodes.dll | `c7f2d1710994208a8799b443d3810e13bd177066c941f219238212fb4641a3e4` | `d2846269-6929-79f4-0f87-7cc86346ab45` |

REA's `inspect_managed_artifact` classified all three as x86-64 CIL targeting `.NETCoreApp,Version=v8.0`, with complete admitted assembly metadata. Their names and MVIDs are build-local identities. Evidence M1–M3 records these facts.

The local, ignored evidence directory is `.local/gaea/evidence/`. `managed-static-bundle.json` contains the exported REA records. `example-schema.json` contains original aggregate schema facts and a SHA-256 for every inspected example. Reproduce the latter without dependencies or target execution:

```sh
python scripts/inspect-gaea.py /path/to/extracted/Examples > /tmp/gaea-schema.json
```

All **59** supplied `.terrain` examples were read: **659 node instances**, **106 referenced node types**, **771 stored connection records**, **2,207 ports**, **140 modifiers**, and **59 graph tabs**. All stored connection endpoint node IDs exist in their respective terrain. These counts cover the supplied examples, not the complete node catalog. One example, `Glacier - Complex Setup.terrain`, has a trailing comma; the script removes only trailing commas outside string literals for parsing, reports that relaxation, and hashes the unmodified source bytes. The script emits field names and counts, without copying saved parameter values or terrain geometry.

## Editor architecture

**Observed:** `Gaea.dll` references `PresentationFramework`, `PresentationCore`, `WindowsBase`, `System.Xaml`, `System.Windows.Forms`, Actipro WPF grids, and its Engine and Nodes assemblies. The exact type `QuadSpinner.Gaea.UI.Graph.GraphControl` is present. Its declared methods include node creation, validation and manipulation, grouping, copy/paste, viewport operations, and graph reconstruction. (M1, U1)

| Area | Observed declarations | What they establish |
| --- | --- | --- |
| Wiring | `CreateConnection`, `IsConnectionValid`, `ReverseConnection`, `ConveyRenderIntent` | The editor has explicit connection validation and render-intent handling. The complete rule set was not recovered. |
| Editing | `CopyNodes`, `CutNodes`, `PasteNodes`, `ReplaceNode`, `RecreateConnectionsElements`, `InterjectNodeInConnection` | These commands and reconnection operations exist; their exact edge cases require runtime verification. |
| Navigation | `ZoomAtPosition`, `ZoomSelection`, `ZoomExtents`, `PanToElementLocation`, `GetViewportFrustum` | Graph navigation and visible-region concepts exist. |
| Organization | `AddGroup`, `GroupCollapsed`, `GroupUnCollapsed`, `OnConvertGroupToTab`, `CreatePortalConnection` | Groups, tabs, and portal connections have explicit editor support. |
| Selection/layout | `HighlightAncestors`, `HighlightDescendants`, `SelectAncestors`, `SelectDescendants`, `LayoutGraph`, `SnapElementToGrid` | Dependency navigation and automatic layout/snapping commands exist. Their algorithms remain unknown. |

**Inference:** The node editor and graph model are distinct layers: the UI declares visual connection/node operations, while `Gaea.Engine.Fx` declares `Node`, `Port`, `Connection`, `ConnectionRecord`, `Terrain`, and `Project`. This separation is a useful reconstruction boundary. WPF references explain why the shipped frontend cannot simply be run as a Linux web component. The evidence does not prove that every engine subsystem is independent of Windows. (M1–M3, E1, U1)

## Saved graph contract

**Observed:** The examples are readable JSON with object-identity markers `$id`, `$ref`, collection wrappers `$values`, and CLR type-name strings `$type`. The structure is:

```text
Project
  Assets[]
    Terrain
      Nodes[id] → node parameters, position, ports, modifiers
      Groups / Notes / GraphTabs
      Width / Height / Ratio
    BuildDefinition / BuildProfiles
    State
```

Each node records `Id`, `Name`, a concrete `$type`, `Position` (`X`, `Y`), and ports. A connected input port stores a `Record` with `From`, `To`, `FromPort`, `ToPort`, and `IsValid`. This is a directed, named-port relation. The saved examples spell port flags as `PrimaryIn`, `PrimaryIn, Required`, `In`, `In, Required`, `PrimaryOut`, or `Out`. Some nodes expose extra inputs and several independent outputs. The metadata additionally declares `PortType` members such as `Agnostic`, `Collapsed`, and `PostProcess`; the sample set does not establish all combinations. (S1, E1)

Graph tabs save `Name`, `Color`, optional `Index`, `ZoomFactor`, and `ViewportLocation`. Asset `State` separately saves fields including `PreviewResolution`, `HDResolution`, `BakeResolution`, `SelectedNode`, `SelectedTab`, `UnderlayNode`, `Viewport`, and `NodeBookmarks`. Build definitions contain export resolution, tile/bucket settings, destination, and edge-blending settings. Display position and selection therefore have an identifiable storage boundary from node parameters and export configuration. (S1)

**Design choice for this project:** Represent the graph with explicit node and edge records, keep UI state separately, use stable node-definition IDs, and version the document format. A future importer can parse saved Gaea data as plain JSON and translate an explicit subset of known node types. Static schema observations do not establish full `.terrain` compatibility or recover omitted default parameter values.

## Node evaluation, cache, and parameters

**Observed:** `Node` declares `Build`, `CheckValidity`, `ApplyModifiers`, `Commit`, and `PostBuild`. `Commit` has an overload taking a port-name string, a `Map`, and render intent. Node data includes `IsDirty`, `BuildOrder`, `BuildTime`, `Resolution`, `CacheStatus`, `Thumbprint`, `Parity`, `LastParity`, `Jobs`, and `JobID`, plus state/cache/port-count/build-time events. `NodeState` declares `Unbuilt`, `Bypassed`, `Error`, `IsBuilding`, `Built`, `Baked`, and `BakedOffloaded`. These are declared states, not a recovered transition diagram. (E1)

`Cache` identifies both a node and a port, holds map data and a thumbprint, and declares `MarkStale`, `Offload`, `Reload`, `GetBakedMap`, and disposal methods. A static call edge from `Node.Touch` reaches `Guid.NewGuid` and `set_Thumbprint`. `UpdateParity` accesses current and previous parity strings and compares strings. (E1)

**Inference:** Per-port output caching, dirty state, and parameter fingerprints are deliberate architectural concepts. The findings support an original dependency-aware cache, but do not establish Gaea's exact invalidation traversal, fingerprint composition, job scheduler, cancellation guarantees, or parallel ordering. Some relevant internal names are obfuscated. (E1)

`ParameterAttribute` exposes default value, minimum/maximum, visibility, enabled state, and parameter type. The assembly also declares attributes for names, categories/toolbox placement, sliders, ticks, groups, custom controls, and ordered/dynamic ports. A node-definition registry with parameter schemas and generated property editors is an appropriate original design inspired by these metadata contracts. Exact property editor behavior was not inspected at runtime. (E1, T1)

The optional build-manager inspection found declared `JobManager`, `WorkerServer`, `Job`, `Worker`, `Bucket`, and their state types in a separate .NET 8 assembly. That is evidence of a separate job/worker model, not proof that this process governs interactive preview scheduling. (B1)

## Terrain algorithm outline and native boundary

These are **observed processing boundaries and parameter concepts**, not recovered numerical implementations:

| Family | Observed evidence | Useful original implementation direction |
| --- | --- | --- |
| Fractal noise | `Perlin.Build` reads scale, octaves, gain, seed, anisotropic scale/offset and warp settings, then calls `Noises.Perlin`; that wrapper calls `Core.RawNoise.Perlin`. | Implement seeded gradient noise, octave accumulation and domain warping with independently chosen formulas. |
| Hydraulic erosion | `Erosion2.Build` reads duration, downcutting, erosion scale, suspended/bed/coarse-sediment discharge controls, shape settings and seed. It calls `Erosions.PE` and commits four outputs; examples label outputs `Out`, `Flow`, `Wear`, `Deposits`. | Model water/sediment transport and publish terrain plus diagnostic maps. The choice between droplets, grid flux, or a hybrid solver remains open. |
| Erosion controls | `Erosion2.BuildInhibitors` calls slope and normalized-height helpers and handles directional precipitation/rain-shadow settings. | Construct spatial influence fields from slope, altitude and precipitation before simulation. |
| Thermal erosion | `Thermal2.Build` reads duration, strength, anisotropy, angle, feature scale and sediment removal, calls `Erosions.Thermal2`, and commits three outputs. | Implement talus/slope relaxation with optional directional bias and independently designed sediment handling. |
| Reusable modifiers | Examples attach modifiers such as height, slope, warp and blur to nodes; `Node` declares `ApplyModifiers`. | Model modifiers explicitly or compile them into an evaluation chain while preserving serializable parameters. |

Evidence N1 and N2 establish the wrapper paths. `Erosions.PE` calls `Engine.SyclFunctions.ParallelErosion.Simulation`, which accesses map arrays and invokes `ParallelErosionSimulationDelegate`. Thermal processing follows the analogous `SyclFunctions.Thermal2.ThermalSimulation` path. The delegates accept device identifiers, arrays of 32-bit floats, parameter structures, and an interop bridge. The bridge declares progress, cancellation, logging and memory-pressure delegates. This is a managed-to-compute boundary; the captured call graph does not identify or decode the actual native numerical kernels. (N2–N4)

The examples also include explicit `LoopBegin`, `LoopEnd`, `Route`, and `Switch` nodes. `LoopEnd.Build` has static calls to `Node.Build` and state associated with loop progress and seeds. This shows higher-level control nodes exist. It does not prove that arbitrary cycles are valid connections or that their semantics should be copied into this repository's initial DAG evaluator. (S1, N1)

## Coverage and remaining questions

| Investigation question | Status |
| --- | --- |
| Shipped editor framework and portable extraction boundary | Answered for these assemblies. |
| Saved project/node/port/editor-state schema | Answered for the 59 bundled examples; omitted defaults and full format remain unknown. |
| Editor command surface | Partially answered by exact declarations; runtime shortcuts, visual details and command edge cases were not tested. |
| Node/cache contracts | Partially answered; state fields and static relationships observed, scheduler/invalidation implementation unknown. |
| Terrain algorithm families and compute boundary | Partially answered; managed wrapper calls and parameter concepts observed, native equations unknown. |
| Linux behavior or pixel/numerical parity | Unresolved; no vendor runtime was executed. |

REA completely admitted Engine/Nodes member inventories, but whole-editor member inspection initially exceeded its 64 MiB representation budget. A subsequent exact-type selection for `GraphControl` and `Shell` succeeded with complete coverage of that selection. An attempted `QuadSpinner.Gaea.UI.Graph.NodeElement` name was unmatched; no claim is made about that nonexistent exact full name. Many private names and literals are obfuscated. Metadata and CIL edges cannot establish runtime branch selection, execution order, or visual behavior. No native disassembler session was opened.

## Evidence ledger

The full records and selected views are in the local REA bundle. These IDs identify retained parent evidence, rather than transient display summaries.

| Label | REA evidence ID / source | Scope |
| --- | --- | --- |
| M1 | `ev_c939b8b36bafc190520ef74f38b4b1cf2687ec581ef50a93520225e9a172d85e` | Gaea.dll metadata; references inspected through a retained view. |
| M2 | `ev_cd1a0cbf5eed185f06b02ede7a3703812b47f15fa8aaee7971cd12ac854508c0` | Gaea.Engine.dll metadata. |
| M3 | `ev_af3b3aa469b67087da0a9c7b31f66f3aa588daf2b6272176f31ad520bef6a286` | Gaea.Nodes.dll metadata. |
| T1 | `ev_57ebd91df5f83bff5d26d22560dca23ca7983a273be511f4799916cee3462cae` | Engine member inventory; all 824 declared types. |
| U1 | `ev_365dbf0169b5857725cf4528778a0a0e16350abcda6047524b5e65691f405556` | Exact GraphControl/Shell selection, 707 methods; unmatched NodeElement request retained. |
| E1 | `ev_7d37056f5b13799f6c14337ab9de21ef9f4719948ca2e369fc377f6effffde43` | Twelve selected graph/model/cache/parameter types and their call relationships. |
| N1 | `ev_d3e4a752940ab33f7c306c8e35a76c234d8aee90573f2d68b463758748b0d01d` | Eight selected node/noise/loop types and their call relationships. |
| N2 | `ev_ff0827063013b10e0ee8017dad2c9bdf5dbe9bd1d20b352fb5374daf240003e8` | Erosions and Noises wrappers. |
| N3 | `ev_8b37e9037fbb41bee7432ef5568702425b24464e44b22363c7e11a9864378a1a` | SYCL wrappers, Map, Sycl and InteropBridge. |
| N4 | `ev_2cb991befc6eef871944b920f64876462a33ba62ee26aae30efc89efc74fc92b` | Thermal/parallel erosion/queue delegate signatures. |
| B1 | `ev_0dbd7dfbf80c716eaa20bf3bb9c8e770777fd6304f837c9c6ce7f8e352bfed07` | BuildManager member inventory, 53 types and 266 methods. |
| S1 | `scripts/inspect-gaea.py` → `.local/gaea/evidence/example-schema.json` | Read-only analysis of all 59 examples; each source digest retained. |
