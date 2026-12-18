//! Conservative bounds tests against the projection sent to wgpu.
//!
//! E-0300 增补十六 B records the original block visibility list and its six-plane
//! test. This uses the rebuilt renderer's homogeneous clip space (E-0254 camera
//! projection), without reproducing the original viewport or residency logic.

use super::model3d::Mat4;

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub(super) min: [f32; 3],
    pub(super) max: [f32; 3],
}

impl Bounds {
    pub(super) fn empty() -> Self {
        Self {
            min: [f32::INFINITY; 3],
            max: [f32::NEG_INFINITY; 3],
        }
    }

    pub(super) fn from_points(points: impl IntoIterator<Item = [f32; 3]>) -> Self {
        let mut bounds = Self::empty();
        for point in points {
            bounds.include(point);
        }
        bounds
    }

    pub(super) fn include(&mut self, point: [f32; 3]) {
        if point.iter().any(|coord| !coord.is_finite()) {
            self.min = [f32::NEG_INFINITY; 3];
            self.max = [f32::INFINITY; 3];
            return;
        }
        for (axis, coord) in point.into_iter().enumerate() {
            self.min[axis] = self.min[axis].min(coord);
            self.max[axis] = self.max[axis].max(coord);
        }
    }
}

pub(super) struct ClipVolume {
    planes: [[f64; 4]; 6],
    error_scale: [f64; 4],
}

impl ClipVolume {
    pub(super) fn new(matrix: &Mat4) -> Self {
        let mut planes = [[0.0; 4]; 6];
        let mut error_scale = [0.0; 4];
        for (axis, column) in matrix.chunks_exact(4).enumerate() {
            let [x, y, z, w] = [column[0], column[1], column[2], column[3]].map(f64::from);
            planes[0][axis] = w + x;
            planes[1][axis] = w - x;
            planes[2][axis] = w + y;
            planes[3][axis] = w - y;
            planes[4][axis] = z;
            planes[5][axis] = w - z;
            error_scale[axis] = w.abs() + x.abs() + y.abs() + z.abs();
        }
        Self {
            planes,
            error_scale,
        }
    }

    /// A draw is skippable only if the whole box lies outside a single clip
    /// plane. Retain boundary contacts and non-finite or unavailable bounds.
    pub(super) fn intersects(&self, bounds: Bounds) -> bool {
        let mut error = self.error_scale[3];
        for axis in 0..3 {
            if !bounds.min[axis].is_finite() || !bounds.max[axis].is_finite() {
                return true;
            }
            error += self.error_scale[axis]
                * f64::from(bounds.min[axis].abs().max(bounds.max[axis].abs()));
        }
        // Account for cancellation and rounding in the GPU's f32 dot products
        // and clip comparisons without shifting the actual viewport planes.
        let margin = error * f64::from(16.0 * f32::EPSILON);
        !self.planes.iter().any(|p| {
            let mut support = p[3];
            for (axis, normal) in p[..3].iter().copied().enumerate() {
                let coord = if normal < 0.0 {
                    bounds.min[axis]
                } else {
                    bounds.max[axis]
                };
                support += normal * f64::from(coord);
            }
            support < -margin
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_clip_contacts_crossings_and_unknown_bounds() {
        let identity = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        let clip = ClipVolume::new(&identity);
        for point in [
            [-2.0, 0.0, 0.5],
            [2.0, 0.0, 0.5],
            [0.0, -2.0, 0.5],
            [0.0, 2.0, 0.5],
            [0.0, 0.0, -0.5],
            [0.0, 0.0, 1.5],
        ] {
            assert!(!clip.intersects(Bounds::from_points([point])));
        }
        assert!(clip.intersects(Bounds::from_points([[1.0, 1.0, 0.0], [3.0, 3.0, 1.0]])));
        assert!(clip.intersects(Bounds::from_points([[-2.0, -2.0, -2.0], [2.0, 2.0, 2.0]])));
        assert!(clip.intersects(Bounds::from_points([[f32::NAN, 0.0, 0.0]])));
        assert!(clip.intersects(Bounds::empty()));

        let mut translated = identity;
        translated[12] = -4.0;
        let moved = ClipVolume::new(&translated);
        let bounds = Bounds::from_points([[4.0, 0.0, 0.5]]);
        assert!(!clip.intersects(bounds));
        assert!(moved.intersects(bounds));
    }

    #[test]
    fn tests_perspective_planes_before_dividing_by_w() {
        let matrix = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 2.0, 1.0, 0.0, 0.0, -2.0, 0.0,
        ];
        let clip = ClipVolume::new(&matrix);
        assert!(clip.intersects(Bounds::from_points([[1.5, 0.0, 1.5]])));
        assert!(!clip.intersects(Bounds::from_points([[1.6, 0.0, 1.5]])));
        assert!(!clip.intersects(Bounds::from_points([[0.0, 0.0, -1.0]])));
        assert!(!clip.intersects(Bounds::from_points([[0.0, 0.0, 3.0]])));
    }
}
