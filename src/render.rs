use crate::camera::Camera;
use crate::film::Film;
use crate::ray::Ray;
use crate::sampling::{jittered_sample, sample_unit_disk, PixelSampler};
use crate::scene::{Light, Material, RectLight, Scene, Shape};
use crate::triangle::Hit;
use crate::vec3::Vec3;
use rand::Rng;
use rayon::prelude::*;
//Setting all render option 
//Default value shippinh 
#[derive(Clone, Copy)]
pub struct Settings {
    pub width: u32,
    pub height: u32,
    pub spp: u32,
    pub light_samples: u32,
    pub area_light: bool,
    pub lens_radius: f64,
    pub focus_distance: f64,
    pub ray_bias: f64,
    pub seed: u64,
    pub threads: usize,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            width: 960,
            height: 640,
            spp: 64,
            light_samples: 16,
            area_light: true,
            lens_radius: 0.18,
            focus_distance: 12.3,
            ray_bias: 1e-4,
            seed: 116,
            threads: std::thread::available_parallelism().map_or(1, |n| n.get()),
        }
    }
}


// convert between sRGB and linear color
// Convert between sRGB (how image files store color) and linear light.

fn to_linear(color: [u8; 3]) -> Vec3 {
    let convert = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Vec3::new(convert(color[0]), convert(color[1]), convert(color[2]))

}
// Lighting math (adding/scaling light) is only physically correct in linear space,
// so colors are linearized before shading and results are re-encoded with gamma

fn to_pixel(color: Vec3) -> [u8; 3] {
    let convert = |c: f64| {
        let c = c.clamp(0.0, 1.0);
        let c = if c <= 0.0031308 {
            c * 12.92
            //Apply Rcb formula 
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (c * 255.0 + 0.5) as u8
    };
    //Apply to all funtion 
    [convert(color.x), convert(color.y), convert(color.z)]
}


// touch and basic color

fn trace(ray: &Ray, scene: &Scene, flat: bool) -> Vec3 {
    let Some((hit, shape, material)) = scene.hit(ray, 1e-5, f64::MAX) else {
        return to_linear(scene.background_at(ray));
    };

    //if color matchh have texture at u an dv otherwise get h4e materoal color
    let color = match (shape, &material.texture) {
        (Shape::Sphere(sphere), Some(texture)) => {
            let (u, v) = sphere.uv_at(hit.point);
            texture.sample(u, v)
        }
        _ => material.color,
    };
    let base = to_linear(color);
    if flat {
        return base;
    }
    let mut color = base * scene.ambient;
    let view = -ray.dir.unit();
    for light in &scene.lights {
        let offset = light.position - hit.point;
        let direction = offset.unit();
        let diffuse = hit.normal.dot(direction).max(0.0);
        if diffuse <= 0.0 {
            continue;
        }
        // Vase terminator fix.
        let terminator =
            material.trust_shading_normal && hit.geometric_normal.dot(direction) <= 0.0;
        if !terminator {
            let origin = hit.point + hit.geometric_normal * 1e-4;
            let to_light = light.position - origin;
            let shadow = Ray::new(origin, to_light.unit());
            if scene.occluded(&shadow, to_light.length() - 1e-4) {
                continue;
            }
        }
        let halfway = direction + view;
        //Use blin phon to calculate if H =0 so is - 
        let specular = if halfway.length() > 1e-12 {
            material.specular
                * hit
                    .normal
                    .dot(halfway.unit())
                    .max(0.0)
                    .powf(material.shininess)
        } else {
            0.0
        };
        let amount = light.intensity;
        color = color
        // use formula to calculate the light from each light source
            + Vec3::new(
                (base.x * diffuse + specular) * light.color.x * amount,
                (base.y * diffuse + specular) * light.color.y * amount,
                (base.z * diffuse + specular) * light.color.z * amount,
            );
    }
    color // give back the color after all light calculation
}

pub fn render(
    cam: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    samples: u32,
    flat: bool,
) -> Film {
    let mut pixels = vec![[0; 3]; width as usize * height as usize];
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let rows_per_thread = (height as usize).div_ceil(threads);
    std::thread::scope(|scope| {
        for (part, chunk) in pixels
            .chunks_mut(rows_per_thread * width as usize)
            .enumerate()
        {
            scope.spawn(move || {
                for (i, pixel) in chunk.iter_mut().enumerate() {
                    let x = i % width as usize;
                    let y = part * rows_per_thread + i / width as usize;
                    let mut color = Vec3::new(0.0, 0.0, 0.0);
                    for sy in 0..samples {
                        for sx in 0..samples {
                            let s = (x as f64 + (sx as f64 + 0.5) / samples as f64) / width as f64;
                            let t = 1.0
                                - (y as f64 + (sy as f64 + 0.5) / samples as f64) / height as f64;
                            color = color + trace(&cam.get_ray(s, t), scene, flat);
                        }
                    }
                    *pixel = to_pixel(color / (samples * samples) as f64);
                }
            });
        }
    });
    let mut film = Film::new(width, height);
    for (i, color) in pixels.into_iter().enumerate() {
        film.set_pixel(i as u32 % width, i as u32 / width, color);
    }
    film
}

pub fn offset_ray_origin(hit: &Hit, outgoing: Vec3, bias: f64) -> Vec3 {
    let sign = if hit.geometric_normal.dot(outgoing) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    hit.point + hit.geometric_normal * (bias * sign)
}

// direct_light computes the light one point light adds to a hit.
fn direct_light(
    hit: &Hit, //điểm chạm
    material: &Material,
    base: Vec3,
    view: Vec3,
    light: &Light,
    scene: &Scene,
    bias: f64,
) -> Vec3 {
    let offset = light.position - hit.point; // from hit point to light position
    let direction = offset.unit();
    let diffuse = hit.normal.dot(direction).max(0.0);

    // If the light is behind the surface or the surface is facing away from the light, return black. 
    if diffuse == 0.0 || hit.geometric_normal.dot(direction) <= 0.0 {
        return Vec3::new(0.0, 0.0, 0.0);
    }
    let origin = offset_ray_origin(hit, direction, bias);
    let to_light = light.position - origin;
    let shadow = Ray::new(origin, to_light.unit());
    if scene
        .objects
        .iter()
        .any(|(shape, _)| shape.hit(&shadow, 0.0, to_light.length() - bias).is_some())
    {
        return Vec3::new(0.0, 0.0, 0.0);
    }
    // Compute the halfway vector between the light direction and the view direction for specular reflection calculations.
    let halfway = (direction + view).unit();
    let specular = material.specular * hit.normal.dot(halfway).max(0.0).powf(material.shininess); // Blin_Phone ks max shines
    let amount = light.intensity;
    Vec3::new(
        (base.x * diffuse + specular) * light.color.x * amount,
        (base.y * diffuse + specular) * light.color.y * amount,
        (base.z * diffuse + specular) * light.color.z * amount,
    )
}


// trace returns the color seen along one camera ray in the final renderer
fn trace_sampled(
    ray: &Ray,
    scene: &Scene,
    light: &RectLight,
    opt: &Settings,
    rng: &mut PixelSampler,
) -> Vec3 {
    let Some((hit, _, material)) = scene.hit(ray, 1e-6, f64::MAX) else {
        return to_linear(scene.background);
    };
    let base = to_linear(material.color);
    let view = -ray.dir;
    let mut color = base * scene.ambient;
    for fill in &scene.lights {
        color = color + direct_light(&hit, material, base, view, fill, scene, opt.ray_bias);
    }
    let count = if opt.area_light { opt.light_samples } else { 1 };
    let grid = (count as f64).sqrt() as u32;
    let mut key = Vec3::new(0.0, 0.0, 0.0);
    for sample in 0..count {
        let position = if opt.area_light {
            let (u, v) = jittered_sample(sample, grid, &mut rng.light);
            light.sample_rectangle(u, v)
        } else {
            light.center
        };
        key = key
            + direct_light(
                &hit,
                material,
                base,
                view,
                &Light {
                    position,
                    color: light.color,
                    intensity: light.intensity,
                },
                scene,
                opt.ray_bias,
            );
    }
    color + key / count as f64
}

pub fn render_sampled(
    cam: &Camera,
    scene: &Scene,
    light: &RectLight,
    opt: &Settings,
) -> Result<Film, String> {
    let width = opt.width;
    let height = opt.height;
    let samples = opt.spp;
    let grid = (samples as f64).sqrt() as u32;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(opt.threads)
        .build()
        .map_err(|e| e.to_string())?;
    let mut pixels = vec![[0; 3]; width as usize * height as usize];
    pool.install(|| {
        pixels
            .par_chunks_mut(width as usize)
            .enumerate()
            .for_each(|(y, row)| {
                for (x, pixel) in row.iter_mut().enumerate() {
                    let mut rng = PixelSampler::new(opt.seed, y as u64 * width as u64 + x as u64);
                    let mut color = Vec3::new(0.0, 0.0, 0.0);
                    let mut lens_sample = rng.lens.gen_range(0..samples);

                    // I loop over jittered light samples, to sample the whole light. For each sample, direct_light at line 174 computes the diffuse light and specular light from that sample. The result is averaged over all samples to get the final color for that pixel.
                    // The lens_sample variable is used to sample the lens for depth of field effects. It is incremented for each pixel, and wraps around when it reaches the number of samples. The jittered_sample function is used to generate random offsets for both the pixel and the lens, to create a more realistic sampling pattern.
                    for sample in 0..samples {
                        let (dx, dy) = if samples == 1 {
                            (0.5, 0.5)
                        } else {
                            jittered_sample(sample, grid, &mut rng.pixel)
                        };
                        let (lens_u, lens_v) = jittered_sample(lens_sample, grid, &mut rng.lens);
                        lens_sample += 1;
                        if lens_sample == samples {
                            lens_sample = 0;
                        }
                        let disk = sample_unit_disk(lens_u, lens_v);
                        let s = (x as f64 + dx) / width as f64;
                        let t = 1.0 - (y as f64 + dy) / height as f64;
                        let ray =
                            cam.thin_lens_ray(s, t, disk, opt.lens_radius, opt.focus_distance);
                            //average sample so a point that sees only part of the light gets a soft shadow. 
                            //n the left, a point light gives hard edges. On the right is my area light, with soft shadows.
                        color = color + trace_sampled(&ray, scene, light, opt, &mut rng);
                    }
                    *pixel = to_pixel(color / samples as f64);
                }
            });
    });
    let mut film = Film::new(width, height);
    for (i, pixel) in pixels.into_iter().enumerate() {
        film.set_pixel(i as u32 % width, i as u32 / width, pixel);
    }
    Ok(film)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Material;
    use crate::sphere::Sphere;

    #[test]
    fn nearest_sphere() {
        let near = Sphere::new(Vec3::new(0.0, 0.0, -3.0), 1.0, [255, 0, 0]);
        let far = Sphere::new(Vec3::new(0.0, 0.0, -6.0), 1.0, [0, 0, 255]);
        for spheres in [[near, far], [far, near]] {
            let mut scene = Scene::new();
            for sphere in spheres {
                let material = Material::new(sphere.color, 0.0, 1.0);
                scene.objects.push((Shape::Sphere(sphere), material));
            }
            let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
            assert_eq!(to_pixel(trace(&ray, &scene, true)), near.color);
        }
    }

    #[test]
    fn shadow_range() {
        let mut scene = Scene::new();
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let material = Material::new([255, 255, 255], 0.0, 1.0);
        scene.objects.push((
            Shape::Sphere(Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, material.color)),
            material,
        ));
        assert!(!scene.occluded(&ray, 3.0));
        assert!(scene.occluded(&ray, 6.0));
    }

    #[test]
    fn vase_terminator() {
        use crate::polymesh::PolyMesh;
        use crate::scene::Light;
        use crate::triangle::Triangle;

        let mut scene = Scene::new();
        scene.ambient = 0.0;
        scene.lights = vec![Light {
            position: Vec3::new(3.0, 0.0, -2.0),
            color: Vec3::new(1.0, 1.0, 1.0),
            intensity: 1.0,
        }];
        let mesh = PolyMesh::new(
            vec![
                Vec3::new(-2.0, -2.0, 0.0),
                Vec3::new(2.0, -2.0, 0.0),
                Vec3::new(0.0, 2.0, 0.0),
            ],
            vec![Vec3::new(1.0, 0.0, 0.2).unit()],
            vec![Triangle::new([0, 1, 2], [0; 3])],
        );
        scene.add_mesh(mesh, Material::new([150, 150, 150], 0.0, 1.0));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, -1.0));
        assert_eq!(trace(&ray, &scene, false), Vec3::new(0.0, 0.0, 0.0));
        scene.objects[0].1.trust_shading_normal = true;
        assert!(trace(&ray, &scene, false).x > 0.0);
        scene.lights[0].position = Vec3::new(-3.0, 0.0, -2.0);
        assert_eq!(trace(&ray, &scene, false), Vec3::new(0.0, 0.0, 0.0));
        scene.lights[0].position = Vec3::new(3.0, 0.0, 2.0);
        assert!(trace(&ray, &scene, false).x > 0.0);
        let blocker = Sphere::new(Vec3::new(1.5, 0.0, 1.0), 0.3, [0, 0, 0]);
        scene
            .objects
            .push((Shape::Sphere(blocker), Material::new([0, 0, 0], 0.0, 1.0)));
        assert_eq!(trace(&ray, &scene, false), Vec3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn shadow_distance() {
        let mut scene = Scene::new();
        let material = Material::new([200; 3], 0.0, 1.0);
        scene.objects.push((
            crate::scene::Shape::Sphere(Sphere::new(Vec3::new(0.0, 0.0, 5.0), 0.5, [0; 3])),
            Material::new([0; 3], 0.0, 1.0),
        ));
        let hit = Hit {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            geometric_normal: Vec3::new(0.0, 0.0, 1.0),
            beta: 0.0,
            gamma: 0.0,
            tri: None,
        };
        let light = Light {
            position: Vec3::new(0.0, 0.0, 3.0),
            color: Vec3::new(1.0, 1.0, 1.0),
            intensity: 1.0,
        };
        let contribution = |scene: &Scene| {
            direct_light(
                &hit,
                &material,
                to_linear(material.color),
                hit.normal,
                &light,
                scene,
                1e-4,
            )
        };
        assert!(contribution(&scene).x > 0.0);
        if let crate::scene::Shape::Sphere(sphere) = &mut scene.objects[0].0 {
            sphere.center.z = 1.5;
        }
        assert_eq!(contribution(&scene), Vec3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn thread_repeatability() {
        let (scene, light) = crate::scene::studio_scene();
        let camera = crate::make_camera(1.5);
        let mut s = Settings {
            width: 24,
            height: 16,
            spp: 4,
            light_samples: 4,
            threads: 1,
            ..Settings::default()
        };
        let a = render_sampled(&camera, &scene, &light, &s).unwrap();
        s.threads = 3;
        let b = render_sampled(&camera, &scene, &light, &s).unwrap();
        for y in 0..s.height {
            for x in 0..s.width {
                assert_eq!(a.get_pixel(x, y), b.get_pixel(x, y));
            }
        }
    }

    #[test]
    fn shadow_bias() {
        let shape =
            crate::scene::Shape::Sphere(Sphere::new(Vec3::new(0.0, 0.0, 0.0), 1.0, [255; 3]));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 3.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = shape.hit(&ray, 0.0, 10.0).unwrap();
        let direction = Vec3::new(0.4, 0.0, 1.0).unit();
        let shadow = Ray::new(offset_ray_origin(&hit, direction, 1e-4), direction);
        assert!(shape.hit(&shadow, 0.0, 10.0).is_none());
    }
}
