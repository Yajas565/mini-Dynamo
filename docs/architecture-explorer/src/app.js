/* Mini Dynamo Architecture Explorer.
 * Everything shown here is derived from the embedded data model (docs/architecture-explorer/data/*.json).
 * No framework, no network: one file you can open from disk.
 */
(() => {
  "use strict";
  const D = JSON.parse(document.getElementById("md-data").textContent);
  const $ = (s, el = document) => el.querySelector(s);
  const $$ = (s, el = document) => [...el.querySelectorAll(s)];
  const esc = (s) => String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const SVGNS = "http://www.w3.org/2000/svg";

  // ------------------------------------------------------------------ model
  const M = { items: new Map() };
  const add = (kind, arr) => (arr || []).forEach((x) => M.items.set(x.id, Object.assign(x, { _kind: kind })));
  add("container", D.components.containers);
  add("component", D.components.components);
  add("interface", D.interfaces.interfaces);
  add("br", D.requirements.business);
  add("fr", D.requirements.functional);
  add("nfr", D.requirements.nonfunctional);
  add("rule", D.requirements.rules);
  add("entity", D["data-models"].entities);
  add("sm", D["data-models"].state_machines);
  add("workflow", D.workflows.workflows);
  add("failure", D.workflows.failure_modes);
  add("test", D.tests.tests);
  add("experiment", D.tests.experiments);
  const A = D.architecture;
  add("adr", A.adrs); add("milestone", A.milestones); add("layer", A.layers); add("limitation", A.limitations);
  add("extension", A.extensions); add("assumption", A.assumptions); add("oq", A.open_questions);
  const get = (id) => M.items.get(id);
  const nameOf = (id) => (get(id) && (get(id).name || get(id).title || get(id).capability)) || id;
  const comps = D.components.components, ifaces = D.interfaces.interfaces, frs = D.requirements.functional, tests = D.tests.tests;
  const KIND_LABEL = { container: "Container (process)", component: "Component", interface: "Interface", br: "Business requirement", fr: "Functional requirement", nfr: "Non-functional requirement", rule: "Business rule", entity: "Data entity", sm: "State machine", workflow: "Workflow", failure: "Failure mode", test: "Test", experiment: "Experiment", adr: "Architecture decision", milestone: "Milestone", layer: "Architecture layer", limitation: "Limitation", extension: "Future extension", assumption: "Assumption", oq: "Open question" };
  const GROUP_COLOR = { frontend: "var(--fe)", worker: "var(--wk)", gpu: "var(--gpu)", shared: "var(--sh)", tools: "var(--sh)", external: "var(--ext)" };
  const CT_COLOR = { "CT-01": "var(--fe)", "CT-02": "var(--wk)", "CT-03": "var(--gpu)", "CT-04": "var(--sh)" };
  const chipClass = (id) => { const x = get(id); const g = x && x.layer_group; return g ? { frontend: "c-fe", worker: "c-wk", gpu: "c-gpu", shared: "c-sh", tools: "c-sh", external: "c-ext" }[g] : ""; };
  const IDRE = /\b(?:CT|C|X|IF|FR|NFR|BR|RULE|DM|SM|TS|WF|FM|ADR|EXP|LIM|EXT|OQ|A|M|L)-[A-Z0-9]+\b|\bM\d{1,2}\b|\bL\d{1,2}\b/g;
  const linkify = (s) => esc(s).replace(IDRE, (m) => (get(m) ? `<span class="chip ${chipClass(m)}" data-id="${m}">${m}</span>` : m));
  const chips = (ids) => (ids && ids.length ? ids.map((i) => (get(i) ? `<span class="chip ${chipClass(i)}" data-id="${i}" title="${esc(nameOf(i))}">${esc(i)}</span>` : `<span class="pill">${esc(i)}</span>`)).join("") : '<span class="empty">none</span>');

  // derived relations
  const testsFor = (key, v) => tests.filter((t) => (t[key] || []).includes(v)).map((t) => t.id);
  const ifIn = (c) => ifaces.filter((i) => i.destination === c).map((i) => i.id);
  const ifOut = (c) => ifaces.filter((i) => i.source === c || (i.also_used_by || []).includes(c)).map((i) => i.id);
  const frsFor = (c) => frs.filter((f) => f.components.includes(c)).map((f) => f.id);
  const frsForIf = (i) => [...new Set([...(get(i).requirements || []), ...frs.filter((f) => f.interfaces.includes(i)).map((f) => f.id)])].sort();
  const ifIdsIn = (label) => { const out = []; const re = /IF-(\d{3})((?:\/\d{3})*)/g; let m; while ((m = re.exec(label || ""))) { out.push("IF-" + m[1]); (m[2] || "").split("/").filter(Boolean).forEach((n) => out.push("IF-" + n)); } return out; };

  // ------------------------------------------------------------------ state
  const S = { layer: "L3", sel: null, collapsed: new Set(), pos: {}, view: null, modes: new Set(["sync", "async", "event", "control", "data", "gpu"]), groups: new Set(["frontend", "worker", "gpu", "shared", "tools", "external"]), query: "", tab: "insp", wf: null, step: -1, timer: null, layout: null };

  // ------------------------------------------------------------------ layout
  const W = 178, H = 48, GX = 64, GY = 22, PAD = 16, TOP = 92;
  function nodeKind(id) {
    const x = get(id);
    if (!x) return "component";
    if (x._kind === "container") return "container";
    if (x._kind === "entity") return "entity";
    if (x.kind === "external") return "ext";
    return "component";
  }
  function nodeColor(id) {
    const x = get(id);
    if (!x) return "var(--sh)";
    if (x._kind === "container") return CT_COLOR[id] || "var(--sh)";
    if (x._kind === "entity") return "var(--dm)";
    return GROUP_COLOR[x.layer_group] || "var(--sh)";
  }
  function visibleNode(id) {
    const x = get(id);
    if (!x) return true;
    if (x._kind === "component") return S.groups.has(x.layer_group);
    if (x._kind === "container") return true;
    return true;
  }
  function computeLayout() {
    const L = get(S.layer);
    const nodes = [], groups = [], map = new Map();
    let x = 40;
    L.groups.forEach((g, gi) => {
      const gid = `G${gi}`;
      const key = `${S.layer}:${gi}`;
      const members = g.nodes.filter(visibleNode);
      if (!members.length) return;
      const collapsed = S.collapsed.has(key);
      const maxRows = members.some((n) => n.startsWith("DM-")) ? 9 : 7;
      const cols = collapsed ? 1 : Math.ceil(members.length / maxRows);
      const rows = collapsed ? 1 : Math.min(members.length, maxRows);
      const gw = cols * W + (cols - 1) * 18 + PAD * 2;
      const gh = rows * H + (rows - 1) * GY + PAD * 2 + 18;
      groups.push({ key, gi, label: g.label, x, y: TOP - 30, w: gw, h: gh, collapsed, trust: /trust boundary/i.test(g.label), count: members.length });
      if (collapsed) {
        const n = { id: gid, label: g.label, sub: `${members.length} items (collapsed)`, x: x + PAD, y: TOP - 12 + PAD, kind: "collapsed", color: "var(--ink-3)", group: key, members };
        nodes.push(n); members.forEach((m) => map.set(m, gid));
      } else {
        members.forEach((m, k) => {
          const c = Math.floor(k / maxRows), r = k % maxRows;
          const saved = (S.pos[S.layer] || {})[m];
          const n = { id: m, label: m, sub: nameOf(m), x: saved ? saved.x : x + PAD + c * (W + 18), y: saved ? saved.y : TOP - 12 + PAD + r * (H + GY), kind: nodeKind(m), color: nodeColor(m), group: key };
          nodes.push(n); map.set(m, m);
        });
      }
      x += gw + GX;
    });
    // edges
    const edges = [];
    const pushEdge = (e) => {
      const a = map.get(e.from), b = map.get(e.to);
      if (!a || !b) return;
      if (a === b && e.from !== e.to) return; // internal to a collapsed group
      edges.push(Object.assign(e, { a, b }));
    };
    if (L.edges === "owners") {
      D["data-models"].entities.forEach((en) => pushEdge({ key: `own:${en.id}`, from: en.owner, to: en.id, label: "owns", ifs: [], mode: "sync" }));
    } else {
      (L.edges || []).forEach((e, k) => { const ifs = ifIdsIn(e.label); pushEdge({ key: `x${k}`, from: e.from, to: e.to, label: e.label, ifs, mode: (get(ifs[0]) || {}).mode || "sync" }); });
      if (!L.edges || L.interfaces) {
        const allowed = new Set(L.interfaces || ifaces.map((i) => i.id));
        ifaces.forEach((i) => { if (allowed.has(i.id)) pushEdge({ key: i.id, from: i.source, to: i.destination, label: i.id, ifs: [i.id], mode: i.mode }); });
      }
    }
    // parallel edge offsets
    const pairCount = {};
    edges.forEach((e) => { const k = [e.a, e.b].sort().join("|"); e.par = pairCount[k] = (pairCount[k] || 0) + 1; });
    S.layout = { nodes, groups, edges, byId: new Map(nodes.map((n) => [n.id, n])), map };
    return S.layout;
  }

  function edgeGeom(e, byId) {
    const A1 = byId.get(e.a), B1 = byId.get(e.b);
    const off = (e.par - 1) * 16 * (e.par % 2 ? 1 : -1);
    if (A1 === B1) {
      const sx = A1.x + W, sy = A1.y + H / 2 - 8, ex = A1.x + W, ey = A1.y + H / 2 + 8;
      const d = `M${sx},${sy} C${sx + 60},${sy - 40} ${ex + 60},${ey + 40} ${ex},${ey}`;
      return { d, lx: sx + 48, ly: A1.y + H / 2 };
    }
    const ac = { x: A1.x + W / 2, y: A1.y + H / 2 }, bc = { x: B1.x + W / 2, y: B1.y + H / 2 };
    let sx, sy, ex, ey, c1x, c1y, c2x, c2y;
    if (Math.abs(ac.x - bc.x) < W * 0.9) {
      const down = bc.y > ac.y;
      sx = ac.x + off; sy = down ? A1.y + H : A1.y; ex = bc.x + off; ey = down ? B1.y : B1.y + H;
      const bend = 40 + Math.abs(off) * 2;
      c1x = sx + bend; c1y = sy + (down ? 20 : -20); c2x = ex + bend; c2y = ey + (down ? -20 : 20);
    } else {
      const right = bc.x > ac.x;
      sx = right ? A1.x + W : A1.x; sy = ac.y + off * 0.6; ex = right ? B1.x : B1.x + W; ey = bc.y + off * 0.6;
      const dx = Math.max(40, Math.abs(ex - sx) * 0.45);
      c1x = sx + (right ? dx : -dx); c1y = sy + off; c2x = ex + (right ? -dx : dx); c2y = ey + off;
    }
    const t = 0.5, mt = 1 - t;
    const lx = mt ** 3 * sx + 3 * mt * mt * t * c1x + 3 * mt * t * t * c2x + t ** 3 * ex;
    const ly = mt ** 3 * sy + 3 * mt * mt * t * c1y + 3 * mt * t * t * c2y + t ** 3 * ey;
    return { d: `M${sx},${sy} C${c1x},${c1y} ${c2x},${c2y} ${ex},${ey}`, lx, ly };
  }

  // ------------------------------------------------------------------ render canvas
  const svg = $("#svg");
  function el(tag, attrs, parent) { const n = document.createElementNS(SVGNS, tag); for (const k in attrs) n.setAttribute(k, attrs[k]); if (parent) parent.appendChild(n); return n; }
  function render() {
    const L = get(S.layer);
    const lay = computeLayout();
    svg.innerHTML = "";
    const defs = el("defs", {}, svg);
    [["arr", "#8a8a92"], ["arr-hot", "#d6336c"], ["arr-play", "#0b7285"], ["arr-gpu", "#c2621a"]].forEach(([id, c]) => {
      const mk = el("marker", { id, viewBox: "0 0 10 10", refX: 9, refY: 5, markerWidth: 7, markerHeight: 7, orient: "auto-start-reverse" }, defs);
      el("path", { d: "M0,0 L10,5 L0,10 z", fill: c }, mk);
    });
    const vp = el("g", { id: "vp" }, svg);
    const gG = el("g", {}, vp), gE = el("g", {}, vp), gN = el("g", {}, vp);
    lay.groups.forEach((g) => {
      const grp = el("g", { class: "group", "data-group": g.key }, gG);
      el("rect", { class: "group-box" + (g.trust ? " trust" : ""), x: g.x, y: g.y, width: g.w, height: g.h, rx: 10 }, grp);
      const t = el("text", { class: "group-label", x: g.x + 12, y: g.y + 17, "data-collapse": g.key }, grp);
      t.textContent = `${g.collapsed ? "▸" : "▾"} ${g.label}`;
    });
    lay.edges.forEach((e) => {
      const g = el("g", { class: `edge m-${e.mode}`, "data-edge": e.key }, gE);
      const geo = edgeGeom(e, lay.byId);
      el("path", { class: "hit", d: geo.d }, g);
      const p = el("path", { class: "vis", d: geo.d, "marker-end": `url(#${e.mode === "gpu" ? "arr-gpu" : "arr"})` }, g);
      e._path = p;
      const ttl = el("title", {}, g); ttl.textContent = e.ifs.length ? e.ifs.map((i) => `${i} ${nameOf(i)}`).join("\n") : e.label;
      const txt = e.label.length > 26 ? e.label.slice(0, 25) + "…" : e.label;
      const tw = txt.length * 6.1 + 8;
      el("rect", { class: "lbg", x: geo.lx - tw / 2, y: geo.ly - 8, width: tw, height: 15, rx: 3 }, g);
      const tx = el("text", { x: geo.lx, y: geo.ly + 3.5, "text-anchor": "middle" }, g); tx.textContent = txt;
      if (!S.modes.has(e.mode)) g.classList.add("filtered");
    });
    lay.nodes.forEach((n) => {
      const g = el("g", { class: `node ${n.kind}`, "data-node": n.id, transform: `translate(${n.x},${n.y})` }, gN);
      el("rect", { width: W, height: H, rx: n.kind === "ext" ? 22 : 7, stroke: n.color }, g);
      if (n.kind !== "ext") el("rect", { class: "bar", width: 5, height: H, rx: 2, fill: n.color }, g);
      const a = el("text", { class: "nid", x: 13, y: 17 }, g); a.textContent = n.label.length > 30 ? n.label.slice(0, 29) + "…" : n.label;
      const b = el("text", { class: "nname", x: 13, y: 35 }, g); b.textContent = (n.sub || "").length > 24 ? n.sub.slice(0, 23) + "…" : n.sub;
      const tt = el("title", {}, g); tt.textContent = `${n.label} ${n.sub}`;
    });
    $("#layer-desc").innerHTML = `<b>${esc(L.id)} · ${esc(L.name)}</b>${esc(L.description || "")}`;
    $$(".layers button").forEach((b) => b.classList.toggle("on", b.dataset.layer === S.layer));
    if (!S.view) fit(); else applyView();
    paint();
  }

  // ------------------------------------------------------------------ highlight
  function related(id) {
    const x = get(id), nodes = new Set(), edgesIf = new Set();
    if (!x) return { nodes, edgesIf, self: id };
    const addC = (arr) => (arr || []).forEach((c) => nodes.add(c));
    const addI = (arr) => (arr || []).forEach((i) => { edgesIf.add(i); const f = get(i); if (f && f._kind === "interface") { nodes.add(f.source); nodes.add(f.destination); } });
    switch (x._kind) {
      case "component": nodes.add(id); addC(x.data_owned); addC(x.data_accessed); break; // neighbors resolved from layout
      case "container": nodes.add(id); break;
      case "interface": addI([id]); (x.also_used_by || []).forEach((c) => nodes.add(c)); break;
      case "fr": addC(x.components); x.interfaces.forEach((i) => edgesIf.add(i)); break;
      case "nfr": addC(x.components); break;
      case "br": x.frs.forEach((f) => { addC(get(f).components); get(f).interfaces.forEach((i) => edgesIf.add(i)); }); break;
      case "rule": addC(x.components); break;
      case "entity": nodes.add(id); nodes.add(x.owner); addC(x.components); comps.forEach((c) => (c.data_accessed || []).includes(id) && nodes.add(c.id)); x.interfaces.forEach((i) => edgesIf.add(i)); break;
      case "sm": return related(x.entity);
      case "test": addC(x.components); x.interfaces.forEach((i) => edgesIf.add(i)); break;
      case "workflow": x.steps.forEach((s) => { nodes.add(s.from); nodes.add(s.to); edgesIf.add(s.interface); }); break;
      case "adr": addC(x.affects); break;
      case "milestone": frs.filter((f) => f.milestone === id).forEach((f) => addC(f.components)); ifaces.filter((i) => i.milestone === id).forEach((i) => edgesIf.add(i.id)); break;
      case "failure": addI(x.interfaces); break;
      case "extension": addC([...x.affected, ...(x.new_components || [])].filter(get)); addI((x.modified_interfaces || []).map((s) => s.split(" ")[0]).filter(get)); break;
      default: break;
    }
    return { nodes, edgesIf, self: id };
  }
  function paint() {
    const lay = S.layout;
    $$(".node, .edge, .group", svg).forEach((n) => n.classList.remove("hot", "dim", "sel", "match", "play"));
    $$(".edge path.vis", svg).forEach((p) => p.setAttribute("marker-end", p.closest(".edge").classList.contains("m-gpu") ? "url(#arr-gpu)" : "url(#arr)"));
    const toVis = (id) => {
      if (lay.map.has(id)) return lay.map.get(id);
      const x = get(id);
      if (x && x._kind === "component" && x.container && lay.map.has(x.container)) return lay.map.get(x.container);
      return null;
    };
    if (S.sel && get(S.sel)) {
      const r = related(S.sel);
      const hotN = new Set([...r.nodes].map(toVis).filter(Boolean));
      const hotE = new Set();
      lay.edges.forEach((e) => {
        if (e.ifs.some((i) => r.edgesIf.has(i))) hotE.add(e.key);
        const k = get(S.sel)._kind;
        if ((k === "component" || k === "container") && (e.a === toVis(S.sel) || e.b === toVis(S.sel))) { hotE.add(e.key); hotN.add(e.a); hotN.add(e.b); }
        if (k === "entity" && e.key === `own:${S.sel}`) hotE.add(e.key);
      });
      lay.edges.forEach((e) => { if (hotE.has(e.key)) { hotN.add(e.a); hotN.add(e.b); } });
      if (hotN.size || hotE.size) {
        $$(".node", svg).forEach((n) => n.classList.add(hotN.has(n.dataset.node) ? "hot" : "dim"));
        $$(".edge", svg).forEach((g) => { const on = hotE.has(g.dataset.edge); g.classList.add(on ? "hot" : "dim"); if (on) $("path.vis", g).setAttribute("marker-end", "url(#arr-hot)"); });
        const selV = toVis(S.sel); if (selV) { const n = $(`.node[data-node="${CSS.escape(selV)}"]`, svg); n && n.classList.add("sel"); }
      }
    }
    if (S.query) {
      const q = S.query.toLowerCase();
      lay.nodes.forEach((n) => { if ((n.label + " " + n.sub).toLowerCase().includes(q)) { const g = $(`.node[data-node="${CSS.escape(n.id)}"]`, svg); g && g.classList.add("match"); } });
    }
    paintPlay();
    $$(".nav li").forEach((li) => li.classList.toggle("on", li.dataset.id === S.sel));
  }

  // ------------------------------------------------------------------ zoom / pan / drag
  function applyView() { $("#vp").setAttribute("transform", `translate(${S.view.x},${S.view.y}) scale(${S.view.k})`); $("#zoom").textContent = `${Math.round(S.view.k * 100)}%`; }
  function fit() {
    const lay = S.layout; if (!lay.nodes.length) return;
    const xs = [...lay.groups.map((g) => g.x), ...lay.nodes.map((n) => n.x)], ys = [...lay.groups.map((g) => g.y), ...lay.nodes.map((n) => n.y)];
    const x2 = Math.max(...lay.groups.map((g) => g.x + g.w), ...lay.nodes.map((n) => n.x + W)) + 70, y2 = Math.max(...lay.groups.map((g) => g.y + g.h), ...lay.nodes.map((n) => n.y + H)) + 20;
    const x1 = Math.min(...xs) - 10, y1 = Math.min(...ys) - 10;
    const r = svg.getBoundingClientRect();
    const k = Math.min(1.25, (r.width - 30) / (x2 - x1), (r.height - 90) / (y2 - y1));
    S.view = { k, x: (r.width - (x2 - x1) * k) / 2 - x1 * k, y: 56 + (r.height - 80 - (y2 - y1) * k) / 2 - y1 * k };
    applyView();
  }
  let drag = null;
  svg.addEventListener("mousedown", (ev) => {
    const nodeEl = ev.target.closest(".node");
    const pt = { x: ev.clientX, y: ev.clientY };
    if (nodeEl && !nodeEl.classList.contains("collapsed")) {
      const n = S.layout.byId.get(nodeEl.dataset.node);
      drag = { type: "node", n, start: pt, ox: n.x, oy: n.y, moved: false, el: nodeEl };
    } else drag = { type: "pan", start: pt, ox: S.view.x, oy: S.view.y, moved: false, target: ev.target };
  });
  window.addEventListener("mousemove", (ev) => {
    if (!drag) return;
    const dx = ev.clientX - drag.start.x, dy = ev.clientY - drag.start.y;
    if (Math.abs(dx) + Math.abs(dy) > 3) drag.moved = true;
    if (!drag.moved) return;
    if (drag.type === "pan") { svg.classList.add("panning"); S.view.x = drag.ox + dx; S.view.y = drag.oy + dy; applyView(); }
    else {
      drag.n.x = drag.ox + dx / S.view.k; drag.n.y = drag.oy + dy / S.view.k;
      drag.el.setAttribute("transform", `translate(${drag.n.x},${drag.n.y})`);
      (S.pos[S.layer] = S.pos[S.layer] || {})[drag.n.id] = { x: drag.n.x, y: drag.n.y };
      S.layout.edges.forEach((e) => { if (e.a === drag.n.id || e.b === drag.n.id) redrawEdge(e); });
    }
  });
  window.addEventListener("mouseup", (ev) => {
    if (!drag) return;
    const d = drag; drag = null; svg.classList.remove("panning");
    if (d.moved) return;
    const t = ev.target;
    const col = t.closest && t.closest("[data-collapse]");
    if (col) { const k = col.dataset.collapse; S.collapsed.has(k) ? S.collapsed.delete(k) : S.collapsed.add(k); render(); return; }
    const nodeEl = t.closest && t.closest(".node");
    if (nodeEl) {
      const n = S.layout.byId.get(nodeEl.dataset.node);
      if (n.kind === "collapsed") { S.collapsed.delete(n.group); render(); return; }
      select(n.id); return;
    }
    const edgeEl = t.closest && t.closest(".edge");
    if (edgeEl) { const e = S.layout.edges.find((x) => x.key === edgeEl.dataset.edge); select(e.ifs[0] || e.from); return; }
    if (svg.contains(t)) select(null);
  });
  function redrawEdge(e) {
    const g = $(`.edge[data-edge="${CSS.escape(e.key)}"]`, svg); if (!g) return;
    const geo = edgeGeom(e, S.layout.byId);
    $$("path", g).forEach((p) => p.setAttribute("d", geo.d));
    const r = $("rect.lbg", g), tx = $("text", g); const w = +r.getAttribute("width");
    r.setAttribute("x", geo.lx - w / 2); r.setAttribute("y", geo.ly - 8); tx.setAttribute("x", geo.lx); tx.setAttribute("y", geo.ly + 3.5);
  }
  svg.addEventListener("wheel", (ev) => {
    ev.preventDefault();
    const r = svg.getBoundingClientRect(), mx = ev.clientX - r.left, my = ev.clientY - r.top;
    const k2 = Math.max(0.2, Math.min(3, S.view.k * Math.exp(-ev.deltaY * 0.0015)));
    S.view.x = mx - ((mx - S.view.x) * k2) / S.view.k; S.view.y = my - ((my - S.view.y) * k2) / S.view.k; S.view.k = k2; applyView();
  }, { passive: false });

  // ------------------------------------------------------------------ selection
  function select(id, opts = {}) {
    if (id && get(id) && get(id)._kind === "layer") { setLayer(id); id = null; }
    S.sel = id;
    if (id && !opts.noHash) history.replaceState(null, "", "#" + id);
    paint(); renderInspector();
    if (id && S.tab === "nb") scrollNotebook(id);
    if (id && get(id) && get(id)._kind === "workflow" && S.wf !== id) loadWorkflow(id);
  }
  function setLayer(id) { S.layer = id; S.view = null; render(); }

  // ------------------------------------------------------------------ inspector
  const row = (k, v) => `<tr><th>${esc(k)}</th><td>${v}</td></tr>`;
  const list = (arr) => (arr && arr.length ? `<ul>${arr.map((a) => `<li>${linkify(a)}</li>`).join("")}</ul>` : '<span class="empty">none</span>');
  function renderInspector() {
    const pane = $("#insp");
    const x = S.sel && get(S.sel);
    if (!x) {
      pane.innerHTML = `<div class="empty"><p><b>Nothing selected.</b></p><p>Click a node, an edge label, or anything in the left panel. Selecting highlights every connected component and interface; everything else fades.</p><p>Drag to pan, scroll to zoom, drag nodes to rearrange, click a group title to collapse it. <kbd>/</kbd> focuses search, <kbd>Esc</kbd> clears.</p><p>Play a request in the timeline below to watch it cross the system.</p></div>${summaryStats()}`;
      return;
    }
    const k = x._kind;
    let h = `<div class="kind">${esc(KIND_LABEL[k] || k)} · ${esc(x.id)}</div><h2>${esc(nameOf(x.id))}</h2>`;
    if (k === "component") {
      h += `<p class="lead">${linkify(x.purpose)}</p>`;
      if (x.kind !== "external") {
        h += `<table>${row("Container", chips([x.container].filter(Boolean)))}${row("Module", `<code>${esc(x.crate_module)}</code>`)}${row("Status", `<span class="pill">${esc(x.status)}</span>`)}</table>`;
        h += `<h4>Responsibilities</h4>${list(x.responsibilities)}<h4>Internal modules</h4>${list(x.internal_modules)}`;
        h += `<h4>Incoming interfaces</h4>${chips(ifIn(x.id))}<h4>Outgoing interfaces</h4>${chips(ifOut(x.id))}<h4>Dependencies</h4>${chips(x.dependencies)}`;
        h += `<h4>Data owned</h4>${chips(x.data_owned)}<h4>Data accessed</h4>${chips(x.data_accessed)}<h4>Requirements</h4>${chips(frsFor(x.id))} ${chips(D.requirements.nonfunctional.filter((n) => n.components.includes(x.id)).map((n) => n.id))}`;
        h += `<h4>Tests</h4>${chips(testsFor("components", x.id))}<h4>Events produced / consumed</h4>${list([...(x.events_produced || []).map((e) => "→ " + e), ...(x.events_consumed || []).map((e) => "← " + e)])}`;
        h += `<h4>Error behavior</h4><p>${linkify(x.error_behavior)}</p><h4>Performance</h4><p>${linkify(x.performance)}</p><h4>Testing strategy</h4><p>${linkify(x.testing)}</p><h4>Future</h4><p>${linkify(x.future)}</p><h4>NVIDIA Dynamo equivalent</h4><p>${linkify(x.dynamo_equivalent)}</p>`;
      } else h += `<h4>Incoming</h4>${chips(ifIn(x.id))}<h4>Outgoing</h4>${chips(ifOut(x.id))}<h4>Failure</h4><p>${esc(x.error_behavior)}</p>`;
    } else if (k === "container") {
      h += `<p class="lead">${esc(x.purpose)}</p><table>${row("Technology", esc(x.technology))}${row("Entry point", `<code>${esc(x.entry_point)}</code>`)}${row("Protocol", esc(x.protocol))}${row("Deployment", esc(x.deployment))}${row("Inputs", esc(x.inputs.join("; ")))}${row("Outputs", esc(x.outputs.join("; ")))}</table><h4>Responsibilities</h4>${list(x.responsibilities)}<h4>Components</h4>${chips(x.components)}<h4>Failure behavior</h4><p>${linkify(x.failure_behavior)}</p>`;
    } else if (k === "interface") {
      h += `<p class="lead"><span class="chip ${chipClass(x.source)}" data-id="${x.source}">${x.source}</span> ${esc(nameOf(x.source))} → <span class="chip ${chipClass(x.destination)}" data-id="${x.destination}">${x.destination}</span> ${esc(nameOf(x.destination))}</p>`;
      h += `<table>${row("Type", esc(x.type))}${row("Mode / locality", `<span class="pill">${esc(x.mode)}</span><span class="pill">${esc(x.locality)}</span><span class="pill">${esc(x.stability)}</span><span class="pill">${esc(x.milestone)}</span>`)}${row("Protocol", esc(x.protocol))}${row("Source fn", `<code>${esc(x.source_fn)}</code>`)}${row("Destination", `<code>${esc(x.destination_module)} :: ${esc(x.destination_fn)}</code>`)}${x.also_used_by ? row("Also called by", chips(x.also_used_by)) : ""}</table>`;
      h += `<h4>Contract</h4><pre>${esc(x.contract)}</pre><table>${row("Request", linkify(x.request))}${row("Response", linkify(x.response))}${row("Required fields", esc(x.required_fields.join(", ") || "-"))}${row("Optional fields", esc(x.optional_fields.join(", ") || "-"))}${row("Validation", linkify(x.validation))}${row("Errors", linkify(x.errors))}${row("Timeout", linkify(x.timeout))}${row("Retry", linkify(x.retry))}${row("Cancellation", linkify(x.cancellation))}${row("Ordering", linkify(x.ordering))}${row("Delivery", linkify(x.delivery))}</table>`;
      h += `<h4>Requirements</h4>${chips(frsForIf(x.id))}<h4>Tests</h4>${chips(testsFor("interfaces", x.id))}<h4>Workflows</h4>${chips(D.workflows.workflows.filter((w) => w.steps.some((s) => s.interface === x.id)).map((w) => w.id))}`;
    } else if (k === "fr") {
      h += `<p class="lead">${linkify(x.description)}</p><table>${row("Category", esc(x.category))}${row("Priority / milestone", `<span class="pill">${esc(x.priority)}</span>${chips([x.milestone])}`)}${row("Status", '<span class="pill">planned</span>')}${row("Actor", esc(x.actor))}${row("Trigger", esc(x.trigger))}${row("Business req.", chips(x.br))}</table>`;
      h += `<h4>Acceptance criteria</h4>${list(x.acceptance)}<h4>Main workflow</h4>${list(x.main_flow)}<h4>Alternatives</h4>${list(x.alt_flows)}<h4>Failure scenarios</h4>${list(x.failures)}`;
      h += `<h4>Components</h4>${chips(x.components)}<h4>Interfaces</h4>${chips(x.interfaces)}<h4>Data</h4>${chips(x.data)}<h4>Rules</h4>${chips(x.rules)}<h4>Tests</h4>${chips(testsFor("verifies", x.id))}<h4>Depends on</h4>${chips(x.depends_on)}`;
    } else if (k === "nfr") {
      h += `<p class="lead">${linkify(x.requirement)}</p><table>${row("Category", esc(x.category))}${row("Class", `<span class="pill">${esc(x.class)}</span>`)}${row("Rationale", linkify(x.rationale))}${row("Measurement", linkify(x.measurement))}${row("Target", linkify(x.target))}${row("Verification", linkify(x.verification))}</table><h4>Components</h4>${chips(x.components)}<h4>Tests</h4>${chips(testsFor("verifies", x.id))}`;
    } else if (k === "br") {
      h += `<p class="lead">${esc(x.objective)}</p><table>${row("Kind", esc(x.kind))}${row("Why", esc(x.why))}${row("Outcome", esc(x.outcome))}${row("Stakeholder", esc(x.stakeholder))}${row("Success metric", linkify(x.metric))}</table><h4>Functional requirements</h4>${chips(x.frs)}`;
    } else if (k === "rule") {
      h += `<table>${row("Conditions", linkify(x.conditions))}${row("Behavior", linkify(x.behavior))}${row("Exceptions", linkify(x.exceptions))}</table><h4>Requirements</h4>${chips(x.requirements)}<h4>Components</h4>${chips(x.components)}<h4>Tests</h4>${chips(testsFor("verifies", x.id))}`;
    } else if (k === "entity") {
      h += `<p class="lead">${esc(x.purpose)}</p><table>${row("Owner (single writer)", chips([x.owner]))}${row("Lifecycle", linkify(x.lifecycle))}</table><h4>Fields</h4><table>${x.fields.map((f) => `<tr><th><code>${esc(f.name)}</code>${f.required ? "" : " <span class='empty'>opt</span>"}</th><td>${esc(f.type)}${f.validation ? `<br><span class="empty">${esc(f.validation)}</span>` : ""}</td></tr>`).join("")}</table><h4>Used by</h4>${chips(x.components)}<h4>Interfaces</h4>${chips(x.interfaces)}`;
      const sm = D["data-models"].state_machines.find((s) => s.entity === x.id);
      if (sm) h += `<h4>State machine</h4>${chips([sm.id])}`;
    } else if (k === "sm") {
      h += `<table>${row("Entity", chips([x.entity]))}${row("States", esc(x.states.join(" · ")))}${row("Terminal", esc(x.terminal.join(", ") || "-"))}</table><h4>Transitions</h4><table>${x.transitions.map((t) => `<tr><th>${esc(t.from)} → ${esc(t.to)}</th><td>${linkify(t.on)}</td></tr>`).join("")}</table>${x.invalid ? `<h4>Invalid</h4>${list(x.invalid)}` : ""}${x.routing_effect ? `<h4>Effect on routing</h4><table>${Object.entries(x.routing_effect).map(([s, e]) => row(s, esc(e))).join("")}</table>` : ""}${x.notes ? `<p>${esc(x.notes)}</p>` : ""}`;
    } else if (k === "workflow") {
      h += `<h4>Requirements</h4>${chips(x.requirements)}<h4>Steps</h4><table>${x.steps.map((s, i) => `<tr><th>${i + 1}. ${esc(nameOf(s.from))} → ${esc(nameOf(s.to))}</th><td>${chips([s.interface])} ${esc(s.data)}${s.state !== "-" ? `<br><b>${esc(s.state)}</b>` : ""}${s.failure !== "-" ? `<br><span style="color:#b02a37">${esc(s.failure)}</span>` : ""}</td></tr>`).join("")}</table>`;
    } else if (k === "test") {
      h += `<table>${row("Type", `<span class="pill">${esc(x.type)}</span>`)}${row("Milestone", chips([x.milestone]))}</table><h4>Verifies</h4>${chips(x.verifies)}<h4>Interfaces</h4>${chips(x.interfaces)}<h4>Components</h4>${chips(x.components)}`;
    } else if (k === "adr") {
      h += `<table>${row("Status", `<span class="pill">${esc(x.status)}</span>`)}</table><h4>Context</h4><p>${linkify(x.context)}</p><h4>Options</h4><table>${x.options.map((o) => `<tr><th>${esc(o.name)}</th><td>+ ${esc(o.pros)}<br>− ${esc(o.cons)}</td></tr>`).join("")}</table><h4>Decision</h4><p>${linkify(x.decision)}</p><h4>Consequences</h4>${list(x.consequences)}<h4>Affects</h4>${chips(x.affects)} ${chips(x.requirements)}`;
    } else if (k === "milestone") {
      const mf = frs.filter((f) => f.milestone === x.id).map((f) => f.id), mi = ifaces.filter((i) => i.milestone === x.id).map((i) => i.id), mt = tests.filter((t) => t.milestone === x.id).map((t) => t.id);
      h += `<p class="lead">${esc(x.objective)}</p><table>${row("Depends on", chips(x.depends_on))}${row("Learning", esc(x.learning))}${row("Rust", esc(x.rust.join(", ") || "-"))}${row("Old roadmap step", esc(x.old_roadmap))}</table><h4>Acceptance</h4>${list(x.acceptance)}<h4>Requirements</h4>${chips(mf)}<h4>Interfaces introduced</h4>${chips(mi)}<h4>Tests</h4>${chips(mt)}`;
    } else if (k === "failure") {
      h += `<table>${row("Component", linkify(x.component))}${row("Detection", linkify(x.detection))}${row("Impact", linkify(x.impact))}${row("Recovery", linkify(x.recovery))}${row("Handled in v1", `<span class="pill">${esc(x.v1)}</span>`)}</table><h4>Interfaces</h4>${chips(x.interfaces)}<h4>Requirements</h4>${chips(x.requirements)}`;
    } else if (k === "experiment") {
      h += `<p class="lead">${esc(x.question)}</p><table>${row("Setup", esc(x.setup))}${row("Metrics", esc(x.metrics.join(", ")))}${row("Milestone", chips([x.milestone]))}</table>`;
    } else if (k === "limitation") {
      h += `<table>${row("Category", esc(x.category))}${row("What", esc(x.what))}${row("Why", linkify(x.why))}${row("Impact", esc(x.impact))}${row("Later?", esc(x.later))}${row("Change needed", linkify(x.change))}</table>`;
    } else if (k === "extension") {
      h += `<table>${row("Phase", esc(x.phase))}${row("Affected", chips(x.affected))}${row("New components", esc(x.new_components.join(", ") || "-"))}${row("New interfaces", esc(x.new_interfaces.join(", ") || "-"))}${row("Modified interfaces", linkify(x.modified_interfaces.join(", ") || "-"))}${row("Data", esc(x.data))}${row("Depends on", linkify(x.deps.join(", ")))}${row("Risks", esc(x.risks))}</table>`;
    } else {
      h += `<p>${linkify(x.text || x.question || "")}</p>${x.impact ? `<p>${linkify(x.impact)}</p>` : ""}`;
    }
    pane.innerHTML = h;
  }
  function summaryStats() {
    const n = (k) => [...M.items.values()].filter((x) => x._kind === k).length;
    const c = comps.filter((x) => x.kind !== "external").length;
    return `<h4>Model</h4><table>${row("Components", c)}${row("Interfaces", n("interface"))}${row("Requirements", `${n("br")} BR · ${n("fr")} FR · ${n("nfr")} NFR · ${n("rule")} rules`)}${row("Data entities", n("entity"))}${row("Workflows", n("workflow"))}${row("Tests", n("test"))}${row("Dynamo commit", `<code>${esc(A.meta.dynamo_commit.slice(0, 12))}</code>`)}</table>`;
  }

  // ------------------------------------------------------------------ nav
  function navList(title, items, opts = {}) {
    const lis = items.map((it) => (it.grp ? `<div class="grp">${esc(it.grp)}</div>` : `<li data-id="${esc(it.id)}" class="${it.sub ? "sub" : ""}"><span class="id">${esc(it.id)}</span><span>${esc(it.name || nameOf(it.id))}</span></li>`)).join("");
    return `<details ${opts.open ? "open" : ""}><summary>${esc(title)} <span class="n">${items.filter((i) => !i.grp).length}</span></summary><ul>${lis}</ul></details>`;
  }
  function renderNav() {
    const byCt = [];
    D.components.containers.forEach((ct) => { byCt.push({ grp: `${ct.id} ${ct.name}` }); comps.filter((c) => c.container === ct.id && c.kind !== "library").forEach((c) => byCt.push({ id: c.id, sub: true })); });
    byCt.push({ grp: "Shared libraries" }); comps.filter((c) => c.kind === "library").forEach((c) => byCt.push({ id: c.id, sub: true }));
    byCt.push({ grp: "External" }); comps.filter((c) => c.kind === "external").forEach((c) => byCt.push({ id: c.id, sub: true }));
    const frItems = []; let cat = null;
    frs.forEach((f) => { if (f.category !== cat) { cat = f.category; frItems.push({ grp: cat }); } frItems.push({ id: f.id, sub: true }); });
    const req = [{ grp: "Business" }, ...D.requirements.business.map((b) => ({ id: b.id })), ...frItems, { grp: "Non-functional" }, ...D.requirements.nonfunctional.map((n) => ({ id: n.id, name: n.requirement })), { grp: "Business rules" }, ...D.requirements.rules.map((r) => ({ id: r.id }))];
    const filters = `<details open><summary>Filters</summary><div class="filters">
      <div class="row"><span class="lab">Edge modes</span>${["sync", "async", "event", "control", "data", "gpu"].map((m) => `<label><input type="checkbox" data-mode="${m}" checked>${m}</label>`).join("")}</div>
      <div class="row"><span class="lab">Component groups</span>${["frontend", "worker", "gpu", "shared", "tools", "external"].map((g) => `<label><input type="checkbox" data-grp="${g}" checked><span class="swatch" style="border-color:${GROUP_COLOR[g]}"></span>${g}</label>`).join("")}</div>
      <div class="row"><span class="lab">Requirement focus</span><select id="req-focus" style="width:100%"><option value="">(none)</option>${frs.map((f) => `<option value="${f.id}">${f.id} ${esc(f.name)}</option>`).join("")}</select></div></div></details>`;
    $("#nav").innerHTML = filters +
      navList("Architecture layers", A.layers.map((l) => ({ id: l.id })), { open: true }) +
      navList("Components", byCt) +
      navList("Interfaces", ifaces.map((i) => ({ id: i.id }))) +
      navList("Requirements", req) +
      navList("Data models", [...D["data-models"].entities.map((e) => ({ id: e.id })), { grp: "State machines" }, ...D["data-models"].state_machines.map((s) => ({ id: s.id }))]) +
      navList("Workflows", D.workflows.workflows.map((w) => ({ id: w.id }))) +
      navList("Failure modes", D.workflows.failure_modes.map((f) => ({ id: f.id, name: f.failure }))) +
      navList("Tests & experiments", [...tests.map((t) => ({ id: t.id })), { grp: "Experiments" }, ...D.tests.experiments.map((e) => ({ id: e.id }))]) +
      navList("Decisions (ADRs)", A.adrs.map((a) => ({ id: a.id, name: a.title }))) +
      navList("Milestones", A.milestones.map((m) => ({ id: m.id })));
    $$("#nav input[data-mode]").forEach((cb) => cb.addEventListener("change", () => { cb.checked ? S.modes.add(cb.dataset.mode) : S.modes.delete(cb.dataset.mode); render(); }));
    $$("#nav input[data-grp]").forEach((cb) => cb.addEventListener("change", () => { cb.checked ? S.groups.add(cb.dataset.grp) : S.groups.delete(cb.dataset.grp); render(); }));
    $("#req-focus").addEventListener("change", (e) => select(e.target.value || null));
  }

  // ------------------------------------------------------------------ notebook
  function cell(id, title, body) { return `<div class="cell" data-nb="${esc(id)}"><div class="hd"><span class="chip ${chipClass(id)}" data-id="${esc(id)}">${esc(id)}</span><b>${esc(title)}</b></div>${body ? `<p>${body}</p>` : ""}</div>`; }
  function renderNotebook() {
    const secs = [
      ["overview", "Project overview", `<p>Mini Dynamo: an educational distributed LLM inference system modeled on NVIDIA Dynamo (<code>${esc(A.meta.dynamo_repo)}</code> @ <code>${esc(A.meta.dynamo_commit.slice(0, 10))}</code>, analysed ${esc(A.meta.analysis_date)}).</p>` + A.assumptions.map((a) => cell(a.id, a.provisional ? "Assumption (provisional)" : "Assumption", linkify(a.text))).join("") + A.open_questions.map((q) => cell(q.id, "Open question", linkify(q.question) + "<br>" + linkify(q.impact))).join("")],
      ["srs", "SRS", D.requirements.business.map((b) => cell(b.id, b.name, esc(b.objective))).join("") + frs.map((f) => cell(f.id, f.name, linkify(f.description))).join("") + D.requirements.nonfunctional.map((n) => cell(n.id, `${n.category} (${n.class})`, linkify(n.requirement))).join("") + D.requirements.rules.map((r) => cell(r.id, r.name, linkify(r.behavior))).join("")],
      ["arch", "Architecture", A.layers.map((l) => cell(l.id, l.name, linkify(l.description))).join("") + D.components.containers.map((c) => cell(c.id, c.name, esc(c.purpose))).join("")],
      ["components", "Components", comps.filter((c) => c.kind !== "external").map((c) => cell(c.id, c.name, linkify(c.purpose))).join("")],
      ["interfaces", "Interfaces", ifaces.map((i) => cell(i.id, i.name, `${esc(nameOf(i.source))} → ${esc(nameOf(i.destination))} · ${esc(i.protocol)}`)).join("")],
      ["data", "Data models", D["data-models"].entities.map((e) => cell(e.id, e.name, esc(e.purpose))).join("") + D["data-models"].state_machines.map((s) => cell(s.id, s.name, esc(s.states.join(" → ")))).join("")],
      ["workflows", "Workflows", D.workflows.workflows.map((w) => cell(w.id, w.name, `${w.steps.length} steps · ${chips(w.requirements)}`)).join("") + D.workflows.failure_modes.map((f) => cell(f.id, f.failure, linkify(f.recovery))).join("")],
      ["gpu", "GPU architecture", cell("L8", "GPU resource architecture", linkify(get("L8").description)) + ["C-17", "C-13", "X-GPU"].map((c) => cell(c, nameOf(c), linkify(get(c).purpose))).join("")],
      ["experiments", "Experiments", D.tests.experiments.map((e) => cell(e.id, e.name, esc(e.question))).join("") + cell("TS-050", "Architecture tests", "This explorer and the docs are checked for consistency on every commit.")],
      ["limits", "Limitations", A.limitations.map((l) => cell(l.id, l.category, esc(l.what))).join("")],
      ["future", "Future extensions", A.extensions.map((e) => cell(e.id, e.name, esc(e.phase))).join("")],
      ["adrs", "ADRs", A.adrs.map((a) => cell(a.id, a.title, linkify(a.decision))).join("")],
      ["roadmap", "Roadmap", A.milestones.map((m) => cell(m.id, m.name, esc(m.objective))).join("")],
    ];
    $("#nb").innerHTML = `<div class="nb"><div class="toc">${secs.map(([k, t]) => `<a href="#" data-sec="${k}">${esc(t)}</a>`).join("")}</div>${secs.map(([k, t, b]) => `<section id="sec-${k}"><h3>${esc(t)}</h3>${b}</section>`).join("")}</div>`;
    $$("#nb .toc a").forEach((a) => a.addEventListener("click", (e) => { e.preventDefault(); $(`#sec-${a.dataset.sec}`).scrollIntoView({ behavior: "smooth" }); }));
  }
  function scrollNotebook(id) {
    const c = $(`#nb .cell[data-nb="${CSS.escape(id)}"]`); if (!c) return;
    c.scrollIntoView({ behavior: "smooth", block: "center" }); c.classList.add("flash"); setTimeout(() => c.classList.remove("flash"), 1200);
  }

  // ------------------------------------------------------------------ timeline (workflow playback)
  function renderTimelineBar() {
    $("#wf-select").innerHTML = `<option value="">Choose a workflow to play…</option>` + D.workflows.workflows.map((w) => `<option value="${w.id}">${w.id} · ${esc(w.name)}</option>`).join("");
  }
  function loadWorkflow(id) {
    stop(); S.wf = id || null; S.step = -1; $("#wf-select").value = id || "";
    const wf = id && get(id);
    $("#tl-steps").innerHTML = wf ? wf.steps.map((s, i) => `<div class="step" data-step="${i}"><span class="t">${s.t_ms} ms</span><div class="no">step ${i + 1}</div><div class="route">${esc(nameOf(s.from))} → ${esc(nameOf(s.to))}</div><div class="if">${esc(s.interface)} · ${esc(s.mode)}</div><div>${esc(s.data)}</div>${s.state !== "-" ? `<div class="st">⟶ ${esc(s.state)}</div>` : ""}${s.failure !== "-" ? `<div class="fl">⚠ ${esc(s.failure)}</div>` : ""}</div>`).join("") : '<div class="empty" style="padding:8px">Pick a workflow and press ▶ to watch a request cross components and interfaces. Click any step to jump to it.</div>';
    $$("#tl-steps .step").forEach((d) => d.addEventListener("click", () => goStep(+d.dataset.step)));
    $("#tl-info").textContent = wf ? `${wf.steps.length} steps · ${wf.requirements.join(" ")}` : "";
    if (wf) {
      const needed = new Set(wf.steps.flatMap((s) => [s.from, s.to]));
      const fits = (lid) => { const ns = new Set(get(lid).groups.flatMap((g) => g.nodes)); return [...needed].every((n) => ns.has(n)); };
      if (!fits(S.layer)) setLayer(["L6", "L7", "L5"].find(fits) || "L5");
    }
  }
  function goStep(i) {
    const wf = S.wf && get(S.wf); if (!wf) return;
    S.step = Math.max(-1, Math.min(wf.steps.length - 1, i));
    $$("#tl-steps .step").forEach((d, k) => { d.classList.toggle("cur", k === S.step); d.classList.toggle("done", k < S.step); });
    const cur = $(`#tl-steps .step[data-step="${S.step}"]`); cur && cur.scrollIntoView({ behavior: "smooth", inline: "center", block: "nearest" });
    paint(); animatePacket();
  }
  function paintPlay() {
    const wf = S.wf && get(S.wf); if (!wf || S.step < 0) return;
    const s = wf.steps[S.step], lay = S.layout;
    const vis = (id) => lay.map.get(id);
    [s.from, s.to].map(vis).filter(Boolean).forEach((n) => { const g = $(`.node[data-node="${CSS.escape(n)}"]`, svg); g && (g.classList.remove("dim"), g.classList.add("play")); });
    const e = lay.edges.find((e) => e.ifs.includes(s.interface) && ((e.a === vis(s.from) && e.b === vis(s.to)) || (e.a === vis(s.to) && e.b === vis(s.from)))) || lay.edges.find((e) => e.ifs.includes(s.interface));
    if (e) { const g = $(`.edge[data-edge="${CSS.escape(e.key)}"]`, svg); if (g) { g.classList.remove("dim", "filtered"); g.classList.add("play"); $("path.vis", g).setAttribute("marker-end", "url(#arr-play)"); } }
    S._playEdge = e ? { e, reverse: e.a !== vis(s.from) } : null;
  }
  let raf = null;
  function animatePacket() {
    cancelAnimationFrame(raf); $$(".packet", svg).forEach((p) => p.remove());
    const pe = S._playEdge; if (!pe || !pe.e._path) return;
    const path = pe.e._path, len = path.getTotalLength();
    const dot = el("circle", { r: 5.5, class: "packet" }, $("#vp")); const t0 = performance.now();
    const tick = (t) => { const u = Math.min(1, (t - t0) / 700); const p = path.getPointAtLength((pe.reverse ? 1 - u : u) * len); dot.setAttribute("cx", p.x); dot.setAttribute("cy", p.y); if (u < 1) raf = requestAnimationFrame(tick); else setTimeout(() => dot.remove(), 250); };
    raf = requestAnimationFrame(tick);
  }
  function play() {
    const wf = S.wf && get(S.wf); if (!wf) { const first = D.workflows.workflows[0].id; loadWorkflow(first); return play(); }
    if (S.timer) return stop();
    if (S.step >= wf.steps.length - 1) S.step = -1;
    $("#btn-play").textContent = "❚❚";
    goStep(S.step + 1);
    S.timer = setInterval(() => { if (S.step >= wf.steps.length - 1) return stop(); goStep(S.step + 1); }, 1300);
  }
  function stop() { clearInterval(S.timer); S.timer = null; const b = $("#btn-play"); if (b) b.textContent = "▶"; }

  // ------------------------------------------------------------------ search
  function applySearch(q) {
    S.query = q.trim();
    const ql = S.query.toLowerCase();
    $$(".nav li").forEach((li) => { const x = get(li.dataset.id); const txt = (li.textContent + " " + (x ? JSON.stringify(x).slice(0, 600) : "")).toLowerCase(); li.classList.toggle("hidden", !!ql && !txt.includes(ql)); });
    if (ql) $$(".nav details").forEach((d) => { if ($$("li:not(.hidden)", d).length) d.open = true; });
    paint();
  }

  // ------------------------------------------------------------------ wire up
  function init() {
    $("#layers").innerHTML = A.layers.map((l) => `<button data-layer="${l.id}" title="${esc(l.description)}">${esc(l.name)}</button>`).join("");
    $$("#layers button").forEach((b) => b.addEventListener("click", () => setLayer(b.dataset.layer)));
    renderNav(); renderNotebook(); renderTimelineBar(); loadWorkflow(null);
    document.addEventListener("click", (e) => {
      const c = e.target.closest("[data-id]");
      if (c && !e.target.closest("svg")) { e.preventDefault(); select(c.dataset.id); }
      const nb = e.target.closest(".cell .hd"); if (nb && !c) select(nb.parentElement.dataset.nb);
    });
    $("#q").addEventListener("input", (e) => applySearch(e.target.value));
    $("#q").addEventListener("keydown", (e) => { if (e.key === "Enter") { const li = $(".nav li:not(.hidden)"); li && select(li.dataset.id); } });
    document.addEventListener("keydown", (e) => {
      if (e.key === "/" && document.activeElement !== $("#q")) { e.preventDefault(); $("#q").focus(); }
      if (e.key === "Escape") { $("#q").value = ""; applySearch(""); select(null); }
      if (document.activeElement === $("#q")) return;
      if (e.key === "ArrowRight" && S.wf) goStep(S.step + 1);
      if (e.key === "ArrowLeft" && S.wf) goStep(S.step - 1);
    });
    $("#btn-fit").addEventListener("click", fit);
    $("#btn-reset").addEventListener("click", () => { S.pos = {}; S.collapsed.clear(); S.view = null; render(); });
    $("#btn-expand").addEventListener("click", () => { const L = get(S.layer); const allCollapsed = L.groups.every((_, i) => S.collapsed.has(`${S.layer}:${i}`)); L.groups.forEach((_, i) => (allCollapsed ? S.collapsed.delete(`${S.layer}:${i}`) : S.collapsed.add(`${S.layer}:${i}`))); render(); });
    $("#btn-zin").addEventListener("click", () => { S.view.k = Math.min(3, S.view.k * 1.2); applyView(); });
    $("#btn-zout").addEventListener("click", () => { S.view.k = Math.max(0.2, S.view.k / 1.2); applyView(); });
    $("#btn-tl").addEventListener("click", () => { $(".app").classList.toggle("no-timeline"); setTimeout(fit, 50); });
    $$(".tabs button").forEach((b) => b.addEventListener("click", () => { S.tab = b.dataset.tab; $$(".tabs button").forEach((x) => x.classList.toggle("on", x === b)); $("#insp").classList.toggle("hidden", S.tab !== "insp"); $("#nb").classList.toggle("hidden", S.tab !== "nb"); if (S.sel && S.tab === "nb") scrollNotebook(S.sel); }));
    $("#wf-select").addEventListener("change", (e) => { loadWorkflow(e.target.value); if (e.target.value) select(e.target.value); });
    $("#btn-play").addEventListener("click", play);
    $("#btn-prev").addEventListener("click", () => goStep(S.step - 1));
    $("#btn-next").addEventListener("click", () => goStep(S.step + 1));
    window.addEventListener("resize", () => fit());
    render(); renderInspector();
    const h = decodeURIComponent(location.hash.slice(1)); if (h && get(h)) select(h, { noHash: true });
  }
  init();
  window.__md = { S, M, select, setLayer, goStep, loadWorkflow };
})();
