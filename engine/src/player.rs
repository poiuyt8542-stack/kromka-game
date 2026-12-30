use bevy::prelude::*;

use crate::{
    config::EngineConfig,
    world::height_at,
};
use std::path::Path;

#[derive(Component)]
pub struct PlayerCharacter {
    yaw: f32,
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
    ));

    if Path::new("assets/models/player.glb").is_file() {
        player_root.insert(WorldAssetRoot(asset_server.load("models/player.glb#Scene0")));
        info!("Kromka Engine: loaded assets/models/player.glb");
    } else {
        player_root.insert((
            Mesh3d(body_mesh),
            MeshMaterial3d(body_material),
        ));
        info!("Kromka Engine: player.glb missing; using capsule placeholder.");
    }

    let fog_color = config.rendering.fog_color;
    commands.spawn((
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

    info!("Kromka Engine: basic third-person player controller spawned.");
}

pub fn player_movement(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    config: Res<EngineConfig>,
    mut players: Query<(&mut Transform, &mut PlayerCharacter)>,
) {
    let dt = time.delta_secs().min(0.05);

    for (mut transform, mut player) in &mut players {
        let turn = 1.9 * dt;
        if keyboard.pressed(KeyCode::KeyQ) {
            player.yaw -= turn;
        }
        if keyboard.pressed(KeyCode::KeyE) {
            player.yaw += turn;
        }

        let forward = Vec3::new(player.yaw.sin(), 0.0, -player.yaw.cos());
        let right = Vec3::new(-forward.z, 0.0, forward.x);
        let mut movement = Vec3::ZERO;

        if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
            movement += forward;
        }
        if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
            movement -= forward;
        }
        if keyboard.pressed(KeyCode::KeyD) {
            movement += right;
        }
        if keyboard.pressed(KeyCode::KeyA) {
            movement -= right;
        }

        let speed = if keyboard.pressed(KeyCode::ShiftLeft) {
            config.player.sprint_speed
        } else {
            config.player.walk_speed
        };

        if movement.length_squared() > 0.0 {
            transform.translation += movement.normalize() * speed * dt;
        }

        let edge_limit = (config.world.shore_radius - config.player.edge_margin).max(4.0);
        let distance = Vec2::new(transform.translation.x, transform.translation.z).length();
        if distance > edge_limit {
            let direction = Vec2::new(transform.translation.x, transform.translation.z).normalize();
            transform.translation.x = direction.x * edge_limit;
            transform.translation.z = direction.y * edge_limit;
        }

        let ground = height_at(transform.translation.x, transform.translation.z, &config.world);
        transform.translation.y = ground + 0.84;
        transform.rotation = Quat::from_rotation_y(player.yaw);
    }
}

pub fn follow_player(
    players: Query<(&Transform, &PlayerCharacter)>,
    mut cameras: Query<&mut Transform, (With<PlayerFollowCamera>, Without<PlayerCharacter>)>,
) {
    let Ok((player_transform, player)) = players.single() else {
        return;
    };

    let forward = Vec3::new(player.yaw.sin(), 0.0, -player.yaw.cos());
    let target = player_transform.translation + Vec3::Y * 0.58;

    for mut camera in &mut cameras {
        camera.translation = player_transform.translation - forward * 6.5 + Vec3::Y * 3.1;
        camera.look_at(target, Vec3::Y);
    }
}
