use super::PreviewProjection;

// The turn of the preview camera around its pivot, in degrees, the zoom over the fitted start view, and the pan of
// the pivot away from the structure's centre. Yaw 0 looks from +Z towards -Z; pitch is the angle above the horizon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    // 1 is the fitted start view; 2 shows the structure twice as large.
    pub zoom: f32,
    // The pivot's offset from the structure's centre in world axes, in radii of the structure's bounding sphere.
    pub pan: [f32; 3],
}

impl OrbitCamera {
    pub const START_YAW: f32 = 45.0;
    pub const START_PITCH: f32 = 30.0;
    pub const MIN_PITCH: f32 = -60.0;
    pub const MAX_PITCH: f32 = 89.0;
    /// The smallest zoom, against the fitted start view.
    pub const MIN_ZOOM: f32 = 0.5;
    /// The largest zoom, against the fitted start view.
    pub const MAX_ZOOM: f32 = 8.0;
    /// The zoom factor of one wheel step.
    pub const ZOOM_STEP: f32 = 1.15;
    /// The farthest the pivot moves from the structure's centre, in radii of its bounding sphere, so the structure
    /// cannot be panned out of reach.
    pub const MAX_PAN: f32 = 1.0;

    pub fn new(yaw: f32, pitch: f32) -> Self {
        Self {
            yaw: yaw.rem_euclid(360.0),
            pitch: pitch.clamp(Self::MIN_PITCH, Self::MAX_PITCH),
            zoom: 1.0,
            pan: [0.0; 3],
        }
    }

    // The view a preview starts with, at zoom 1 with no pan.
    pub fn start() -> Self {
        Self::new(Self::START_YAW, Self::START_PITCH)
    }

    // Turns by the given degrees around the pivot; the pitch stops at its limits and the yaw wraps. The zoom and the
    // pan are kept.
    pub fn turned(self, yaw: f32, pitch: f32) -> Self {
        Self { zoom: self.zoom, pan: self.pan, ..Self::new(self.yaw + yaw, self.pitch + pitch) }
    }

    // Zooms by `steps` wheel steps, in when positive; the zoom stops at its limits. The turn and the pan are kept.
    pub fn zoomed(self, steps: i32) -> Self {
        let zoom = (self.zoom * Self::ZOOM_STEP.powi(steps)).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        Self { zoom, ..self }
    }

    // Moves the pivot so the structure follows a drag of `right` and `down`, each a share of half the image's shorter
    // side. The pivot stays within `MAX_PAN` of the structure's centre; turns then orbit the new pivot.
    pub fn panned(self, right: f32, down: f32) -> Self {
        let [_, right_axis, up_axis] = self.axes();
        let half_fov = (PreviewProjection::FOV_DEGREES / 2.0).to_radians();
        // radii of the bounding sphere across half the shorter side, at the pivot's depth, before the start fit
        let scale = half_fov.tan() / half_fov.sin() / self.zoom;
        let mut pan = [0.0; 3];
        for (axis, value) in pan.iter_mut().enumerate() {
            *value = self.pan[axis] + (up_axis[axis] * down - right_axis[axis] * right) * scale;
        }
        let length = Self::dot(pan, pan).sqrt();
        if length > Self::MAX_PAN {
            pan = pan.map(|value| value * Self::MAX_PAN / length);
        }
        Self { pan, ..self }
    }

    // The unit vectors from the pivot to the eye, to the image's right and to the image's top.
    pub fn axes(&self) -> [[f32; 3]; 3] {
        let (yaw, pitch) = (self.yaw.to_radians(), self.pitch.to_radians());
        let back = [pitch.cos() * yaw.sin(), pitch.sin(), pitch.cos() * yaw.cos()];
        let forward = back.map(|axis| -axis);
        let right = Self::normalise(Self::cross(forward, [0.0, 1.0, 0.0]));
        let up = Self::cross(right, forward);
        [back, right, up]
    }

    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }

    fn normalise(a: [f32; 3]) -> [f32; 3] {
        let length = Self::dot(a, a).sqrt();
        if length <= f32::EPSILON { [1.0, 0.0, 0.0] } else { a.map(|axis| axis / length) }
    }
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self::start()
    }
}
