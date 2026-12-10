import sys
from PIL import Image, ImageSequence
src, out = sys.argv[1], sys.argv[2]
FILES = {"idle": "idle", "thinking": "waiting", "waiting": "thinking", "coding": "coding",
         "reading": "reading", "running": "running", "delegating": "delegating",
         "error": "puke_panic", "done": "done", "sleepy": "sleepy"}
H = 200
for emo, f in FILES.items():
    im = Image.open(f"{src}/{f}.webp")
    frames, durs = [], []
    for fr in ImageSequence.Iterator(im):
        frames.append(fr.convert("RGBA")); durs.append(fr.info.get("duration") or 80)
    box = None
    for fr in frames:
        b = fr.getbbox()
        if b: box = b if box is None else (min(box[0],b[0]),min(box[1],b[1]),max(box[2],b[2]),max(box[3],b[3]))
    # same canvas for every tile: square-ish, feet at the bottom
    res = []
    for fr in frames:
        c = fr.crop(box); w = round(c.width * H / c.height)
        c = c.resize((w, H), Image.LANCZOS)
        tile = Image.new("RGBA", (220, H), (0, 0, 0, 0))
        if w > 220:
            c = c.resize((220, round(H * 220 / w)), Image.LANCZOS)
        tile.alpha_composite(c, ((220 - c.width) // 2, H - c.height))
        res.append(tile)
    res[0].save(f"{out}/{emo}.webp", save_all=True, append_images=res[1:], duration=durs, loop=0, quality=70, method=6)
