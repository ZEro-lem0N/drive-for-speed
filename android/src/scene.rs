use super::*;

#[derive(Deserialize)]
struct Yard {
    half_size: f32,
    road_width: f32,
    grass: [f32; 3],
    buildings: Vec<[f32; 3]>,
}

pub fn start() -> Transform {
    Transform::from_xyz(0., 0., 28.)
}

pub fn spawn(
    mut commands: Commands,
    car: Res<Car>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let yard: Yard = serde_json::from_str(include_str!("../config/yard.json")).expect("yard.json");
    let cube = meshes.add(Cuboid::default());
    let mut paint = |[r, g, b]: [f32; 3]| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            ..default()
        })
    };
    let red = paint(car.paint);
    let dark = paint([0.08, 0.1, 0.14]);
    let asphalt = paint([0.25, 0.28, 0.32]);
    let green = paint(yard.grass);
    let cream = paint([0.96, 0.93, 0.78]);
    let yellow = paint([1., 0.67, 0.05]);
    let skin = paint([0.67, 0.4, 0.28]);
    let blue = paint([0.12, 0.35, 0.75]);
    let block = |color: &Handle<StandardMaterial>, x, y, z, w, h, d| PbrBundle {
        mesh: cube.clone(),
        material: color.clone(),
        transform: Transform::from_xyz(x, y, z).with_scale(Vec3::new(w, h, d)),
        ..default()
    };
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 18000.,
            ..default()
        },
        transform: Transform::from_xyz(5., 10., 3.).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });
    commands.insert_resource(AmbientLight {
        brightness: 400.,
        ..default()
    });
    let r = yard.half_size;
    let w = yard.road_width;
    commands.spawn(block(&green, 0., -0.11, 0., 2. * r, 0.1, 2. * r));
    for offset in [0., r - w, -r + w] {
        commands.spawn(block(&asphalt, offset, -0.05, 0., w, 0.08, 2. * r));
        commands.spawn(block(&asphalt, 0., -0.055, offset, 2. * r, 0.08, w));
    }
    for i in -((r / 10.) as i32)..(r / 10.) as i32 {
        commands.spawn(block(&cream, 0., -0.005, i as f32 * 10., 0.14, 0.01, 4.));
    }
    // Keep collision transforms unscaled. Visual dimensions live on children.
    let mut obstacle = |color: &Handle<StandardMaterial>, x, z, w: f32, h: f32, d: f32| {
        commands
            .spawn((
                SpatialBundle::from_transform(Transform::from_xyz(x, h / 2., z)),
                Collider::cuboid(w / 2., h / 2., d / 2.),
            ))
            .with_children(|p| {
                p.spawn(block(color, 0., 0., 0., w, h, d));
                p.spawn(block(&yellow, 0., h * 0.35, 0., w + 0.02, 0.18, d + 0.02));
            });
    };
    for side in [-r, r] {
        obstacle(&cream, side, 0., 0.6, 0.9, 2. * r);
        obstacle(&cream, 0., side, 2. * r, 0.9, 0.6);
    }
    for [x, z, h] in yard.buildings {
        obstacle(&blue, x, z, 22., h, 28.);
    }
    for i in 0..6 {
        obstacle(
            &red,
            if i % 2 == 0 { 2. } else { -2. },
            -12. * i as f32,
            1.,
            1.,
            1.,
        );
    }

    let wheel = meshes.add(Cylinder::new(0.31, 0.21));
    let head = meshes.add(Sphere::new(0.15));
    commands
        .spawn((
            Player,
            SpatialBundle::from_transform(start()),
            RigidBody::Dynamic,
            Collider::cuboid(0.88, 0.63, 1.92),
            Velocity::zero(),
            GravityScale(0.),
            LockedAxes::ROTATION_LOCKED_X
                | LockedAxes::ROTATION_LOCKED_Z
                | LockedAxes::TRANSLATION_LOCKED_Y,
            Sleeping::disabled(),
            Ccd::enabled(),
        ))
        .with_children(|p| {
            // Swift hatchback, front toward -Z. Open windows expose the driver.
            p.spawn(block(&red, 0., 0.59, 0., 1.73, 0.62, 3.84));
            p.spawn(block(&red, 0., 1.46, 0.32, 1.51, 0.11, 2.27));
            p.spawn(block(&dark, 0., 0.53, -1.93, 1., 0.32, 0.04));
            p.spawn(block(&cream, 0., 0.56, 1.93, 0.55, 0.16, 0.03));
            for side in [-1., 1.] {
                for z in [-1.22, 1.22] {
                    p.spawn(PbrBundle {
                        mesh: wheel.clone(),
                        material: dark.clone(),
                        transform: Transform::from_xyz(side * 0.81, 0.31, z)
                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                        ..default()
                    });
                }
                for (z, angle) in [(-1., 0.62), (0.25, 0.), (1.61, -0.51)] {
                    let mut pillar = block(&dark, side * 0.73, 1.15, z, 0.1, 0.71, 0.13);
                    pillar.transform.rotate_x(angle);
                    p.spawn(pillar);
                }
                p.spawn(block(&cream, side * 0.66, 0.76, -1.93, 0.33, 0.14, 0.04));
                p.spawn(block(&yellow, side * 0.71, 0.77, 1.93, 0.24, 0.19, 0.04));
                p.spawn(block(&dark, side * 0.94, 1., -0.8, 0.22, 0.13, 0.16));
            }
            p.spawn(block(&blue, 0.38, 1., -0.17, 0.4, 0.42, 0.29));
            p.spawn(PbrBundle {
                mesh: head,
                material: skin.clone(),
                transform: Transform::from_xyz(0.38, 1.29, -0.2),
                ..default()
            });
            for x in [0.19, 0.57] {
                p.spawn(block(&skin, x, 1.09, -0.45, 0.1, 0.1, 0.45));
            }
        });
    commands.spawn(Camera3dBundle {
        tonemapping: bevy::core_pipeline::tonemapping::Tonemapping::AcesFitted,
        ..default()
    });
}

pub fn camera(
    player: Query<&Transform, With<Player>>,
    mut view: Query<&mut Transform, (With<Camera3d>, Without<Player>)>,
    settings: Res<Settings>,
) {
    let car = player.single();
    let offset = if settings.overhead {
        Vec3::new(0., 22., 5.)
    } else {
        Vec3::new(0., 4., 8.)
    };
    *view.single_mut() = Transform::from_translation(car.transform_point(offset))
        .looking_at(car.transform_point(Vec3::new(0., 0.8, -3.)), Vec3::Y);
}
