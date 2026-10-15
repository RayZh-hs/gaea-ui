# Measured Gaea editor visuals

The visual reconstruction now has literal evidence from Gaea **2.3.1.0's shipped WPF templates**, rather than a generic dark node-editor interpretation. The actual templates establish node dimensions, typography, port shapes, wire thickness, category colors, and a graph surface without a grid by default. These measurements are inputs to an original native renderer. They do not establish overall pixel parity with a running Windows application.

The machine-readable subset is [gaea-visual-tokens.json](gaea-visual-tokens.json). All dimensions below are **WPF device-independent pixels (DIP)**. A source screenshot's image pixels must not be substituted for DIP without establishing its display scale and graph zoom.

## Source and extraction boundary

The inspected `Gaea.dll` SHA-256 is `80d1fdfaafdcfdc764205c4914cbc7ad5f665a3ee9c48194ca494c792042a0dd`. REA metadata evidence `ev_c939b8b36bafc190520ef74f38b4b1cf2687ec581ef50a93520225e9a172d85e` identifies its single private resource, `pxrO`: 4,521,235 bytes at file offset 969,996, SHA-256 `4f14e1f6a724bec68ff5f8232fce842a1507764c5882ac0dff1831f313286486`.

Static inspection of the resource envelope and resolver allowed the carrier bytes to be decoded as data. The resulting **resource-only PE** is 4,520,960 bytes, SHA-256 `87b3c0098f59ab10f3f5c9121594b96f79b3ca210e1f9a01242cec7807c1f4a3`. Its resource catalog contains `Gaea.g.resources`, message resources, and packed string/numeric tables. No target assembly was loaded, no target initializer was invoked, and no Gaea runtime was launched.

An explicitly supplied local `ilspycmd` **11.1.0.9782** decoded 15 relevant BAML entries to XAML. The raw carrier, derived PE, decoded XAML, and focused static C# representations remain under ignored `.local/gaea/`. The tracked repository contains original measurements and extraction tooling, not copied vendor templates or font binaries.

Reproduce the resource pass with Python, OpenSSL, and an existing ILSpy command:

```sh
python scripts/inspect-gaea-resources.py \
  .local/gaea/portable/Gaea.dll .local/gaea/visual-new \
  --ilspycmd .local/gaea/tools/ilspycmd --extract-xaml --numeric-constants
```

The output directory must be new or empty. The script validates the exact source SHA-256 before using this build's resource layout. Its `resource-provenance.json` records source and derived hashes, tool version, resource entry paths and decoded XAML hashes. It deliberately does not claim support for arbitrary Gaea builds.

## Standard node

The source is `Gaea.g.resources/ui/themes/styles/graph/nodeelement.baml`.

| Element | Literal template value |
| --- | --- |
| Main grid | Width 230; minimum width 120; minimum height 80; automatic height |
| Main border | Rectangle; radius 4 on both axes; stroke 2; round dash caps |
| Body fill | `NodeBg` = `#1a1b1d` |
| Building fill | `NodeBgBuilding` = `#010101` |
| Category icon | 20 × 20; margin left 18, top 14; aligned top left |
| Title | Segoe UI, 13, Semibold; margin `50,14,25,0`; maximum width 100; character ellipsis |
| Input port grid | Margin `8,40,0,20`; left/top aligned |
| Output port grid | Margin `0,40,8,20`; right/top aligned |
| Build-time label | Monospace resource, size 10; bottom right; `ParamsN-Color6` = `#495057` |
| Progress bar | Height 1; margin 3; top aligned |
| Mask port | Bottom-left attachment, margin `6,0,0,-18`; muted magenta |
| Status icons | Locked/underlay 16 × 16; exporting 14 × 14 |

The title and icon use the category brush. There is no separate bright, filled title bar in the recovered template. The standard node is not invariably 230 × 80: its port rows participate in automatic height. With a 40-DIP top margin, 20-DIP bottom margin and 16-DIP row definitions, four visible rows require at least 124 DIP. That final height is a layout inference from literal constraints, not a runtime screenshot measurement.

Selection uses `EffectiveBorderBrush`, `EffectiveSelectionBorderBrush`, and `EffectiveSelectedBackground`. The static callback changes category-versus-neutral treatment based on `User.Options.ClassicNodeStyle`, assigned to the `UseModernTemplate` property. Literal resources include `NodeBgSelected=#050505` and `NodeBorderSelected=#797979`, but the selected fill and border cannot be treated as unconditional constants. The older public full-interface screenshot shows a category-colored selected border; the reconstruction should preserve an explicit style choice rather than conflating all states.

State-specific declarations include dashed `1 2` borders for unbuilt/error/baked states, `2 4` for bypassed (opacity 0.8), and `4 6` for offloaded baked nodes. Error and bypassed states change their accent brushes. These are template declarations; precedence with later dynamic bindings still requires runtime verification.

## Other node scales and ports

Compact nodes are **170 × 64**, with title centered vertically at left margin 80 and icon at left margin 45. Small nodes are **64 × 64**, with a centered icon and a size-10 title below the body (`4,0,0,-16` margin). Both use centered port grids with margins `5,14,0,0` and `0,14,5,0`. Compact/small nodes can collapse multiple ports; the full static mode logic should not be approximated by drawing every standard port inside a 64-DIP square.

The port template is `ui/themes/styles/graph/portelement.baml`. Focused static inspection of `NodeElement.InitializePorts` and `AddRowDefinitions`, with this build's numeric table decoded as data, establishes the 16-DIP row pitch.

| Port detail | Literal value |
| --- | --- |
| Template slot | 20 × 12 |
| Visible dot | 8 × 8; radius 4 |
| Hit rectangle | Height 20; extends 4 DIP beyond the nominal right margin |
| Label | Size 10, Semibold, `Label-Default=#909090` |
| Input label margin | `18,0,-55,0`; left aligned |
| Output label margin | `-35,0,18,0`; right aligned |
| Disconnected/connected dot opacity | 0.4 / 1.0 |
| Portal badge | Height 18; minimum width 36; corner radius 9; label size 11 |
| Collapsed port | Visible bar width 18 |
| Simplified port | 24 × 16; square corners; ordinary labels hidden |

The simplified node presentation hides its icon and build/status strip, increases title size to 24, and uses a square outline with stroke 3. The progress bar becomes height 3 with margin 6. These are zoom/simplification states, distinct from the explicit Small node size.

## Connections and graph surface

`ui/themes/styles/graph/connection.baml` sets normal wire thickness **2**, selected thickness **3**, and an invisible hit stroke of **8**. The ordinary path uses flat end caps and a bevel join in the template. Static `ConnectionElement` code establishes normal routed points: source, a point 24 DIP to its right, a point 24 DIP to the target's left, target. This creates horizontal leads and a diagonal middle segment. The optional Bezier mode uses horizontal control offsets of 30 DIP. Simplified routing at distant zoom uses a straight segment. A proximity branch uses 8-DIP leads; its full compact-node condition is retained in local static evidence.

The temporary connection preview uses stroke 1.5, dash `2 3`, a pale-yellow-to-gold gradient and an animated dash offset from 0 to -16 over one second. These values describe the preview trigger, not every established connection's final color.

`areas/grapharea.baml` gives the containing panel `Panel-Background=#2a2a2a`. The graph template's canvases are transparent. Although `dark.baml` declares `GraphSurface=#323232`, the recovered graph template does not apply that brush; using it as the visible background would be an unsupported assumption. Public interface screenshots independently show the dark panel presentation.

The graph template sets `ShowGrid=False`; user preferences can override it. When enabled, grid layers are 10-DIP cells with `#333333`, 100-DIP cells with `#3f3f3f`, and 500-DIP cells with `#444444`, all stroke 1. The fine layer is suppressed in the corresponding zoomed-out trigger. The grid's object name contains "dots", but the recovered geometry draws cell edges.

Graph tabs occupy a 26-DIP strip. Their template height is 25, minimum tab width 135, monospace size 11, text margin 24 on each horizontal side, a 3-DIP color swatch and border thickness 1.5. A bottom-left graph status strip has height 26 and minimum width 128.

## Color and menu measurements

The category brushes in `ui/themes/colors/dark.baml` are:

| Category | RGB |
| --- | --- |
| Primitive | `#94ac5c` |
| Terrain | `#55a07a` |
| Modify | `#5892a5` |
| Surface | `#a2dcbe` |
| Simulate | `#d39467` |
| Derive | `#ad5590` |
| Colorize | `#60538f` |
| Output | `#c86275` |
| Utility | `#b390a6` |

Focused static inspection also recovered actual node attributes from `Gaea.Nodes.dll`: Perlin declares category **Primitive**, family **Basic**; Mountain declares category **Terrain**, family **Primitive**; Erosion2 declares category **Simulate**, family **Erosion**; Combine declares category **Utility**, family **Routing**. `NodeElement.SetNodeColor` constructs a resource key from an eight-character prefix and a `NodeCategory`, retrieves a solid brush and applies it. The `Toolbox-*` resource names and observed category attributes therefore support static-derived node colors Perlin `#94ac5c`, Mountain `#55a07a`, Erosion2 `#d39467`, Combine `#b390a6`. The packed prefix string was not decoded, so this is a named-resource inference grounded in the actual assignment structure, not a runtime color sample. A node's family name should not be confused with its category.

Property-editor coloring follows a different mechanism. `EditorBase.CreateParameters` uses a property ordinal modulo eight, advances a three-way selector at group-attribute boundaries, and resolves the selected brush before creating the property control. The resource dictionary contains three eight-entry palettes `ParamsX`, `ParamsY`, and `ParamsZ`, recorded literally in the token file. Their exact cyclic prefix order remains unresolved. The official Perlin screenshot supports Noise using the gold-to-green palette, Warp cyan, and Transform gold-to-magenta, but that group assignment is an inference from a different version's image. Assigning all property controls the node-category color would not reproduce this behavior.

Relevant neutral brushes are label `#909090`, emphasized label `#dddddd`, menu background `#202020`, menu foreground `#e0e0e0`, hover `#353535`, menu border `#2f2f2f`, textbox background `#101010` and focused textbox border `#1492e6`. The toolbox button resource is `#232323`; a lossy documentation screenshot's dominant button pixel is `#242424`, so the literal template takes priority.

`Default-Menu-Item` in `menus.baml` uses the interface font at size 11, minimum width 190 and padding `2,6`, with 30-DIP icon and 20-DIP arrow columns. The submenu border has radius 6, padding 1 and border 1. These are default menu metrics; toolbar items and toolbox categories have different keyed styles and triggers. `Toolbox-Border` declares padding `4,3,4,4`, border 1, margin 40 and a shadow with blur 35, depth 8 and opacity 0.6. They should not all be applied to every popup.

The global resource dictionary declares `Font-Interface=Segoe UI`, `Font-Header=Segoe UI Semibold`, and `Font-Monospace=../../Resources/Fonts/#GaeaMono Fixed`. This machine has Segoe UI Variable Static Text and Semibold available for runtime loading. That font is a substitute for the declared classic Segoe UI face: glyph widths, hinting and rasterization have not been proved equal. Bundled GaeaMono OTF binaries were cataloged and remain local; they are not redistributed.

## Independent screenshot evidence and limits

The official [user-interface documentation](https://docs.gaea.app/ui/index.html) links a [full interface image](https://docs.gaea.app/.data/ui/index/complete-ui.webp) and an [annotated interface map](https://docs.gaea.app/.data/ui/index/main-ui-annotated.webp). They serve as composition references, separately from the 2.3.1.0 artifact values. The full image visibly identifies **Gaea 2.2.7.0 Dev**; it is not same-version runtime evidence. Its 3840 × 2088 pixels also do not establish a 1:1 relationship with WPF DIP or the current graph zoom.

| Local image | Dimensions | SHA-256 |
| --- | --- | --- |
| `.local/reference/gaea-complete.webp` | 3840 × 2088 | `e2360a13a8f1733714988df36f21aa41824f252f19a4c587887dc0032b473da6` |
| `.local/reference/gaea-annotated.webp` | 1921 × 1080 | `1f4d1391d5246e0b0c27608bd66b623beaafb6ff058361162e1c00a25b2aaeaf` |
| `.local/reference/gaea-toolbox.webp` | 213 × 744 | `dee808afb30c330b615b9b4121d57c7c1379d329be5036966a96def8d2ea3dd4` |
| `.local/reference/gaea-search.webp` | 724 × 753 | `fa1c9ffe6b5dc35158b42336b978f4dbe9c936b2c9b314cf6b1b63539ae78fc5` |

The local resource provenance manifest records the decoded template hashes. For example, node XAML hashes to `d948bf6e03749e350d81db99d1d467bf2de3335cdc4855440146167d56efb55c`, port XAML to `963c60eb606e45de4cc63a634ca1130b84a48ea400c082c84aae45e8eaf573a5`, graph XAML to `4387b333eeb52996bb3bbaa54978268f279d6078cd92c49540af64f67f789269`, and dark-color XAML to `1a5b2a39fceab3e5a45bc8b11390098f554fdf1104d4aeae9c446e1aece54698`. These are ILSpy-derived representations, not original source files.

Still unresolved: final state/style precedence, exact graph zoom thresholds, complete icon geometry and assignments, source font availability on every platform, Windows text antialiasing, DPI-dependent layout rounding, and runtime command edge cases. A claim of pixel parity requires same-version Windows captures at a known scale and state, followed by image comparison. This static pass substantially improves the measurement basis but does not substitute for that validation.
