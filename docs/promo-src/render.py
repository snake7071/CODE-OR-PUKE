"""Render the Code or Puke promo: raw RGB frames on stdout (pipe into ffmpeg).
usage: python3 -I render.py SPRITES_DIR FONTS_DIR [--still T OUT.png]"""
import math
import sys
from functools import lru_cache

from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageSequence

W, H, FPS = 1280, 720, 30
DUR = 32.0
SPRITES, FONTS = sys.argv[1], sys.argv[2]

BG0, BG1 = (26, 15, 22), (11, 7, 9)
PINK, PINK_L, PINK_D = (224, 122, 168), (255, 209, 228), (184, 69, 122)
TEXT, MUTED = (217, 195, 207), (154, 125, 140)
GREEN, RED, YELLOW = (134, 211, 150), (240, 110, 120), (240, 200, 120)

MONO = "/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Regular.ttf"
MONO_B = "/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Bold.ttf"


@lru_cache(None)
def font(name, size, weight=None):
    path = {"mono": MONO, "monob": MONO_B, "cinzel": f"{FONTS}/Cinzel.ttf",
            "deco": f"{FONTS}/CinzelDecorative-Bold.ttf", "sans": "/usr/share/fonts/TTF/DejaVuSans.ttf"}[name]
    f = ImageFont.truetype(path, size)
    if weight:
        try:
            f.set_variation_by_axes([weight])
        except Exception:
            pass
    return f


def ease(x):
    x = max(0.0, min(1.0, x))
    return x * x * (3 - 2 * x)


# ---------------------------------------------------------------- background
def make_bg():
    bg = Image.new("RGB", (W, H))
    px = bg.load()
    for y in range(H):
        k = y / (H - 1)
        c = tuple(int(BG0[i] + (BG1[i] - BG0[i]) * k) for i in range(3))
        for x in range(W):
            px[x, y] = c
    d = ImageDraw.Draw(bg)
    for y in range(11, H, 26):
        for x in range(11, W, 26):
            d.line([(x, y - 4), (x, y + 4)], fill=(48, 28, 40))
            d.line([(x - 4, y), (x + 4, y)], fill=(48, 28, 40))
    return bg


def glow(cx, cy, rx, ry, alpha=90):
    g = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(g).ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=PINK + (alpha,))
    return g.filter(ImageFilter.GaussianBlur(min(rx, ry) * 0.6))


BG = make_bg()
GLOW_RIGHT = glow(1010, 430, 230, 250)
GLOW_CENTER = glow(640, 420, 330, 220, 70)


def frame_border(img, a=1.0):
    d = ImageDraw.Draw(img, "RGBA")
    d.rounded_rectangle([12, 12, W - 13, H - 13], 6, outline=PINK + (int(140 * a),), width=2)
    d.rounded_rectangle([20, 20, W - 21, H - 21], 4, outline=PINK + (int(50 * a),), width=1)


# ---------------------------------------------------------------- sprites
# Same mapping as the bundled manifest.json
FILES = {"idle": "idle", "thinking": "waiting", "waiting": "thinking", "coding": "coding",
         "reading": "reading", "running": "running", "delegating": "delegating",
         "error": "puke_panic", "done": "done", "sleepy": "sleepy"}


@lru_cache(None)
def sprite(emo, height):
    im = Image.open(f"{SPRITES}/{FILES[emo]}.webp")
    frames, times, t = [], [], 0.0
    for fr in ImageSequence.Iterator(im):
        f = fr.convert("RGBA")
        bbox = f.getbbox()
        frames.append(f)
        times.append(t)
        t += (fr.info.get("duration") or 80) / 1000
    # one crop box for the whole animation so she doesn't jitter
    box = None
    for f in frames:
        b = f.getbbox()
        if b:
            box = b if box is None else (min(box[0], b[0]), min(box[1], b[1]), max(box[2], b[2]), max(box[3], b[3]))
    out = []
    for f in frames:
        f = f.crop(box)
        w = round(f.width * height / f.height)
        out.append(f.resize((w, height), Image.LANCZOS))
    return out, times, t


def sprite_frame(emo, t, height):
    frames, times, total = sprite(emo, height)
    t = t % total
    i = max(0, sum(1 for x in times if x <= t) - 1)
    return frames[i]


def paste_char(img, emo, t, feet_x, feet_y, height, alpha=1.0):
    f = sprite_frame(emo, t, height)
    if alpha < 1:
        f = f.copy()
        f.putalpha(f.getchannel("A").point(lambda a: int(a * alpha)))
    img.alpha_composite(f, (int(feet_x - f.width / 2), int(feet_y - f.height)))


# ---------------------------------------------------------------- script
T_INTRO, T_DEMO, T_MENU, T_OUTRO = 0.0, 3.6, 23.6, 28.2

# (time, emotion, caption)
MOODS = [
    (3.6, "idle", None),
    (5.2, "thinking", "CLAUDE THINKS · SHE PONDERS"),
    (6.9, "reading", "CLAUDE READS · SHE READS ALONG"),
    (8.6, "running", "EVERY COMMAND IS A SHOT"),
    (9.9, "error", "EVERY ERROR IS A PUKE"),
    (12.4, "coding", "CLAUDE CODES · SHE RAISES A GLASS"),
    (14.4, "delegating", "SUBAGENTS? SHE POINTS FINGERS"),
    (16.2, "running", "BOTTOMS UP"),
    (17.8, "waiting", "CLAUDE NEEDS YOU · SO DOES SHE"),
    (20.0, "done", "ALL GREEN · SHE CELEBRATES"),
    (21.9, "sleepy", "NOBODY'S DRINKING · SHE DOZES OFF"),
]

# terminal lines: (time, kind, text); kind decides colour; "type" lines are typed out
LINES = [
    (3.9, "prompt", "> the cart tests are red, fix them"),
    (5.2, "dim", "* Thinking…"),
    (6.9, "tool", "● Read(src/cart.ts)"),
    (7.2, "out", "  └  Read 142 lines"),
    (8.6, "tool", "● Bash(npm test)"),
    (9.9, "err", "  └  ✗ 2 failing: total ignores discount"),
    (12.4, "tool", "● Update(src/cart.ts)"),
    (12.7, "del", "  - return total"),
    (12.9, "add", "  + return total * (1 - discount)"),
    (14.4, "tool", "● Task(3 agents: review · lint · docs)"),
    (16.2, "tool", "● Bash(npm test)"),
    (16.9, "ok", "  └  ✓ 14 passing"),
    (17.8, "ask", "? Allow git push origin main?  (y/n)"),
    (19.4, "prompt", "> y"),
    (20.0, "ok", "● Pushed. All tests green. 🍸"),
    (21.9, "dim", "> █"),
]
COLORS = {"prompt": PINK_L, "dim": MUTED, "tool": TEXT, "out": MUTED, "err": RED, "del": RED,
          "add": GREEN, "ok": GREEN, "ask": YELLOW}

TERM = (56, 96, 56 + 700, 96 + 528)


def mood_at(t):
    cur = MOODS[0]
    for m in MOODS:
        if m[0] <= t:
            cur = m
    return cur


def draw_terminal(img, t, a=1.0):
    x0, y0, x1, y1 = TERM
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.rounded_rectangle([x0 + 6, y0 + 10, x1 + 6, y1 + 14], 16, fill=(0, 0, 0, 120))
    layer = layer.filter(ImageFilter.GaussianBlur(10))
    d = ImageDraw.Draw(layer)
    d.rounded_rectangle([x0, y0, x1, y1], 14, fill=(18, 11, 16, 245), outline=PINK + (110,), width=2)
    d.rounded_rectangle([x0, y0, x1, y0 + 42], 14, fill=(32, 20, 28, 255))
    d.rectangle([x0 + 2, y0 + 28, x1 - 2, y0 + 42], fill=(32, 20, 28, 255))
    for i, c in enumerate([(240, 110, 120), (240, 200, 120), (134, 211, 150)]):
        d.ellipse([x0 + 18 + i * 22, y0 + 15, x0 + 30 + i * 22, y0 + 27], fill=c + (255,))
    d.text(((x0 + x1) / 2, y0 + 21), "claude  ·  ~/shop", font=font("mono", 15), fill=MUTED, anchor="mm")

    shown = []
    for lt, kind, text in LINES:
        if t < lt:
            break
        if kind == "prompt":  # typed
            n = int((t - lt) * 34) + 2
            text = text[:n]
        shown.append((kind, text))
    lh, top = 29, y0 + 66
    maxl = (y1 - top - 16) // lh
    shown = shown[-maxl:]
    f = font("mono", 19)
    for i, (kind, text) in enumerate(shown):
        y = top + i * lh
        if kind in ("del", "add"):
            d.rectangle([x0 + 22, y - 3, x1 - 22, y + 24], fill=(COLORS[kind] + (28,)))
        if kind == "tool":
            d.text((x0 + 26, y), "●", font=f, fill=PINK)
            d.text((x0 + 26 + f.getlength("● "), y), text[2:], font=f, fill=TEXT)
        else:
            d.text((x0 + 26, y), text.replace("🍸", ""), font=f, fill=COLORS[kind])
    if a < 1:
        layer.putalpha(layer.getchannel("A").point(lambda v: int(v * a)))
    img.alpha_composite(layer)


def chip(img, text, cx, cy, a=1.0):
    f = font("cinzel", 20, 700)
    w = f.getlength(text) + 54
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.rounded_rectangle([cx - w / 2, cy - 21, cx + w / 2, cy + 21], 21, fill=(26, 15, 22, 235), outline=PINK + (200,), width=2)
    # little cross
    d.line([(cx - w / 2 + 22, cy - 8), (cx - w / 2 + 22, cy + 8)], fill=PINK, width=3)
    d.line([(cx - w / 2 + 16, cy - 3), (cx - w / 2 + 28, cy - 3)], fill=PINK, width=3)
    d.text((cx + 10, cy + 1), text, font=f, fill=PINK_L, anchor="mm")
    if a < 1:
        layer.putalpha(layer.getchannel("A").point(lambda v: int(v * a)))
    img.alpha_composite(layer)


def caption(img, text, a=1.0, y=54):
    f = font("cinzel", 30, 700)
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.text((W / 2, y), text, font=f, fill=PINK_L + (int(255 * a),), anchor="mm",
           stroke_width=2, stroke_fill=BG0 + (int(255 * a),))
    img.alpha_composite(layer)


def title(img, cy, size, a=1.0):
    """CODE OR PUKE with the banner's pink gradient."""
    f = font("deco", size)
    text = "CODE OR PUKE"
    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).text((W / 2, cy), text, font=f, anchor="mm", fill=255)
    bbox = mask.getbbox()
    grad = Image.new("RGBA", (W, H))
    gd = ImageDraw.Draw(grad)
    y0, y1 = bbox[1], bbox[3]
    for y in range(H):
        k = (y - y0) / max(1, y1 - y0)
        k = max(0, min(1, k))
        if k < 0.55:
            c = tuple(int(PINK_L[i] + (PINK[i] - PINK_L[i]) * k / 0.55) for i in range(3))
        else:
            c = tuple(int(PINK[i] + (PINK_D[i] - PINK[i]) * (k - 0.55) / 0.45) for i in range(3))
        gd.line([(0, y), (W, y)], fill=c + (255,))
    shadow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(shadow).text((W / 2, cy + 4), text, font=f, anchor="mm", fill=(0, 0, 0, int(200 * a)))
    img.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(6)))
    grad.putalpha(mask.point(lambda v: int(v * a)))
    img.alpha_composite(grad)


def text_c(img, xy, text, f, fill, a=1.0, anchor="mm"):
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(layer).text(xy, text, font=f, fill=fill + (int(255 * a),), anchor=anchor)
    img.alpha_composite(layer)


def cursor(img, x, y):
    pts = [(0, 0), (0, 26), (7, 20), (12, 31), (17, 29), (12, 18), (21, 18)]
    d = ImageDraw.Draw(img)
    d.polygon([(x + px, y + py) for px, py in pts], fill=(250, 250, 250), outline=(20, 20, 20))


def menu(img, x, y, hi):
    items = ["Hide", "Move to corner", None, "Settings…"]
    f = font("sans", 17)
    w, ih = 210, 34
    h = sum(ih if i else 11 for i in items) + 10
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.rounded_rectangle([x + 3, y + 5, x + w + 3, y + h + 5], 8, fill=(0, 0, 0, 110))
    layer = layer.filter(ImageFilter.GaussianBlur(5))
    d = ImageDraw.Draw(layer)
    d.rounded_rectangle([x, y, x + w, y + h], 8, fill=(40, 40, 44, 250), outline=(70, 70, 76, 255))
    cy = y + 5
    for i, it in enumerate(items):
        if it is None:
            d.line([(x + 8, cy + 5), (x + w - 8, cy + 5)], fill=(70, 70, 76))
            cy += 11
            continue
        if i == hi:
            d.rounded_rectangle([x + 4, cy, x + w - 4, cy + ih], 5, fill=(70, 66, 76, 255))
        d.text((x + 20, cy + ih / 2), it, font=f, fill=(235, 235, 235), anchor="lm")
        cy += ih
    img.alpha_composite(layer)
    return y + 5 + ih + ih / 2  # y of "Move to corner"


# ---------------------------------------------------------------- scenes
def scene_intro(img, t):
    img.alpha_composite(GLOW_CENTER)
    a = ease(t / 0.8)
    title(img, 250, 92, a)
    text_c(img, (W / 2, 330), "A  DRUNK  DEMON  GIRL  WATCHES  CLAUDE  CODE  WORK", font("cinzel", 24, 600), TEXT, ease((t - 0.5) / 0.8))
    text_c(img, (W / 2, 372), "every tool call is a shot  ·  every error is a puke", font("cinzel", 19, 400), MUTED, ease((t - 0.9) / 0.8))
    paste_char(img, "idle", t, W / 2, 700, 300, ease((t - 1.2) / 0.9))


def scene_demo(img, t):
    img.alpha_composite(GLOW_RIGHT)
    a_in = ease((t - T_DEMO) / 0.5)
    draw_terminal(img, t, a_in)
    mt, emo, cap = mood_at(t)
    # crossfade from previous mood
    idx = MOODS.index((mt, emo, cap))
    k = ease((t - mt) / 0.18)
    if idx > 0 and k < 1:
        paste_char(img, MOODS[idx - 1][1], t - MOODS[idx - 1][0], 1010, 640, 470, a_in * (1 - k))
    paste_char(img, emo, t - mt, 1010, 640, 470, a_in * (k if idx > 0 else 1))
    chip(img, emo.upper(), 1010, 664, a_in)
    if cap:
        caption(img, cap, ease((t - mt) / 0.25))


def scene_menu(img, t):
    lt = t - T_MENU
    img.alpha_composite(GLOW_CENTER)
    caption(img, "RIGHT-CLICK HER: HIDE · MOVE TO A CORNER", ease(lt / 0.4))
    # she starts centred, then slides into the bottom-right corner and shrinks a bit
    slide = ease((lt - 2.6) / 0.9)
    fx = 640 + (1150 - 640) * slide
    fy = 660 + (700 - 660) * slide
    hgt = int(440 - 170 * slide)
    paste_char(img, "idle", t, fx, fy, hgt)
    if lt < 2.6:
        cx = 900 - 210 * ease((lt - 0.3) / 0.7)
        cy = 560 - 170 * ease((lt - 0.3) / 0.7)
        if lt > 1.1:
            hi = 1 if lt > 1.7 else 0
            ty = menu(img, 692, 392, hi)
            if lt > 1.4:
                cy = 392 + (ty - 392) * ease((lt - 1.4) / 0.3)
                cx = 690 + 70 * ease((lt - 1.4) / 0.3)
        cursor(img, cx, cy)
    if lt > 3.2:
        text_c(img, (W / 2, 400), "pick the corner in Settings · bring her back from the tray",
               font("cinzel", 20, 500), MUTED, ease((lt - 3.2) / 0.5))


def scene_outro(img, t):
    lt = t - T_OUTRO
    img.alpha_composite(GLOW_CENTER)
    a = ease(lt / 0.6)
    title(img, 170, 78, a)
    text_c(img, (W / 2, 238), "a desktop companion for Claude Code", font("cinzel", 22, 600), TEXT, a)
    box_a = ease((lt - 0.4) / 0.6)
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    cmd = "curl -fsSL https://raw.githubusercontent.com/snake7071/code-or-puke/main/install.sh | sh"
    f = font("mono", 16)
    w = f.getlength(cmd) + 50
    d.rounded_rectangle([W / 2 - w / 2, 278, W / 2 + w / 2, 322], 10, fill=(18, 11, 16, int(240 * box_a)), outline=PINK + (int(160 * box_a),), width=2)
    d.text((W / 2, 300), cmd, font=f, fill=PINK_L + (int(255 * box_a),), anchor="mm")
    img.alpha_composite(layer)
    text_c(img, (W / 2, 352), "Linux  ·  Windows  ·  macOS   —   12 languages   —   github.com/snake7071/code-or-puke",
           font("cinzel", 17, 600), MUTED, box_a)
    text_c(img, (W / 2, 672), "art: PUKEY GODDESS SHOT TRICK by Alliance Arts & WHO YOU  ·  buy the game on Steam",
           font("cinzel", 15, 500), MUTED, ease((lt - 0.8) / 0.6))
    paste_char(img, "done", lt, W / 2, 650, 270, ease((lt - 0.2) / 0.6))


def render(t):
    img = BG.convert("RGBA")
    if t < T_DEMO:
        scene_intro(img, t)
    elif t < T_MENU:
        scene_demo(img, t)
    elif t < T_OUTRO:
        scene_menu(img, t)
    else:
        scene_outro(img, t)
    frame_border(img)
    # fade through black between scenes and at the ends
    for edge in (0.0, T_DEMO, T_MENU, T_OUTRO, DUR):
        dist = abs(t - edge)
        if dist < 0.25:
            k = 1 - dist / 0.25
            if edge in (0.0, DUR):
                k = max(k, 0)
            img = Image.blend(img, Image.new("RGBA", (W, H), (0, 0, 0, 255)), k * 0.85)
    return img.convert("RGB")


if __name__ == "__main__":
    if len(sys.argv) > 3 and sys.argv[3] == "--still":
        render(float(sys.argv[4])).save(sys.argv[5])
        sys.exit()
    out = sys.stdout.buffer
    for i in range(int(DUR * FPS)):
        out.write(render(i / FPS).tobytes())
