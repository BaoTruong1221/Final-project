# Soft shadows and depth of field

Bao Truong · CS 116A Section 01 · Fall 2026 · Solo project

This is Project D from the final-project handout. It extends the Stage 4 Rust ray tracer with jittered anti-aliasing, rectangle-light shadows and a thin-lens camera. The scene stays fixed while each effect is switched on or off.

![Final render](images/hero.png)

This is the full download package. GitHub contains code and rendered comparisons only; the poster and video stay in this package, as requested.

## Build and run

The submitted lockfile was built and tested with Rust 1.98.1 and Cargo on macOS 15.1. Run these commands from the repository root. Cargo downloads the dependencies on the first build.

```sh
git clone https://github.com/BaoTruong1221/cs116a-final-project.git
cd cs116a-final-soft-shadows-dof
cargo build --locked --release
cargo test --locked
cargo run --locked --release -- --width 720 --height 480 --spp 16 --light-samples 4 --aperture 0 --output images/preview.png
```

The repository is public. Once cloned, rendering does not need a network connection. `--help` lists the options. The executable is `target/release/bao-final-project` (`.exe` on Windows).

## Reproduce the images

The script uses only Python’s standard library and invokes the Rust renderer. It writes each PNG and a JSON sidecar containing the exact settings and measured render time.

```sh
python3 scripts/render_all.py --threads 8
python3 scripts/render_all.py --only hero --threads 8
```

Use `--quick` for 480 × 320 previews. Run without it to restore the submission-resolution images. The full set takes several minutes on the measured machine.

| Image | Camera spp | Light samples/ray | Lens radius | Purpose |
| --- | ---: | ---: | ---: | --- |
| `before.png` | 256 | 1, point | 0 | Sharp-shadow baseline |
| `soft_shadows.png` | 256 | 4, rectangle | 0 | Isolate the light change |
| `depth_of_field.png` | 256 | 4, rectangle | 0.6 | Isolate the lens change |
| `hero.png` | 576 | 4, rectangle | 0.28 | Final composed image |
| `bug_no_bias.png` / `bug_fixed.png` | 64 | 4, rectangle | 0 | Same settings, bias 0 versus 0.0001 |

These images are 1920 × 1280. All use seed 116 and focus distance 11.9. The same camera and geometry are used throughout. `focus_near.png` and `focus_far.png` additionally demonstrate moving the focus plane at 1280 × 854.

A direct comparison command:

```sh
target/release/bao-final-project --width 960 --height 640 --spp 64 --light point --aperture 0 --focus 11.9 --output images/point_demo.png
target/release/bao-final-project --width 960 --height 640 --spp 64 --light area --light-samples 16 --aperture 0 --focus 11.9 --output images/area_demo.png
target/release/bao-final-project --width 960 --height 640 --spp 64 --light area --light-samples 16 --aperture 0.6 --focus 11.9 --output images/lens_demo.png
```

`--spp` and `--light-samples` are total sample counts and must be positive perfect squares. Aperture is a lens radius in scene units. Focus is measured along the camera’s optical axis. It is not the distance along an individual ray.

## Where the technique lives

The project builds on **Sampling and Distributed Ray Tracing** and **Mesh Rendering**.

| File | What to read |
| --- | --- |
| `src/sampling.rs` | Jittered grid samples, uniform disk mapping and separate seeded streams |
| `src/camera.rs` | `thin_lens_ray`: focus-plane intersection and lens-origin offset |
| `src/scene.rs` | `sample_rectangle` and the procedural demonstration scene |
| `src/render.rs` | Finite shadow segments, per-light averaging, linear color averaging and parallel rows |
| `src/sphere.rs`, `src/triangle.rs`, `src/polymesh.rs` | Existing sphere and mesh intersection math |
| `src/legacy.rs`, `src/render.rs` | Earlier Stage 4 command path and renderer |

The renderer is implemented here. `rand` generates random numbers, `rayon` schedules rows, and `image` writes PNGs. No engine or rendering crate generates the scene images.

The light sample is `c + (u - 0.5) edge_u + (v - 0.5) edge_v`. A blocked shadow ray contributes zero; the total is divided by all light samples. For the lens, the pinhole ray meets the focus plane at `o + d * D / dot(d, forward)`. A sampled disk origin aims at that point. See [the code walkthrough](docs/code-walkthrough.md) for the equations and questions to rehearse.

## Bug comparison and hard cases

Setting `--bias 0` reproduces self-intersection speckles. The default offset, 0.0001, moves each shadow-ray origin along the geometric normal toward the outgoing hemisphere. This is a regression demonstration of the offset already used in the course renderer, extended to every rectangle-light sample. It is not presented as a newly discovered bug.

The tests cover focus-plane convergence, the pinhole limit, disk-area statistics, sampling strata, identical output at different worker counts, self-shadowing, blockers beyond the light, back faces, degenerate triangles, OBJ normals and texture seams. The submitted scene uses opaque materials. Refraction and total internal reflection are outside this Project D implementation.

## Measurements

```sh
python3 scripts/measure.py
```

This rebuilds the executable, performs a warmup, then runs three repeats at each worker count. It also renders the shadow-noise study. Compile time and PNG encoding are excluded from the reported render times.

Conditions: Apple M4, 16 GiB RAM, macOS 15.1; 640 × 426; 16 camera samples/pixel; 4 light samples/camera ray; 18 triangles and 4 spheres; seed 116; pinhole camera.

| Workers | Median render time |
| ---: | ---: |
| 1 | 2.144 s |
| 2 | 1.104 s |
| 4 | 0.571 s |
| 8 | 0.428 s |

The measured 1-to-8-worker speedup is 5.02× for this scene. Raw runs are in [timings.csv](measurements/timings.csv); hardware details, methodology and noise errors are in [measurements](measurements/results.md). This small scene does not establish scaling for larger workloads.

To rebuild the labeled comparisons and error summary, install the optional media dependencies in a virtual environment, then run:

```sh
python3 -m venv .venv-media
.venv-media/bin/python -m pip install -r requirements-media.txt
.venv-media/bin/python scripts/summarize_results.py
```

The noise study uses one centered camera sample per pixel. Its linear-RGB RMSE is measured in a fixed crop against a 1024-light-sample reference; the reference is a finite estimate rather than ground truth.

## Poster, video and live talk

- [Poster PDF](poster/bao-truong-poster.pdf), [poster image](poster/bao-truong-poster.png), and [editable PowerPoint source](poster/bao-truong-poster.pptx). The poster retains the instructor template’s 48 × 36 inch size, header, logo, palette and four-column structure. The PDF embeds the high-resolution poster render; use the PowerPoint source to edit the text and images.
- [Five-minute 1080p video](video/bao-truong-final-demo.mp4), with an actual executable run and selectable subtitles. This version uses the macOS Samantha computer voice. The [narration](video/narration.txt) and [chapter source](video/chapters.json) are included for recording your own narration.
- [Three-minute presentation notes](docs/presentation-script.md) and [code walkthrough](docs/code-walkthrough.md).

The video can be rebuilt on macOS with `say` and the optional media dependencies:

```sh
.venv-media/bin/python scripts/build_video.py --work /tmp/cs116a-video-build
```

The script uses FFmpeg from PATH, `--ffmpeg`, or the `imageio-ffmpeg` package. The Rust renderer itself does not depend on Python, FFmpeg or a speech tool. The editable poster source can be exported to PDF from presentation software.

## Academic references

1. Robert L. Cook, Thomas Porter, and Loren Carpenter. “Distributed ray tracing.” *ACM SIGGRAPH Computer Graphics*, 18(3), 137–145, 1984. [DOI: 10.1145/964965.808590](https://doi.org/10.1145/964965.808590). Used for distributing rays over the light and camera lens.
2. Robert L. Cook. “Stochastic sampling in computer graphics.” *ACM Transactions on Graphics*, 5(1), 51–72, 1986. [DOI: 10.1145/7529.8927](https://doi.org/10.1145/7529.8927). Used for jittered sampling and the noise tradeoff.
3. Matt Pharr, Wenzel Jakob, and Greg Humphreys. *Physically Based Rendering: From Theory to Implementation*, 4th ed., MIT Press, 2023, Chapters 5 and 8 and Appendix A.5. [Online book](https://pbr-book.org/4ed/). Used for the focus-plane construction and uniform disk-area mapping.

[Research notes](docs/research-notes.md) connect these references to the implementation. The proposal is retained in [docs/proposal.pdf](docs/proposal.pdf).

## Scope and assets

The surface model remains ambient + diffuse + Blinn–Phong shading. The rectangle light averages normalized point-light contributions; it is not a radiometrically calibrated emitter. This project does not add global illumination, diffraction, lens aberrations, motion blur or the optional glossy-reflection stretch goal.

The final scene is generated entirely in `studio.rs`, so it requires no downloaded scene assets. Earlier Stage 4 assets are retained for the legacy demos:

- `earth-map.jpg`: course-provided NASA Blue Marble Next Generation map, NASA Earth Observatory, public domain.
- `fox.obj`: PixelMannen’s Fox, CC0/public domain, [original asset](https://opengameart.org/content/fox-and-shiba); the OBJ contains its original and mirror URLs.
- `vase.obj`, `table.obj`, `backdrop.obj`, and `uv-grid.png`: retained from the existing Stage 3/4 assignment files; not used by the final studio scene. The OBJ headers identify Blender exports; no new authorship claim is made for them.
- Poster template and school artwork: instructor-provided `FinalProjectPosterTemplate.pptx`.

Run the earlier demos with `cargo run --locked --release -- legacy --help`. The imported Stage 4 checksums are recorded in `docs/stage4-baseline-sha256.json`.

## Submission status

See [the handout checklist](docs/submission-checklist.md). The code, images, poster and narrated video are prepared in this download package. GitHub contains the code and comparison images, with no video or poster files. Canvas submission, the separate photo-gallery upload, instructor access to the repository, and the live presentation still need to be completed. The repository records the imported baseline and the actual final-project work done in this session; no earlier development dates are reconstructed.
