# PaintCraft — painterly style engine

PaintCraft is a native desktop application written in Rust with
[eframe/egui](https://github.com/emilk/egui). It repaints photos and video
frames with algorithmic brushes — locally, without cloud services and without
AI models. Rendering is deterministic: the same image and the same preset
produce the same result.

The interface and the manual are available in **English and Polish**. The app
detects the system language on first launch and remembers your choice.

- **Author / copyright:** VIDEOGRAF - Sławomir Zasadzki
- **Licence:** MIT OR Apache-2.0 (see `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`)
- **Status:** early public release, version 0.1.0

## Quick start

```powershell
cargo run --release
```

Always use the `--release` profile. The debug build is many times slower because
the engine lays down a large number of brush strokes per pixel. The compiled
binary is written to `target\release\paintcraft.exe`.

### Requirements

- A recent stable Rust toolchain.
- Windows 10/11 for the optional “sleep after batch” feature.
- **FFmpeg** with `ffprobe` on `PATH` for the Video tab. FFmpeg is not bundled.

Install FFmpeg with `winget install ffmpeg`, or unpack a “full” build and add its
`bin` folder to `PATH`. Video output uses H.264/AAC. Note that many FFmpeg
builds with `libx264` are distributed under the GPL; if you redistribute such a
binary together with PaintCraft, you are responsible for complying with its
licence. PaintCraft itself only launches the external executable.

## Language

Use the **PL / EN** switch in the top toolbar. The setting is stored in:

- Windows: `%APPDATA%\PaintCraft\settings.json`
- other systems: `~/.config/paintcraft/settings.json`

Preset files keep their canonical Polish names and metadata, so existing JSON
files remain compatible. The English catalogue is a display layer; user-created
presets fall back to their authored text.

## Features

- **Studio** — load an image, watch the four-stage painting process, compare
  with the original, tune the style live and save the result.
- **Batch** — repaint a list of images or a whole folder with one tuned style.
- **Keyframes** — repaint every Nth frame of a sequence into a `KEYFRAMES`
  folder while preserving file names.
- **Video** — extract frames with FFmpeg, repaint them with the same engine and
  encode a new MP4 with the original audio.
- **Presets** — 46 built-in styles, editable JSON files, import/export and a
  live palette editor.
- **Bilingual UI** — English/Polish with persisted language selection.

## Controls

| Action | Shortcut / gesture |
| --- | --- |
| Load an image | **Load image** button or drag a file onto the window |
| Zoom | mouse wheel (anchored at the cursor) |
| Pan | drag with the left mouse button |
| Fit the view | double-click the canvas or **Fit view** |
| Show the original | hold **SPACE** |
| Before/after comparison | drag the **Comparison** slider |
| Start / pause / paint again | toolbar button |
| Reset the canvas | **Reset canvas** |
| Save preset changes | **Ctrl+S** |

After an image loads, painting starts automatically. The top bar shows the
current stage and progress. **Save result** finishes any remaining strokes
before writing the file, so the output is never just a blurred underpainting.

## Style catalogue

The catalogue contains **46 built-in presets**, grouped into four disciplines.
The list is filterable by category and searchable by name, era or artist in the
active language.

**Painting:** Painterly Realism (default), Watercolour, Gouache, Oil / Easel,
Impressionism / Monet, Post-Impressionism / Van Gogh, Pointillism / Seurat,
Expressionism / Munch, Fauvism / Matisse, Art Nouveau / Klimt, Ukiyo-e / Hokusai,
Baroque / Caravaggio, Romanticism / Turner, Renaissance / Leonardo,
Vermeer / Window Light, Surrealism / Dreamlike Precision, Pop Art / Ben-Day.

**Comics:** Ligne Claire Comic, Classic Comic Strip, Superhero Comic / Silver
Age, Black-and-White Manga, Noir Comic / High Contrast, Underground /
Counterculture, European Fantasy Comic, Vertical Digital Comic.

**Animation:** Japanese Painted Animation, Classic Cel Animation, 1990s Anime,
Flat TV / Television Animation, Soft 3D / Studio Animation, Mid-Century Modern /
Animation, Claymation / Stop-Motion, 16-Bit Pixel Art.

**Cinema:** Film Noir, Neo-Noir, Three-Strip Colour / Classic Hollywood,
Vintage / 1970s–80s, Western / Sepia, The Cabinet of Dr. Caligari, Metropolis,
Early Trick Film / Theatre of Illusion, Cyberpunk Neon, Symmetrical Pastel /
Auteur Cinema, Silent Cinema, Giallo, Cinematic Realism.

Cinema presets are not just “painting with different sliders”: they use small
brushes to keep detail readable and build character through light, palette and
film emulation. Independent settings control **highlight halation**, **grain**,
**vignette** and **scratches/dust**. Technical presets differ in their physical
medium as well: Watercolour mixes wet and shows the paper, Gouache lays opaque
matte patches, and Oil / Easel builds a thick impasto layer. 16-Bit Pixel Art
adds a finishing pass that averages square blocks; the **Pixelation** slider
controls it (0 disables the pass).

Descriptions are shown as tooltips when you hover over a style row, so the list
stays compact.

### Tuning and palettes

The left-hand panel edits the style live: contrast, saturation, posterisation,
shadow/highlight tint, global colour cast, palette, brush size and stroke
length, curvature, flow alignment, opacity, wet mixing, colour jitter, impasto,
ink, surface texture, pixelation and film effects.

The **Colour palette** section adds, removes and edits swatches and sets how
strongly pixels are pulled toward the nearest swatch. An empty palette means the
full colours of the photo; strength 1.0 gives the flattest, most authored colour
set.

### Saving presets

- **Save changes** (or `Ctrl+S`) overwrites the current preset JSON with the
  values currently shown on the sliders.
- **Save as new…** creates a separate preset file and never overwrites an
  existing one.

The save button is highlighted when the style has unsaved changes. Renaming and
saving creates a new file; the old preset stays on disk.

Every preset is a readable JSON file in `presets/`. You can edit, copy and import
them with **Import JSON**. The full `PaintStyle` schema is preserved on export.
On the first launch after an update, missing built-in presets are seeded
automatically. Files you deleted or edited are not overwritten on later starts.

## Batch processing

The **Batch** tab accepts a list of images or a whole folder. The entire series
uses **one style** — the same one currently shown in Studio. This is deliberately
simpler than selecting many styles at once: a large folder should not launch
thousands of renders.

Typical workflow:

1. Add a folder or images to the queue.
2. Click **Tune on 1st image** — the first file opens in Studio.
3. Adjust the style with the sliders.
4. Return to Batch and click **Start batch**.

Rendering runs in a bounded parallel pool (at most 8 images at once), so a large
folder does not exhaust memory or block the interface. Progress is reported live
and cancellation works even in the middle of a single image. A failed file is
written to the log and does not stop the remaining jobs.

**Sleep the computer after the batch** allows a long render to run unattended.
After the last file the app waits 5 seconds (with a visible countdown that can be
cancelled by unchecking the option) and then suspends the system. Sleep is
skipped if the batch was cancelled. It uses the native Windows
`SetSuspendState` API without extra tools.

By default, results are written **next to the photos** in an automatically
created subfolder (default `Przemalowane` / `Repainted`):

```text
selected_folder/
  photo_01.jpg
  photo_02.jpg
  Repainted/
    photo_01.png      ← file name unchanged
    photo_02.png
```

The subfolder name is editable, and you can choose a **Custom folder** instead.
Re-running into the same folder overwrites files with the same names; use a
different subfolder or output folder to keep an earlier result.

### Keyframes from a frame sequence

For a folder of frames, enable **Keyframes (film sequence)** and set the
interval with the **Every Nth frame** slider (1–30). PaintCraft repaints the
first frame and then every Nth frame (for example every 5: frames 1, 6, 11, …)
into a new `KEYFRAMES` folder next to the sources. File names stay unchanged and
natural sorting is used (`frame_2` before `frame_10`):

```text
shot/
  0001.png
  0002.png
  0003.png
  …
  KEYFRAMES/
    0001.png
    0006.png
    0011.png
```

The subfolder/custom-folder setting is ignored in this mode. If the queue
contains files from several folders, list order decides which frames are
sampled; the app shows a warning in that case.

## Video

The **Video** tab repaints a whole clip with one style. The pipeline is local and
deliberately simple:

```text
clip → ffmpeg (PNG frames) → the same four-stage engine → ffmpeg (H.264 + AAC)
```

Workflow:

1. Choose a **clip** (MP4, MOV, MKV, AVI, WEBM). The app reads duration,
   dimensions, source fps and audio presence.
2. Set the **style**, the number of **output frames** (12/15/24/30 fps) and the
   **max side** (640/960/1280/1920 px).
3. Click **Tune on a sample frame** — a representative frame opens in Studio.
   Adjust the sliders, then return to Video.
4. Click **5 s preview**, inspect the result, then **Render full clip**. The full
   render stays locked until a successful preview exists for the current clip,
   fps, size and style.

Results are written next to the source without renaming the clip:

```text
clips/
  holiday.mp4
  holiday_paintcraft_podglad.mp4   ← first 5 s
  holiday_paintcraft.mp4           ← full clip
  holiday_paintcraft_klatki/       ← only with “Keep frames”
```

Default encoding is H.264 (`libx264`, CRF 18, `yuv420p`, `+faststart`) with AAC
192 kbps. Audio is kept when the source has it and the option is enabled.
Temporary frames are removed after encoding; **Keep frames for review** moves
them to `<name>_paintcraft_klatki` (cleared before each new render). The whole
process can be cancelled — the app stops the current FFmpeg process or painting
batch.

### Video limitations

The engine is deterministic for a given style and size but **does not track
motion between frames**. Static areas stay stable, while fast motion and fine
detail can “boil” as strokes change direction from frame to frame. This is an
intentional part of the animated-painting aesthetic, not a bug; there is no
optical flow or temporal smoothing. Therefore:

- start with the **5 s preview** before rendering the full clip;
- graphic styles with flat colour fields (comic, pixel art, noir, flat) are the
  most stable;
- all frames must have the same dimensions; max side cannot change mid-render,
  and the source is scaled proportionally with even dimensions and no SAR
  distortion.

The mode handles one input and one output; it does not batch multiple clips or
perform editing. PNG sequences are still handled by the **Batch** tab.

## Project layout

```text
src/
  analysis/       gradients, structure tensor, colour grading
  brush/          brush masks, paths, paint mixing, impasto
  engine/         four painting stages + ink + texture + film
  presets/        PaintStyle schema, 46-style catalogue, JSON I/O
  i18n/           language switch and English catalogue metadata
  batch.rs        bounded parallel queue
  video.rs        video API: options, events, output paths
  video/          ffprobe, ffmpeg → painting → MP4 pipeline
  power.rs        native Windows sleep after a batch
  ui/             Studio, Batch, Video, canvas, sliders, theme
  settings.rs     persisted user preferences
  qa.rs           ignored preview-generating tests
presets/          style catalogue as JSON
preview/          sample renders (banner + catalogue)
docs/             detailed English and Polish manuals
```

## Testing

```powershell
cargo fmt
cargo check --release --tests
cargo test --release
```

Ignored QA tests generate preview images into `preview/`:

```powershell
cargo test --release qa_banner -- --ignored --nocapture
cargo test --release qa_catalog -- --ignored --nocapture
```

The end-to-end video test needs FFmpeg and can be run with:

```powershell
cargo test --release qa_video_pipeline_end_to_end -- --ignored --nocapture
```

## Naming and trademarks

PaintCraft is an independent project. It is **not affiliated with, endorsed by,
sponsored by, or approved by** any studio, publisher, artist, estate or rights
holder. Built-in presets use descriptive names for styles, techniques,
movements and eras; active company/product names and living-artist names are not
used as preset names. Historical artists and public-domain movements may appear
in a descriptive, educational sense. See `TRADEMARKS.md` and `INSPIRATIONS.md`.

No third-party logos, characters, film frames or other protected works are
bundled. The MIT and Apache-2.0 licences cover the source code, preset
definitions and documentation authored for this project; they do not grant
rights to third-party trademarks or characters.

## Licence and credits

Copyright (c) 2026 VIDEOGRAF - Sławomir Zasadzki.

Licensed under either of:

- Apache License, Version 2.0 (`LICENSE-APACHE`)
- MIT licence (`LICENSE-MIT`)

at your option. Unless you explicitly state otherwise, any contribution
intentionally submitted for inclusion in this project shall be dual-licensed as
above, without additional terms.

Third-party dependency licences are listed in `THIRD_PARTY_LICENSES.md`.
FFmpeg is an external optional dependency and is not distributed with this
project. See also `AUTHORS.md`, `CHANGELOG.md`, `CONTRIBUTING.md` and
`CITATION.cff`.

A Polish version of this document is available in `README.pl.md`. Detailed
manuals: `docs/manual.en.md` and `docs/manual.pl.md`.
