# Contributing to PaintCraft

Thanks for taking a look. This is a small, local-first desktop project, so the
process is intentionally lightweight.

## Before you start

- Open an issue for larger changes, especially changes to the preset schema,
  catalogue names, or the video pipeline.
- Keep the existing module boundaries and the 300-line guideline for source
  files.
- Do not add AI services, cloud rendering, or bundled proprietary assets.

## Building and testing

```powershell
cargo fmt
cargo check --release --tests
cargo test --release
```

Optional end-to-end video test (requires `ffmpeg` and `ffprobe` in `PATH`):

```powershell
cargo test --release qa_video_pipeline_end_to_end -- --ignored --nocapture
```

## Presets

- `presets/*.json` is the runtime catalogue; the Rust files under
  `src/presets/` seed missing entries.
- Preserve `PaintStyle` JSON compatibility. New fields must use
  `#[serde(default)]`.
- Use descriptive, non-brand preset names. Do not add names of active
  companies, products, or living artists. See `TRADEMARKS.md`.

## Licensing of contributions

By submitting a contribution you agree that it is your original work and that
it may be distributed under the project's dual **MIT OR Apache-2.0** licence.

Please sign off your commits (Developer Certificate of Origin):

```text
Signed-off-by: Your Name <you@example.com>
```

Use `git commit -s` to add the sign-off automatically. No separate CLA is
required for normal contributions.

## Language

The application and documentation are bilingual (Polish and English). New
user-facing strings should go through the `i18n` module and provide both
languages. Keep code comments in English where practical.
