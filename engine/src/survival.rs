use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::interaction::ResourceInventory;

const MAX_STAT: f32 = 100.0;

#[derive(Resource, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurvivalStats {
    pub health: f32,
    pub hunger: f32,
    pub thirst: f32,
}

impl Default for SurvivalStats {
    fn default() -> Self {
        Self {
            health: MAX_STAT,
            hunger: MAX_STAT,
            thirst: MAX_STAT,
        }
    }
}

#[derive(Component)]
struct SurvivalHud;

pub fn spawn_survival_hud(mut commands: Commands) {
    commands.spawn((
        Text::new("ВЫЖИВАНИЕ\nЗдоровье: 100   Голод: 100   Жажда: 100\nH — есть ягоды | J — пить воду | M — аптечка\nC — создать аптечку | V — создать костёр | B — поставить костёр"),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::srgb(0.96, 0.95, 0.88)),
        Node {
            position_type: PositionType::Absolute,
            top: px(14),
            right: px(14),
            padding: UiRect::all(px(12)),
            max_width: Val::Px(430.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.055, 0.045, 0.78)),
        SurvivalHud,
    ));
}

pub fn update_survival(time: Res<Time>, mut stats: ResMut<SurvivalStats>) {
    let delta = time.delta_secs().min(0.1);
    advance_survival(&mut stats, delta);
}

fn advance_survival(stats: &mut SurvivalStats, seconds: f32) {
    let dt = seconds.max(0.0);
    stats.hunger = (stats.hunger - 0.075 * dt).clamp(0.0, MAX_STAT);
    stats.thirst = (stats.thirst - 0.12 * dt).clamp(0.0, MAX_STAT);

    let starvation_damage = if stats.hunger <= 0.0 { 0.35 } else { 0.0 };
    let dehydration_damage = if stats.thirst <= 0.0 { 0.7 } else { 0.0 };
    stats.health = (stats.health - (starvation_damage + dehydration_damage) * dt)
        .clamp(0.0, MAX_STAT);
}

pub fn handle_survival_items(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut inventory: ResMut<ResourceInventory>,
    mut stats: ResMut<SurvivalStats>,
) {
    if keyboard.just_pressed(KeyCode::KeyH) && inventory.berries > 0 && stats.hunger < MAX_STAT {
        inventory.berries -= 1;
        stats.hunger = (stats.hunger + 24.0).min(MAX_STAT);
        stats.thirst = (stats.thirst + 3.0).min(MAX_STAT);
        info!("Kromka Engine: ate berries.");
    }

    if keyboard.just_pressed(KeyCode::KeyJ) && inventory.water > 0 && stats.thirst < MAX_STAT {
        inventory.water -= 1;
        stats.thirst = (stats.thirst + 36.0).min(MAX_STAT);
        info!("Kromka Engine: drank water.");
    }

    if keyboard.just_pressed(KeyCode::KeyM) && inventory.bandages > 0 && stats.health < MAX_STAT {
        inventory.bandages -= 1;
        stats.health = (stats.health + 38.0).min(MAX_STAT);
        info!("Kromka Engine: used a bandage.");
    }
}

pub fn craft_items(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut inventory: ResMut<ResourceInventory>,
) {
    if keyboard.just_pressed(KeyCode::KeyC) {
        if inventory.fiber >= 3 && inventory.berries >= 2 {
            inventory.fiber -= 3;
            inventory.berries -= 2;
            inventory.bandages += 1;
            info!("Kromka Engine: crafted one bandage (3 fiber + 2 berries).");
        } else {
            info!("Kromka Engine: bandage recipe needs 3 fiber and 2 berries.");
        }
    }

    if keyboard.just_pressed(KeyCode::KeyV) {
        if inventory.wood >= 5 && inventory.stone >= 3 {
            inventory.wood -= 5;
            inventory.stone -= 3;
            inventory.campfires += 1;
            info!("Kromka Engine: crafted one campfire kit (5 wood + 3 stone).");
        } else {
            info!("Kromka Engine: campfire recipe needs 5 wood and 3 stone.");
        }
    }
}

pub fn update_survival_hud(
    stats: Res<SurvivalStats>,
    mut labels: Query<&mut Text, With<SurvivalHud>>,
) {
    if !stats.is_changed() {
        return;
    }

    let Ok(mut text) = labels.single_mut() else {
        return;
    };

    text.0 = format!(
        "ВЫЖИВАНИЕ\nЗдоровье: {:.0}   Голод: {:.0}   Жажда: {:.0}\nH — есть ягоды | J — пить воду | M — аптечка\nC — создать аптечку | V — создать костёр | B — поставить костёр",
        stats.health, stats.hunger, stats.thirst
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hunger_and_thirst_decrease_over_time() {
        let mut stats = SurvivalStats::default();
        advance_survival(&mut stats, 10.0);
        assert!(stats.hunger < 100.0);
        assert!(stats.thirst < 100.0);
        assert_eq!(stats.health, 100.0);
    }

    #[test]
    fn starvation_and_dehydration_damage_health() {
        let mut stats = SurvivalStats {
            health: 100.0,
            hunger: 0.0,
            thirst: 0.0,
        };
        advance_survival(&mut stats, 10.0);
        assert!(stats.health < 100.0);
        assert_eq!(stats.hunger, 0.0);
        assert_eq!(stats.thirst, 0.0);
    }

    #[test]
    fn survival_values_never_exceed_bounds() {
        let mut stats = SurvivalStats {
            health: 2.0,
            hunger: 0.0,
            thirst: 0.0,
        };
        advance_survival(&mut stats, 1000.0);
        assert!((0.0..=100.0).contains(&stats.health));
    }
}
