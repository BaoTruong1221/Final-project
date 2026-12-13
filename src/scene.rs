use crate::camera::Camera;
use crate::obj::read_obj;
use crate::polymesh::PolyMesh;
use crate::ray::Ray;
use crate::sphere::Sphere;
use crate::texture::Texture;
use crate::triangle::{Hit, Triangle};
use crate::vec3::Vec3;

pub struct Material {
    pub color: [u8; 3],
    pub texture: Option<Texture>,
    pub specular: f64,
    pub shininess: f64,
    pub trust_shading_normal: bool,
}

impl Material {
    pub fn new(color: [u8; 3], specular: f64, shininess: f64) -> Material {
        Material {
            color,
            texture: None,
            specular,
            shininess,
            trust_shading_normal: false,
        }
    }
}

pub struct Light {
    pub position: Vec3,
    pub color: Vec3,
    pub intensity: f64,
}

pub struct RectLight {
    pub center: Vec3,
    pub edge_u: Vec3,
    pub edge_v: Vec3,
    pub color: Vec3,
    pub intensity: f64,
}

impl RectLight {
    pub fn sample_rectangle(&self, u: f64, v: f64) -> Vec3 {
        self.center + self.edge_u * (u - 0.5) + self.edge_v * (v - 0.5)
    }
}

pub enum Shape {
    Sphere(Sphere),
    Mesh(PolyMesh),
}

impl Shape {
    pub fn hit(&self, ray: &Ray, tmin: f64, tmax: f64) -> Option<Hit> {
        match self {
            Shape::Mesh(mesh) => mesh.hit(ray, tmin, tmax),
            Shape::Sphere(sphere) => sphere.hit(ray, tmin, tmax).map(|t| {
                let point = ray.at(t);
                let outward = (point - sphere.center).unit();
                // Interior hit.
                let normal = if outward.dot(ray.dir) > 0.0 {
                    -outward
                } else {
                    outward
                };
                Hit {
                    t,
                    point,
                    normal,
                    geometric_normal: normal,
                    beta: 0.0,
                    gamma: 0.0,
                    tri: None,
                }
            }),
        }
    }
}

pub struct Scene {
    pub objects: Vec<(Shape, Material)>,
    stars: Vec<Sphere>,
    pub lights: Vec<Light>,
    pub background: [u8; 3],
    pub ambient: f64,
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            objects: Vec::new(),
            stars: Vec::new(),
            lights: vec![
                // Warm key.
                Light {
                    position: Vec3::new(-3.5, 6.0, 4.0),
                    color: Vec3::new(1.0, 0.91, 0.78),
                    intensity: 0.85,
                },
                // Cool fill.
                Light {
                    position: Vec3::new(4.0, 3.8, 2.0),
                    color: Vec3::new(0.72, 0.83, 1.0),
                    intensity: 0.35,
                },
                // Back rim.
                Light {
                    position: Vec3::new(0.5, 5.0, -3.0),
                    color: Vec3::new(1.0, 0.95, 0.85),
                    intensity: 0.5,
                },
            ],
            background: [103, 100, 106],
            ambient: 0.12,
        }
    }

    pub fn hit(&self, ray: &Ray, tmin: f64, tmax: f64) -> Option<(Hit, &Shape, &Material)> {
        let mut closest = tmax;
        let mut result = None;
        for (shape, material) in &self.objects {
            if let Some(hit) = shape.hit(ray, tmin, closest) {
                closest = hit.t;
                result = Some((hit, shape, material));
            }
        }
        result
    }

    pub fn background_at(&self, ray: &Ray) -> [u8; 3] {
        let mut closest = f64::MAX;
        let mut color = self.background;
        for star in &self.stars {
            if let Some(t) = star.hit(ray, 1e-5, closest) {
                closest = t;
                color = star.color;
            }
        }
        color
    }

    pub fn occluded(&self, ray: &Ray, distance: f64) -> bool {
        self.objects
            .iter()
            .any(|(shape, _)| shape.hit(ray, 1e-5, distance).is_some())
    }

    pub fn add_mesh(&mut self, mesh: PolyMesh, material: Material) {
        self.objects.push((Shape::Mesh(mesh), material));
    }
}

pub fn earth_scene(texture: Texture, cam: &Camera) -> Scene {
    let mut scene = Scene::new();
    scene.background = [0, 0, 0];
    scene.ambient = 0.07;
    scene.lights = vec![Light {
        position: Vec3::new(-4.5, 3.1, 3.4),
        color: Vec3::new(1.0, 0.98, 0.95),
        intensity: 1.22,
    }];

    let mut earth = Material::new([255, 255, 255], 0.025, 55.0);
    earth.texture = Some(texture);
    scene.objects.push((
        Shape::Sphere(Sphere::new(Vec3::new(0.0, 0.0, 0.0), 2.0, earth.color)),
        earth,
    ));

    // Fixed starfield behind the planet.
    let mut seed = 45u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f64 / (u32::MAX as f64 + 1.0)
    };
    for _ in 0..340 {
        let center = cam.get_ray(random(), random()).at(55.0);
        let bright = random().powi(3);
        let radius = 0.018 + bright * 0.068;
        let gray = (135.0 + bright * 120.0) as u8;
        let color = match (random() * 4.0) as u32 {
            0 => [gray.saturating_sub(30), gray.saturating_sub(15), gray],
            1 => [gray, gray.saturating_sub(11), gray.saturating_sub(30)],
            _ => [gray; 3],
        };
        scene.stars.push(Sphere::new(center, radius, color));
    }
    scene
}

pub fn flat_mesh(vertices: Vec<Vec3>, faces: &[[usize; 3]]) -> PolyMesh {
    let mut normals = Vec::new();
    let mut triangles = Vec::new();
    for face in faces {
        let n = (vertices[face[1]] - vertices[face[0]])
            .cross(vertices[face[2]] - vertices[face[0]])
            .unit();
        let ni = normals.len();
        normals.push(n);
        triangles.push(Triangle::new(*face, [ni; 3]));
    }
    PolyMesh::new(vertices, normals, triangles)
}

fn floor(scene: &mut Scene) {
    let mesh = flat_mesh(
        vec![
            Vec3::new(-12.0, 0.0, -12.0),
            Vec3::new(-12.0, 0.0, 12.0),
            Vec3::new(12.0, 0.0, 12.0),
            Vec3::new(12.0, 0.0, -12.0),
        ],
        &[[0, 1, 2], [0, 2, 3]],
    );
    scene.add_mesh(mesh, Material::new([151, 143, 133], 0.03, 20.0));
}

pub fn mesh_tests() -> Scene {
    let mut scene = Scene::new();
    floor(&mut scene);

    // Pyramid.
    let pyramid = flat_mesh(
        vec![
            Vec3::new(-2.7, 0.02, 1.0),
            Vec3::new(-0.7, 0.02, 1.0),
            Vec3::new(-0.7, 0.02, -1.0),
            Vec3::new(-2.7, 0.02, -1.0),
            Vec3::new(-1.7, 2.4, 0.0),
        ],
        &[
            [0, 1, 4],
            [1, 2, 4],
            [2, 3, 4],
            [3, 0, 4],
            [0, 3, 2],
            [0, 2, 1],
        ],
    );
    scene.add_mesh(pyramid, Material::new([196, 141, 81], 0.12, 50.0));

    // Curved panel with shared vertex normals.
    let vertices = vec![
        Vec3::new(0.7, 0.05, -0.4),
        Vec3::new(1.7, 0.05, 0.0),
        Vec3::new(2.7, 0.05, -0.4),
        Vec3::new(0.7, 1.2, -0.4),
        Vec3::new(1.7, 1.2, 0.0),
        Vec3::new(2.7, 1.2, -0.4),
        Vec3::new(0.7, 2.35, -0.4),
        Vec3::new(1.7, 2.35, 0.0),
        Vec3::new(2.7, 2.35, -0.4),
    ];
    let normals = vec![
        Vec3::new(-0.8, 0.0, 1.0).unit(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.8, 0.0, 1.0).unit(),
    ];
    let faces = [
        [0, 1, 4],
        [0, 4, 3],
        [1, 2, 5],
        [1, 5, 4],
        [3, 4, 7],
        [3, 7, 6],
        [4, 5, 8],
        [4, 8, 7],
    ];
    let triangles = faces
        .iter()
        .map(|v| Triangle::new(*v, v.map(|i| i % 3)))
        .collect();
    scene.add_mesh(
        PolyMesh::new(vertices, normals, triangles),
        Material::new([55, 130, 151], 0.3, 30.0),
    );
    scene
}

pub fn vase_scene() -> Result<Scene, String> {
    let mut scene = Scene::new();
    let mut ceramic = Material::new([226, 222, 202], 0.4, 90.0);
    ceramic.trust_shading_normal = true; // Smooth vase normals.
    for (file, material) in [
        ("vase.obj", ceramic),
        ("table.obj", Material::new([169, 145, 112], 0.07, 30.0)),
        ("backdrop.obj", Material::new([112, 108, 116], 0.0, 10.0)),
    ] {
        scene.add_mesh(read_obj(format!("assets/{file}"))?, material);
    }
    Ok(scene)
}

pub fn imported_scene(path: &str) -> Result<Scene, String> {
    let mut scene = Scene::new();
    let mut mesh = read_obj(path)?;
    mesh.fit(2.8, Vec3::new(0.0, 0.02, 0.0));
    floor(&mut scene);
    scene.add_mesh(mesh, Material::new([193, 124, 74], 0.08, 30.0));
    Ok(scene)
}

pub fn spheres() -> Scene {
    let mut scene = Scene::new();
    scene.background = [23, 29, 43];
    for sphere in [
        Sphere::new(Vec3::new(-0.75, -0.3, 1.0), 0.9, [230, 66, 72]),
        Sphere::new(Vec3::new(0.8, 0.0, -0.55), 1.0, [45, 194, 123]),
        Sphere::new(Vec3::new(-0.4, 0.65, -2.3), 0.85, [64, 126, 235]),
    ] {
        let color = sphere.color;
        scene
            .objects
            .push((Shape::Sphere(sphere), Material::new(color, 0.0, 1.0)));
    }
    scene
}

pub fn studio_scene() -> (Scene, RectLight) {
    let mut scene = Scene::new();
    scene.background = [30, 39, 51];
    scene.ambient = 0.15;
    scene.lights.clear();

    let floor = flat_mesh(
        vec![
            Vec3::new(-200.0, 0.0, -200.0),
            Vec3::new(-200.0, 0.0, 200.0),
            Vec3::new(200.0, 0.0, 200.0),
            Vec3::new(200.0, 0.0, -200.0),
        ],
        &[[0, 1, 2], [0, 2, 3]],
    );
    scene.add_mesh(floor, Material::new([190, 187, 180], 0.02, 40.0));

    for (center, radius, color) in [
        (Vec3::new(-1.9, 0.9, 2.4), 0.9, [207, 74, 51]),
        (Vec3::new(0.0, 1.15, 0.0), 1.15, [39, 143, 146]),
        (Vec3::new(1.65, 0.85, -2.9), 0.85, [63, 92, 177]),
        (Vec3::new(-2.6, 0.52, -1.7), 0.52, [221, 180, 74]),
    ] {
        scene.objects.push((
            Shape::Sphere(Sphere::new(center, radius, color)),
            Material::new(color, 0.24, 80.0),
        ));
    }

    let center = Vec3::new(2.1, 0.0, 1.25);
    let mut vertices = vec![
        center + Vec3::new(0.0, 1.85, 0.0),
        center + Vec3::new(0.0, 0.0, 0.0),
    ];
    for i in 0..8 {
        let a = i as f64 * std::f64::consts::TAU / 8.0;
        vertices.push(center + Vec3::new(0.73 * a.cos(), 0.7, 0.73 * a.sin()));
    }
    let mut faces = Vec::new();
    for i in 0..8 {
        let next = 2 + (i + 1) % 8;
        faces.push([0, 2 + i, next]);
        faces.push([1, next, 2 + i]);
    }
    scene.add_mesh(
        flat_mesh(vertices, &faces),
        Material::new([195, 150, 76], 0.14, 50.0),
    );

    let light = RectLight {
        center: Vec3::new(-3.5, 7.0, 4.5),
        edge_u: Vec3::new(4.0, 0.0, 0.0),
        edge_v: Vec3::new(0.0, 0.0, 3.0),
        color: Vec3::new(1.0, 0.91, 0.78),
        intensity: 0.95,
    };
    (scene, light)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_samples() {
        let (_, light) = studio_scene();
        assert_eq!(light.sample_rectangle(0.5, 0.5), light.center);
        assert_eq!(
            light.sample_rectangle(0.0, 1.0),
            light.center - light.edge_u * 0.5 + light.edge_v * 0.5
        );
    }
}
