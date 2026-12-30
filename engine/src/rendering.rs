use bevy::{light::VolumetricLight, prelude::*};
use crate::config::EngineConfig;

#[derive(Component)]
pub struct SunLight;

pub fn spawn_sun(mut commands: Commands, config: Res<EngineConfig>) {
    let mut sun = commands.spawn((
        SunLight,
        DirectionalLight {
            illuminance: config.rendering.sun_illuminance,
            shadow_maps_enabled: config.rendering.shadows,
            ..default()
        },
        Transform::from_rotation(
            Quat::from_rotation_x(-0.88) * Quat::from_rotation_y(-0.42),
        ),
    ));

    if config.rendering.style == "sky" && config.rendering.profile == "high" {
        sun.insert(VolumetricLight);
    }
}

pub fn spawn_ocean(
    mut commands: Commands,
    config: Res<EngineConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let extent = config.world.island_half_extent * 1.7;
    let water_mesh = meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(extent)));
    let water_color = if config.rendering.style == "sky" {
        Color::srgba(0.20, 0.48, 0.68, config.rendering.water_opacity)
    } else {
        Color::srgba(0.035, 0.16, 0.22, config.rendering.water_opacity)
    };
    let water_material = materials.add(StandardMaterial {
        base_color: water_color,
        perceptual_roughness: config.rendering.water_roughness,
        metallic: 0.08,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    commands.spawn((
        Mesh3d(water_mesh),
        MeshMaterial3d(water_material),
        Transform::from_xyz(0.0, config.world.water_level, 0.0),
    ));
}
