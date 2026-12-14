use crate::ray::Ray;
use crate::triangle::{Hit, Triangle};
use crate::vec3::Vec3;
// A PolyMesh stores lists of vertices, vertex normals and triangles.
#[derive(Debug)]

//structure all pun a list of normal triangle
///A PolyMesh stores lists of vertices, vertex normals and triangles.
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
}

// Triangles only hold indices, so vertices shared by several triangles are stored once
impl PolyMesh {
    pub fn new(vertices: Vec<Vec3>, normals: Vec<Vec3>, triangles: Vec<Triangle>) -> Self {
        //check that all triangle indices are valid
        Self {
            vertices,
            normals,
            triangles,
        }
    }

    pub fn hit(&self, ray: &Ray, tmin: f64, tmax: f64) -> Option<Hit> {
        let mut closest = tmax;
        let mut hit = None;
        for (i, tri) in self.triangles.iter().enumerate() {
            if let Some((t, beta, gamma)) = tri.hit(ray, &self.vertices, tmin, closest) {
                closest = t;
                hit = Some(Hit {
                    t,
                    point: ray.at(t),
                    beta,
                    gamma,
                    tri: Some(i),
                    normal: Vec3::new(0.0, 0.0, 0.0),
                    geometric_normal: Vec3::new(0.0, 0.0, 0.0),
                });
            }
        }
        let mut hit = hit?;
        let tri = &self.triangles[hit.tri.unwrap()];
        let [a, b, c] = tri.vertices.map(|i| self.vertices[i]);
        let mut geom = (b - a).cross(c - a).unit();
        let [n0, n1, n2] = tri.normals.map(|i| self.normals[i]);
        let alpha = 1.0 - hit.beta - hit.gamma;
        let blended = n0 * alpha + n1 * hit.beta + n2 * hit.gamma;
        let mut normal = if blended.length() > 1e-12 {
            blended.unit()
        } else {
            geom
        };
        // Align the shading normal with the face
        if normal.dot(geom) < 0.0 {
            normal = -normal;
        }
        // Flip both normals on the back face
        if geom.dot(ray.dir) > 0.0 {
            geom = -geom;
            normal = -normal;
        }
        hit.normal = normal;
        hit.geometric_normal = geom;
        Some(hit)
    }

    // Fit to the given height and bottom center
    // Mesh intersection: loops over every triangle and keeps the closest hit.
    pub fn fit(&mut self, height: f64, bottom_center: Vec3) {
        if self.vertices.is_empty() {
            return;
        }
        let mut low = self.vertices[0];
        let mut high = low;
        for v in &self.vertices {
            low = Vec3::new(low.x.min(v.x), low.y.min(v.y), low.z.min(v.z));
            high = Vec3::new(high.x.max(v.x), high.y.max(v.y), high.z.max(v.z));
        }
        let scale = height / (high.y - low.y).max(1e-8);
        let base = Vec3::new((low.x + high.x) * 0.5, low.y, (low.z + high.z) * 0.5);
        for v in &mut self.vertices {
            *v = (*v - base) * scale + bottom_center;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_closest() {
        let verts = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, -2.0),
            Vec3::new(1.0, 0.0, -2.0),
            Vec3::new(0.0, 1.0, -2.0),
        ];
        let near = Triangle::new([0, 1, 2], [0, 0, 0]);
        let far = Triangle::new([3, 4, 5], [0, 0, 0]);
        for tris in [vec![near, far], vec![far, near]] {
            let mesh = PolyMesh::new(verts.clone(), vec![Vec3::new(0.0, 0.0, 1.0)], tris);
            let ray = Ray::new(Vec3::new(0.2, 0.2, 1.0), Vec3::new(0.0, 0.0, -1.0));
            assert!((mesh.hit(&ray, 0.0, 10.0).unwrap().t - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn different_normals_shared_vert() {
        let mesh = PolyMesh::new(
            vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            vec![Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0)],
            vec![
                Triangle::new([0, 1, 2], [0, 0, 0]),
                Triangle::new([0, 3, 1], [1, 1, 1]),
            ],
        );
        let front = Ray::new(Vec3::new(0.2, 0.2, 1.0), Vec3::new(0.0, 0.0, -1.0));
        let top = Ray::new(Vec3::new(0.2, 1.0, 0.2), Vec3::new(0.0, -1.0, 0.0));
        assert_eq!(mesh.hit(&front, 0.0, 10.0).unwrap().normal, mesh.normals[0]);
        assert_eq!(mesh.hit(&top, 0.0, 10.0).unwrap().normal, mesh.normals[1]);
    }

    #[test]
    fn interpolates_normals() {
        let ns = vec![
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 1.0).unit(),
            Vec3::new(0.0, 1.0, 1.0).unit(),
        ];
        let mesh = PolyMesh::new(
            vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ],
            ns.clone(),
            vec![Triangle::new([0, 1, 2], [0, 1, 2])],
        );
        let ray = Ray::new(Vec3::new(0.25, 0.25, 2.0), Vec3::new(0.0, 0.0, -2.0));
        let h = mesh.hit(&ray, 0.0, 10.0).unwrap();
        let expected = (ns[0] * 0.5 + ns[1] * 0.25 + ns[2] * 0.25).unit();
        assert!((h.normal - expected).length() < 1e-9);
        assert_eq!(h.tri, Some(0));
        assert!((h.beta - 0.25).abs() < 1e-9);
        assert!((h.gamma - 0.25).abs() < 1e-9);
        let back = Ray::new(Vec3::new(0.25, 0.25, -2.0), Vec3::new(0.0, 0.0, 1.0));
        let h = mesh.hit(&back, 0.0, 10.0).unwrap();
        assert!(h.normal.dot(back.dir) < 0.0);
        assert!(h.geometric_normal.dot(back.dir) < 0.0);
    }
}
