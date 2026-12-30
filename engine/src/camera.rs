use bevy::prelude::*;
use crate::config::EngineConfig;

#[derive(Component)]
pub struct EditorCamera;

pub fn spawn_editor_camera(mut commands: Commands, config: Res<EngineConfig>) {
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
        Transform::from_xyz(0.0, 30.0, 104.0)
            .looking_at(Vec3::new(0.0, 2.0, 0.0), Vec3::Y),
        EditorCamera,
    ));
}

pub fn editor_camera_controls(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut cameras: Query<&mut Transform, With<EditorCamera>>,
) {
    for mut transform in &mut cameras {
        let forward = transform.rotation * Vec3::NEG_Z;
        let right = transform.rotation * Vec3::X;
        let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        let flat_right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();
        let mut direction = Vec3::ZERO;

        if keyboard.pressed(KeyCode::KeyW) { direction += flat_forward; }
        if keyboard.pressed(KeyCode::KeyS) { direction -= flat_forward; }
        if keyboard.pressed(KeyCode::KeyD) { direction += flat_right; }
        if keyboard.pressed(KeyCode::KeyA) { direction -= flat_right; }
        if keyboard.pressed(KeyCode::Space) { direction += Vec3::Y; }
        if keyboard.pressed(KeyCode::ControlLeft) { direction -= Vec3::Y; }

        let speed = if keyboard.pressed(KeyCode::ShiftLeft) { 30.0 } else { 16.0 };
        if direction.length_squared() > 0.0 {
            transform.translation += direction.normalize() * speed * time.delta_secs();
        }

        let turn_speed = 1.25 * time.delta_secs();
        if keyboard.pressed(KeyCode::KeyQ) { transform.rotate_y(turn_speed); }
        if keyboard.pressed(KeyCode::KeyE) { transform.rotate_y(-turn_speed); }
    }
}
