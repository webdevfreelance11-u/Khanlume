# Khanlume app icon

The Khanlume **K**: a white monogram on an indigo-to-teal tile
(`#2e1f8f` -> `#0891b2`) with a gold four-point lumen (`#fbbf24`) at the join of the arms. The
Nightly icon adds a gold ring in the top-right corner. The artwork is original to this project.

Colours, sizes and type in the app come from the theme tokens in `crates/ui-egui/src/theme.rs`:
the same indigo-to-teal brand with a gold accent, so light and dark themes both work.

## Files

- `khanlume.svg`: the scalable master (also the Linux scalable icon).
- `khanlume-1024.png`: 1024 px render.
- `khanlume.ico`: Windows icon (16, 20, 24, 32, 40, 48, 64, 128, 256).
- `khanlume.icns`: macOS bundle icon.
- `khanlume-nightly.png`, `khanlume-nightly.ico`, `khanlume-nightly.icns`: Nightly flavour.
- `hicolor/<size>/apps/ai.khanlume.app.png` (16-512) and
  `hicolor/scalable/apps/ai.khanlume.app.svg`: Linux icon theme.
- `khanlume-icon-source.jpg`: the source artwork for reference.

`assets/brand/khanlume-symbols.jpg` is the four-symbol version used on the splash screen and the
About page.

## Regenerate

```sh
python packaging/icons.py    # needs Pillow; writes every file above from the same drawing
```

The app draws `khanlume.svg` itself at the exact pixel size (title bar, welcome screen); the window
icon is the 256 px PNG.
