#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pedals() {
        assert_eq!(pedal(false, 0.99), 1.);
        assert_eq!(pedal(true, 0.), 1.);
        assert_eq!(pedal(true, 0.5), 0.5);
        assert_eq!(pedal(true, 1.2), 0.);
    }
    #[test]
    fn steering() {
        assert_eq!(tilt(0.22, 0.2, 0.05, 2.), 0.);
        assert_eq!(tilt(-1., 0., 0.05, 2.), -1.);
        assert!(tilt(0.3, 0., 0.05, 2.) > tilt(0.3, 0., 0.05, 1.));
        assert!(!analog(true, false));
        assert!(analog(true, true));
        assert!(!analog(false, true));
    }
    #[test]
    fn stop_reverse_and_limit() {
        assert_eq!(speed(0.01, 0., 1., false, 30., 5.), 0.);
        assert!(speed(0., 0., 1., false, 30., 5.) < 0.);
        assert_eq!(speed(0., 1., 0., true, 30., 5.), 0.);
        assert_eq!(speed(30., 1., 0., false, 30., 10.), 30.);
        assert!(speed(-3., 1., 0., false, 30., 5.) > -3.);
    }
}

pub const HZ: f32 = 240.;
pub fn analog(requested: bool, available: bool) -> bool {
    requested && available
}
pub fn pedal(variable: bool, y: f32) -> f32 {
    if variable {
        (1. - y).clamp(0., 1.)
    } else {
        1.
    }
}
pub fn tilt(sample: f32, center: f32, dead: f32, gain: f32) -> f32 {
    let d = sample - center;
    d.signum() * ((d.abs() - dead) * gain).clamp(0., 1.)
}
pub fn speed(v: f32, gas: f32, brake: f32, hand: bool, max: f32, accel: f32) -> f32 {
    let drive = gas - brake;
    let slowing = drive * v < 0.;
    let drag = if hand {
        22.
    } else if slowing {
        14. * drive.abs()
    } else {
        0.6 + 0.002 * v * v
    };
    let coast = v.signum() * (v.abs() - drag / HZ).max(0.);
    if hand || slowing {
        return coast;
    }
    (coast + drive * accel / HZ).clamp(-max * 0.25, max)
}

#[test]
fn right_down_is_positive_for_all_display_rotations() {
    for (rotation, x, y) in [(0, -1., 0.), (1, 0., 1.), (2, 1., 0.), (3, 0., -1.)] {
        assert_eq!(screen_tilt(rotation, x, y), 1.);
        assert_eq!(screen_tilt(rotation, -x, -y), -1.);
    }
}

// Android reports acceleration relative to the device's natural orientation.
// Convert to gravity along the screen's positive X axis.
pub fn screen_tilt(rotation: i32, x: f32, y: f32) -> f32 {
    match rotation {
        0 => -x,
        1 => y,
        2 => x,
        _ => -y,
    }
}

#[test]
fn silent_sensor_reverts_to_buttons() {
    assert!(!fresh(None));
    assert!(!fresh(Some(std::time::Duration::from_secs(1))));
    assert!(fresh(Some(std::time::Duration::from_millis(100))));
}

pub fn fresh(age: Option<std::time::Duration>) -> bool {
    age.is_some_and(|d| d < std::time::Duration::from_millis(500))
}
