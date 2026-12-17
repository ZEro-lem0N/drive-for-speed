#[cfg(not(all(target_os = "android", feature = "android")))]
compile_error!("Build with cargo apk build --lib --release --features android");

mod controls;
mod hud;
mod scene;
mod sensor;

use bevy::{
    prelude::*,
    render::{
        settings::{Backends, WgpuSettings},
        RenderPlugin,
    },
    window::PresentMode,
};
use bevy_rapier3d::prelude::*;
use controls::*;
use sensor::Tilt;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Resource, Deserialize)]
struct Car {
    paint: [f32; 3],
    acceleration: f32,
    max_speed: f32,
    turn_rate: f32,
}

#[derive(Resource, Default)]
struct InputState {
    gas: f32,
    brake: f32,
    steer: f32,
    hand: bool,
}

#[derive(Resource, Deserialize, Serialize)]
struct Settings {
    variable: bool,
    gain: f32,
    dead: f32,
    center: f32,
    fps: u32,
    overhead: bool,
}
impl Settings {
    fn path() -> Option<std::path::PathBuf> {
        bevy::winit::ANDROID_APP
            .get()?
            .internal_data_path()
            .map(|p| p.join("prefs.json"))
    }
    fn load() -> Self {
        let mut s: Self = Self::path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Self {
                variable: true,
                gain: 2.,
                dead: 0.05,
                center: 0.,
                fps: 60,
                overhead: false,
            });
        s.fps = s.fps.clamp(30, 240);
        s.gain = s.gain.clamp(0.5, 4.);
        s.dead = s.dead.clamp(0., 0.3);
        s
    }
    fn save(&self) {
        if let Some(path) = Self::path() {
            let temp = path.with_extension("tmp");
            if let Err(e) = std::fs::write(&temp, serde_json::to_vec(self).unwrap())
                .and_then(|_| std::fs::rename(temp, path))
            {
                warn!("Settings save failed {e}");
            }
        }
    }
}

#[derive(Component)]
struct Player;

fn drive(
    input: Res<InputState>,
    car: Res<Car>,
    mut player: Query<(&Transform, &mut Velocity), With<Player>>,
) {
    let (pose, mut velocity) = player.single_mut();
    let forward = *pose.forward();
    let v = velocity.linvel.dot(forward);
    let next = speed(
        v,
        input.gas,
        input.brake,
        input.hand,
        car.max_speed,
        car.acceleration,
    );
    let lateral = velocity.linvel - forward * v;
    let grip = if input.hand { 2. } else { 13. };
    velocity.linvel = forward * next + lateral * (1. - grip / HZ);
    velocity.angvel.y =
        -input.steer * car.turn_rate * (next / 5.).clamp(-1., 1.) / (1. + next.abs() * 0.035);
}

fn limit(settings: Res<Settings>, mut last: Local<Option<Instant>>) {
    if let Some(previous) = *last {
        let interval = Duration::from_secs_f64(1. / settings.fps as f64);
        if let Some(delay) = interval.checked_sub(previous.elapsed()) {
            std::thread::sleep(delay);
        }
    }
    *last = Some(Instant::now());
}

#[bevy_main]
fn main() {
    let mut physics = RapierConfiguration::new(1.);
    physics.timestep_mode = TimestepMode::Fixed {
        dt: 1. / HZ,
        substeps: 1,
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        present_mode: PresentMode::AutoNoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: WgpuSettings {
                        backends: Some(Backends::VULKAN),
                        ..default()
                    }
                    .into(),
                    ..default()
                })
                .set(AssetPlugin {
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .insert_resource(physics)
        .add_plugins(RapierPhysicsPlugin::<()>::default().in_fixed_schedule())
        .insert_resource(Time::<Fixed>::from_hz(HZ as f64))
        .insert_resource(Msaa::Off)
        .insert_resource(ClearColor(Color::srgb(0.46, 0.73, 0.94)))
        .insert_resource(Settings::load())
        .insert_resource(Tilt::start())
        .insert_resource(
            serde_json::from_str::<Car>(include_str!("../config/swift.json")).expect("swift.json"),
        )
        .init_resource::<InputState>()
        .add_systems(Startup, (scene::spawn, hud::spawn))
        .add_systems(PreUpdate, hud::touch.after(bevy::input::InputSystem))
        .add_systems(FixedUpdate, drive.before(PhysicsSet::SyncBackend))
        .add_systems(Update, (scene::camera, hud::display))
        .add_systems(Last, limit)
        .run();
}
