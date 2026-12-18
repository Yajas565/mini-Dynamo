# Architecture Explorer

An interactive engineering workspace for the Mini Dynamo blueprint. It renders every view from the shared data model in [`data/`](data), the same files that generate the markdown docs, so the diagrams, catalogs and explorer cannot disagree.

**Open it:** [`../../src/index.html`](../../src/index.html) directly in a browser (it is self-contained: no server, no network, no paid service).

## Layout

| Area | What it shows |
|---|---|
| Top bar | Search (`/`), the 11 architecture layers, zoom, fit, collapse groups, reset layout, timeline toggle |
| Left panel | Filters (edge mode, component group, requirement focus) and catalogs: layers, components (as a process tree), interfaces, requirements (BR/FR/NFR/rules), data models and state machines, workflows, failure modes, tests and experiments, ADRs, milestones |
| Center canvas | Nodes, directed edges labeled with interface IDs, groups (processes, trust boundaries), per-layer descriptions |
| Right panel | **Inspector** for the selected item, and a **Notebook** with the documentation as cells |
| Bottom panel | Request lifecycle timeline: play any workflow step by step and watch the packet move along the interface it uses |

## Interactions

- Click a **component** to highlight all incoming and outgoing connections and its neighbors.
- Click an **interface** (edge label or catalog) to highlight its source and destination.
- Click a **requirement** to highlight the components and interfaces that implement it.
- Click a **data entity** to highlight its owner and every component that reads it (best seen in *Data Architecture*).
- Click a **test, ADR, milestone or failure mode** to see its footprint.
- Click a group title to **collapse/expand** it; drag nodes to rearrange; **Reset** restores the computed layout.
- Any `ID` chip anywhere (inspector, notebook, timeline) navigates to that item; with the Notebook tab open, canvas selection scrolls the notebook to the matching cell and vice versa.
- Deep links: `index.html#IF-010` opens with that item selected.
- Keyboard: `/` search, `Enter` select first match, `Esc` clear, `←`/`→` step through a workflow.

## Development

```bash
npm run build   # inline src/, public/index.html and data/*.json into ../../src/index.html
npm run serve   # build and serve on http://localhost:5173
npm run check   # build, then run the architecture consistency tests
```

No dependencies. `src/app.js` is plain JavaScript and SVG; `src/styles.css` holds all styles; `public/index.html` is the template. After changing anything in `data/`, also run `python3 tools/generate_docs.py` from the repo root (the tests fail if either output is stale).

## Data model

| File | Contents |
|---|---|
| `components.json` | containers (processes) and components, including externals |
| `interfaces.json` | every interface with its full contract |
| `requirements.json` | business, functional, non-functional requirements and business rules |
| `data-models.json` | entities and state machines |
| `workflows.json` | sequence workflows (with illustrative timings) and failure modes |
| `tests.json` | tests and experiments, with what each verifies |
| `architecture.json` | layers, ADRs, milestones, limitations, extensions, Dynamo comparison and research evidence, freeze checklist |

The schema for interface records is [`schemas/interface.schema.json`](../../schemas/interface.schema.json); cross-file integrity rules live in [`tests/architecture`](../../tests/architecture).
