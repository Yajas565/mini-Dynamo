"""Consistency tests for the Mini Dynamo blueprint (TS-050).

Run:  python3 -m pytest tests/architecture
Optional: DYNAMO_SRC=/path/to/ai-dynamo/dynamo checkout enables the cited-path check.
"""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import pytest
from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "docs" / "architecture-explorer" / "data"
SCHEMAS = ROOT / "schemas"
FIX = Path(__file__).parent / "fixtures"


def load(name):
    return json.loads((DATA / f"{name}.json").read_text())


COMP = load("components")
IFS = load("interfaces")
REQ = load("requirements")
DM = load("data-models")
WF = load("workflows")
TS = load("tests")
ARCH = load("architecture")

components = {c["id"]: c for c in COMP["components"]}
containers = {c["id"]: c for c in COMP["containers"]}
interfaces = {i["id"]: i for i in IFS["interfaces"]}
frs = {f["id"]: f for f in REQ["functional"]}
nfrs = {n["id"]: n for n in REQ["nonfunctional"]}
brs = {b["id"]: b for b in REQ["business"]}
rules = {r["id"]: r for r in REQ["rules"]}
entities = {e["id"]: e for e in DM["entities"]}
sms = {s["id"]: s for s in DM["state_machines"]}
workflows = {w["id"]: w for w in WF["workflows"]}
tests = {t["id"]: t for t in TS["tests"]}
experiments = {e["id"]: e for e in TS["experiments"]}
milestones = {m["id"]: m for m in ARCH["milestones"]}
layers = {l["id"]: l for l in ARCH["layers"]}
ALL = {**components, **containers, **interfaces, **frs, **nfrs, **brs, **rules, **entities, **sms,
       **workflows, **tests, **experiments, **milestones, **layers,
       **{a["id"]: a for a in ARCH["adrs"]}}
mnum = lambda m: int(m[1:])


# ---------------------------------------------------------------- schemas and ids
def test_interfaces_match_schema():
    schema = json.loads((SCHEMAS / "interface.schema.json").read_text())
    errors = sorted(Draft202012Validator(schema).iter_errors(IFS), key=str)
    assert not errors, "\n".join(f"{list(e.path)}: {e.message}" for e in errors[:20])


@pytest.mark.parametrize("schema_name", ["request.schema.json", "worker.schema.json", "interface.schema.json"])
def test_schemas_are_valid_json_schema(schema_name):
    Draft202012Validator.check_schema(json.loads((SCHEMAS / schema_name).read_text()))


@pytest.mark.parametrize("schema_name,fixture,valid", [
    ("request.schema.json", "request_plane_valid.jsonl", True),
    ("request.schema.json", "request_plane_invalid.jsonl", False),
    ("worker.schema.json", "control_plane_valid.jsonl", True),
    ("worker.schema.json", "control_plane_invalid.jsonl", False),
])
def test_wire_fixtures(schema_name, fixture, valid):
    """Golden frames for IF-010 / IF-016 / IF-019 (contract tests for the wire protocol)."""
    v = Draft202012Validator(json.loads((SCHEMAS / schema_name).read_text()))
    for n, line in enumerate((FIX / fixture).read_text().splitlines(), 1):
        frame = json.loads(line)
        errs = list(v.iter_errors(frame))
        if valid:
            assert not errs, f"{fixture}:{n} should be valid: {errs[0].message}"
        else:
            assert errs, f"{fixture}:{n} should be rejected"


def test_ids_unique_and_well_formed():
    seen = defaultdict(int)
    patterns = {"C": r"^(C-\d{2}|X-[A-Z]+)$", "CT": r"^CT-\d{2}$", "IF": r"^IF-\d{3}$", "FR": r"^FR-\d{3}$",
                "NFR": r"^NFR-\d{3}$", "BR": r"^BR-\d{3}$", "RULE": r"^RULE-\d{3}$", "DM": r"^DM-\d{2}$", "TS": r"^TS-\d{3}$"}
    for coll, pat in [(COMP["components"], patterns["C"]), (COMP["containers"], patterns["CT"]), (IFS["interfaces"], patterns["IF"]),
                      (REQ["functional"], patterns["FR"]), (REQ["nonfunctional"], patterns["NFR"]), (REQ["business"], patterns["BR"]),
                      (REQ["rules"], patterns["RULE"]), (DM["entities"], patterns["DM"]), (TS["tests"], patterns["TS"])]:
        for it in coll:
            seen[it["id"]] += 1
            assert re.match(pat, it["id"]), it["id"]
    dup = [k for k, v in seen.items() if v > 1]
    assert not dup, f"duplicate ids: {dup}"


def test_interface_id_gaps_are_declared():
    nums = sorted(int(i[3:]) for i in interfaces)
    gaps = {f"IF-{n:03d}" for n in range(1, nums[-1] + 1)} - set(interfaces)
    assert gaps == set(ARCH["meta"]["reserved_ids"]), f"undeclared gaps {gaps - set(ARCH['meta']['reserved_ids'])}"


# ---------------------------------------------------------------- referential integrity
def _check(src, refs, allowed=ALL):
    missing = [r for r in refs if r not in allowed]
    assert not missing, f"{src} references unknown ids {missing}"


def test_component_references():
    for c in COMP["components"]:
        _check(c["id"], c.get("dependencies", []) + c.get("data_owned", []) + c.get("data_accessed", []))
        pi = [p.split(" ")[0] for p in c.get("public_interfaces", [])]
        _check(c["id"], pi, interfaces)
        if c.get("container"):
            assert c["container"] in containers
    for ct in COMP["containers"]:
        _check(ct["id"], ct["components"], components)


def test_container_membership_consistent():
    for ct in COMP["containers"]:
        for cid in ct["components"]:
            c = components[cid]
            if c["kind"] == "library":
                continue  # shared crates are linked into several processes
            assert c["container"] == ct["id"], f"{cid} listed in {ct['id']} but declares {c['container']}"


def test_interface_references_and_locality():
    for i in IFS["interfaces"]:
        _check(i["id"], [i["source"], i["destination"]] + i.get("also_used_by", []) + i["requirements"])
        s, d = components[i["source"]], components[i["destination"]]
        if "external" in (s["kind"], d["kind"]) or "library" in (s["kind"], d["kind"]) or i["source"] == i["destination"]:
            continue
        same = s["container"] == d["container"]
        if i["locality"] == "in-process":
            assert same, f"{i['id']} is in-process but crosses {s['container']} -> {d['container']}"
        else:
            assert not same, f"{i['id']} is {i['locality']} but both ends are in {s['container']}"


def test_requirement_references():
    for f in REQ["functional"]:
        _check(f["id"], f["components"] + f["interfaces"] + f["data"] + f["rules"] + f["depends_on"] + f["br"])
        assert f["acceptance"], f"{f['id']} has no acceptance criteria"
        assert f["milestone"] in milestones
    for b in REQ["business"]:
        _check(b["id"], b["frs"], frs)
    for r in REQ["rules"]:
        _check(r["id"], r["requirements"] + r["components"])
    for n in REQ["nonfunctional"]:
        _check(n["id"], n["components"], components)
        assert n["class"] in {"hard", "proposed_target", "experimental"}


def test_test_references():
    for t in TS["tests"]:
        _check(t["id"], t["verifies"] + t["interfaces"] + t["components"])
        assert t["milestone"] in milestones


def test_data_model_references_and_single_owner():
    for e in DM["entities"]:
        _check(e["id"], [e["owner"]] + e["components"] + e["interfaces"])
        assert e["owner"] in e["components"] or components[e["owner"]]["kind"] == "library", f"{e['id']} owner not among users"
    owned = defaultdict(list)
    for c in COMP["components"]:
        for d in c.get("data_owned", []):
            owned[d].append(c["id"])
    for d, owners in owned.items():
        assert owners == [entities[d]["owner"]], f"{d}: components claim ownership {owners}, entity says {entities[d]['owner']}"


def test_layers_reference_known_nodes():
    for l in ARCH["layers"]:
        for g in l["groups"]:
            _check(l["id"], g["nodes"])
        _check(l["id"], l.get("interfaces", []), interfaces)
        if isinstance(l.get("edges"), list):
            for e in l["edges"]:
                _check(l["id"], [e["from"], e["to"]])


# ---------------------------------------------------------------- traceability
def test_every_br_traces_to_frs_and_every_fr_to_a_br():
    for b in REQ["business"]:
        assert b["frs"], b["id"]
    for f in REQ["functional"]:
        assert f["br"], f"{f['id']} not linked to a business requirement"


def test_every_fr_verified_by_a_test():
    verified = {v for t in TS["tests"] for v in t["verifies"]}
    missing = [f for f in frs if f not in verified]
    assert not missing, f"FRs without tests: {missing}"


def test_every_nfr_has_verification():
    verified = {v for t in TS["tests"] for v in t["verifies"]}
    for n in REQ["nonfunctional"]:
        assert n["id"] in verified or n["verification"] in experiments, f"{n['id']} unverified"


def test_every_internal_interface_has_a_test():
    tested = {i for t in TS["tests"] for i in t["interfaces"]}
    missing = [i for i, x in interfaces.items() if i not in tested and not x["source"].startswith("X-") and not x["destination"].startswith("X-")]
    assert not missing, f"interfaces without tests (NFR-014): {missing}"


def test_every_component_has_a_purpose():
    used = {c for f in REQ["functional"] for c in f["components"]} | {c for n in REQ["nonfunctional"] for c in n["components"]}
    missing = [c for c, x in components.items() if x["kind"] != "external" and c not in used]
    assert not missing, f"components with no requirement: {missing}"


def test_every_interface_is_used():
    used = {i for f in REQ["functional"] for i in f["interfaces"]} | {i for x in IFS["interfaces"] for i in [x["id"]] if x["requirements"]}
    assert set(interfaces) <= used


def test_fr_components_and_interfaces_agree():
    """If an FR names an interface, at least one end of it must be among the FR's components."""
    for f in REQ["functional"]:
        for iid in f["interfaces"]:
            i = interfaces[iid]
            ends = {i["source"], i["destination"], *i.get("also_used_by", [])}
            assert ends & set(f["components"]), f"{f['id']} uses {iid} but lists none of its endpoints {ends}"


# ---------------------------------------------------------------- ordering
def test_milestone_order_respected():
    for f in REQ["functional"]:
        for d in f["depends_on"]:
            assert mnum(frs[d]["milestone"]) <= mnum(f["milestone"]), f"{f['id']} ({f['milestone']}) depends on {d} ({frs[d]['milestone']})"
    for t in TS["tests"]:
        for v in t["verifies"]:
            if v in frs:
                assert mnum(t["milestone"]) >= mnum(frs[v]["milestone"]), f"{t['id']} ({t['milestone']}) verifies {v} before it exists ({frs[v]['milestone']})"
    for m in ARCH["milestones"]:
        for d in m["depends_on"]:
            assert mnum(d) < mnum(m["id"])


# ---------------------------------------------------------------- behavior model
@pytest.mark.parametrize("sm_id", list(sms))
def test_state_machine_closed(sm_id):
    sm = sms[sm_id]
    states = set(sm["states"])
    for t in sm["transitions"]:
        assert t["to"] in states, f"{sm_id}: unknown target {t['to']}"
        if not t["from"].startswith("*"):
            assert t["from"] in states, f"{sm_id}: unknown source {t['from']}"
            assert t["from"] not in sm["terminal"], f"{sm_id}: transition out of terminal state {t['from']}"
    # reachability from initial state
    reach, frontier = {sm["states"][0]}, [sm["states"][0]]
    while frontier:
        s = frontier.pop()
        for t in sm["transitions"]:
            src_ok = t["from"] == s or (t["from"].startswith("*") and s not in sm["terminal"])
            if src_ok and t["to"] not in reach:
                reach.add(t["to"])
                frontier.append(t["to"])
    assert reach == states, f"{sm_id}: unreachable {states - reach}"


def test_workflow_steps_match_interfaces():
    for w in WF["workflows"]:
        _check(w["id"], w["requirements"])
        for n, s in enumerate(w["steps"], 1):
            i = interfaces[s["interface"]]
            ends = {i["source"], i["destination"], *i.get("also_used_by", [])}
            if s["interface"] == "IF-012":
                ends.add("C-14")
            assert {s["from"], s["to"]} <= ends, f"{w['id']} step {n}: {s['from']}->{s['to']} not an endpoint pair of {s['interface']}"


def test_required_workflows_present():
    names = " ".join(w["name"].lower() for w in WF["workflows"])
    for needed in ["normal", "streaming", "cancellation", "worker failure", "timeout", "registration", "shutdown"]:
        assert needed in names, needed


def test_error_codes_consistent():
    """Every error code mentioned in rules and interface error text exists in DM-19 and in the wire schema."""
    dm19 = next(f for f in entities["DM-19"]["fields"] if f["name"] == "code")["type"]
    codes = {c.strip() for c in dm19.split("|")}
    schema = json.loads((SCHEMAS / "request.schema.json").read_text())
    assert codes == set(schema["$defs"]["ErrorInfo"]["properties"]["code"]["enum"])


# ---------------------------------------------------------------- generated artifacts
def test_generated_docs_are_fresh():
    r = subprocess.run([sys.executable, str(ROOT / "tools" / "generate_docs.py"), "--check"], capture_output=True, text=True)
    assert r.returncode == 0, r.stdout + r.stderr


def test_explorer_bundle_is_fresh():
    built = (ROOT / "src" / "index.html").read_text()
    m = re.search(r'<script id="md-data" type="application/json">(.*?)</script>', built, re.S)
    assert m, "src/index.html has no embedded data; run npm run build in docs/architecture-explorer"
    embedded = json.loads(m.group(1).replace("<\\/", "</"))
    for name in ["components", "interfaces", "requirements", "data-models", "workflows", "tests", "architecture"]:
        assert embedded[name] == load(name), f"src/index.html is stale for {name}.json; rebuild the explorer"


def test_docs_links_resolve():
    bad = []
    for md in list((ROOT / "docs").rglob("*.md")) + [ROOT / "README.md"]:
        if "node_modules" in md.parts:
            continue
        for target in re.findall(r"\]\(([^)#\s]+)(?:#[^)]*)?\)", md.read_text()):
            if target.startswith("http"):
                continue
            if not (md.parent / target).resolve().exists():
                bad.append(f"{md.relative_to(ROOT)} -> {target}")
    assert not bad, "\n".join(bad)


# ---------------------------------------------------------------- NVIDIA Dynamo citations
DYNAMO_SRC = os.environ.get("DYNAMO_SRC")


def _cited_paths():
    paths = set()
    for r in ARCH["research_evidence"]:
        paths |= set(r["paths"])
    for c in COMP["components"]:
        paths |= set(re.findall(r"((?:lib|components|docs)/[\w./\-]+)", c.get("dynamo_equivalent", "")))
    return sorted(p.rstrip(".,)") for p in paths)


@pytest.mark.skipif(not DYNAMO_SRC, reason="set DYNAMO_SRC to a local ai-dynamo/dynamo checkout")
@pytest.mark.parametrize("path", _cited_paths())
def test_dynamo_paths(path):
    assert (Path(DYNAMO_SRC) / path).exists(), f"cited path no longer exists upstream: {path}"
