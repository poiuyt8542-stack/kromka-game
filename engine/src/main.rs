use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

const TERRAIN_SEGMENTS: usize = 144;
const TERRAIN_HALF_EXTENT: f32 = 112.0;
const WATER_LEVEL: f32 = -1.55;

#[derive(Component)]
struct EditorCamera;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.56, 0.73, 0.84)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.73, 0.79, 0.88),
            brightness: 135.0,
            affects_lightmapped_meshes: true,
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Kromka Engine 0.1 — Island Runtime".into(),
                resolution: (1440, 900).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, build_island)
        .add_systems(Update, editor_camera_controls)
        .run();
}

fn build_island(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 30.0, 104.0).looking_at(Vec3::new(0.0, 2.0, 0.0), Vec3::Y),
        EditorCamera,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 18_000.0,
            shadow_map_enabled: true,
            ..default()
        },
        Transform::from_rotation(
            Quat::from_rotation_x(-0.88) * Quat::from_rotation_y(-0.42),
        ),
    ));

    let terrain_mesh = meshes.add(build_terrain_mesh());
    let terrain_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.96,
        metallic: 0.0,
        ..default()
    });
    commands.spawn((
        Mesh3d(terrain_mesh),
        MeshMaterial3d(terrain_material),
        Transform::default(),
    ));

    let water_mesh = meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(190.0)));
    let water_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.035, 0.16, 0.22, 0.88),
        perceptual_roughness: 0.2,
        metallic: 0.08,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        Mesh3d(water_mesh),
        MeshMaterial3d(water_material),
        Transform::from_xyz(0.0, WATER_LEVEL, 0.0),
    ));

    let trunk_mesh = meshes.add(Cylinder::new(0.22, 2.8));
    let lower_crown_mesh = meshes.add(Cone::new(1.8, 3.7));
    let upper_crown_mesh = meshes.add(Cone::new(1.35, 3.0));
    let rock_mesh = meshes.add(Sphere::new(1.0));

    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.105, 0.055),
        perceptual_roughness: 0.94,
        ..default()
    });
    let pine_material_a = materials.add(StandardMaterial {
        base_color: Color::srgb(0.075, 0.19, 0.105),
        perceptual_roughness: 0.98,
        ..default()
    });
    let pine_material_b = materials.add(StandardMaterial {
        base_color: Color::srgb(0.105, 0.245, 0.13),
        perceptual_roughness: 0.98,
        ..default()
    });
    let rock_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.29, 0.30, 0.28),
        perceptual_roughness: 0.97,
        ..default()
    });

    scatter_test_forest(
        &mut commands,
        &trunk_mesh,
        &lower_crown_mesh,
        &upper_crown_mesh,
        &trunk_material,
        &pine_material_a,
        &pine_material_b,
    );

    scatter_test_rocks(&mut commands, &rock_mesh, &rock_material);

    let marker_mesh = meshes.add(Sphere::new(0.7));
    let marker_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.35, 0.12),
        perceptual_roughness: 0.38,
        ..default()
    });
    commands.spawn((
        Mesh3d(marker_mesh),
        MeshMaterial3d(marker_material),
        Transform::from_xyz(0.0, height_at(0.0, 0.0) + 0.8, 0.0),
    ));

    info!("Kromka Engine 0.1 started: procedural island, PBR materials and shadowed sunlight.");
}

fn build_terrain_mesh() -> Mesh {
    let segments = TERRAIN_SEGMENTS;
    let row = segments + 1;
    let step = (TERRAIN_HALF_EXTENT * 2.0) / segments as f32;

    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(row * row);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(row * row);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(row * row);
    let mut colors: Vec<[f32; 4]> = Vec::with_capacity(row * row);

    for z_index in 0..=segments {
        for x_index in 0..=segments {
            let x = -TERRAIN_HALF_EXTENT + x_index as f32 * step;
            let z = -TERRAIN_HALF_EXTENT + z_index as f32 * step;
            let height = height_at(x, z);

            positions.push([x, height, z]);

            let normal_step = 0.35;
            let left = height_at(x - normal_step, z);
            let right = height_at(x + normal_step, z);
            let back = height_at(x, z - normal_step);
            let front = height_at(x, z + normal_step);
            let normal = Vec3::new(
                left - right,
                normal_step * 2.0,
                back - front,
            )
            .normalize_or_zero();
            normals.push([normal.x, normal.y, normal.z]);

            uvs.push([x / 7.0, z / 7.0]);
            colors.push(terrain_color(height, x, z));
        }
    }

    let mut indices = Vec::with_capacity(segments * segments * 6);
    for z in 0..segments {
        for x in 0..segments {
            let a = (z * row + x) as u32;
            let b = a + 1;
            let c = ((z + 1) * row + x) as u32;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(Indices::U32(indices))
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn height_at(x: f32, z: f32) -> f32 {
    let distance = (x * x + z * z).sqrt();
    let shore_distance = 96.0;
    let inland_distance = 66.0;

    let t = ((shore_distance - distance) / (shore_distance - inland_distance))
        .clamp(0.0, 1.0);
    let island_mask = t * t * (3.0 - 2.0 * t);

    let broad_hills = (x * 0.043).sin() * 2.2
        + (z * 0.057).cos() * 1.8
        + ((x + z) * 0.026).sin() * 1.1;
    let small_hills = (x * 0.13 + z * 0.07).sin()
        * (z * 0.11 - x * 0.05).cos()
        * 0.45;

    -2.15 + island_mask * (5.8 + broad_hills + small_hills)
}

fn terrain_color(height: f32, x: f32, z: f32) -> [f32; 4] {
    let variation = ((x * 0.17).sin() * (z * 0.13).cos() * 0.035).abs();

    if height < -0.75 {
        [0.70 + variation, 0.61 + variation, 0.43 + variation, 1.0]
    } else if height < 4.4 {
        [0.19 + variation, 0.31 + variation, 0.14 + variation, 1.0]
    } else {
        [0.31 + variation, 0.32 + variation, 0.29 + variation, 1.0]
    }
}

fn scatter_test_forest(
    commands: &mut Commands,
    trunk_mesh: &Handle<Mesh>,
    lower_crown_mesh: &Handle<Mesh>,
    upper_crown_mesh: &Handle<Mesh>,
    trunk_material: &Handle<StandardMaterial>,
    pine_material_a: &Handle<StandardMaterial>,
    pine_material_b: &Handle<StandardMaterial>,
) {
    let mut seed = 1042_u32;

    for _ in 0..92 {
        let angle = random01(&mut seed) * std::f32::consts::TAU;
        let radius = 14.0 + random01(&mut seed) * 52.0;
        let x = angle.cos() * radius;
        let z = angle.sin() * radius;
        let ground = height_at(x, z);

        if ground < 0.25 {
            continue;
        }

        let scale = 0.72 + random01(&mut seed) * 0.72;
        let yaw = random01(&mut seed) * std::f32::consts::TAU;

        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_material.clone()),
            Transform::from_xyz(x, ground + 1.25 * scale, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ));

        commands.spawn((
            Mesh3d(lower_crown_mesh.clone()),
            MeshMaterial3d(pine_material_a.clone()),
            Transform::from_xyz(x, ground + 3.1 * scale, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ));

        commands.spawn((
            Mesh3d(upper_crown_mesh.clone()),
            MeshMaterial3d(pine_material_b.clone()),
            Transform::from_xyz(x, ground + 4.35 * scale, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ));
    }
}

fn scatter_test_rocks(
    commands: &mut Commands,
    rock_mesh: &Handle<Mesh>,
    rock_material: &Handle<StandardMaterial>,
) {
    let mut seed = 781_231_u32;

    for _ in 0..34 {
        let angle = random01(&mut seed) * std::f32::consts::TAU;
        let radius = 20.0 + random01(&mut seed) * 68.0;
        let x = angle.cos() * radius;
        let z = angle.sin() * radius;
        let ground = height_at(x, z);

        if ground < -0.2 {
            continue;
        }

        let size = 0.45 + random01(&mut seed) * 1.15;
        let scale = Vec3::new(
            size * (0.85 + random01(&mut seed) * 0.5),
            size * (0.55 + random01(&mut seed) * 0.45),
            size * (0.8 + random01(&mut seed) * 0.55),
        );

        commands.spawn((
            Mesh3d(rock_mesh.clone()),
            MeshMaterial3d(rock_material.clone()),
            Transform::from_xyz(x, ground + scale.y * 0.62, z)
                .with_rotation(Quat::from_rotation_y(random01(&mut seed) * 3.14))
                .with_scale(scale),
        ));
    }
}

fn random01(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*seed >> 8) as f32) / 16_777_216.0
}

fn editor_camera_controls(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut cameras: Query<&mut Transform, With<EditorCamera>>,
) {
    for mut transform in &mut cameras {
        let mut direction = Vec3::ZERO;
        let forward = transform.rotation * Vec3::NEG_Z;
        let right = transform.rotation * Vec3::X;
        let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        let flat_right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

        if keyboard.pressed(KeyCode::KeyW) {
            direction += flat_forward;
        }
        if keyboard.pressed(KeyCode::KeyS) {
            direction -= flat_forward;
        }
        if keyboard.pressed(KeyCode::KeyD) {
            direction += flat_right;
        }
        if keyboard.pressed(KeyCode::KeyA) {
            direction -= flat_right;
        }
        if keyboard.pressed(KeyCode::Space) {
            direction += Vec3::Y;
        }
        if keyboard.pressed(KeyCode::ControlLeft) {
            direction -= Vec3::Y;
        }

        let speed = if keyboard.pressed(KeyCode::ShiftLeft) {
            30.0
        } else {
            16.0
        };

        if direction.length_squared() > 0.0 {
            transform.translation += direction.normalize() * speed * time.delta_secs();
        }

        let turn_speed = 1.25 * time.delta_secs();
        if keyboard.pressed(KeyCode::KeyQ) {
            transform.rotate_y(turn_speed);
        }
        if keyboard.pressed(KeyCode::KeyE) {
            transform.rotate_y(-turn_speed);
        }
    }
}
