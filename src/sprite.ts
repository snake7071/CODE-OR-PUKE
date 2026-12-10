import { DEFAULT_TIMINGS, type Emotion, type MoodTimings } from "./state.ts";

/** Returned by the Rust `load_sprites` command */
export interface SpriteSet {
  dir: string;
  opacity: number;
  timings: MoodTimings;
  sprites: Partial<Record<Emotion, string>>; // emotion -> data URL
}

const COLORS: Record<Emotion, string> = {
  idle: "#9aa5b1",
  thinking: "#7c8cf8",
  coding: "#4fb286",
  reading: "#3fa7d6",
  running: "#e0a43a",
  delegating: "#b07cf8",
  error: "#e5484d",
  waiting: "#f2c94c",
  done: "#56c271",
  sleepy: "#6b7280",
};

export class SpriteView {
  private img = document.getElementById("sprite") as HTMLImageElement;
  private ph = document.getElementById("placeholder") as HTMLDivElement;
  private set: SpriteSet = {
    dir: "",
    opacity: 1,
    timings: DEFAULT_TIMINGS,
    sprites: {},
  };
  /** Fired after the character's on-screen box may have changed */
  onChange: () => void = () => {};

  constructor() {
    this.img.addEventListener("load", () => this.onChange());
  }

  visibleElement(): HTMLElement {
    return this.img.hidden ? this.ph : this.img;
  }

  load(set: SpriteSet): void {
    this.set = set;
    document.getElementById("stage")!.style.opacity = String(set.opacity);
  }

  show(e: Emotion): void {
    const src = this.set.sprites[e] ?? this.set.sprites.idle;
    document.body.dataset.emotion = e;

    if (src) {
      this.ph.hidden = true;
      this.img.hidden = false;
      if (this.img.src !== src) this.img.src = src;
    } else {
      this.img.hidden = true;
      this.ph.hidden = false;
      this.ph.style.background = COLORS[e];
      this.ph.textContent = e;
    }

    // restart the pop animation
    const stage = document.getElementById("stage")!;
    stage.classList.remove("pop");
    void stage.offsetWidth;
    stage.classList.add("pop");
    this.onChange();
  }
}
