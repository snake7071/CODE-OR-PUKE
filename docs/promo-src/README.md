# Promo sources

Scripts that render `docs/promo.mp4`, `docs/promo.webp` and `docs/moods/*.webp` from the
bundled sprites (Python 3 + Pillow, ffmpeg). Fonts: JetBrains Mono, Cinzel and Cinzel Decorative
(Google Fonts, OFL) in a folder passed as `FONTS`.

```sh
python3 render.py ../../src-tauri/sprites FONTS | ffmpeg -f rawvideo -pix_fmt rgb24 -s 1280x720 -r 30 -i - \
  -c:v libx264 -preset slow -crf 20 -pix_fmt yuv420p -movflags +faststart ../promo.mp4
ffmpeg -ss 0.9 -i ../promo.mp4 -vf "fps=15,scale=880:-1:flags=lanczos" -c:v libwebp_anim -q:v 85 \
  -compression_level 6 -preset drawing -loop 0 ../promo.webp
python3 moods.py ../../src-tauri/sprites ../moods
```
