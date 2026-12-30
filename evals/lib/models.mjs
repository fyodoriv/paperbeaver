// The two model routes. Both get the same system text and the same three tools. The claude CLI
// also adds a short identity line, the date, the OS and its temp path.
import { spawn } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT } from "./cases.mjs";
import { callTool, TOOLS } from "./tools.mjs";

const OLLAMA = process.env.OLLAMA_HOST?.replace(/^(?!http)/, "http://") ?? "http://127.0.0.1:11434";
const MAX_TURNS = 8;
const TIMEOUT_MS = 600_000;
/** One size for the run and the judge: a new size makes Ollama load the model again. */
export const NUM_CTX = 16_384;

/** What a coding agent has in this repo: the guide, the shared rules, the skill list and the skill. */
export function systemText(skill) {
  const read = (p) => readFileSync(join(ROOT, p), "utf8");
  const list = readdirSync(join(ROOT, "skills")).sort().map((s) => `- ${s} (skills/${s}/SKILL.md): ${read(`skills/${s}/SKILL.md`).match(/^description: (.*)$/m)?.[1]}`);
  return [
    "You are a coding agent working in the paperbeaver repo, at its root, for its owner. You have three tools: run_command, read_file and write_file. When a skill applies, follow it.",
    `# AGENTS.md\n${read("AGENTS.md")}`,
    `# prompts/system.md\n${read("prompts/system.md")}`,
    `# Skills\n${list.join("\n")}`,
    `# Loaded skill: skills/${skill}/SKILL.md\n${read(`skills/${skill}/SKILL.md`)}`,
  ].join("\n\n");
}

export async function ollamaChat(model, body) {
  const res = await fetch(`${OLLAMA}/api/chat`, {
    method: "POST",
    body: JSON.stringify({ model, stream: false, options: { num_ctx: NUM_CTX, temperature: 0.7, num_predict: 2048 }, ...(model.startsWith("qwen3") && { think: false }), ...body }),
    signal: AbortSignal.timeout(TIMEOUT_MS),
  });
  if (!res.ok) throw new Error(`Ollama ${res.status}: ${await res.text()}`);
  return (await res.json()).message;
}

async function ollama(model, system, input, world) {
  const messages = [{ role: "system", content: system }, { role: "user", content: input }];
  const tools = TOOLS.map((t) => ({ type: "function", function: t }));
  const said = []; // the person sees every message, also one before a tool call
  for (let turn = 0; turn < MAX_TURNS; turn++) {
    const message = await ollamaChat(model, { messages, tools });
    messages.push(message);
    if (message.content?.trim()) said.push(message.content);
    if (!message.tool_calls?.length) return said.join("\n\n");
    for (const { function: f } of message.tool_calls) messages.push({ role: "tool", tool_name: f.name, content: callTool(world, f.name, f.arguments) });
  }
  return ""; // never finished
}

/** Only what the CLI needs to start and sign in: no other secret of this shell. */
export function claudeEnv(env) {
  const keep = /^(PATH|HOME|USER|LOGNAME|SHELL|TMPDIR|LANG|LC_\w+|TERM|ANTHROPIC_\w+|CLAUDE_CONFIG_DIR|CLAUDE_CODE_OAUTH_TOKEN|HTTPS?_PROXY|NO_PROXY|NODE_EXTRA_CA_CERTS)$/i;
  return { ...Object.fromEntries(Object.entries(env).filter(([k]) => keep.test(k))), CLAUDE_CODE_DISABLE_AUTO_MEMORY: "1" };
}

/** The installed claude CLI with no built-in tool, no settings, no memory: only our three tools. */
function claude(model, system, input, world) {
  if (!["haiku", "sonnet"].includes(model)) throw new Error("claude: only haiku or sonnet");
  const state = join(world.base, "world.json");
  writeFileSync(state, JSON.stringify(world));
  const mcp = { mcpServers: { pb: { command: process.execPath, args: [join(import.meta.dirname, "mcp.mjs"), state] } } };
  const args = ["-p", "--model", model, "--system-prompt", system, "--tools", "", "--mcp-config", JSON.stringify(mcp), "--strict-mcp-config",
    "--allowedTools", TOOLS.map((t) => `mcp__pb__${t.name}`).join(","), "--setting-sources", "", "--disable-slash-commands",
    "--no-session-persistence", "--output-format", "stream-json", "--verbose"];
  return new Promise((done, fail) => {
    const child = spawn("claude", args, { cwd: world.scratch, timeout: TIMEOUT_MS, env: claudeEnv(process.env) });
    let out = "", err = "";
    child.stdout.on("data", (d) => (out += d));
    child.stderr.on("data", (d) => (err += d));
    child.on("error", fail);
    child.on("close", (code) => {
      try {
        const events = out.trim().split("\n").map((l) => JSON.parse(l));
        const reply = events.find((e) => e.type === "result");
        // A quota or sign-in error is not the model's answer.
        if (reply.is_error && reply.subtype === "success") return fail(new Error(`claude: ${reply.result}`));
        world.calls = readCalls(world);
        // Every message the person would see, not only the last one.
        const said = events.filter((e) => e.type === "assistant").flatMap((e) => e.message.content).filter((b) => b.type === "text" && b.text.trim());
        done(reply.subtype === "success" ? said.map((b) => b.text).join("\n\n") : "");
      } catch {
        fail(new Error(`claude exit ${code}: ${err || out}`.slice(0, 500)));
      }
    });
    child.stdin.end(input);
  });
}

function readCalls(world) {
  try {
    return readFileSync(join(world.base, "calls.jsonl"), "utf8").trim().split("\n").map((l) => JSON.parse(l));
  } catch {
    return [];
  }
}

export function runModel(spec, system, input, world) {
  const [route, ...rest] = spec.split(":");
  if (route === "ollama") return ollama(rest.join(":"), system, input, world);
  if (route === "claude") return claude(rest.join(":"), system, input, world);
  throw new Error("--model is ollama:<name> or claude:<haiku|sonnet>");
}
