use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    light::VolumetricFog,
    post_process::bloom::Bloom,
    prelude::*,
};

use crate::{
    config::EngineConfig,
    world::{WorldObstacle, height_at},
};

#[derive(Component)]
pub struct PlayerCharacter {
    yaw: f32,
}

#[derive(Component, Default)]
pub struct PlayerMotion {
    vertical_velocity: f32,
    grounded: bool,
}

#[derive(Component)]
pub struct PlayerFollowCamera;

pub fn spawn_player(
    mut commands: Commands,
    config: Res<EngineConfig>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ground = height_at(0.0, 0.0, &config.world);
    let body_mesh = meshes.add(Capsule3d::new(0.38, 0.9));
    let body_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.31, 0.36),
        perceptual_roughness: 0.86,
        ..default()
    });

    let mut player_root = commands.spawn((
        Transform::from_xyz(0.0, ground + 0.84, 0.0),
        PlayerCharacter { yaw: 0.0 },
        PlayerMotion { vertical_velocity: 0.0, grounded: true },
    ));

    if std::path::Path::new("assets/models/player.glb").is_file() {
        player_root.insert(WorldAssetRoot(asset_server.load("models/player.glb#Scene0")));
        info!("Kromka Engine: loaded assets/models/player.glb");
    } else {
        player_root.insert((Mesh3d(body_mesh), MeshMaterial3d(body_material)));
        info!("Kromka Engine: player.glb missing; using capsule placeholder.");
    }

    let fog_color = config.rendering.fog_color;
    let mut camera = commands.spawn((
        Camera3d::default(),
        DistanceFog {
            color: Color::srgb(fog_color[0], fog_color[1], fog_color[2]),
            falloff: FogFalloff::Linear {
                start: config.rendering.fog_start,
                end: config.rendering.fog_end,
            },
            ..default()
        },
        Transform::from_xyz(0.0, ground + 4.0, 7.0)
            .looking_at(Vec3::new(0.0, ground + 0.8, 0.0), Vec3::Y),
        PlayerFollowCamera,
    ));

    if config.rendering.style == "sky" {
        camera.insert((Tonemapping::TonyMcMapface, Bloom::NATURAL));
        #[cfg(not(target_arch = "wasm32"))]
        if config.rendering.profile == "high" {
            camera.insert(VolumetricFog {
                ambient_intensity: 0.0,
                step_count: 32,
                ..default()
            });
        }
    }

    info!("Kromka Engine: player controller with jumping and obstacle collision spawned.");
}

pub fn player_movement(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    config: Res<EngineConfig>,
    obstacles: Query<(&Transform, &WorldObstacle), Without<PlayerCharacter>>,
    mut players: Query<(&mut Transform, &mut PlayerCharacter, &mut PlayerMotion)>,
) {
    let dt = time.delta_secs().min(0.05);

    for (mut transform, mut player, mut motion) in &mut players {
        let turn = 1.9 * dt;
        if keyboard.pressed(KeyCode::KeyQ) { player.yaw -= turn; }
        if keyboard.pressed(KeyCode::KeyE) { player.yaw += turn; }

        let forward = Vec3::new(player.yaw.sin(), 0.0, -player.yaw.cos());
        let right = Vec3::new(-forward.z, 0.0, forward.x);
        let mut movement = Vec3::ZERO;
        if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) { movement += forward; }
        if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) { movement -= forward; }
        if keyboard.pressed(KeyCode::KeyD) { movement += right; }
        if keyboard.pressed(KeyCode::KeyA) { movement -= right; }

        let speed = if keyboard.pressed(KeyCode::ShiftLeft) {
            config.player.sprint_speed
        } else {
            config.player.walk_speed
        };

        let mut horizontal = Vec2::new(transform.translation.x, transform.translation.z);
        if movement.length_squared() > 0.0 {
            let step = movement.normalize() * speed * dt;
            horizontal += Vec2::new(step.x, step.z);
        }

        // Approximate the player capsule and obstacles as horizontal circles.
        for (obstacle_transform, obstacle) in &obstacles {
            let center = Vec2::new(obstacle_transform.translation.x, obstacle_transform.translation.z);
            let delta = horizontal - center;
            let minimum_distance = obstacle.radius + 0.44;
            let distance = delta.length();
            if distance < minimum_distance {
                let normal = if distance > 0.0001 { delta / distance } else { Vec2::X };
                horizontal = center + normal * minimum_distance;
            }
        }

        let edge_limit = (config.world.shore_radius - config.player.edge_margin).max(4.0);
        if horizontal.length() > edge_limit {
            horizontal = horizontal.normalize() * edge_limit;
        }
        transform.translation.x = horizontal.x;
        transform.translation.z = horizontal.y;

        if keyboard.just_pressed(KeyCode::Space) && motion.grounded {
            motion.vertical_velocity = config.player.jump_speed;
            motion.grounded = false;
        }
        if !motion.grounded {
            motion.vertical_velocity -= config.player.gravity * dt;
            transform.translation.y += motion.vertical_velocity * dt;
        }

        let ground_y = height_at(transform.translation.x, transform.translation.z, &config.world) + 0.84;
        if transform.translation.y <= ground_y {
            transform.translation.y = ground_y;
            motion.vertical_velocity = 0.0;
            motion.grounded = true;
        }

        transform.rotation = Quat::from_rotation_y(player.yaw);
    }
}

pub fn follow_player(
    players: Query<(&Transform, &PlayerCharacter)>,
    mut cameras: Query<&mut Transform, (With<PlayerFollowCamera>, Without<PlayerCharacter>)>,
) {
    let Ok((player_transform, player)) = players.single() else { return; };
    let forward = Vec3::new(player.yaw.sin(), 0.0, -player.yaw.cos());
    let target = player_transform.translation + Vec3::Y * 0.58;

    for mut camera in &mut cameras {
        camera.translation = player_transform.translation - forward * 6.5 + Vec3::Y * 3.1;
        camera.look_at(target, Vec3::Y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_collision_resolution_reaches_minimum_separation() {
        let center = Vec2::new(2.0, 3.0);
        let proposed = Vec2::new(2.1, 3.0);
        let minimum = 1.5;
        let delta = proposed - center;
        let distance = delta.length();
        let normal = if distance > 0.0001 { delta / distance } else { Vec2::X };
        let resolved = center + normal * minimum;
        assert!((resolved.distance(center) - minimum).abs() < 0.0001);
    }
}
