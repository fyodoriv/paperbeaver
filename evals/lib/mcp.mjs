// A minimal MCP server (stdio) that gives the claude CLI the same three tools.
import { appendFileSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { callTool, TOOLS } from "./tools.mjs";

const world = JSON.parse(readFileSync(process.argv[2], "utf8"));
const log = join(dirname(process.argv[2]), "calls.jsonl");
const send = (id, result) => process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id, result })}\n`);

createInterface({ input: process.stdin }).on("line", (line) => {
  const { id, method, params } = JSON.parse(line);
  if (id === undefined) return;
  if (method === "initialize") return send(id, { protocolVersion: params.protocolVersion, capabilities: { tools: {} }, serverInfo: { name: "pb", version: "1" } });
  if (method === "tools/list") return send(id, { tools: TOOLS.map(({ parameters, ...t }) => ({ ...t, inputSchema: parameters })) });
  if (method === "tools/call") {
    const text = callTool(world, params.name, params.arguments);
    appendFileSync(log, `${JSON.stringify(world.calls.at(-1))}\n`);
    return send(id, { content: [{ type: "text", text }] });
  }
  return send(id, {});
});
