import { invoke } from "@tauri-apps/api/core";
import { EMOTIONS, type Emotion } from "./state.ts";
import { CORNERS, DEFAULT_LANG, LANGUAGES, strings, type Corner, type Lang } from "./i18n.ts";

interface Settings {
  language: string;
  scale: number;
  opacity: number;
  emotions: Partial<Record<Emotion, string>>;
  minHoldMs: number;
  errorHoldMs: number;
  doneToIdleS: number;
  idleToSleepyMin: number;
  launchWithClaude: boolean;
  corner: Corner;
}

interface Assets {
  dir: string;
  files: string[];
  defaults: Partial<Record<Emotion, string>>;
}

const DEFAULTS: Settings = {
  language: DEFAULT_LANG,
  scale: 1,
  opacity: 1,
  emotions: {},
  minHoldMs: 800,
  errorHoldMs: 3000,
  doneToIdleS: 10,
  idleToSleepyMin: 5,
  launchWithClaude: true,
  corner: "bottom-right",
};

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const status = $("status");

let settings: Settings = await invoke<Settings>("get_settings");
let assets: Assets = await invoke<Assets>("list_assets");
let t = strings(settings.language);

function applyLanguage() {
  t = strings(settings.language);
  document.documentElement.lang = settings.language;
  for (const el of document.querySelectorAll<HTMLElement>("[data-i18n]")) {
    const v = t[el.dataset.i18n as keyof typeof t];
    if (typeof v === "string") el.textContent = v;
  }
}

// ---- saving: every change is applied right away (debounced for sliders) ----

let saveTimer: ReturnType<typeof setTimeout> | undefined;
function save(delay = 150) {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    try {
      settings = await invoke<Settings>("save_settings", { value: settings });
      flash(t.saved);
    } catch (e) {
      flash(`${t.error}: ${e}`);
    }
  }, delay);
}

let flashTimer: ReturnType<typeof setTimeout> | undefined;
function flash(text: string) {
  status.textContent = text;
  clearTimeout(flashTimer);
  flashTimer = setTimeout(() => (status.textContent = ""), 1500);
}

// ---- appearance & behaviour fields ----

const percent = (v: number) => `${Math.round(v * 100)}%`;

function bindRange(key: "scale" | "opacity") {
  const input = $<HTMLInputElement>(key);
  const out = $<HTMLOutputElement>(`${key}-out`);
  input.value = String(settings[key]);
  out.textContent = percent(settings[key]);
  input.oninput = () => {
    settings[key] = Number(input.value);
    out.textContent = percent(settings[key]);
    save();
  };
}

function bindNumber(key: "minHoldMs" | "errorHoldMs" | "doneToIdleS" | "idleToSleepyMin") {
  const input = $<HTMLInputElement>(key);
  input.value = String(settings[key]);
  input.onchange = () => {
    const v = Number(input.value);
    if (!Number.isFinite(v) || v < 0) {
      input.value = String(settings[key]);
      return;
    }
    settings[key] = v;
    save(0);
  };
}

function bindAll() {
  const lang = $<HTMLSelectElement>("lang");
  lang.replaceChildren(...Object.entries(LANGUAGES).map(([code, name]) => new Option(name, code)));
  lang.value = settings.language in LANGUAGES ? settings.language : DEFAULT_LANG;
  lang.onchange = () => {
    settings.language = lang.value as Lang;
    applyLanguage();
    renderEmotions();
    void renderClaude();
    renderCorner();
    save(0);
  };
  renderCorner();
  bindRange("scale");
  bindRange("opacity");
  const launch = $<HTMLInputElement>("launchWithClaude");
  launch.checked = settings.launchWithClaude;
  launch.onchange = () => {
    settings.launchWithClaude = launch.checked;
    save(0);
  };
  bindNumber("minHoldMs");
  bindNumber("errorHoldMs");
  bindNumber("doneToIdleS");
  bindNumber("idleToSleepyMin");
}

function renderCorner() {
  const corner = $<HTMLSelectElement>("corner");
  corner.replaceChildren(...CORNERS.map((c) => new Option(t.corners[c], c)));
  corner.value = CORNERS.includes(settings.corner) ? settings.corner : DEFAULTS.corner;
  corner.onchange = async () => {
    settings.corner = corner.value as Corner;
    // save first so the move uses the new corner
    settings = await invoke<Settings>("save_settings", { value: settings });
    await invoke("reset_position");
    flash(t.movedToCorner);
  };
}

// ---- emotions ----

const previewCache = new Map<string, Promise<string | null>>();
function previewUrl(file: string): Promise<string | null> {
  if (!previewCache.has(file)) previewCache.set(file, invoke<string | null>("asset_url", { name: file }));
  return previewCache.get(file)!;
}

function effectiveFile(e: Emotion): string | undefined {
  return settings.emotions[e] ?? assets.defaults[e];
}

async function setPreview(img: HTMLImageElement, file: string | undefined) {
  img.removeAttribute("src");
  img.classList.toggle("empty", !file);
  if (!file) return;
  const url = await previewUrl(file);
  if (url) img.src = url;
}

function renderEmotions() {
  const root = $("emotions");
  root.replaceChildren();
  for (const e of EMOTIONS) {
    const card = document.createElement("div");
    card.className = "emotion";

    const img = document.createElement("img");
    img.alt = "";
    void setPreview(img, effectiveFile(e));

    const name = document.createElement("div");
    name.className = "name";
    name.textContent = t.emotion[e];

    const select = document.createElement("select");
    const auto = new Option(assets.defaults[e] ? t.byDefault(assets.defaults[e]!) : t.byDefaultNone, "");
    select.add(auto);
    for (const f of assets.files) select.add(new Option(f, f));
    select.value = settings.emotions[e] && assets.files.includes(settings.emotions[e]!) ? settings.emotions[e]! : "";
    select.onchange = () => {
      if (select.value) settings.emotions[e] = select.value;
      else delete settings.emotions[e];
      void setPreview(img, effectiveFile(e));
      save(0);
    };

    const show = document.createElement("button");
    show.type = "button";
    show.textContent = t.show;
    show.onclick = () => invoke("preview_emotion", { emotion: e });

    card.append(img, name, select, show);
    root.append(card);
  }
}

// ---- Claude Code hooks ----

async function renderClaude() {
  const st = await invoke<{ claudeFound: boolean; hooksInstalled: boolean }>("claude_status");
  const box = $<HTMLInputElement>("hooks");
  box.checked = st.hooksInstalled;
  box.disabled = !st.claudeFound && !st.hooksInstalled;
  $("hooks-hint").textContent = st.claudeFound ? t.hooksHint : t.claudeMissing;
  box.onchange = async () => {
    try {
      await invoke("set_claude_hooks", { enable: box.checked });
      flash(t.saved);
    } catch (e) {
      flash(`${t.error}: ${e}`);
    }
    await renderClaude();
  };
}

// ---- buttons ----

$("reset-position").onclick = async () => {
  await invoke("reset_position");
  flash(t.movedToCorner);
};
$("open-dir").onclick = () => invoke("open_assets_dir");
$("rescan").onclick = async () => {
  previewCache.clear();
  assets = await invoke<Assets>("list_assets");
  renderEmotions();
  await invoke("save_settings", { value: settings }); // overlay re-reads the files
  flash(t.listUpdated);
};
$("reset-all").onclick = () => {
  if (!confirm(t.resetConfirm)) return;
  settings = { ...structuredClone(DEFAULTS), language: settings.language };
  bindAll();
  renderEmotions();
  save(0);
};

applyLanguage();
bindAll();
renderEmotions();
await renderClaude();
