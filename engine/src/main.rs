mod camera;
mod config;
mod player;
mod rendering;
mod world;

use bevy::prelude::*;
use config::EngineConfig;

fn main() {
    let config = EngineConfig::load();

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.56, 0.73, 0.84)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.73, 0.79, 0.88),
            brightness: config.rendering.ambient_brightness,
            affects_lightmapped_meshes: true,
        })
        .insert_resource(config.clone())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: config.window.title.clone(),
                resolution: (config.window.width, config.window.height).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(
            Startup,
            (
                rendering::spawn_sun,
                rendering::spawn_ocean,
                world::build_island,
                player::spawn_player,
            ),
        )
        .add_systems(
            Update,
            (player::player_movement, player::follow_player),
        )
        .run();
}
