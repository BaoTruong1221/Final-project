use std::{fs, path::Path};

use crate::polymesh::PolyMesh;
use crate::triangle::Triangle;
use crate::vec3::Vec3;

pub fn read_obj(path: impl AsRef<Path>) -> Result<PolyMesh, String> {
    let path = path.as_ref();
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse_obj(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn resolve_index(s: &str, len: usize) -> Result<usize, String> {
    let i: i64 = s.parse().map_err(|_| format!("bad index '{s}'"))?;
    let resolved = if i > 0 { i - 1 } else { len as i64 + i };
    if i == 0 || resolved < 0 || resolved >= len as i64 {
        return Err(format!("index {i} out of range (len {len})"));
    }
    Ok(resolved as usize)
}

fn parse_vec3(parts: &[&str]) -> Result<Vec3, String> {
    if parts.len() != 3 {
        return Err("need 3 coords".into());
    }
    let x = parts[0].parse::<f64>().map_err(|_| "bad number")?;
    let y = parts[1].parse::<f64>().map_err(|_| "bad number")?;
    let z = parts[2].parse::<f64>().map_err(|_| "bad number")?;
    if ![x, y, z].iter().all(|v| v.is_finite()) {
        return Err("non-finite coord".into());
    }
    Ok(Vec3::new(x, y, z))
}

pub fn parse_obj(text: &str) -> Result<PolyMesh, String> {
    let mut verts = Vec::new();
    let mut normals = Vec::new();
    let mut tris = Vec::new();

    for (line_no, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let err = |msg: &str| format!("line {}: {msg}", line_no + 1);

        match parts[0] {
            "v" => verts.push(parse_vec3(&parts[1..]).map_err(|e| err(&e))?),
            "vn" => {
                let n = parse_vec3(&parts[1..]).map_err(|e| err(&e))?;
                if n.length() < 1e-12 {
                    return Err(err("zero normal"));
                }
                normals.push(n.unit());
            }
            "f" => {
                if parts.len() != 4 {
                    return Err(err("only triangles"));
                }
                let mut vi = [0; 3];
                let mut ni = [None; 3];
                for i in 0..3 {
                    let corner: Vec<&str> = parts[i + 1].split('/').collect();
                    if corner.is_empty() || corner[0].is_empty() || corner.len() > 3 {
                        return Err(err("bad face corner"));
                    }
                    vi[i] = resolve_index(corner[0], verts.len()).map_err(|e| err(&e))?;
                    // Normal index in v/vt/vn.
                    if corner.len() == 3 && !corner[2].is_empty() {
                        ni[i] = Some(resolve_index(corner[2], normals.len()).map_err(|e| err(&e))?);
                    }
                }
                // Use the face normal when vn is missing.
                if ni.iter().any(|n| n.is_none()) {
                    let edge1 = verts[vi[1]] - verts[vi[0]];
                    let edge2 = verts[vi[2]] - verts[vi[0]];
                    let face = edge1.cross(edge2);
                    if face.length() < 1e-12 {
                        return Err(err("degenerate face"));
                    }
                    let flat_idx = normals.len();
                    normals.push(face.unit());
                    for n in &mut ni {
                        if n.is_none() {
                            *n = Some(flat_idx);
                        }
                    }
                }
                tris.push(Triangle::new(vi, ni.map(|o| o.unwrap())));
            }
            _ => {} // Skip unused OBJ records.
        }
    }

    if verts.is_empty() || tris.is_empty() {
        return Err("no triangles".into());
    }
    Ok(PolyMesh::new(verts, normals, tris))
}

#[cfg(test)]
mod tests {
    use super::*;
    const TRIS: &str = "v 0 0 0\nv 1 0 0\nv 0 1 0\n";

    #[test]
    fn normal_indices() {
        let mesh = parse_obj(&format!("{TRIS}vn 0 0 1\nvn 0 1 1\nf 1//2 2//1 3//2\n")).unwrap();
        assert_eq!(mesh.triangles[0].vertices, [0, 1, 2]);
        assert_eq!(mesh.triangles[0].normals, [1, 0, 1]);
    }

    #[test]
    fn negative_indices() {
        let mesh = parse_obj(&format!("{TRIS}vn 0 0 1\nf -3/50/-1 -2/51/-1 -1/52/-1\n")).unwrap();
        assert_eq!(mesh.triangles[0].vertices, [0, 1, 2]);
        assert_eq!(mesh.triangles[0].normals, [0, 0, 0]);
    }

    #[test]
    fn face_normal_fallback() {
        let mesh = parse_obj(&format!("{TRIS}f 1 2 3\n")).unwrap();
        assert_eq!(mesh.normals, vec![Vec3::new(0.0, 0.0, 1.0)]);
        let mesh = parse_obj(&format!("{TRIS}f 1/4 2/5 3/6\n")).unwrap();
        assert_eq!(mesh.triangles[0].normals, [0, 0, 0]);
    }

    #[test]
    fn error_line_numbers() {
        for face in [
            "f 0 2 3",
            "f 1 2 4",
            "f 1 2 3 1",
            "f 1//9 2//9 3//9",
            "f 1///1 2 3",
        ] {
            let err = parse_obj(&format!("{TRIS}{face}\n")).unwrap_err();
            assert!(err.contains("line 4"), "{err}");
        }
        assert!(parse_obj("v NaN 0 0").is_err());
        assert!(parse_obj("vn 0 0 0").is_err());
        assert!(parse_obj("").is_err());
    }
}
