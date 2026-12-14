# Soft shadows and depth of field

Bao Truong · CS 116A · Fall 2026 · Solo project

This is Project D from the final-project handout: distributed ray tracing. It adds three things to my course ray tracer:

- jittered samples per pixel for anti-aliasing,
- a rectangular area light, sampled with shadow rays, for soft shadows,
- a thin-lens camera for depth of field.

It also has a turntable mode that renders a 360° orbit around the scene as a short video.

The scene is the same in every image. Only the light type, the lens radius and the focus distance change.

![Hero image](images/hero.png)

The project builds on the **Sampling and Distributed Ray Tracing** and **Mesh Rendering** lectures.

## Build and run

Requires stable Rust and Cargo. Cargo downloads the dependencies on the first build. Run everything from the repository root.

```sh
git clone https://github.com/BaoTruong1221/Final-project.git
cd Final-project
cargo build --locked --release
cargo test --locked
```

Quick preview (720 x 480, 16 samples per pixel, rectangle light, pinhole camera):

```sh
cargo run --locked --release -- --width 720 --height 480 --spp 16 --light-samples 4 --aperture 0 --focus 12.3 --output images/preview.png
```

`cargo run --locked --release -- --help` prints the options.

The executable is `target/release/bao-final-project`. Each render saves the PNG and a `.json` file next to it with the settings used (size, samples, light type, lens radius, focus distance, bias, threads, seed, triangle and sphere counts, render time).

### Options

| Flag | Meaning | Default |
| --- | --- | --- |
| `--width N --height N` | Image size | 960 x 640 |
| `--spp N` | Camera samples per pixel (total, must be a perfect square) | 64 |
| `--light area\|point` | Rectangle light or a point light at its center | `area` |
| `--light-samples N` | Shadow samples per camera ray (must be a perfect square) | 16 |
| `--aperture R` | Lens radius; 0 gives the pinhole camera | 0.18 |
| `--focus D` | Focus distance along the camera axis | 12.3 |
| `--bias E` | Shadow-ray origin offset; 0 reproduces shadow acne | 0.0001 |
| `--seed N` | Random seed | 116 |
| `--threads N` | Number of worker threads | all available |
| `--output FILE.png` | Output image | `images/preview.png` |

Turntable (360° orbit) frames, 75 by default:

```sh
cargo run --locked --release -- turntable 75
```

See [Turntable animation (360°)](#turntable-animation-360) below.

Earlier course scenes are still available with `cargo run --locked --release -- legacy --help`.

## Images

| File | What it shows |
| --- | --- |
| `images/hero.png` | Hero image: rectangle light and thin lens (radius 0.28), 576 samples per pixel |
| `images/before.png` | Before: point light, pinhole camera, hard shadow edges |
| `images/soft_shadows.png` | After: rectangle light, same pinhole camera, soft shadow edges |
| `images/depth_of_field.png` | After: rectangle light and thin lens (radius 0.6), focus at 11.9 |
| `images/bug_no_bias.png` | Bug: `--bias 0`, shadow acne (speckles) on the surfaces |
| `images/bug_fixed.png` | Fix: `--bias 0.0001`, same settings otherwise |
| `images/focus_near.png` / `images/focus_far.png` | Moving the focus plane: focus 10 (front) and focus 14.2 (back) |
| `images/shadows_pair.png` | Labeled side-by-side of point light vs. rectangle light |
| `images/bug_pair.png` | Labeled side-by-side crops of the bug and the fix |
| `images/focus_pair.png` | Labeled side-by-side of pinhole vs. thin lens (radius 0.6) |
| `images/noise_strip.png` | Soft-shadow noise with 1, 4, 16 and 64 light samples, with RMSE values |
| `images/preview.png` | Small preview render |
| `images/notes.txt` | Short notes on the before/after and bug images |

Copies of the same 13 PNGs are also in `output/images/`, next to the turntable video in `output/video360/`.

The labeled pair images and the noise strip are layouts made from the renders; the renderer does not write them directly.

### Settings of each render

From the JSON files. All renders use seed 116 and the same camera and scene (18 triangles, 4 spheres).

| Image | Size | spp | Light | Light samples | Lens radius | Focus | Bias |
| --- | --- | ---: | --- | ---: | ---: | ---: | ---: |
| `hero` | 1920 x 1280 | 576 | area | 4 | 0.28 | 11.9 | 0.0001 |
| `before` | 1920 x 1280 | 256 | point | 1 | 0 | 11.9 | 0.0001 |
| `soft_shadows` | 1920 x 1280 | 256 | area | 4 | 0 | 11.9 | 0.0001 |
| `depth_of_field` | 1920 x 1280 | 256 | area | 4 | 0.6 | 11.9 | 0.0001 |
| `bug_no_bias` | 1920 x 1280 | 64 | area | 4 | 0 | 11.9 | 0 |
| `bug_fixed` | 1920 x 1280 | 64 | area | 4 | 0 | 11.9 | 0.0001 |
| `focus_near` | 1280 x 854 | 256 | area | 4 | 0.6 | 10 | 0.0001 |
| `focus_far` | 1280 x 854 | 256 | area | 4 | 0.6 | 14.2 | 0.0001 |
| `preview` | 720 x 480 | 16 | area | 4 | 0 | 12.3 | 0.0001 |

### Regenerate the images

```sh
cargo build --locked --release

# Hero
target/release/bao-final-project --width 1920 --height 1280 --spp 576 --light area --light-samples 4 --aperture 0.28 --focus 11.9 --bias 0.0001 --seed 116 --output images/hero.png

# Before / after: point light, then rectangle light
target/release/bao-final-project --width 1920 --height 1280 --spp 256 --light point --aperture 0 --focus 11.9 --bias 0.0001 --seed 116 --output images/before.png
target/release/bao-final-project --width 1920 --height 1280 --spp 256 --light area --light-samples 4 --aperture 0 --focus 11.9 --bias 0.0001 --seed 116 --output images/soft_shadows.png

# Depth of field
target/release/bao-final-project --width 1920 --height 1280 --spp 256 --light area --light-samples 4 --aperture 0.6 --focus 11.9 --bias 0.0001 --seed 116 --output images/depth_of_field.png

# Bug and fix
target/release/bao-final-project --width 1920 --height 1280 --spp 64 --light area --light-samples 4 --aperture 0 --focus 11.9 --bias 0 --seed 116 --output images/bug_no_bias.png
target/release/bao-final-project --width 1920 --height 1280 --spp 64 --light area --light-samples 4 --aperture 0 --focus 11.9 --bias 0.0001 --seed 116 --output images/bug_fixed.png

# Moving the focus plane
target/release/bao-final-project --width 1280 --height 854 --spp 256 --light area --light-samples 4 --aperture 0.6 --focus 10 --bias 0.0001 --seed 116 --output images/focus_near.png
target/release/bao-final-project --width 1280 --height 854 --spp 256 --light area --light-samples 4 --aperture 0.6 --focus 14.2 --bias 0.0001 --seed 116 --output images/focus_far.png
```

Each pixel has its own random stream based on the seed and the pixel index, so the thread count does not change the image. The committed JSON files were rendered with 8 threads.

## Where the technique lives

| Part | File | Function |
| --- | --- | --- |
| Jittered pixel sampling (one random point in each cell of a grid over the pixel) | `src/sampling.rs` | `jittered_sample`, called from `render_sampled` in `src/render.rs` |
| Seeded random streams per pixel | `src/sampling.rs` | `PixelSampler` |
| Rectangle area light | `src/scene.rs` | `RectLight`, `RectLight::sample_rectangle`, `studio_scene` |
| Soft shadows from the rectangle light | `src/render.rs` | `trace_sampled` (loops over jittered light samples and averages) and `direct_light` (one shadow ray per light sample) |
| Thin-lens depth of field | `src/camera.rs` | `Camera::thin_lens_ray`; lens points come from `sample_unit_disk` in `src/sampling.rs` |
| Shadow-ray origin offset (bug fix) | `src/render.rs` | `offset_ray_origin`, used by `direct_light` |
| Turntable (360° orbit) frames | `src/main.rs` | `render_turntable` |
| Command-line options and JSON output | `src/main.rs` | `run`, `validate`, `save_info` |

Short version of the math:

- **Light:** a point on the rectangle is `center + (u - 0.5) * edge_u + (v - 0.5) * edge_v`. Each light sample sends one shadow ray. Samples that are blocked add nothing, and the result is divided by the total number of light samples, so points that see only part of the rectangle get a partial shadow.
- **Lens:** the pinhole ray is followed to the focus plane, `focus_distance / dot(dir, forward)` along the ray. A new ray starts from a random point on the lens disk and aims at that point. Objects on the focus plane stay sharp; objects in front of or behind it blur.
- **Bias:** the shadow ray starts a small distance (`ray_bias`) off the surface along the geometric normal, so it does not hit the surface it started from.

`rand` is used for random numbers, `rayon` for parallel rows, and `image` for writing PNGs. The ray tracing itself is in this repository.

## Turntable animation (360°)

`turntable` moves the camera once around the scene (a full 360° around the vertical axis through the target) and saves one numbered PNG per frame. Each frame uses 480 x 320, 16 samples per pixel, the rectangle light with 4 light samples, and a pinhole camera. Frame `k` of `N` is at angle `2π · k / N`.

```sh
cargo run --locked --release -- turntable 75
```

The frames are written to `video/turntable_75/frame_0000.png` … `frame_0074.png`. Combine them into an MP4 with ffmpeg:

```sh
ffmpeg -framerate 15 -i video/turntable_75/frame_%04d.png -c:v libx264 -pix_fmt yuv420p output/video360/turntable.mp4
```

Result: [`output/video360/turntable.mp4`](output/video360/turntable.mp4) (480 x 320, 75 frames, 15 fps, 5 seconds).

## Bug: shadow acne

With `--bias 0` the shadow ray starts exactly on the surface and can hit that same surface, which shows up as dark speckles (`images/bug_no_bias.png`). With the default bias of 0.0001 the origin is moved slightly off the surface and the speckles disappear (`images/bug_fixed.png`). See `images/notes.txt`.

## Tests

`cargo test --locked` runs the unit tests in `src/`. They check, among other things, that jittered samples stay inside their grid cell, that disk samples are inside the unit disk, that lens rays from different lens points meet on the focus plane, that a lens radius of 0 gives the pinhole ray, that a biased shadow ray does not re-hit its own sphere, that the output is the same with 1 and 3 threads, and that invalid options are rejected.

## Repository layout

| Path | Contents |
| --- | --- |
| `src/` | Renderer source code and unit tests |
| `images/` | Final renders, their JSON settings, labeled pairs, noise strip and notes |
| `output/images/` | Copies of the final renders |
| `output/video360/` | 360° turntable video |
| `poster/` | Poster PDF |
| `assets/` | Models and textures used only by the earlier `legacy` scenes |

## Assets

The final scene is built in `studio_scene` in `src/scene.rs` and does not load any files from `assets/`. The files in `assets/` (`earth-map.jpg`, `fox.obj`, `vase.obj`, `table.obj`, `backdrop.obj`, `uv-grid.png`) are from the earlier course stages and are only used by the `legacy` scenes.

## Poster and video

- Poster PDF: [`poster/CS116A_Final_Poster.pdf`](poster/CS116A_Final_Poster.pdf)
- Video (MP4, 1080p, about 5 minutes): https://www.loom.com/share/682acc9bb7044e7eaa9e23c567297b7e
- 360° turntable clip: [`output/video360/turntable.mp4`](output/video360/turntable.mp4)

## Academic references

1. Robert L. Cook, Thomas Porter, and Loren Carpenter. "Distributed ray tracing." *ACM SIGGRAPH Computer Graphics* 18(3), 137–145, 1984. https://doi.org/10.1145/964965.808590
2. Robert L. Cook. "Stochastic sampling in computer graphics." *ACM Transactions on Graphics* 5(1), 51–72, 1986. https://doi.org/10.1145/7529.8927
3. Matt Pharr, Wenzel Jakob, and Greg Humphreys. *Physically Based Rendering: From Theory to Implementation*, 4th ed. MIT Press, 2023. https://pbr-book.org/4ed/
4. Steve Marschner and Peter Shirley. *Fundamentals of Computer Graphics*, 4th ed. CRC Press. (Course textbook.)
