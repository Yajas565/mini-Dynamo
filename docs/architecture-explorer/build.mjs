// Builds the self-contained explorer: inlines CSS, JS and the architecture data model
// into ../../src/index.html (open it directly from disk, no server needed).
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const names = ["components", "interfaces", "requirements", "data-models", "workflows", "tests", "architecture"];
const data = Object.fromEntries(names.map((n) => [n, JSON.parse(readFileSync(join(here, "data", `${n}.json`), "utf8"))]));
const json = JSON.stringify(data).replace(/<\//g, "<\\/");
const html = readFileSync(join(here, "public", "index.html"), "utf8")
  .replace("/*__CSS__*/", () => readFileSync(join(here, "src", "styles.css"), "utf8"))
  .replace("/*__JS__*/", () => readFileSync(join(here, "src", "app.js"), "utf8"))
  .replace("/*__DATA__*/", () => json);
const out = join(here, "..", "..", "src", "index.html");
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, html);
console.log(`wrote ${out} (${(html.length / 1024).toFixed(0)} KiB)`);
