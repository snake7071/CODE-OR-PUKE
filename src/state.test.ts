import { test } from "node:test";
import assert from "node:assert/strict";
import { emotionFor, Mood, type Emotion } from "./state.ts";

test("maps hook events to emotions", () => {
  assert.equal(emotionFor({ event: "UserPromptSubmit" }), "thinking");
  assert.equal(emotionFor({ event: "PreToolUse", tool: "Edit" }), "coding");
  assert.equal(emotionFor({ event: "PreToolUse", tool: "Grep" }), "reading");
  assert.equal(emotionFor({ event: "PreToolUse", tool: "Bash" }), "running");
  assert.equal(emotionFor({ event: "PreToolUse", tool: "Agent" }), "delegating");
  assert.equal(emotionFor({ event: "PostToolUse", tool: "Bash", failed: true }), "error");
  assert.equal(emotionFor({ event: "PostToolUse", tool: "Bash" }), "thinking");
  assert.equal(emotionFor({ event: "PostToolUseFailure", tool: "Bash" }), "error");
  assert.equal(emotionFor({ event: "Notification" }), "waiting");
  assert.equal(emotionFor({ event: "Stop" }), "done");
  assert.equal(emotionFor({ event: "SubagentStop" }), null);
});

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const T = { minHold: 30, errorHold: 100, doneToIdle: 60, idleToSleepy: 60 };

test("holds an emotion for minHold and then shows the latest one", async () => {
  const seen: Emotion[] = [];
  const m = new Mood((e) => seen.push(e), T);
  m.set("coding");
  m.set("reading");
  m.set("running");
  assert.deepEqual(seen, ["coding"]);
  await sleep(50);
  assert.deepEqual(seen, ["coding", "running"]);
  m.dispose();
});

test("error stays for errorHold", async () => {
  const seen: Emotion[] = [];
  const m = new Mood((e) => seen.push(e), T);
  m.set("error");
  await sleep(50);
  m.set("thinking");
  await sleep(20);
  assert.equal(m.current, "error");
  await sleep(60);
  assert.equal(m.current, "thinking");
  m.dispose();
});

test("done -> idle -> sleepy", async () => {
  const seen: Emotion[] = [];
  const m = new Mood((e) => seen.push(e), T);
  m.set("done");
  await sleep(160);
  assert.deepEqual(seen, ["done", "idle", "sleepy"]);
  m.dispose();
});
