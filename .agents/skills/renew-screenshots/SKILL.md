---
name: renew-screenshots
description: >-
  Regenerate and verify the hoarfrost widget screenshot library in doc/img/
  using hoarfrost-gallery and audit README.md image references. Use when the
  user asks to update, renew, refresh, or check repository screenshots after
  widget, demo, theme, or renderer changes.
---

# Renew Screenshots

Regenerates the per-section widget PNGs in `doc/img/` from `hoarfrost-gallery`
(UIF-VER-004), compares them against the committed screenshots, copies only the
rendered `.png` files (never `manifest.txt`), and verifies that every image in
`doc/img/` matches `README.md` one-to-one.

## Steps

### 1. Run the renewal script

Use the bundled zero-dependency Python 3 script
[renew_screenshots.py](./scripts/renew_screenshots.py) from the repository root:

```bash
# Full refresh (renders to target/gallery-png, copies PNGs to doc/img, audits README.md)
python .agents/skills/renew-screenshots/scripts/renew_screenshots.py

# Preview diffs without modifying doc/img/
python .agents/skills/renew-screenshots/scripts/renew_screenshots.py --dry-run

# Refresh a single section or matching subset without touching other PNGs
python .agents/skills/renew-screenshots/scripts/renew_screenshots.py --filter tab-strip

# Drift check (exits non-zero if any PNG differs or README.md is out of sync)
python .agents/skills/renew-screenshots/scripts/renew_screenshots.py --check

# Full refresh that also deletes stale PNGs in doc/img/ no longer in the catalog
python .agents/skills/renew-screenshots/scripts/renew_screenshots.py --prune
```

Useful flags:
- `--cargo <path>`: override `cargo` binary path (auto-detects `PATH` and `~/.cargo/bin`).
- `--skip-render`: reuse an existing `target/gallery-png` sweep without invoking `cargo`.
- `--width <px>` / `--scale <f>`: forward custom logical width or raster scale to `hoarfrost-gallery` (defaults: `700.0` / `2.0`).
- `--no-readme-check`: skip the `README.md` reference audit when updating `README.md` in a follow-up step.

#### Fallback when Python is not installed

1. Run `cargo run -p hoarfrost-gallery` (uses default `target/gallery-png`, width `700`, scale `2`).
   - If `cargo` is not on `PATH` on Windows, invoke `C:\Users\<user>\.cargo\bin\cargo.exe`.
2. Inspect `target/gallery-png/manifest.txt` and confirm `# failed: 0`.
3. Copy only `target/gallery-png/*.png` into `doc/img/` (do **not** copy `manifest.txt`).
4. Verify that every `doc/img/*.png` referenced in `README.md` exists, with 0 duplicates, 0 missing, and 0 unreferenced files.

### 2. Handle added or removed sections

If the diff summary reports added or removed PNGs:

- **Added sections:** Add a matching section and `![...](doc/img/<file>.png)` entry to `README.md` under the appropriate group (`Atoms`, `Composites`, or `Resolver palettes` for resolver-only previews in `src/hoarfrost-demo/src/previews.rs`), using a concise description grounded in the widget's module doc comment.
- **Removed sections:** Remove stale entries from `README.md` and re-run with `--prune` (or delete the obsolete PNG from `doc/img/`).

### 3. Visually spot-check the updated PNGs

Read key changed PNGs (at minimum any widgets modified in recent commits, plus a
representative sample such as `doc/img/buttons.png`,
`doc/img/code-block-uif-comp-015.png`, and
`doc/img/empty-states-uif-comp-014.png`) to verify:

- No collapsed heights, clipped labels, or blank frames.
- No missing-glyph tofu boxes (`hoarfrost-gallery` calls `hoarfrost_demo::font_fallback::register()` before rendering).
- Expected monospace/symbol font rendering (note that generic families like `Monospace` resolve via host system fonts in `fontdb`, so OS font differences can affect code/diff screenshots).

### 4. Final verification

1. Confirm `doc/img/manifest.txt` does **not** exist.
2. Check `git status` and `git diff --stat` to confirm only intended PNGs (and `README.md`, if sections changed) are modified.
3. Run the applicable checks from `AGENTS.md`:
   - If only screenshots/docs changed: `cargo fmt --check` and `cargo check --workspace --all-features`.
   - If Rust sources also changed: run the full `AGENTS.md` Quality Gate.
