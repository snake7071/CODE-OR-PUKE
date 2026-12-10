import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Mood, type CCEvent, type Emotion } from "./state.ts";
import { SpriteView, type SpriteSet } from "./sprite.ts";

const view = new SpriteView();
const mood = new Mood((e) => view.show(e));

async function reloadSprites() {
  try {
    const set = await invoke<SpriteSet>("load_sprites");
    view.load(set);
    mood.setTimings(set.timings);
  } catch (err) {
    console.error("load_sprites failed", err);
  }
  view.show(mood.current);
}

await reloadSprites();

await listen<CCEvent>("cc-event", ({ payload }) => mood.push(payload));

await listen("reload-sprites", reloadSprites);

// "Show" button in settings: display an emotion for a few seconds, then go back
let previewTimer: ReturnType<typeof setTimeout> | undefined;
await listen<Emotion>("preview-emotion", ({ payload }) => {
  clearTimeout(previewTimer);
  view.show(payload);
  previewTimer = setTimeout(() => view.show(mood.current), 4000);
});

// Only the character itself takes the mouse (so it can be dragged);
// everything around it stays click-through.
const PAD = 6;
let lastHit = "";
function reportHitRect() {
  const r = view.visibleElement().getBoundingClientRect();
  const rect =
    r.width > 0 && r.height > 0
      ? [
          Math.floor(r.left - PAD),
          Math.floor(r.top - PAD),
          Math.ceil(r.width + 2 * PAD),
          Math.ceil(r.height + 2 * PAD),
        ]
      : null;
  const key = JSON.stringify(rect);
  if (key === lastHit) return;
  lastHit = key;
  invoke("set_hit_rects", { rects: rect ? [rect] : [] }).catch(console.error);
}
view.onChange = () => requestAnimationFrame(reportHitRect);
new ResizeObserver(reportHitRect).observe(document.getElementById("stage")!);
reportHitRect();

// Drag the character. On Hyprland it's a layer surface that Rust moves by following
// the cursor; elsewhere fall back to the window manager's interactive move.
document.addEventListener("mousedown", async (e) => {
  if (e.button !== 0) return;
  e.preventDefault();
  document.body.classList.add("dragging");
  const layer = await invoke<boolean>("begin_drag", { grabX: e.clientX, grabY: e.clientY });
  if (!layer) {
    document.body.classList.remove("dragging");
    await getCurrentWindow().startDragging();
  }
});
const endDrag = () => {
  document.body.classList.remove("dragging");
  invoke("end_drag").catch(console.error);
};
document.addEventListener("mouseup", endDrag);

// Right click: hide / move to corner / settings (native menu, labels come from Rust)
document.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  invoke("show_context_menu").catch(console.error);
});
window.addEventListener("blur", endDrag);
