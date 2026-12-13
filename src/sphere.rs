use std::f64::consts::{PI, TAU};

use crate::ray::Ray;
use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub color: [u8; 3],
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64, color: [u8; 3]) -> Sphere {
        Sphere {
            center,
            radius,
            color,
        }
    }

    pub fn uv_at(&self, point: Vec3) -> (f64, f64) {
        let n = (point - self.center).unit();
        // East points right when viewed from +z.
        let longitude = n.x.atan2(n.z);
        let u = (0.5 + longitude / TAU).rem_euclid(1.0);
        // Row 0 is north.
        let v = n.y.clamp(-1.0, 1.0).acos() / PI;
        (u, v)
    }

    pub fn hit(&self, ray: &Ray, tmin: f64, tmax: f64) -> Option<f64> {
        let oc = ray.origin - self.center;
        let a = ray.dir.dot(ray.dir);
        let b = oc.dot(ray.dir);
        let c = oc.dot(oc) - self.radius * self.radius;
        let disc = b * b - a * c;
        if disc < 0.0 {
            return None;
        }
        let sq = disc.sqrt();
        let t1 = (-b - sq) / a;
        if t1 > tmin && t1 < tmax {
            return Some(t1);
        }
        let t2 = (-b + sq) / a;
        if t2 > tmin && t2 < tmax {
            return Some(t2);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earth_uv_directions() {
        let center = Vec3::new(2.0, 3.0, 4.0);
        let sphere = Sphere::new(center, 2.0, [255; 3]);
        for (offset, u, v) in [
            (Vec3::new(0.0, 0.0, 2.0), 0.5, 0.5),
            (Vec3::new(2.0, 0.0, 0.0), 0.75, 0.5),
            (Vec3::new(-2.0, 0.0, 0.0), 0.25, 0.5),
            (Vec3::new(0.0, 0.0, -2.0), 0.0, 0.5),
            (Vec3::new(0.0, 2.0, 0.0), 0.5, 0.0),
            (Vec3::new(0.0, -2.0, 0.0), 0.5, 1.0),
        ] {
            let (actual_u, actual_v) = sphere.uv_at(center + offset);
            assert!((actual_u - u).abs() < 1e-9);
            assert!((actual_v - v).abs() < 1e-9);
        }
    }

    #[test]
    fn hit_front() {
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, [255, 0, 0]);
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let t = s.hit(&r, 0.001, f64::MAX).unwrap();
        assert!((t - 4.0).abs() < 1e-9);
        assert!((r.at(t) - Vec3::new(0.0, 0.0, -4.0)).length() < 1e-9);
    }

    #[test]
    fn miss() {
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, [255, 0, 0]);
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, -1.0));
        assert!(s.hit(&r, 0.001, f64::MAX).is_none());
    }

    #[test]
    fn from_inside() {
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, [255, 0, 0]);
        let r = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::new(1.0, 0.0, 0.0));
        let t = s.hit(&r, 0.001, f64::MAX).unwrap();
        assert!((t - 1.0).abs() < 1e-9);
        assert!((r.at(t) - Vec3::new(1.0, 0.0, -5.0)).length() < 1e-9);
    }
}
