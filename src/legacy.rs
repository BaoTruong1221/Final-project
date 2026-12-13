use crate::camera::Camera;
use crate::scene::Shape;
use crate::texture::Texture;
use crate::vec3::Vec3;
use crate::{render, scene};
use std::time::Instant;

pub fn run(args: Vec<String>) -> Result<(), String> {
    let mut mode = "earth".to_string();
    let mut model = "assets/fox.obj".to_string();
    let mut texture_path = None;
    let mut width = 1280;
    let mut height = 960;
    let mut samples = 2;
    let mut out = "images".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                println!(
                    "usage: cargo run --release -- [--scene earth|vase|tests|obj|stage1]
    [--texture FILE (earth only)] [--obj FILE]
    [--width N] [--height N] [--samples N] [--out DIR]
samples is the grid size (2 = 4 rays per pixel)"
                );
                return Ok(());
            }
            flag => {
                let value = args
                    .get(i + 1)
                    .ok_or_else(|| format!("missing value for {flag}"))?;
                match flag {
                    "--scene" => mode = value.clone(),
                    "--texture" => texture_path = Some(value.as_str()),
                    "--obj" => {
                        model = value.clone();
                        mode = "obj".into();
                    }
                    "--width" => width = value.parse().map_err(|_| "bad width")?,
                    "--height" => height = value.parse().map_err(|_| "bad height")?,
                    "--samples" => samples = value.parse().map_err(|_| "bad samples")?,
                    "--out" => out = value.clone(),
                    _ => return Err(format!("unknown flag {flag}")),
                }
                i += 2;
            }
        }
    }
    if width == 0 || height == 0 || samples == 0 || samples > 8 {
        return Err("width/height must be > 0, samples 1-8".into());
    }
    if texture_path.is_some() && mode != "earth" {
        return Err("--texture only works with the earth scene".into());
    }

    let aspect = width as f64 / height as f64;
    let (scene, target, views, flat) = match mode.as_str() {
        "earth" => {
            let eye = Vec3::new(-2.85, 1.65, 7.4);
            let target = Vec3::new(0.32, 0.0, 0.1);
            let cam = make_camera(eye, target, aspect, false);
            let texture = Texture::load(texture_path.unwrap_or("assets/earth-map.jpg"))?;
            (
                scene::earth_scene(texture, &cam),
                target,
                vec![("earth.png", eye)],
                false,
            )
        }
        "vase" => (
            scene::vase_scene()?,
            Vec3::new(0.0, 1.75, 0.0),
            vec![
                ("view_01_front.png", Vec3::new(0.0, 2.75, 8.2)),
                ("view_02_left.png", Vec3::new(-5.6, 3.0, 6.3)),
                ("view_03_high.png", Vec3::new(4.9, 5.3, 6.3)),
            ],
            false,
        ),
        "tests" => (
            scene::mesh_tests(),
            Vec3::new(0.0, 1.1, 0.0),
            vec![("mesh_tests.png", Vec3::new(1.0, 3.5, 8.0))],
            false,
        ),
        "obj" => (
            scene::imported_scene(&model)?,
            Vec3::new(0.0, 1.2, 0.0),
            vec![("imported_obj.png", Vec3::new(4.8, 3.1, 6.2))],
            false,
        ),
        "stage1" => (
            scene::spheres(),
            Vec3::new(0.0, 0.25, -0.5),
            vec![("stage1_front.png", Vec3::new(0.0, 1.0, 7.0))],
            true,
        ),
        _ => return Err(format!("unknown scene '{mode}'")),
    };

    let tri_count: usize = scene
        .objects
        .iter()
        .map(|(shape, _)| match shape {
            Shape::Mesh(m) => m.triangles.len(),
            _ => 0,
        })
        .sum();
    println!(
        "{mode}: {tri_count} tris, {width}x{height}, {} spp",
        samples * samples
    );

    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    for (name, eye) in views {
        let start = Instant::now();
        let cam = make_camera(eye, target, aspect, flat);
        let film = render::render(&cam, &scene, width, height, samples, flat);
        let path = format!("{out}/{name}");
        film.save_png(&path).map_err(|e| e.to_string())?;
        println!("  {path} ({:.1}s)", start.elapsed().as_secs_f64());
    }
    Ok(())
}

fn make_camera(eye: Vec3, target: Vec3, aspect: f64, flat: bool) -> Camera {
    Camera::new(
        eye,
        target,
        Vec3::new(0.0, 1.0, 0.0),
        if flat { 40.0 } else { 35.0 },
        aspect,
    )
}
