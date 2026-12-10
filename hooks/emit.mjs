#!/usr/bin/env node
// Claude Code hook: forwards the event to the femmeSoul overlay.
// Never blocks or fails Claude Code: short timeout, all errors swallowed, always exit 0.

const PORT = process.env.FEMMESOUL_PORT || 47821;

function isFailure(r) {
  if (!r || typeof r !== "object") return false;
  if (r.is_error === true || r.success === false) return true;
  for (const k of ["exit_code", "exitCode", "returnCode"]) {
    if (typeof r[k] === "number" && r[k] !== 0) return true;
  }
  return false;
}

try {
  let raw = "";
  for await (const chunk of process.stdin) raw += chunk;
  const p = JSON.parse(raw || "{}");

  const body = {
    event: p.hook_event_name,
    tool: p.tool_name,
    session_id: p.session_id,
    notification_type: p.notification_type,
    failed: p.hook_event_name === "PostToolUseFailure" || isFailure(p.tool_response),
  };

  await fetch(`http://127.0.0.1:${PORT}/event`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(body),
    signal: AbortSignal.timeout(300),
  });
} catch {
  // overlay not running or bad input: ignore
}
process.exit(0);
