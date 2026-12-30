use bevy::prelude::*;

use crate::{
    config::EngineConfig,
    interaction::ResourceInventory,
    player::PlayerCharacter,
    world::height_at,
};

const CAMPFIRE_SPACING: f32 = 3.5;

#[derive(Component)]
struct PlacedCampfire;

#[derive(Component)]
struct CampfireGlow {
    phase: f32,
}

pub fn place_campfire(
    keyboard: Res<ButtonInput<KeyCode>>,
    config: Res<EngineConfig>,
    players: Query<&Transform, With<PlayerCharacter>>,
    existing: Query<&Transform, With<PlacedCampfire>>,
    mut inventory: ResMut<ResourceInventory>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyB) || inventory.campfires == 0 {
        return;
    }

    let Ok(player) = players.single() else {
        return;
    };

    let forward = player.rotation * Vec3::NEG_Z;
    let target = player.translation + forward * 3.0;
    let flat_position = Vec2::new(target.x, target.z);
    let edge_limit = (config.world.shore_radius - 3.0).max(4.0);

    if flat_position.length() > edge_limit {
        info!("Kromka Engine: too close to the shoreline to place a campfire.");
        return;
    }

    if existing.iter().any(|transform| {
        Vec2::new(transform.translation.x, transform.translation.z)
            .distance(flat_position) < CAMPFIRE_SPACING
    }) {
        info!("Kromka Engine: campfires need more space between them.");
        return;
    }

    let ground = height_at(target.x, target.z, &config.world);
    if ground <= config.world.water_level + 0.2 {
        info!("Kromka Engine: cannot place a campfire in water.");
        return;
    }

    let stone_mesh = meshes.add(Cylinder::new(0.78, 0.18));
    let log_mesh = meshes.add(Cylinder::new(0.13, 1.45));
    let flame_mesh = meshes.add(Capsule3d::new(0.19, 0.42));

    let stone_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.24, 0.23),
        perceptual_roughness: 0.98,
        ..default()
    });
    let log_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.105, 0.045),
        perceptual_roughness: 0.96,
        ..default()
    });
    let flame_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.31, 0.035),
        emissive: Color::srgb(4.0, 0.75, 0.08).to_linear(),
        unlit: true,
        ..default()
    });

    commands.spawn((
        Mesh3d(stone_mesh),
        MeshMaterial3d(stone_material),
        Transform::from_xyz(target.x, ground + 0.09, target.z),
        PlacedCampfire,
    ));

    commands.spawn((
        Mesh3d(log_mesh.clone()),
        MeshMaterial3d(log_material.clone()),
        Transform::from_xyz(target.x, ground + 0.26, target.z)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    ));
    commands.spawn((
        Mesh3d(log_mesh),
        MeshMaterial3d(log_material),
        Transform::from_xyz(target.x, ground + 0.30, target.z)
            .with_rotation(
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
                    * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            ),
    ));
    commands.spawn((
        Mesh3d(flame_mesh),
        MeshMaterial3d(flame_material),
        Transform::from_xyz(target.x, ground + 0.72, target.z)
            .with_scale(Vec3::new(0.8, 1.0, 0.8)),
    ));
    commands.spawn((
        Transform::from_xyz(target.x, ground + 0.95, target.z),
        PointLight {
            color: Color::srgb(1.0, 0.39, 0.12),
            intensity: 780.0,
            range: 11.0,
            radius: 0.32,
            shadow_maps_enabled: false,
            ..default()
        },
        CampfireGlow {
            phase: target.x * 0.7 + target.z * 0.3,
        },
    ));

    inventory.campfires -= 1;
    info!("Kromka Engine: campfire placed.");
}

pub fn animate_campfires(
    time: Res<Time>,
    mut lights: Query<(&mut PointLight, &CampfireGlow)>,
) {
    let elapsed = time.elapsed_secs();
    for (mut light, glow) in &mut lights {
        let flicker = (elapsed * 7.3 + glow.phase).sin() * 65.0
            + (elapsed * 13.1 + glow.phase * 1.7).cos() * 28.0;
        light.intensity = (780.0 + flicker).max(500.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campfire_spacing_rejects_nearby_positions() {
        let a = Vec2::new(2.0, 3.0);
        let b = Vec2::new(4.0, 3.0);
        assert!(a.distance(b) < CAMPFIRE_SPACING);
    }

    #[test]
    fn campfire_spacing_accepts_separated_positions() {
        let a = Vec2::new(2.0, 3.0);
        let b = Vec2::new(8.0, 3.0);
        assert!(a.distance(b) >= CAMPFIRE_SPACING);
    }
}
