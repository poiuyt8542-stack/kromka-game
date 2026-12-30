use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use crate::config::{EngineConfig, WorldConfig};
use std::path::Path;

#[derive(Component, Clone, Copy)]
pub struct WorldObstacle { pub radius: f32 }

pub fn build_island(
    mut commands: Commands,
    config: Res<EngineConfig>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let sky_style = config.rendering.style == "sky";
    let terrain = meshes.add(build_terrain_mesh(&config.world, sky_style));
    let mut terrain_pbr = StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.96,
        metallic: 0.0,
        ..default()
    };

    if !sky_style && Path::new("assets/textures/forest-ground-diff-4k.jpg").is_file() {
        terrain_pbr.base_color_texture =
            Some(asset_server.load("textures/forest-ground-diff-4k.jpg"));
        info!("Kromka Engine: loaded forest ground base-color texture.");
    }

    if !sky_style && Path::new("assets/textures/forest-ground-normal-4k.jpg").is_file() {
        terrain_pbr.normal_map_texture =
            Some(asset_server.load("textures/forest-ground-normal-4k.jpg"));
        info!("Kromka Engine: loaded forest ground normal map.");
    }

    let terrain_material = materials.add(terrain_pbr);

    commands.spawn((
        Mesh3d(terrain),
        MeshMaterial3d(terrain_material),
        Transform::default(),
    ));

    spawn_test_forest(&mut commands, &config, &asset_server, &mut meshes, &mut materials);
    spawn_test_rocks(&mut commands, &config, &asset_server, &mut meshes, &mut materials);

    let marker = meshes.add(Sphere::new(0.7));
    let marker_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.35, 0.12),
        perceptual_roughness: 0.38,
        ..default()
    });
    commands.spawn((
        Mesh3d(marker),
        MeshMaterial3d(marker_material),
        Transform::from_xyz(0.0, height_at(0.0, 0.0, &config.world) + 0.8, 0.0),
    ));

    info!(
        "Kromka Engine {}: island ready; {} terrain segments, {} trees, {} rocks.",
        env!("CARGO_PKG_VERSION"),
        config.world.terrain_segments,
        config.vegetation.trees,
        config.rocks.count
    );
}

fn build_terrain_mesh(world: &WorldConfig, sky_style: bool) -> Mesh {
    let segments = world.terrain_segments;
    let row = segments + 1;
    let step = (world.island_half_extent * 2.0) / segments as f32;

    let mut positions = Vec::with_capacity(row * row);
    let mut normals = Vec::with_capacity(row * row);
    let mut uvs = Vec::with_capacity(row * row);
    let mut colors = Vec::with_capacity(row * row);

    for z_index in 0..=segments {
        for x_index in 0..=segments {
            let x = -world.island_half_extent + x_index as f32 * step;
            let z = -world.island_half_extent + z_index as f32 * step;
            let height = height_at(x, z, world);
            positions.push([x, height, z]);

            let sample = 0.35;
            let normal = Vec3::new(
                height_at(x - sample, z, world) - height_at(x + sample, z, world),
                sample * 2.0,
                height_at(x, z - sample, world) - height_at(x, z + sample, world),
            ).normalize_or_zero();
            normals.push([normal.x, normal.y, normal.z]);
            uvs.push([x / 7.0, z / 7.0]);
            colors.push(terrain_color(height, x, z, sky_style));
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

    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_indices(Indices::U32(indices))
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

pub fn height_at(x: f32, z: f32, world: &WorldConfig) -> f32 {
    let distance = (x * x + z * z).sqrt();
    let t = ((world.shore_radius - distance)
        / (world.shore_radius - world.inland_radius)).clamp(0.0, 1.0);
    let island_mask = t * t * (3.0 - 2.0 * t);

    let broad = (x * 0.043).sin() * 2.2
        + (z * 0.057).cos() * 1.8
        + ((x + z) * 0.026).sin() * 1.1;
    let detail = (x * 0.13 + z * 0.07).sin()
        * (z * 0.11 - x * 0.05).cos()
        * 0.45;

    world.base_height + island_mask * (world.hill_height + broad + detail)
}

fn terrain_color(height: f32, x: f32, z: f32, sky_style: bool) -> [f32; 4] {
    let variation = ((x * 0.17).sin() * (z * 0.13).cos() * 0.035).abs();
    if sky_style {
        if height < -0.75 {
            [0.76 + variation, 0.73 + variation, 0.62 + variation, 1.0]
        } else if height < 4.4 {
            [0.31 + variation, 0.47 + variation, 0.25 + variation, 1.0]
        } else {
            [0.48 + variation, 0.52 + variation, 0.56 + variation, 1.0]
        }
    } else if height < -0.75 {
        [0.70 + variation, 0.61 + variation, 0.43 + variation, 1.0]
    } else if height < 4.4 {
        [0.19 + variation, 0.31 + variation, 0.14 + variation, 1.0]
    } else {
        [0.31 + variation, 0.32 + variation, 0.29 + variation, 1.0]
    }
}

fn spawn_test_forest(
    commands: &mut Commands,
    config: &EngineConfig,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let has_pine_model = Path::new("assets/models/pine-tree.glb").is_file();
    let has_oak_model = Path::new("assets/models/oak-tree.glb").is_file();

    let trunk_mesh = meshes.add(Cylinder::new(0.22, 2.8));
    let crown_a = meshes.add(Cone::new(1.8, 3.7));
    let crown_b = meshes.add(Cone::new(1.35, 3.0));
    let sky_style = config.rendering.style == "sky";
    let trunk_mat = materials.add(StandardMaterial {
        base_color: if sky_style { Color::srgb(0.28, 0.17, 0.10) } else { Color::srgb(0.20, 0.105, 0.055) },
        perceptual_roughness: 0.94,
        ..default()
    });
    let pine_a = materials.add(StandardMaterial {
        base_color: if sky_style { Color::srgb(0.15, 0.32, 0.20) } else { Color::srgb(0.075, 0.19, 0.105) },
        perceptual_roughness: 0.98,
        ..default()
    });
    let pine_b = materials.add(StandardMaterial {
        base_color: if sky_style { Color::srgb(0.21, 0.41, 0.27) } else { Color::srgb(0.105, 0.245, 0.13) },
        perceptual_roughness: 0.98,
        ..default()
    });

    let mut seed = config.world.seed;
    for _ in 0..config.vegetation.trees {
        let angle = random01(&mut seed) * std::f32::consts::TAU;
        let radius = lerp(config.vegetation.radius_min, config.vegetation.radius_max, random01(&mut seed));
        let x = angle.cos() * radius;
        let z = angle.sin() * radius;
        let ground = height_at(x, z, &config.world);
        if ground < 0.25 { continue; }

        let scale = lerp(config.vegetation.scale_min, config.vegetation.scale_max, random01(&mut seed));
        let rotation = Quat::from_rotation_y(random01(&mut seed) * std::f32::consts::TAU);

        let model_path = if has_oak_model && random01(&mut seed) > 0.62 {
            Some("models/oak-tree.glb#Scene0")
        } else if has_pine_model {
            Some("models/pine-tree.glb#Scene0")
        } else if has_oak_model {
            Some("models/oak-tree.glb#Scene0")
        } else {
            None
        };

        if let Some(path) = model_path {
            commands.spawn((
                WorldAssetRoot(asset_server.load(path)),
                Transform::from_xyz(x, ground, z)
                    .with_rotation(rotation)
                    .with_scale(Vec3::splat(scale)),
                WorldObstacle { radius: 0.78 * scale },
            ));
            continue;
        }

        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_mat.clone()),
            WorldObstacle { radius: 0.78 * scale },
            Transform::from_xyz(x, ground + 1.25 * scale, z)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale)),
        ));
        commands.spawn((
            Mesh3d(crown_a.clone()),
            MeshMaterial3d(pine_a.clone()),
            Transform::from_xyz(x, ground + 3.1 * scale, z)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale)),
        ));
        commands.spawn((
            Mesh3d(crown_b.clone()),
            MeshMaterial3d(pine_b.clone()),
            Transform::from_xyz(x, ground + 4.35 * scale, z)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale)),
        ));
    }
}

fn spawn_test_rocks(
    commands: &mut Commands,
    config: &EngineConfig,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let has_rock_model = Path::new("assets/models/mossy-boulder.glb").is_file();
    let mesh = meshes.add(Sphere::new(1.0));
    let material = materials.add(StandardMaterial {
        base_color: if config.rendering.style == "sky" { Color::srgb(0.43, 0.46, 0.49) } else { Color::srgb(0.29, 0.30, 0.28) },
        perceptual_roughness: 0.97,
        ..default()
    });
    let mut seed = config.world.seed ^ 0xA511_E9B3;

    for _ in 0..config.rocks.count {
        let angle = random01(&mut seed) * std::f32::consts::TAU;
        let radius = lerp(config.rocks.radius_min, config.rocks.radius_max, random01(&mut seed));
        let x = angle.cos() * radius;
        let z = angle.sin() * radius;
        let ground = height_at(x, z, &config.world);
        if ground < -0.2 { continue; }

        let size = lerp(config.rocks.scale_min, config.rocks.scale_max, random01(&mut seed));
        let scale = Vec3::new(size * 1.1, size * 0.7, size * 0.95);
        let rotation = Quat::from_rotation_y(random01(&mut seed) * 3.14);

        if has_rock_model {
            commands.spawn((
                WorldAssetRoot(asset_server.load("models/mossy-boulder.glb#Scene0")),
                Transform::from_xyz(x, ground, z)
                    .with_rotation(rotation)
                    .with_scale(Vec3::splat(size)),
                WorldObstacle { radius: size * 0.9 },
            ));
            continue;
        }

        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            WorldObstacle { radius: size * 0.85 },
            Transform::from_xyz(x, ground + scale.y * 0.62, z)
                .with_rotation(rotation)
                .with_scale(scale),
        ));
    }
}

fn random01(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*seed >> 8) as f32) / 16_777_216.0
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
