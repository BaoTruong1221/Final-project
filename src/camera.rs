use crate::ray::Ray;
use crate::vec3::Vec3;

pub struct Camera {
    origin: Vec3,
    lower_left: Vec3,
    horiz: Vec3,
    vert: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
}

impl Camera {
    pub fn new(from: Vec3, at: Vec3, up: Vec3, vfov: f64, aspect: f64) -> Camera {
        let h = (vfov.to_radians() / 2.0).tan();
        let view_h = 2.0 * h;
        let view_w = aspect * view_h;

        // Camera basis; w points backward.
        let w = (from - at).unit();
        let u = up.cross(w).unit();
        let v = w.cross(u);

        let horiz = u * view_w;
        let vert = v * view_h;
        let lower_left = from - horiz / 2.0 - vert / 2.0 - w;

        Camera {
            origin: from,
            lower_left,
            horiz,
            vert,
            u,
            v,
            w,
        }
    }

    // Image coordinates in [0, 1].
    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let p = self.lower_left + self.horiz * s + self.vert * t;
        Ray::new(self.origin, p - self.origin)
    }

    pub fn thin_lens_ray(
        &self,
        s: f64,
        t: f64,
        disk: (f64, f64),
        lens_radius: f64,
        focus_distance: f64,
    ) -> Ray {
        let ray = self.get_ray(s, t);
        // Focus plane along the camera axis.
        let focus_t = focus_distance / ray.dir.dot(-self.w);
        let p = ray.at(focus_t);
        let offset = (self.u * disk.0 + self.v * disk.1) * lens_radius;
        let origin = self.origin + offset;
        Ray::new(origin, (p - origin).unit())
    }
}

#[cfg(test)]
mod lens_tests {
    use super::*;

    #[test]
    fn lens_focus() {
        let cam = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            40.0,
            1.5,
        );
        let pinhole = cam.get_ray(0.8, 0.25);
        let expected = pinhole.at(7.0 / -pinhole.dir.z);
        for disk in [(0.0, 0.0), (0.8, 0.2), (-0.4, 0.6)] {
            let ray = cam.thin_lens_ray(0.8, 0.25, disk, 0.3, 7.0);
            let t = (-7.0 - ray.origin.z) / ray.dir.z;
            assert!((ray.at(t) - expected).length() < 1e-10);
        }
    }

    #[test]
    fn pinhole_limit() {
        let cam = Camera::new(
            Vec3::new(2.0, 3.0, 8.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            35.0,
            1.5,
        );
        let pinhole = cam.get_ray(0.2, 0.7);
        let lens = cam.thin_lens_ray(0.2, 0.7, (0.7, 0.2), 0.0, 8.0);
        assert_eq!(lens.origin, pinhole.origin);
        assert!((lens.dir - pinhole.dir.unit()).length() < 1e-12);
    }
}
