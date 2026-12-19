use stratum_core::structs::preview::OrbitCamera;

#[test]
fn pitch_stops_at_its_limits_and_yaw_wraps() {
    let camera = OrbitCamera::start().turned(-90.0, 500.0);
    assert_eq!(camera.pitch, OrbitCamera::MAX_PITCH);
    assert_eq!(camera.yaw, 315.0);
    let camera = camera.turned(400.0, -500.0);
    assert_eq!(camera.pitch, OrbitCamera::MIN_PITCH);
    assert_eq!(camera.yaw, 355.0);
}

#[test]
fn zoom_stops_at_its_limits_and_a_turn_keeps_it() {
    let camera = OrbitCamera::start().zoomed(2);
    assert!((camera.zoom - OrbitCamera::ZOOM_STEP * OrbitCamera::ZOOM_STEP).abs() < 1e-5);
    assert_eq!(camera.turned(10.0, 5.0).zoom, camera.zoom);
    assert_eq!((camera.zoomed(-1).yaw, camera.zoomed(-1).pitch), (camera.yaw, camera.pitch));
    assert_eq!(camera.zoomed(100).zoom, OrbitCamera::MAX_ZOOM);
    assert_eq!(camera.zoomed(-100).zoom, OrbitCamera::MIN_ZOOM);
}

#[test]
fn a_turn_and_a_zoom_keep_the_pan() {
    let panned = OrbitCamera::start().panned(0.3, -0.2);
    assert_ne!(panned.pan, [0.0; 3]);
    assert_eq!(panned.turned(40.0, -10.0).pan, panned.pan);
    assert_eq!(panned.zoomed(3).pan, panned.pan);
    assert_eq!(OrbitCamera::start().pan, [0.0; 3]);
}

#[test]
fn the_pan_stops_at_its_limit_either_way() {
    for (right, down) in [(100.0, 100.0), (-100.0, -100.0), (-100.0, 0.0)] {
        let pan = OrbitCamera::start().panned(right, down).pan;
        let length = (pan[0] * pan[0] + pan[1] * pan[1] + pan[2] * pan[2]).sqrt();
        assert!((length - OrbitCamera::MAX_PAN).abs() < 1e-4, "pan length {length}");
    }
}

#[test]
fn a_pan_moves_less_when_zoomed_in() {
    let length = |pan: [f32; 3]| (pan[0] * pan[0] + pan[1] * pan[1] + pan[2] * pan[2]).sqrt();
    let fitted = length(OrbitCamera::start().panned(0.1, 0.0).pan);
    let zoomed = length(OrbitCamera::start().zoomed(5).panned(0.1, 0.0).pan);
    assert!((zoomed * OrbitCamera::start().zoomed(5).zoom - fitted).abs() < 1e-4);
}
