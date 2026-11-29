#!/usr/bin/env python3
"""Generate Mini Dynamo docs and diagrams from docs/architecture-explorer/data/*.json.

The JSON files are the single source of truth. This script writes:
  * fully generated files (catalogs, SRS tables, traceability, ADRs, roadmap, diagrams)
  * the regions between <!-- GENERATED:name --> and <!-- /GENERATED:name --> markers
    inside hand-written docs (00, 01, 03, 11).

Usage:
  python3 tools/generate_docs.py          # write files
  python3 tools/generate_docs.py --check  # exit 1 if any file is stale (used by CI / tests)
"""
from __future__ import annotations

import json
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "docs" / "architecture-explorer" / "data"
DOCS = ROOT / "docs"
HEADER = "<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->\n\n"


# --------------------------------------------------------------------------- model
def load():
    m = {}
    for name in ["components", "interfaces", "requirements", "data-models", "workflows", "tests", "architecture"]:
        m[name] = json.loads((DATA / f"{name}.json").read_text())
    return Model(m)


class Model:
    def __init__(self, raw):
        self.raw = raw
        self.containers = raw["components"]["containers"]
        self.components = raw["components"]["components"]
        self.interfaces = raw["interfaces"]["interfaces"]
        self.br = raw["requirements"]["business"]
        self.fr = raw["requirements"]["functional"]
        self.nfr = raw["requirements"]["nonfunctional"]
        self.rules = raw["requirements"]["rules"]
        self.entities = raw["data-models"]["entities"]
        self.state_machines = raw["data-models"]["state_machines"]
        self.workflows = raw["workflows"]["workflows"]
        self.failure_modes = raw["workflows"]["failure_modes"]
        self.tests = raw["tests"]["tests"]
        self.experiments = raw["tests"]["experiments"]
        self.arch = raw["architecture"]
        self.by_id = {}
        for coll in [self.containers, self.components, self.interfaces, self.br, self.fr, self.nfr,
                     self.rules, self.entities, self.state_machines, self.workflows, self.failure_modes,
                     self.tests, self.experiments, self.arch["adrs"], self.arch["milestones"],
                     self.arch["limitations"], self.arch["extensions"], self.arch["layers"],
                     self.arch["assumptions"], self.arch["open_questions"]]:
            for item in coll:
                self.by_id[item["id"]] = item

    def name(self, i):
        x = self.by_id.get(i)
        return x["name"] if x and "name" in x else i

    def label(self, i):
        return f"{i} {self.name(i)}" if i in self.by_id else i

    # derived relations ---------------------------------------------------
    def tests_for(self, key, value):
        return [t["id"] for t in self.tests if value in t.get(key, [])]

    def frs_for_component(self, cid):
        return [f["id"] for f in self.fr if cid in f["components"]]

    def nfrs_for_component(self, cid):
        return [n["id"] for n in self.nfr if cid in n["components"]]

    def ifs_in(self, cid):
        return [i["id"] for i in self.interfaces if i["destination"] == cid]

    def ifs_out(self, cid):
        return [i["id"] for i in self.interfaces if i["source"] == cid or cid in i.get("also_used_by", [])]

    def frs_for_interface(self, iid):
        s = set(self.by_id[iid].get("requirements", []))
        s |= {f["id"] for f in self.fr if iid in f["interfaces"]}
        return sorted(s)


def md_table(headers, rows):
    def cell(v):
        if isinstance(v, (list, tuple)):
            v = ", ".join(str(x) for x in v) if v else "-"
        v = "-" if v in (None, "") else str(v)
        return v.replace("|", "\\|").replace("\n", "<br>")
    out = ["| " + " | ".join(headers) + " |", "|" + "|".join("---" for _ in headers) + "|"]
    out += ["| " + " | ".join(cell(c) for c in r) + " |" for r in rows]
    return "\n".join(out) + "\n"


def bullets(items):
    return "\n".join(f"- {x}" for x in items) + "\n" if items else "- none\n"


def mm_id(i):
    return re.sub(r"[^A-Za-z0-9_]", "_", i)


# --------------------------------------------------------------------------- mermaid
def mermaid_layer(m: Model, layer_id: str) -> str:
    layer = m.by_id[layer_id]
    lines = ["flowchart LR"]
    nodes = []
    for gi, g in enumerate(layer["groups"]):
        lines.append(f'  subgraph G{gi}["{g["label"]}"]')
        for n in g["nodes"]:
            nodes.append(n)
            shape = ('(["', '"])') if n.startswith("X-") else ('["', '"]')
            if n.startswith("DM-"):
                shape = ('[("', '")]')
            lines.append(f'    {mm_id(n)}{shape[0]}{n}<br/>{m.name(n)}{shape[1]}')
        lines.append("  end")
    edges = layer.get("edges")
    if edges == "owners":
        for e in m.entities:
            if e["id"] in nodes and e["owner"] in nodes:
                lines.append(f'  {mm_id(e["owner"])} -- owns --> {mm_id(e["id"])}')
    else:
        for e in edges or []:
            lines.append(f'  {mm_id(e["from"])} -- "{e["label"]}" --> {mm_id(e["to"])}')
        if not edges or "interfaces" in layer:
            allowed = set(layer.get("interfaces", [i["id"] for i in m.interfaces]))
            for i in m.interfaces:
                if i["id"] in allowed and i["source"] in nodes and i["destination"] in nodes:
                    arrow = "-.->" if i["mode"] in ("event",) else ("==>" if i["mode"] == "data" else "-->")
                    lines.append(f'  {mm_id(i["source"])} {arrow}|{i["id"]}| {mm_id(i["destination"])}')
    return "\n".join(lines) + "\n"


def mermaid_sequence(m: Model, wf_id: str) -> str:
    wf = m.by_id[wf_id]
    parts = []
    for s in wf["steps"]:
        for p in (s["from"], s["to"]):
            if p not in parts:
                parts.append(p)
    lines = ["sequenceDiagram", f"  %% {wf_id} {wf['name']}"]
    for p in parts:
        lines.append(f"  participant {mm_id(p)} as {m.name(p)}")
    for s in wf["steps"]:
        arrow = "-)" if s["mode"] in ("event", "async", "control", "data") else "->>"
        text = f'{s["interface"]}: {s["data"]}'.replace(";", ",").replace("#", "")
        lines.append(f"  {mm_id(s['from'])}{arrow}{mm_id(s['to'])}: {text}")
        if s["state"] not in ("-", ""):
            lines.append(f"  Note over {mm_id(s['to'])}: {s['state'].replace(';', ',')}")
    return "\n".join(lines) + "\n"


def mermaid_state(m: Model, sm_id: str) -> str:
    sm = m.by_id[sm_id]
    lines = ["stateDiagram-v2"]
    lines.append(f"  [*] --> {sm['states'][0]}")
    for t in sm["transitions"]:
        frm = t["from"]
        if frm.startswith("*"):
            for s in sm["states"]:
                if s not in sm["terminal"] and s != t["to"]:
                    lines.append(f"  {s} --> {t['to']}: {t['on'].split(' (')[0]}")
        else:
            lines.append(f"  {frm} --> {t['to']}: {t['on'].split(' (')[0]}")
    for s in sm["terminal"]:
        lines.append(f"  {s} --> [*]")
    # dedupe preserving order
    seen, out = set(), []
    for line in lines:
        if line not in seen:
            seen.add(line)
            out.append(line)
    return "\n".join(out) + "\n"


def mermaid_interface_deps(m: Model) -> str:
    """Interface dependency graph: IF-a -> IF-b when a's destination is b's source (call chains)."""
    lines = ["flowchart LR"]
    for i in m.interfaces:
        style = ":::found" if i["stability"] == "foundational" else (":::evol" if i["stability"] == "evolving" else "")
        lines.append(f'  {mm_id(i["id"])}["{i["id"]}<br/>{i["name"]}"]{style}')
    for a in m.interfaces:
        for b in m.interfaces:
            if a["id"] != b["id"] and a["destination"] == b["source"] and not a["destination"].startswith("X-"):
                lines.append(f'  {mm_id(a["id"])} --> {mm_id(b["id"])}')
    lines.append("  classDef found fill:#fde7e7,stroke:#c0392b")
    lines.append("  classDef evol fill:#fff6d6,stroke:#b7950b")
    return "\n".join(lines) + "\n"


# --------------------------------------------------------------------------- generated docs
def gen_component_catalog(m: Model) -> str:
    out = [HEADER, "# 04 - Component Catalog\n\n",
           "Every component of Mini Dynamo. Incoming/outgoing interfaces, requirements and tests are derived from the data model, so they are always consistent with the interface catalog and traceability matrix.\n\n",
           "## Containers (processes)\n\n",
           md_table(["ID", "Name", "Technology", "Purpose", "Protocol", "Failure behavior", "Components"],
                    [[c["id"], c["name"], c["technology"], c["purpose"], c["protocol"], c["failure_behavior"], c["components"]] for c in m.containers]),
           "\n## Summary\n\n",
           md_table(["ID", "Name", "Container", "Kind", "Module", "Status"],
                    [[c["id"], c["name"], c.get("container") or "-", c["kind"], c.get("crate_module", "-"), c["status"]] for c in m.components]),
           "\n"]
    for c in m.components:
        if c["kind"] == "external":
            continue
        cid = c["id"]
        out.append(f"## {cid} {c['name']}\n\n")
        out.append(f"**Container:** {c.get('container')} &nbsp; **Module:** `{c.get('crate_module')}` &nbsp; **Kind:** {c['kind']}\n\n")
        out.append(f"**Purpose.** {c['purpose']}\n\n**Responsibilities**\n\n{bullets(c['responsibilities'])}\n")
        rows = [
            ["Internal modules", c.get("internal_modules", [])],
            ["Public interfaces", c.get("public_interfaces", [])],
            ["Incoming interfaces", [m.label(x) for x in m.ifs_in(cid)]],
            ["Outgoing interfaces", [m.label(x) for x in m.ifs_out(cid)]],
            ["Dependencies", [m.label(x) for x in c.get("dependencies", [])]],
            ["Data owned", [m.label(x) for x in c.get("data_owned", [])]],
            ["Data accessed", [m.label(x) for x in c.get("data_accessed", [])]],
            ["Events produced", c.get("events_produced", [])],
            ["Events consumed", c.get("events_consumed", [])],
            ["Functional requirements", m.frs_for_component(cid)],
            ["Non-functional requirements", m.nfrs_for_component(cid)],
            ["Tests", m.tests_for("components", cid)],
            ["Error behavior", c.get("error_behavior")],
            ["Performance", c.get("performance")],
            ["Testing strategy", c.get("testing")],
            ["Future extensions", c.get("future")],
            ["NVIDIA Dynamo equivalent", c.get("dynamo_equivalent")],
        ]
        out.append(md_table(["Aspect", "Value"], rows) + "\n")
    return "".join(out)


def gen_interface_catalog(m: Model) -> str:
    reserved = m.arch["meta"]["reserved_ids"]
    out = [HEADER, "# 05 - Interface Catalog\n\n",
           "Every connection between components has an ID. Mode legend: **sync** = blocking call, **async** = awaitable/streaming, **event** = fire-and-forget, **control** = membership/lifecycle messages, **data** = bulk transfer, **gpu** = engine/GPU call.\n\n",
           f"Reserved (intentionally unused) IDs: " + "; ".join(f"`{k}` {v}" for k, v in reserved.items()) + "\n\n",
           "## Summary\n\n",
           md_table(["ID", "Name", "Source", "Destination", "Type", "Mode", "Locality", "Stability", "Milestone"],
                    [[i["id"], i["name"], m.label(i["source"]), m.label(i["destination"]), i["type"], i["mode"], i["locality"], i["stability"], i["milestone"]] for i in m.interfaces]),
           "\n## Connection graph\n\nEvery edge carries its interface ID. Dotted = event, thick = data transfer.\n\n```mermaid\n", mermaid_layer(m, "L5"), "```\n\n",
           "## Interface dependency graph\n\nAn edge IF-a -> IF-b means a call through IF-a leads to a call through IF-b (a's destination is b's source). Red = foundational (freeze before coding), yellow = evolving.\n\n```mermaid\n",
           mermaid_interface_deps(m), "```\n\n",
           "## Dependency analysis\n\n",
           md_table(["Class", "Interfaces", "Why"], [
               ["Foundational: finalize before implementation", [i["id"] for i in m.interfaces if i["stability"] == "foundational"], "Cross-process contracts or the spine of the request path; changing them touches several components and contract tests."],
               ["Stable: can evolve independently", [i["id"] for i in m.interfaces if i["stability"] == "stable"], "In-process calls with one caller, or simple external APIs."],
               ["Evolving: likely to change", [i["id"] for i in m.interfaces if i["stability"] == "evolving"], "KV-aware and disaggregation milestones (M10-M11) and third-party engine APIs."],
               ["Coupling hot spots", ["IF-010", "IF-012", "IF-016"], "Every request crosses IF-010 and IF-012; every worker depends on IF-016."],
               ["Potential bottlenecks", ["IF-007", "IF-008", "IF-010", "IF-020"], "Registry lock per route, single indexer actor, connection-per-request, KV event fan-in. Each has a metric and a planned mitigation (LIM-T01, LIM-T02)."],
           ]),
           "\n## Versioning and change rules\n\n",
           "1. **Wire interfaces** (IF-010, IF-016, IF-019, IF-026) carry `v` in every frame. v1 has no negotiation: a mismatch is rejected (RULE-016). A breaking change bumps `v`, and both sides ship together (they compile against the same `md-protocol` crate).\n",
           "2. **Additive changes** (new optional field with a default) are allowed without a version bump; receivers must ignore unknown fields (`#[serde(default)]`, no `deny_unknown_fields` on wire types).\n",
           "3. **In-process traits** (IF-005, IF-006, IF-012) change only with all implementations in the same commit; the trait conformance tests (TS-008) must pass.\n",
           "4. **Deprecation:** a field is marked deprecated in the catalog for one milestone before removal.\n",
           "5. **Breaking-change process:** edit interfaces.json -> run `python3 tools/impact.py IF-xxx` -> update every listed component, test and doc -> regenerate -> PR description lists the impact output.\n",
           "6. **Contract tests are mandatory:** every non-external interface must be referenced by at least one test in tests.json (enforced by tests/architecture).\n\n",
           "## Contracts\n\n"]
    for i in m.interfaces:
        iid = i["id"]
        out.append(f"### {iid} {i['name']}\n\n`{m.label(i['source'])}` &rarr; `{m.label(i['destination'])}`")
        if i.get("also_used_by"):
            out.append(f" (also called by {', '.join(i['also_used_by'])})")
        out.append("\n\n")
        out.append(md_table(["Field", "Value"], [
            ["Source function", i.get("source_fn")], ["Destination module / function", f"{i.get('destination_module')} :: {i.get('destination_fn')}"],
            ["Type / mode / locality", f"{i['type']} / {i['mode']} / {i['locality']}"], ["Protocol", i["protocol"]],
            ["Request", i["request"]], ["Response", i["response"]], ["Required fields", i["required_fields"]], ["Optional fields", i["optional_fields"]],
            ["Validation", i["validation"]], ["Errors", i["errors"]], ["Timeout", i["timeout"]], ["Retry", i["retry"]], ["Cancellation", i["cancellation"]],
            ["Ordering", i["ordering"]], ["Delivery", i["delivery"]], ["Requirements", m.frs_for_interface(iid)], ["Tests", m.tests_for("interfaces", iid)],
            ["Stability / milestone", f"{i['stability']} / {i['milestone']}"],
        ]))
        out.append(f"\n```text\n{i['contract']}\n```\n\n")
    return "".join(out)


def gen_data_models(m: Model) -> str:
    out = [HEADER, "# 06 - Data Models\n\n",
           "Each entity has exactly one owner (the only component allowed to mutate it). Logical KV metadata (DM-13, DM-14, DM-15) is distinct from real GPU KV memory, which in vllm mode is owned by vLLM and never seen by Mini Dynamo.\n\n",
           "## Ownership overview\n\n```mermaid\n", mermaid_layer(m, "L9"), "```\n\n",
           md_table(["ID", "Entity", "Owner", "Purpose", "Interfaces"],
                    [[e["id"], e["name"], m.label(e["owner"]), e["purpose"], e["interfaces"]] for e in m.entities]), "\n"]
    for e in m.entities:
        out.append(f"## {e['id']} {e['name']}\n\n{e['purpose']}\n\n**Owner:** {m.label(e['owner'])}. **Lifecycle:** {e['lifecycle']}\n\n")
        out.append(f"**Used by:** {', '.join(m.label(c) for c in e['components'])}. **Interfaces:** {', '.join(e['interfaces']) or '-'}\n\n")
        out.append(md_table(["Field", "Type", "Required", "Validation"], [[f["name"], f["type"], "yes" if f["required"] else "no", f["validation"]] for f in e["fields"]]) + "\n")
    out.append("## State machines\n\n")
    for sm in m.state_machines:
        out.append(f"### {sm['id']} {sm['name']} ({sm['entity']})\n\n```mermaid\n{mermaid_state(m, sm['id'])}```\n\n")
        out.append(md_table(["From", "To", "On"], [[t["from"], t["to"], t["on"]] for t in sm["transitions"]]))
        if sm.get("invalid"):
            out.append("\n**Invalid transitions (must be rejected and logged as bugs):**\n\n" + bullets(sm["invalid"]))
        if sm.get("routing_effect"):
            out.append("\n**Effect on routing:**\n\n" + md_table(["State", "Routing"], list(sm["routing_effect"].items())))
        if sm.get("notes"):
            out.append(f"\n{sm['notes']}\n")
        out.append("\n")
    return "".join(out)


def gen_srs(m: Model) -> str:
    out = [HEADER, "# 02 - Software Requirements Specification\n\n",
           "IEEE 29148-style SRS for Mini Dynamo v1 (milestones M0-M11). Requirements describe Mini Dynamo, not NVIDIA Dynamo. Every requirement has a stable ID; IDs are never reused.\n\n",
           "Conventions: **Must** = v1 cannot ship without it; **Should** = planned for v1, may slip; NFR class **hard** = pass/fail, **proposed_target** = a number to confirm after first measurement, **experimental** = an objective to measure and report, without a target.\n\n",
           "Business requirements (BR) are project and learning goals. Functional requirements (FR) are runtime behavior of the system.\n\n",
           "## 1. Business requirements\n\n",
           md_table(["ID", "Name", "Kind", "Objective", "Why", "Outcome", "Stakeholder", "Success metric", "Related FRs"],
                    [[b["id"], b["name"], b["kind"], b["objective"], b["why"], b["outcome"], b["stakeholder"], b["metric"], b["frs"]] for b in m.br]),
           "\n## 2. Functional requirements\n\n### 2.1 Summary\n\n",
           md_table(["ID", "Name", "Category", "Priority", "Milestone", "BR"], [[f["id"], f["name"], f["category"], f["priority"], f["milestone"], f["br"]] for f in m.fr]),
           "\n### 2.2 Specifications\n\n"]
    for f in m.fr:
        out.append(f"#### {f['id']} {f['name']}\n\n{f['description']}\n\n")
        out.append(md_table(["Field", "Value"], [
            ["Category / priority / milestone", f"{f['category']} / {f['priority']} / {f['milestone']}"], ["Actor", f["actor"]],
            ["Preconditions", f["preconditions"]], ["Trigger", f["trigger"]], ["Inputs", f["inputs"]], ["Outputs", f["outputs"]],
            ["Main workflow", " -> ".join(f["main_flow"]) if f["main_flow"] else "-"], ["Alternative workflows", f["alt_flows"]], ["Failure scenarios", f["failures"]],
            ["Business rules", f["rules"]], ["Components", [m.label(x) for x in f["components"]]], ["Interfaces", f["interfaces"]], ["APIs", f["apis"]],
            ["Data entities", f["data"]], ["Acceptance criteria", f["acceptance"]], ["Depends on", f["depends_on"]], ["Business requirements", f["br"]],
            ["Verified by", m.tests_for("verifies", f["id"])],
        ]) + "\n")
    out += ["## 3. Non-functional requirements\n\n",
            md_table(["ID", "Category", "Class", "Requirement", "Rationale", "Measurement", "Target", "Verification", "Components"],
                     [[n["id"], n["category"], n["class"], n["requirement"], n["rationale"], n["measurement"], n["target"], n["verification"], n["components"]] for n in m.nfr]),
            "\n## 4. Business rules\n\n",
            md_table(["ID", "Name", "Conditions", "Expected behavior", "Exceptions", "Requirements", "Components"],
                     [[r["id"], r["name"], r["conditions"], r["behavior"], r["exceptions"], r["requirements"], r["components"]] for r in m.rules]),
            "\n## 5. Use cases\n\nThe use cases are the workflows WF-01..WF-09 (sequence diagrams in [03-architecture.md](03-architecture.md#request-lifecycle)).\n\n",
            md_table(["ID", "Use case", "Requirements"], [[w["id"], w["name"], w["requirements"]] for w in m.workflows]),
            "\n## 6. Data requirements and state machines\n\nSee [06-data-models.md](06-data-models.md).\n\n",
            "## 7. Error handling\n\nThe error vocabulary is DM-19. Mapping to HTTP: invalid_request 400, overloaded/all busy 429, no_workers 503, deadline_exceeded 504, everything else 500 (or an SSE error event once streaming has started). Retryability rules: RULE-007. Failure analysis: [09-limitations-and-future-scope.md](09-limitations-and-future-scope.md#failure-analysis).\n\n",
            "## 8. Assumptions and open questions\n\n",
            md_table(["ID", "Assumption", "Provisional"], [[a["id"], a["text"], "yes" if a["provisional"] else "no"] for a in m.arch["assumptions"]]), "\n",
            md_table(["ID", "Question", "Impact", "Blocks"], [[q["id"], q["question"], q["impact"], q["blocking"]] for q in m.arch["open_questions"]])]
    return "".join(out)


def gen_traceability(m: Model) -> str:
    comps = [c for c in m.components if c["kind"] != "external"]
    out = [HEADER, "# 07 - Traceability Matrix\n\n",
           "Chain: **BR -> FR -> Component -> Interface -> Data Entity -> Test**, and **FR/NFR -> ADR -> Milestone**. All matrices are derived from the data model.\n\n",
           "## 1. Requirement chain\n\n"]
    rows = []
    for f in m.fr:
        ents = f["data"]
        rows.append([f["br"], f["id"], f["components"], f["interfaces"], ents, m.tests_for("verifies", f["id"]), f["milestone"]])
    out.append(md_table(["BR", "FR", "Components", "Interfaces", "Data", "Tests", "Milestone"], rows))

    out.append("\n## 2. Requirement-to-component matrix\n\n")
    hdr = ["FR"] + [c["id"] for c in comps]
    out.append(md_table(hdr, [[f["id"]] + ["X" if c["id"] in f["components"] else "" for c in comps] for f in m.fr]))

    out.append("\n## 3. Requirement-to-interface matrix\n\n")
    out.append(md_table(["Interface", "Requirements"], [[i["id"], m.frs_for_interface(i["id"])] for i in m.interfaces]))

    out.append("\n## 4. Requirement-to-test matrix\n\n")
    reqs = [x["id"] for x in m.fr] + [x["id"] for x in m.nfr] + [x["id"] for x in m.rules]
    out.append(md_table(["Requirement", "Tests"], [[r, m.tests_for("verifies", r) or [e["id"] for e in m.experiments if r in (m.by_id[r].get("verification") or "")]] for r in reqs]))

    out.append("\n## 5. Component dependency matrix\n\nRow depends on column (declared dependencies + outgoing interfaces).\n\n")
    deps = {}
    for c in comps:
        d = set(c.get("dependencies", []))
        d |= {m.by_id[i]["destination"] for i in m.ifs_out(c["id"])}
        d.discard(c["id"])
        deps[c["id"]] = d
    out.append(md_table(["Component"] + [c["id"] for c in comps], [[c["id"]] + ["X" if o["id"] in deps[c["id"]] else "" for o in comps] for c in comps]))

    out.append("\n## 6. Interface dependency matrix\n\nRow interface leads to column interface (row's destination is column's source).\n\n")
    ifs = m.interfaces
    out.append(md_table(["IF"] + [i["id"][3:] for i in ifs],
                        [[a["id"]] + ["X" if a["destination"] == b["source"] and a["id"] != b["id"] and not a["destination"].startswith("X-") else "" for b in ifs] for a in ifs]))

    out.append("\n## 7. Data ownership matrix\n\nO = owns (single writer), R = reads/uses.\n\n")
    out.append(md_table(["Entity"] + [c["id"] for c in comps],
                        [[e["id"]] + ["O" if e["owner"] == c["id"] else ("R" if c["id"] in e["components"] or e["id"] in c.get("data_accessed", []) else "") for c in comps] for e in m.entities]))

    out.append("\n## 8. Requirement -> ADR -> milestone\n\n")
    adr_rows = []
    for a in m.arch["adrs"]:
        ms = sorted({m.by_id[r]["milestone"] for r in a["requirements"] if r in m.by_id and "milestone" in m.by_id[r]})
        adr_rows.append([a["id"], a["title"], a["requirements"], a["affects"], ms])
    out.append(md_table(["ADR", "Title", "Requirements", "Components", "Milestones"], adr_rows))

    out.append("\n## 9. Gap analysis\n\n")
    out.append(gap_report(m))
    return "".join(out)


def gap_report(m: Model) -> str:
    comps = [c for c in m.components if c["kind"] != "external"]
    fr_no_test = [f["id"] for f in m.fr if not m.tests_for("verifies", f["id"])]
    fr_no_comp = [f["id"] for f in m.fr if not f["components"]]
    comp_no_req = [c["id"] for c in comps if not m.frs_for_component(c["id"]) and not m.nfrs_for_component(c["id"])]
    if_no_test = [i["id"] for i in m.interfaces if not m.tests_for("interfaces", i["id"]) and not i["source"].startswith("X-") and not i["destination"].startswith("X-")]
    if_unused = [i["id"] for i in m.interfaces if not m.frs_for_interface(i["id"]) and not any(i["id"] == s["interface"] for w in m.workflows for s in w["steps"])]
    nfr_unverified = [n["id"] for n in m.nfr if not m.tests_for("verifies", n["id"]) and not n["verification"].startswith("EXP-")]
    return md_table(["Check", "Result"], [
        ["Functional requirements with no test", fr_no_test or "none"],
        ["Functional requirements with no component", fr_no_comp or "none"],
        ["Components with no requirement (no clear purpose)", comp_no_req or "none"],
        ["Internal interfaces with no test", if_no_test or "none"],
        ["Interfaces not used by any requirement or workflow", if_unused or "none"],
        ["NFRs with neither a test nor an experiment", nfr_unverified or "none"],
    ])


def gen_adrs(m: Model):
    files = {}
    idx = [HEADER, "# 08 - Architecture Decision Records\n\nFormat: context, options considered, decision, consequences. Status values: Proposed, Accepted, Superseded.\n\n",
           md_table(["ADR", "Title", "Status", "Affects"], [[f"[{a['id']}]({a['file']})", a["title"], a["status"], a["affects"]] for a in m.arch["adrs"]])]
    files["08-architecture-decisions/README.md"] = "".join(idx)
    for a in m.arch["adrs"]:
        body = [HEADER, f"# {a['id']}: {a['title']}\n\n**Status:** {a['status']} &nbsp; **Date:** {m.arch['meta']['analysis_date']}\n\n",
                f"## Context\n\n{a['context']}\n\n## Options considered\n\n",
                md_table(["Option", "Pros", "Cons"], [[o["name"], o["pros"], o["cons"]] for o in a["options"]]),
                f"\n## Decision\n\n{a['decision']}\n\n## Consequences\n\n{bullets(a['consequences'])}\n",
                f"## Traceability\n\n- Components: {', '.join(m.label(x) for x in a['affects'])}\n- Requirements: {', '.join(a['requirements'])}\n"]
        files[f"08-architecture-decisions/{a['file']}"] = "".join(body)
    return files


def gen_limitations(m: Model) -> str:
    out = [HEADER, "# 09 - Limitations, Failure Analysis and Future Scope\n\n",
           "Mini Dynamo is an educational system. Its simplifications are listed here so that no result is mistaken for production behavior.\n\n",
           "## Limitations\n\n"]
    by_cat = defaultdict(list)
    for l in m.arch["limitations"]:
        by_cat[l["category"]].append(l)
    for cat in ["Intentional", "Technical", "Hardware", "Educational", "Performance"]:
        out.append(f"### {cat} limitations\n\n")
        out.append(md_table(["ID", "What is limited", "Why", "Impact", "Addressable later", "Required change"],
                            [[l["id"], l["what"], l["why"], l["impact"], l["later"], l["change"]] for l in by_cat[cat]]) + "\n")
    out.append("## Failure analysis\n\nWhat v1 recovers from (`yes`), partially handles (`partial`), or turns into a request failure. Mini Dynamo does **not** claim production-grade fault tolerance: the frontend is a single point of failure.\n\n")
    out.append(md_table(["ID", "Component", "Failure", "Detection", "Impact", "Recovery", "v1", "Interfaces", "Requirements"],
                        [[f["id"], f["component"], f["failure"], f["detection"], f["impact"], f["recovery"], f["v1"], f["interfaces"], f["requirements"]] for f in m.failure_modes]))
    out.append("\n## Future extensions\n\n")
    out.append(md_table(["ID", "Extension", "New components", "Affected", "New interfaces", "Modified interfaces", "Data changes", "Dependencies", "Risks", "Phase"],
                        [[e["id"], e["name"], e["new_components"], e["affected"], e["new_interfaces"], e["modified_interfaces"], e["data"], e["deps"], e["risks"], e["phase"]] for e in m.arch["extensions"]]))
    out.append("\n## NVIDIA Dynamo capabilities and their classification\n\n")
    out.append(dynamo_table(m))
    return "".join(out)


def dynamo_table(m: Model) -> str:
    label = {"v1": "Implement in v1", "v1-late": "Implement in v1 (late milestone)", "later": "Later version", "study": "Study, do not implement", "out": "Out of scope"}
    return md_table(["NVIDIA Dynamo capability", "Actual Dynamo design", "Mini Dynamo design", "Classification", "Reason"],
                    [[d["capability"], d["dynamo"], d["mini"], label[d["class"]], d["reason"]] for d in m.arch["dynamo_comparison"]])


def gen_roadmap(m: Model) -> str:
    out = [HEADER, "# 10 - Implementation Roadmap\n\n",
           "Order is set by dependencies and learning value: the smallest end-to-end system first, then process boundaries, then reliability, then the Dynamo-specific ideas. A milestone is done when its tests pass, its demo command works, and you can explain it without notes.\n\n",
           "Requirements, interfaces, components and tests per milestone are derived from the `milestone` field of each item, so this page cannot drift from the SRS.\n\n",
           "```mermaid\nflowchart LR\n"]
    for ms in m.arch["milestones"]:
        out.append(f'  {ms["id"]}["{ms["id"]}<br/>{ms["name"]}"]\n')
        for d in ms["depends_on"]:
            out.append(f"  {d} --> {ms['id']}\n")
    out.append("```\n\n")
    out.append(md_table(["Milestone", "Name", "Old ROADMAP.md step", "Depends on"], [[x["id"], x["name"], x["old_roadmap"], x["depends_on"]] for x in m.arch["milestones"]]) + "\n")
    for ms in m.arch["milestones"]:
        mid = ms["id"]
        frs = [f["id"] for f in m.fr if f["milestone"] == mid]
        ifs = [i["id"] for i in m.interfaces if i["milestone"] == mid]
        tests = [t["id"] for t in m.tests if t["milestone"] == mid]
        exps = [e["id"] for e in m.experiments if e["milestone"] == mid]
        comps = sorted({c for f in m.fr if f["milestone"] == mid for c in f["components"]})
        out.append(f"## {mid} {ms['name']}\n\n**Objective.** {ms['objective']}\n\n")
        out.append(md_table(["Aspect", "Value"], [
            ["Components touched", [m.label(c) for c in comps]], ["Interfaces introduced", ifs], ["Requirements", frs],
            ["Dependencies", ms["depends_on"]], ["Tests", tests], ["Experiments", exps], ["Acceptance", ms["acceptance"]],
            ["Learning outcome", ms["learning"]], ["Rust concepts", ms["rust"]]]) + "\n")
    out.append("## Architecture freeze checklist\n\nDecisions to approve before M1 coding starts. Change any of them only through the impact process in [05-interface-catalog.md](05-interface-catalog.md#versioning-and-change-rules).\n\n")
    out.append(md_table(["Decision", "Status", "Needs approval", "Reason", "If changed", "Components", "Interfaces", "Tests"],
                        [[f["item"], f["status"], "yes" if f["approval"] else "no", f["reason"], f["if_changed"], f["components"], f["interfaces"], f["tests"]] for f in m.arch["freeze_checklist"]]))
    out.append("\n## Change-impact analysis\n\n```bash\npython3 tools/impact.py IF-010      # or C-05, FR-016, DM-10 ...\n```\n\nIt prints every component, requirement, test, workflow, ADR and document section reachable from the changed item. The explorer shows the same thing when you click an item.\n")
    return "".join(out)


def gen_validation_checks(m: Model) -> str:
    known = set(m.by_id)
    dangling = []

    def chk(src, refs):
        for r in refs:
            if r not in known:
                dangling.append(f"{src} -> {r}")
    for c in m.components:
        chk(c["id"], c.get("dependencies", []) + c.get("data_owned", []) + c.get("data_accessed", []))
    for i in m.interfaces:
        chk(i["id"], [i["source"], i["destination"]] + i.get("requirements", []) + i.get("also_used_by", []))
    for f in m.fr:
        chk(f["id"], f["components"] + f["interfaces"] + f["data"] + f["rules"] + f["depends_on"] + f["br"])
    for t in m.tests:
        chk(t["id"], t["verifies"] + t["interfaces"] + t["components"])
    for w in m.workflows:
        for s in w["steps"]:
            chk(w["id"], [s["from"], s["to"], s["interface"]])
    wf_mismatch = []
    for w in m.workflows:
        for s in w["steps"]:
            i = m.by_id.get(s["interface"])
            if not i:
                continue
            ends = {i["source"], i["destination"]} | set(i.get("also_used_by", []))
            if s["interface"] == "IF-012":
                ends.add("C-14")  # MockEngine implements the Engine trait
            if not {s["from"], s["to"]} <= ends:
                wf_mismatch.append(f"{w['id']}: {s['from']}->{s['to']} via {s['interface']} ({i['source']}->{i['destination']})")
    owners = defaultdict(list)
    for e in m.entities:
        owners[e["id"]].append(e["owner"])
    multi_owner = [k for k, v in owners.items() if len(v) != 1]
    stats = [["Components (internal / external)", f"{sum(c['kind'] != 'external' for c in m.components)} / {sum(c['kind'] == 'external' for c in m.components)}"],
             ["Interfaces", len(m.interfaces)], ["Business / functional / non-functional requirements", f"{len(m.br)} / {len(m.fr)} / {len(m.nfr)}"],
             ["Business rules", len(m.rules)], ["Data entities / state machines", f"{len(m.entities)} / {len(m.state_machines)}"],
             ["Workflows / failure modes", f"{len(m.workflows)} / {len(m.failure_modes)}"], ["Tests / experiments", f"{len(m.tests)} / {len(m.experiments)}"],
             ["Dangling references", dangling or "none"], ["Workflow steps whose endpoints do not match their interface", wf_mismatch or "none"],
             ["Entities without exactly one owner", multi_owner or "none"]]
    return md_table(["Check", "Result"], stats) + "\n" + gap_report(m)


# --------------------------------------------------------------------------- marker regions
def region_content(m: Model, name: str) -> str:
    if name == "dynamo_comparison":
        return dynamo_table(m)
    if name == "research_evidence":
        rows = [[r["component"], "<br>".join(f"`{p}`" for p in r["paths"]), r["symbols"], r["responsibility"], r["communication"], r["why"], r["reproduce"]] for r in m.arch["research_evidence"]]
        return md_table(["Dynamo component", "Repository paths (verified)", "Key symbols", "Responsibility", "Communicates via", "Why it exists", "Mini Dynamo reproduces"], rows)
    if name == "meta":
        mt = m.arch["meta"]
        return md_table(["Item", "Value"], [["Repository", mt["dynamo_repo"]], ["Branch", mt["dynamo_branch"]], ["Commit", f"`{mt['dynamo_commit']}` ({mt['dynamo_commit_date']})"],
                                            ["Version", mt["dynamo_version"]], ["Documentation", mt["dynamo_docs"]], ["Date of analysis", mt["analysis_date"]]])
    if name == "containers":
        return md_table(["ID", "Name", "Technology", "Responsibilities", "Entry point", "Inputs", "Outputs", "Protocol", "Deployment", "Failure behavior"],
                        [[c["id"], c["name"], c["technology"], c["responsibilities"], c["entry_point"], c["inputs"], c["outputs"], c["protocol"], c["deployment"], c["failure_behavior"]] for c in m.containers])
    if name.startswith("layer:"):
        lid = name.split(":", 1)[1]
        return f"_{m.by_id[lid]['description']}_\n\n```mermaid\n{mermaid_layer(m, lid)}```\n"
    if name.startswith("sequence:"):
        wid = name.split(":", 1)[1]
        wf = m.by_id[wid]
        tbl = md_table(["#", "From", "To", "Interface", "Data", "State change", "Mode", "Failure"],
                       [[n + 1, m.name(s["from"]), m.name(s["to"]), s["interface"], s["data"], s["state"], s["mode"], s["failure"]] for n, s in enumerate(wf["steps"])])
        return f"Requirements: {', '.join(wf['requirements'])}\n\n```mermaid\n{mermaid_sequence(m, wid)}```\n\n{tbl}"
    if name.startswith("state:"):
        return f"```mermaid\n{mermaid_state(m, name.split(':', 1)[1])}```\n"
    if name == "validation_checks":
        return gen_validation_checks(m)
    if name == "scope":
        rows = [[f["category"], f["id"], f["name"], f["priority"], f["milestone"]] for f in m.fr]
        return md_table(["Area", "FR", "Capability", "Priority", "Milestone"], rows)
    if name == "experiments":
        return md_table(["ID", "Experiment", "Question", "Setup", "Metrics", "Milestone"], [[e["id"], e["name"], e["question"], e["setup"], e["metrics"], e["milestone"]] for e in m.experiments])
    if name == "assumptions":
        return md_table(["ID", "Assumption", "Provisional"], [[a["id"], a["text"], "yes" if a["provisional"] else "no"] for a in m.arch["assumptions"]]) + "\n" + \
            md_table(["ID", "Open question", "Impact", "Blocks"], [[q["id"], q["question"], q["impact"], q["blocking"]] for q in m.arch["open_questions"]])
    raise KeyError(name)


MARK = re.compile(r"(<!-- GENERATED:(?P<name>[\w:\-]+) -->\n)(?P<body>.*?)(<!-- /GENERATED:(?P=name) -->)", re.S)


def fill_regions(m: Model, text: str) -> str:
    return MARK.sub(lambda mo: mo.group(1) + region_content(m, mo.group("name")).rstrip("\n") + "\n" + mo.group(4), text)


# --------------------------------------------------------------------------- main
def outputs(m: Model) -> dict[str, str]:
    files = {
        "02-srs.md": gen_srs(m),
        "04-component-catalog.md": gen_component_catalog(m),
        "05-interface-catalog.md": gen_interface_catalog(m),
        "06-data-models.md": gen_data_models(m),
        "07-traceability-matrix.md": gen_traceability(m),
        "09-limitations-and-future-scope.md": gen_limitations(m),
        "10-implementation-roadmap.md": gen_roadmap(m),
        "diagrams/system-context.mmd": mermaid_layer(m, "L1"),
        "diagrams/container-architecture.mmd": mermaid_layer(m, "L2"),
        "diagrams/component-architecture.mmd": mermaid_layer(m, "L3"),
        "diagrams/interface-map.mmd": mermaid_layer(m, "L5"),
        "diagrams/request-lifecycle.mmd": mermaid_sequence(m, "WF-02"),
        "diagrams/worker-lifecycle.mmd": mermaid_state(m, "SM-WORKER"),
        "diagrams/gpu-architecture.mmd": mermaid_layer(m, "L8"),
        "diagrams/deployment-architecture.mmd": mermaid_layer(m, "L10"),
    }
    files.update(gen_adrs(m))
    for p in sorted(DOCS.glob("*.md")) + [ROOT / "README.md"]:
        rel = str(p.relative_to(DOCS)) if p.parent == DOCS else "../README.md"
        if rel in files or not p.exists():
            continue
        text = p.read_text()
        if "<!-- GENERATED:" in text:
            files[rel] = fill_regions(m, text)
    return files


def main():
    check = "--check" in sys.argv
    m = load()
    stale = []
    for rel, content in outputs(m).items():
        path = (DOCS / rel).resolve()
        if check:
            if not path.exists() or path.read_text() != content:
                stale.append(rel)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists() or path.read_text() != content:
                path.write_text(content)
                print(f"wrote {path.relative_to(ROOT)}")
    if check and stale:
        print("stale generated files (run python3 tools/generate_docs.py):\n  " + "\n  ".join(stale))
        sys.exit(1)


if __name__ == "__main__":
    main()
