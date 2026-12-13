use crate::ray::Ray;
use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub geometric_normal: Vec3,
    pub beta: f64,
    pub gamma: f64,
    pub tri: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub vertices: [usize; 3],
    pub normals: [usize; 3],
}

impl Triangle {
    pub fn new(vertices: [usize; 3], normals: [usize; 3]) -> Self {
        Self { vertices, normals }
    }

    // Möller-Trumbore
    pub fn hit(
        &self,
        ray: &Ray,
        vertices: &[Vec3],
        tmin: f64,
        tmax: f64,
    ) -> Option<(f64, f64, f64)> {
        let a = vertices[self.vertices[0]];
        let e1 = vertices[self.vertices[1]] - a;
        let e2 = vertices[self.vertices[2]] - a;
        let p = ray.dir.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-8 {
            return None;
        }
        let inv_det = 1.0 / det;
        let s = ray.origin - a;
        let beta = s.dot(p) * inv_det;
        if beta < -1e-9 || beta > 1.0 + 1e-9 {
            return None;
        }
        let q = s.cross(e1);
        let gamma = ray.dir.dot(q) * inv_det;
        if gamma < -1e-9 || beta + gamma > 1.0 + 1e-9 {
            return None;
        }
        let t = e2.dot(q) * inv_det;
        if t <= tmin || t >= tmax {
            return None;
        }
        Some((t, beta, gamma))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri_verts() -> [Vec3; 3] {
        [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ]
    }

    #[test]
    fn basic_hit() {
        let tri = Triangle::new([0, 1, 2], [0, 1, 2]);
        let ray = Ray::new(Vec3::new(0.25, 0.25, 2.0), Vec3::new(0.0, 0.0, -2.0));
        let (t, beta, gamma) = tri.hit(&ray, &tri_verts(), 0.0, 10.0).unwrap();
        assert!((t - 1.0).abs() < 1e-9);
        assert!((beta - 0.25).abs() < 1e-9);
        assert!((gamma - 0.25).abs() < 1e-9);
    }

    #[test]
    fn skewed_and_flipped() {
        let verts = [
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(2.0, 1.0, 4.0),
            Vec3::new(0.0, 4.0, 4.0),
        ];
        let point = verts[0] * 0.5 + verts[1] * 0.2 + verts[2] * 0.3;
        let n = (verts[1] - verts[0]).cross(verts[2] - verts[0]).unit();
        let ray = Ray::new(point + n * 3.0, -n * 2.0);

        let (t, beta, gamma) = Triangle::new([0, 1, 2], [0; 3])
            .hit(&ray, &verts, 0.0, 10.0)
            .unwrap();
        assert!((t - 1.5).abs() < 1e-9);
        assert!((beta - 0.2).abs() < 1e-9);
        assert!((gamma - 0.3).abs() < 1e-9);

        // Reversed winding.
        let (t, beta, gamma) = Triangle::new([0, 2, 1], [0; 3])
            .hit(&ray, &verts, 0.0, 10.0)
            .unwrap();
        assert!((t - 1.5).abs() < 1e-9);
        assert!((beta - 0.3).abs() < 1e-9);
        assert!((gamma - 0.2).abs() < 1e-9);
    }

    #[test]
    fn misses_and_interval() {
        let tri = Triangle::new([0, 1, 2], [0, 0, 0]);
        let verts = tri_verts();
        let ray = |x, y| Ray::new(Vec3::new(x, y, 1.0), Vec3::new(0.0, 0.0, -1.0));

        assert!(tri.hit(&ray(0.0, 0.0), &verts, 0.0, 2.0).is_some());
        assert!(tri.hit(&ray(0.5, 0.5), &verts, 0.0, 2.0).is_some());
        assert!(tri.hit(&ray(0.8, 0.8), &verts, 0.0, 2.0).is_none());
        assert!(tri.hit(&ray(0.2, 0.2), &verts, 0.0, 0.9).is_none());
        assert!(tri.hit(&ray(0.2, 0.2), &verts, 1.1, 3.0).is_none());

        let parallel = Ray::new(Vec3::new(0.2, 0.2, 1.0), Vec3::new(1.0, 0.0, 0.0));
        assert!(tri.hit(&parallel, &verts, 0.0, 10.0).is_none());
        let zero = Ray::new(Vec3::new(0.2, 0.2, 1.0), Vec3::new(0.0, 0.0, 0.0));
        assert!(tri.hit(&zero, &verts, 0.0, 10.0).is_none());

        let deg = Triangle::new([0, 0, 1], [0, 0, 0]);
        assert!(deg.hit(&ray(0.2, 0.2), &verts, 0.0, 2.0).is_none());
    }
}
