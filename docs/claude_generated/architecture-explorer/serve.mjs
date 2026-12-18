// Tiny static server for the built explorer: node serve.mjs [port]
import { createServer } from "node:http";
import { readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
const file = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "src", "index.html");
const port = Number(process.argv[2] || 5173);
createServer((_, res) => { res.writeHead(200, { "content-type": "text/html; charset=utf-8" }); res.end(readFileSync(file)); })
  .listen(port, () => console.log(`explorer on http://localhost:${port}`));
