mod camera;
mod film;
mod legacy;
mod obj;
mod polymesh;
mod ray;
mod render;
mod sampling;
mod scene;
mod sphere;
mod texture;
mod triangle;
mod vec3;

use camera::Camera;
use render::Settings;
use scene::Shape;
use std::path::Path;
use std::time::Instant;
use vec3::Vec3;

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if !args.is_empty() && args[0] == "turntable" {
        if args.len() > 2 {
            return Err("usage: turntable [frame_count]".into());
        }

        let frames = match args.get(1) {
            Some(value) => value.parse::<u32>().map_err(|_| "bad frame count")?,
            None => 75,
        };

        return render_turntable(frames);
    }

    if !args.is_empty() && args[0] == "legacy" {
        return legacy::run(args[1..].to_vec());
    }

    let mut opt = Settings::default();
    let mut out = "images/preview.png".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                println!(
                    "usage: cargo run --locked --release -- [options]
    --width N --height N       Image size (default 960 x 640)
    --spp N                    Total camera samples, a perfect square
    --light area|point         Rectangle light or its center point
    --light-samples N          Shadow samples per camera ray, a perfect square
    --aperture R               Lens radius; 0 gives the pinhole camera
    --focus D                  Focus distance along the camera axis
    --bias E                   Shadow origin offset; 0 reproduces acne
    --seed N                   Random seed (default 116)
    --threads N                Rayon worker count
    --output FILE.png          Output image

Previous scenes: cargo run --locked --release -- legacy --help"
                );
                return Ok(());
            }
            flag => {
                let value = args
                    .get(i + 1)
                    .ok_or_else(|| format!("missing value for {flag}"))?;
                match flag {
                    "--width" => opt.width = value.parse().map_err(|_| "bad width")?,
                    "--height" => opt.height = value.parse().map_err(|_| "bad height")?,
                    "--spp" => opt.spp = value.parse().map_err(|_| "bad spp")?,
                    "--light-samples" => {
                        opt.light_samples = value.parse().map_err(|_| "bad light sample count")?
                    }
                    "--light" => {
                        opt.area_light = match value.as_str() {
                            "area" => true,
                            "point" => false,
                            _ => return Err("light must be area or point".into()),
                        };
                    }
                    "--aperture" => opt.lens_radius = value.parse().map_err(|_| "bad aperture")?,
                    "--focus" => opt.focus_distance = value.parse().map_err(|_| "bad focus")?,
                    "--bias" => opt.ray_bias = value.parse().map_err(|_| "bad bias")?,
                    "--seed" => opt.seed = value.parse().map_err(|_| "bad seed")?,
                    "--threads" => opt.threads = value.parse().map_err(|_| "bad thread count")?,
                    "--output" => out = value.clone(),
                    _ => return Err(format!("unknown flag {flag}")),
                }
                i += 2;
            }
        }
    }
    validate(&opt)?;

    let path = Path::new(&out);
    match path.extension() {
        Some(ext) if ext == "png" => {}
        _ => return Err("output filename must end in .png".into()),
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }

    let (scene, light) = scene::studio_scene();
    let cam = make_camera(opt.width as f64 / opt.height as f64);
    let mut tri_count = 0;
    let mut sphere_count = 0;
    for (shape, _) in &scene.objects {
        match shape {
            Shape::Mesh(m) => tri_count += m.triangles.len(),
            Shape::Sphere(_) => sphere_count += 1,
        }
    }
    let light_samples = if opt.area_light { opt.light_samples } else { 1 };
    println!(
        "{}x{}, {} spp, {} light samples, aperture {}, focus {}, {} threads, seed {}",
        opt.width,
        opt.height,
        opt.spp,
        light_samples,
        opt.lens_radius,
        opt.focus_distance,
        opt.threads,
        opt.seed
    );

    let start = Instant::now();
    let film = render::render_sampled(&cam, &scene, &light, &opt)?;
    let render_time = start.elapsed().as_secs_f64();
    let start = Instant::now();
    film.save_png(&out).map_err(|e| e.to_string())?;
    let save_time = start.elapsed().as_secs_f64();
    save_info(path, &opt, tri_count, sphere_count, render_time, save_time)?;
    println!("Saved {out}; render {render_time:.3}s, PNG {save_time:.3}s");
    Ok(())
}

fn make_camera(aspect: f64) -> Camera {
    Camera::new(
        Vec3::new(6.0, 4.6, 10.0),
        Vec3::new(0.0, 0.75, -0.1),
        Vec3::new(0.0, 1.0, 0.0),
        32.0,
        aspect,
    )
}

fn save_info(
    path: &Path,
    opt: &Settings,
    tris: usize,
    spheres: usize,
    render_time: f64,
    save_time: f64,
) -> Result<(), String> {
    let light_samples = if opt.area_light { opt.light_samples } else { 1 };
    let info = format!(
        r#"{{
  "width": {}, "height": {}, "spp": {},
  "light_samples": {}, "area_light": {},
  "lens_radius": {}, "focus_distance": {}, "ray_bias": {},
  "threads": {}, "seed": {}, "triangles": {tris}, "spheres": {spheres},
  "render_seconds": {render_time:.6}, "png_save_seconds": {save_time:.6}
}}
"#,
        opt.width,
        opt.height,
        opt.spp,
        light_samples,
        opt.area_light,
        opt.lens_radius,
        opt.focus_distance,
        opt.ray_bias,
        opt.threads,
        opt.seed
    );
    std::fs::write(path.with_extension("json"), info).map_err(|e| e.to_string())
}

fn validate(s: &Settings) -> Result<(), String> {
    if s.width == 0 || s.height == 0 || s.threads == 0 {
        return Err("width, height and threads must be positive".into());
    }
    for count in [s.spp, s.light_samples] {
        let n = (count as f64).sqrt() as u32;
        if count == 0 || n * n != count {
            return Err("sample counts must be positive perfect squares".into());
        }
    }
    if !s.lens_radius.is_finite()
        || s.lens_radius < 0.0
        || !s.focus_distance.is_finite()
        || s.focus_distance <= 0.0
        || !s.ray_bias.is_finite()
        || s.ray_bias < 0.0
    {
        return Err("aperture and bias must be nonnegative; focus must be positive".into());
    }
    Ok(())
}

//make a motion turn ảounf the object
fn render_turntable(frames: u32) -> Result<(), String> {
    if frames == 0 {
        return Err("frame count must be positive".into());
    }

    let opt = Settings {
        width: 480,
        height: 320,
        spp: 16,
        light_samples: 4,
        lens_radius: 0.0,
        ..Settings::default()
    };

    let (scene, light) = scene::studio_scene();
    let target = Vec3::new(0.0, 0.75, -0.1);
    let eye = Vec3::new(6.0, 4.6, 10.0);
    let offset = eye - target;
    let aspect = opt.width as f64 / opt.height as f64;

    let out_dir = format!("video/turntable_{frames}");
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    for frame in 0..frames {
        let angle = std::f64::consts::TAU * frame as f64 / frames as f64;
        let c = angle.cos();
        let s = angle.sin();

        let from = target
            + Vec3::new(
                offset.x * c + offset.z * s,
                offset.y,
                -offset.x * s + offset.z * c,
            );

        let cam = Camera::new(from, target, Vec3::new(0.0, 1.0, 0.0), 32.0, aspect);

        let start = Instant::now();
        let film = render::render_sampled(&cam, &scene, &light, &opt)?;
        let out = format!("{out_dir}/frame_{frame:04}.png");
        film.save_png(&out).map_err(|e| e.to_string())?;

        println!(
            "{}/{}: {} ({:.2}s)",
            frame + 1,
            frames,
            out,
            start.elapsed().as_secs_f64()
        );
    }

    Ok(())
}
//.............

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_options() {
        for spp in [0, 2, 63, 4097] {
            let opt = Settings {
                spp,
                ..Settings::default()
            };
            assert!(validate(&opt).is_err());
        }
        for opt in [
            Settings {
                lens_radius: f64::NAN,
                ..Settings::default()
            },
            Settings {
                focus_distance: 0.0,
                ..Settings::default()
            },
            Settings {
                threads: 0,
                ..Settings::default()
            },
        ] {
            assert!(validate(&opt).is_err());
        }
        assert!(validate(&Settings::default()).is_ok());
    }
}
