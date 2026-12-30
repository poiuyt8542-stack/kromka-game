mod camera;
mod config;
mod construction;
mod creatures;
mod environment;
mod interaction;
mod player;
mod rendering;
mod save;
mod survival;
mod world;

use bevy::prelude::*;
use config::EngineConfig;
use interaction::ResourceInventory;
use survival::SurvivalStats;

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
        .insert_resource(ResourceInventory::default())
        .insert_resource(SurvivalStats::default())
        .init_resource::<construction::BuildMode>()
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
                interaction::spawn_pickups,
                interaction::spawn_inventory_hud,
                survival::spawn_survival_hud,
                environment::spawn_weather_entities,
                environment::spawn_environment_hud,
                creatures::spawn_creatures,
                construction::prepare_build_assets,
                construction::spawn_build_hud,
            ),
        )
        .add_systems(
            Update,
            (
                player::player_movement,
                player::follow_player,
                interaction::collect_nearby,
                interaction::update_pickup_respawns,
                interaction::update_inventory_hud,
                survival::update_survival,
                survival::handle_survival_items,
                survival::craft_items,
                survival::update_survival_hud,
                creatures::spawn_deer_when_ready,
                creatures::move_wildlife,
                construction::place_campfire,
                construction::update_build_mode_and_place,
                construction::update_build_hud,
                construction::animate_campfires,
                environment::update_environment,
                save::save_game,
                save::load_game,
            ),
        )
        .run();
}
