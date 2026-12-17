use super::*;

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Key {
    Speed,
    Reset,
    Camera,
    Menu,
    Left,
    Right,
    Gas,
    Brake,
    Hand,
    Mode,
    Gain,
    Dead,
    Zero,
    Fps,
}
use Key::*;

#[derive(Clone, Copy)]
struct Area(f32, f32, f32, f32);
impl Area {
    fn contains(self, p: Vec2) -> bool {
        p.x >= self.0 && p.x < self.0 + self.2 && p.y >= self.1 && p.y < self.1 + self.3
    }
}

impl Key {
    fn area(self, paused: bool, variable: bool) -> Option<Area> {
        Some(match self {
            Speed => Area(2., 3., 30., 11.),
            Menu => Area(76., 3., 22., 11.),
            Reset => Area(35., 3., 17., 11.),
            Camera => Area(54., 3., 20., 11.),
            Mode if paused => Area(22., 18., 56., 13.),
            Gain if paused => Area(22., 34., 56., 13.),
            Dead if paused && variable => Area(22., 50., 56., 13.),
            Zero if paused && variable => Area(22., 66., 56., 13.),
            Fps if paused => Area(22., 82., 56., 13.),
            _ if paused => return None,
            Hand => Area(74., 25., 24., 13.),
            Gas if variable => Area(80., 42., 18., 54.),
            Brake if variable => Area(2., 42., 18., 54.),
            Gas => Area(82., 57., 16., 39.),
            Brake => Area(64., 57., 16., 39.),
            Left if !variable => Area(2., 64., 15., 32.),
            Right if !variable => Area(19., 64., 15., 32.),
            _ => return None,
        })
    }
}

pub fn spawn(mut commands: Commands) {
    for k in [
        Speed, Reset, Camera, Menu, Left, Right, Gas, Brake, Hand, Mode, Gain, Dead, Zero, Fps,
    ] {
        commands
            .spawn((
                k,
                NodeBundle {
                    style: Style {
                        position_type: PositionType::Absolute,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn(TextBundle::from_section(
                    "",
                    TextStyle {
                        font_size: 15.,
                        ..default()
                    },
                ));
            });
    }
}

pub fn touch(
    mut touches: ResMut<Touches>,
    window: Query<&Window>,
    mut sensor: ResMut<Tilt>,
    mut previous_mode: Local<Option<bool>>,
    mut settings: ResMut<Settings>,
    mut input: ResMut<InputState>,
    mut time: ResMut<Time<Virtual>>,
    mut player: Query<(&mut Transform, &mut Velocity), With<Player>>,
) {
    let window = window.single();
    *input = default();
    if !window.focused {
        touches.reset_all();
        time.pause();
    }
    let paused = time.is_paused();
    sensor.update((settings.variable || paused) && window.focused);
    let variable = analog(settings.variable, sensor.available);
    if previous_mode
        .replace(variable)
        .is_some_and(|old| old != variable)
    {
        touches.reset_all();
    }
    if !window.focused {
        return;
    }
    let scale = Vec2::splat(100.) / window.size();
    for tap in touches.iter_just_pressed() {
        let at = tap.position() * scale;
        for key in [Menu, Reset, Camera, Mode, Gain, Dead, Zero, Fps] {
            if !key.area(paused, variable).is_some_and(|a| a.contains(at)) {
                continue;
            }
            match key {
                Menu => {
                    if paused {
                        time.unpause()
                    } else {
                        time.pause()
                    }
                    return;
                }
                Reset => {
                    let (mut pose, mut velocity) = player.single_mut();
                    *pose = scene::start();
                    *velocity = Velocity::zero();
                    return;
                }
                Camera => settings.overhead = !settings.overhead,
                Mode if sensor.available => settings.variable = !settings.variable,
                Gain => {
                    settings.gain = if settings.gain >= 4. {
                        0.5
                    } else {
                        settings.gain + 0.5
                    }
                }
                Dead => {
                    settings.dead = if settings.dead >= 0.299 {
                        0.
                    } else {
                        settings.dead + 0.05
                    }
                }
                Zero => settings.center = sensor.read(),
                Fps => {
                    settings.fps = if settings.fps >= 240 {
                        30
                    } else {
                        (settings.fps + 30).min(240)
                    }
                }
                _ => continue,
            }
            settings.save();
        }
    }
    if paused {
        return;
    }
    if variable {
        input.steer = tilt(sensor.read(), settings.center, settings.dead, settings.gain);
    }
    for finger in touches.iter() {
        let at = finger.start_position() * scale;
        for key in [Left, Right, Hand, Brake, Gas] {
            let Some(a) = key.area(false, variable) else {
                continue;
            };
            if !a.contains(at) {
                continue;
            }
            let amount = pedal(variable, (finger.position().y * scale.y - a.1) / a.3);
            match key {
                Left => input.steer -= settings.gain / 2.,
                Right => input.steer += settings.gain / 2.,
                Hand => input.hand = true,
                Gas => input.gas = input.gas.max(amount),
                Brake => input.brake = input.brake.max(amount),
                _ => {}
            }
        }
    }
}

pub fn display(
    mut nodes: Query<(&Key, &mut Style, &mut BackgroundColor, &Children)>,
    mut labels: Query<&mut Text>,
    input: Res<InputState>,
    settings: Res<Settings>,
    sensor: Res<Tilt>,
    time: Res<Time<Virtual>>,
    player: Query<(&Transform, &Velocity), With<Player>>,
    window: Query<&Window>,
) {
    let paused = time.is_paused();
    let variable = analog(settings.variable, sensor.available);
    let (pose, velocity) = player.single();
    let speed = pose.forward().dot(velocity.linvel);
    for (&key, mut style, mut color, children) in &mut nodes {
        let Some(Area(x, y, w, h)) = key.area(paused, variable) else {
            if style.display != Display::None {
                style.display = Display::None;
            }
            continue;
        };
        if style.display == Display::None
            || style.left != Val::Percent(x)
            || style.top != Val::Percent(y)
        {
            style.display = Display::Flex;
            style.left = Val::Percent(x);
            style.top = Val::Percent(y);
            style.width = Val::Percent(w);
            style.height = Val::Percent(h);
        }
        let (title, active) = match key {
            Speed => (
                format!(
                    "{}  {:.0} km/h",
                    if speed < -0.1 { "R" } else { "D" },
                    speed.abs() * 3.6
                ),
                false,
            ),
            Reset => ("Reset".into(), false),
            Menu => (if paused { "Resume" } else { "Settings" }.into(), paused),
            Camera => ("Camera".into(), settings.overhead),
            Left => ("Left".into(), input.steer < 0.),
            Right => ("Right".into(), input.steer > 0.),
            Hand => ("Handbrake".into(), input.hand),
            Gas => (format!("Gas\n{:.0}%", input.gas * 100.), input.gas > 0.),
            Brake => (
                format!("Brake\n{:.0}%", input.brake * 100.),
                input.brake > 0.,
            ),
            Mode => (
                if variable {
                    "Analog"
                } else if sensor.available {
                    "Classic"
                } else {
                    "Classic (no tilt)"
                }
                .into(),
                variable,
            ),
            Gain => (format!("Sensitivity   {:.1}", settings.gain), false),
            Dead => (format!("Deadzone   {:.0}%", settings.dead * 100.), false),
            Zero => (format!("Calibrate   {:+.2}", settings.center), false),
            Fps => (format!("FPS cap   {}", settings.fps), false),
        };
        let tint = if active {
            Color::srgba(0.02, 0.48, 0.39, 0.94)
        } else {
            Color::srgba(0.03, 0.06, 0.11, 0.8)
        };
        if color.0 != tint {
            color.0 = tint;
        }
        let mut label = labels.get_mut(children[0]).unwrap();
        let size = (window.single().height() * 0.045).clamp(10., 42.);
        if label.sections[0].value != title || label.sections[0].style.font_size != size {
            label.sections[0].value = title;
            label.sections[0].style.font_size = size;
        }
    }
}
