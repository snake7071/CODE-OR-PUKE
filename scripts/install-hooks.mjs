#!/usr/bin/env node
// Registers (or with --uninstall removes) the femmeSoul hooks in ~/.claude/settings.json.
// Other hooks are left untouched; a backup is written next to the file.

import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import { fileURLToPath } from "node:url";

const EVENTS = [
  "SessionStart",
  "SessionEnd",
  "UserPromptSubmit",
  "PreToolUse",
  "PostToolUse",
  "PostToolUseFailure",
  "Notification",
  "Stop",
];

const emitPath = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../hooks/emit.mjs");
const command = `node "${emitPath}"`;
const isOurs = (h) => typeof h?.command === "string" && h.command.includes(emitPath);

const configDir = process.env.CLAUDE_CONFIG_DIR || path.join(os.homedir(), ".claude");
const file = path.join(configDir, "settings.json");
const uninstall = process.argv.includes("--uninstall");

const settings = fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, "utf8")) : {};
if (fs.existsSync(file)) fs.copyFileSync(file, `${file}.bak-femmesoul`);

settings.hooks ??= {};
for (const event of [...EVENTS, "SubagentStop"]) {
  const groups = (settings.hooks[event] ?? [])
    .map((g) => ({ ...g, hooks: (g.hooks ?? []).filter((h) => !isOurs(h)) }))
    .filter((g) => g.hooks.length > 0);
  if (!uninstall && EVENTS.includes(event)) {
    groups.push({ hooks: [{ type: "command", command, timeout: 5 }] });
  }
  if (groups.length) settings.hooks[event] = groups;
  else delete settings.hooks[event];
}
if (Object.keys(settings.hooks).length === 0) delete settings.hooks;

fs.mkdirSync(configDir, { recursive: true });
fs.writeFileSync(file, JSON.stringify(settings, null, 2) + "\n");
console.log(`${uninstall ? "Removed" : "Installed"} femmeSoul hooks in ${file}`);
