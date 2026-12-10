export type Emotion =
  | "idle"
  | "thinking"
  | "coding"
  | "reading"
  | "running"
  | "delegating"
  | "error"
  | "waiting"
  | "done"
  | "sleepy";

export const EMOTIONS: Emotion[] = [
  "idle", "thinking", "coding", "reading", "running",
  "delegating", "error", "waiting", "done", "sleepy",
];

/** Payload sent by hooks/emit.mjs */
export interface CCEvent {
  event: string;
  tool?: string;
  failed?: boolean;
  session_id?: string;
  notification_type?: string;
}

const CODING_TOOLS = new Set(["Edit", "Write", "MultiEdit", "NotebookEdit"]);
const READING_TOOLS = new Set(["Read", "Grep", "Glob", "LS", "WebFetch", "WebSearch", "ToolSearch"]);
const DELEGATING_TOOLS = new Set(["Task", "Agent"]);

export function emotionFor(ev: CCEvent): Emotion | null {
  switch (ev.event) {
    case "SessionStart":
    case "SessionEnd":
      return "idle";
    case "UserPromptSubmit":
      return "thinking";
    case "PreToolUse": {
      const t = ev.tool ?? "";
      if (CODING_TOOLS.has(t)) return "coding";
      if (READING_TOOLS.has(t)) return "reading";
      if (DELEGATING_TOOLS.has(t)) return "delegating";
      if (t === "Bash") return "running";
      return "thinking";
    }
    case "PostToolUseFailure":
      return "error";
    case "PostToolUse":
      return ev.failed ? "error" : "thinking";
    case "Notification":
      return "waiting";
    case "Stop":
      return "done";
    default:
      return null;
  }
}

export interface MoodTimings {
  /** Minimum time an emotion stays on screen, so fast tools don't flicker */
  minHold: number;
  /** How long an error stays on screen at minimum */
  errorHold: number;
  /** done -> idle */
  doneToIdle: number;
  /** idle -> sleepy */
  idleToSleepy: number;
}

export const DEFAULT_TIMINGS: MoodTimings = {
  minHold: 800,
  errorHold: 3000,
  doneToIdle: 10_000,
  idleToSleepy: 5 * 60_000,
};

export class Mood {
  current: Emotion = "idle";
  private lockedUntil = 0;
  private pending: Emotion | null = null;
  private flushTimer?: ReturnType<typeof setTimeout>;
  private followTimer?: ReturnType<typeof setTimeout>;

  private onChange: (e: Emotion) => void;
  private t: MoodTimings;

  constructor(onChange: (e: Emotion) => void, timings: MoodTimings = DEFAULT_TIMINGS) {
    this.onChange = onChange;
    this.t = timings;
    this.scheduleFollowUp("idle");
  }

  push(ev: CCEvent): void {
    const e = emotionFor(ev);
    if (e) this.set(e);
  }

  set(e: Emotion): void {
    const now = Date.now();
    if (now < this.lockedUntil) {
      this.pending = e;
      clearTimeout(this.flushTimer);
      this.flushTimer = setTimeout(() => this.flush(), this.lockedUntil - now);
      return;
    }
    this.apply(e);
  }

  /** New timings apply from the next emotion change */
  setTimings(t: MoodTimings): void {
    this.t = t;
    this.scheduleFollowUp(this.current);
  }

  dispose(): void {
    clearTimeout(this.flushTimer);
    clearTimeout(this.followTimer);
  }

  private flush(): void {
    const p = this.pending;
    this.pending = null;
    if (p) this.apply(p);
  }

  private apply(e: Emotion): void {
    this.lockedUntil = Date.now() + (e === "error" ? this.t.errorHold : this.t.minHold);
    if (e !== this.current) {
      this.current = e;
      this.onChange(e);
    }
    this.scheduleFollowUp(e);
  }

  /** Automatic transitions: done -> idle -> sleepy */
  private scheduleFollowUp(e: Emotion): void {
    clearTimeout(this.followTimer);
    if (e === "done") this.followTimer = setTimeout(() => this.set("idle"), this.t.doneToIdle);
    else if (e === "idle") this.followTimer = setTimeout(() => this.set("sleepy"), this.t.idleToSleepy);
  }
}
