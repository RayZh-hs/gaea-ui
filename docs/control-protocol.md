# Native control protocol

Launch the desktop app with `--control 127.0.0.1:47821`. The channel binds only to loopback and uses newline-delimited JSON. Each request has `id`, `method` and `params`; its response echoes `id` with `ok` and either `result` or `error`. The UI thread executes requests through the same command session used by interactive controls.

```json
{"id":1,"method":"node.add","params":{"kind":"Perlin","x":250,"y":150,"tab":1}}
{"id":2,"method":"node.set_param","params":{"id":2,"key":"seed","value":2718}}
{"id":3,"method":"graph.connect","params":{"from":2,"to":3,"from_port":"Out","to_port":"In"}}
```

Node and edge IDs are returned by creation commands; do not assume example IDs. `ui.inspect` exposes current IDs and port locations. `--list-commands` prints the core command names.

| Area | Commands and parameters |
| --- | --- |
| Project | `project.new {name?}`, `project.demo {}`, `project.open {path}` or `{project}` or `{json}`, `project.save {path?}` |
| Nodes | `node.add {kind,x?,y?,tab?}`, `node.remove {id}`, `node.move {id,x,y}`, `node.rename {id,name}`, `node.set_param {id,key,value}`, `node.bypass {id,value?}`, `node.export {id,value?}`, `node.duplicate {id}` |
| Connections | `graph.connect {from,to,from_port,to_port}`, `graph.disconnect {id}`, `portal.toggle {id,value?}` |
| Editing | `edit.copy {ids}`, `edit.cut {ids}`, `edit.paste {x?,y?,tab?}`, `edit.undo {}`, `edit.redo {}` |
| Organization | `group.create {name?,nodes,color?}`, `group.collapse {id,value?}`, `tab.add {name?}`, `tab.move {id,tab}`, `note.add {text,x?,y?,tab?}` |
| Preview | `preview.lock {id}`; pass `null` to release. `ui.select {id}` or `{ids}` selects without locking. `ui.set {preview_port}` chooses an output. |
| View state | `ui.set` accepts `zoom`, `pan:[x,y]`, `compact`, `toolbox`, `data_view`, `grid`, `modifiers`, `tab`, `right_width`, `split`. `ui.frame {}` frames the graph. |
| Search | `ui.search {query?,category?,position:[x,y]?}` opens the same popup as Tab/right-click. |
| Inspection | `ui.inspect {}` returns project, UI state, panel/node/port rectangles and evaluation status. |
| Capture | `ui.screenshot {path}` requests a real native viewport screenshot, responding after readback and PNG write. |
| Height export | `terrain.export {id?,port?,path}` exports the requested scalar output to `.pgm` or little-endian `.r16`. |

`project.open/save` with a filesystem `path`, `terrain.export`, and `ui.screenshot` are native host services. Headless scripts use core project objects or JSON text and `--open`/`--out` for filesystem operations. Offscreen scripts support UI inspection and selection in addition to core commands.

A screenshot capture does not imply a vendor runtime observation. Native snapshots show this project's actual egui/wgpu output. Reference screenshots and decoded WPF measurements retain their own provenance.
