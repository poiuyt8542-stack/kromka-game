use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;

use crate::{
    interaction::ResourceInventory,
    player::PlayerCharacter,
    survival::SurvivalStats,
};

const SAVE_VERSION: u32 = 1;
const SAVE_PATH: &str = "saves/slot1.json";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SaveGame {
    version: u32,
    player_position: [f32; 3],
    player_rotation: [f32; 4],
    inventory: ResourceInventory,
    #[serde(default)]
    survival: SurvivalStats,
}

impl SaveGame {
    fn capture(
        transform: &Transform,
        inventory: ResourceInventory,
        survival: SurvivalStats,
    ) -> Self {
        Self {
            version: SAVE_VERSION,
            player_position: transform.translation.to_array(),
            player_rotation: transform.rotation.to_array(),
            inventory,
            survival,
        }
    }

    fn apply(
        &self,
        transform: &mut Transform,
        inventory: &mut ResourceInventory,
        survival: &mut SurvivalStats,
    ) {
        transform.translation = Vec3::from_array(self.player_position);
        transform.rotation = Quat::from_array(self.player_rotation).normalize();
        *inventory = self.inventory;
        *survival = self.survival;
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    players: Query<&Transform, With<PlayerCharacter>>,
    inventory: Res<ResourceInventory>,
    survival: Res<SurvivalStats>,
) {
    if !keyboard.just_pressed(KeyCode::F5) {
        return;
    }

    let Ok(player) = players.single() else {
        warn!("Kromka Engine: cannot save because the player is not available.");
        return;
    };

    let data = SaveGame::capture(player, *inventory, *survival);
    let encoded = match serde_json::to_string_pretty(&data) {
        Ok(value) => value,
        Err(error) => {
            error!("Kromka Engine: could not encode save slot: {error}");
            return;
        }
    };

    if let Err(error) = std::fs::create_dir_all("saves").and_then(|()| fs::write(SAVE_PATH, encoded)) {
        error!("Kromka Engine: could not write {SAVE_PATH}: {error}");
        return;
    }

    info!("Kromka Engine: game saved to {SAVE_PATH}.");
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut players: Query<&mut Transform, With<PlayerCharacter>>,
    mut inventory: ResMut<ResourceInventory>,
    mut survival: ResMut<SurvivalStats>,
) {
    if !keyboard.just_pressed(KeyCode::F9) {
        return;
    }

    let encoded = match fs::read_to_string(SAVE_PATH) {
        Ok(value) => value,
        Err(error) => {
            warn!("Kromka Engine: could not read {SAVE_PATH}: {error}");
            return;
        }
    };

    let data = match decode_save(&encoded) {
        Ok(value) => value,
        Err(error) => {
            error!("Kromka Engine: save slot is invalid: {error}");
            return;
        }
    };

    let Ok(mut player) = players.single_mut() else {
        warn!("Kromka Engine: cannot load because the player is not available.");
        return;
    };

    data.apply(&mut player, &mut inventory, &mut survival);
    info!("Kromka Engine: game loaded from {SAVE_PATH}.");
}

#[cfg(target_arch = "wasm32")]
pub fn save_game(keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::F5) {
        warn!("Kromka Engine: browser save storage is not implemented yet.");
    }
}

#[cfg(target_arch = "wasm32")]
pub fn load_game(keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::F9) {
        warn!("Kromka Engine: browser save storage is not implemented yet.");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_save(encoded: &str) -> Result<SaveGame, String> {
    let data: SaveGame =
        serde_json::from_str(encoded).map_err(|error| format!("invalid JSON: {error}"))?;

    if data.version != SAVE_VERSION {
        return Err(format!(
            "unsupported save version {}; expected {}",
            data.version, SAVE_VERSION
        ));
    }

    if data.player_position.iter().any(|value| !value.is_finite())
        || data.player_rotation.iter().any(|value| !value.is_finite())
    {
        return Err("player transform contains non-finite values".into());
    }

    let rotation_length_squared: f32 = data.player_rotation.iter().map(|value| value * value).sum();
    if rotation_length_squared < 0.0001 {
        return Err("player rotation quaternion is invalid".into());
    }

    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_save() -> SaveGame {
        SaveGame {
            version: SAVE_VERSION,
            player_position: [12.5, 3.0, -8.25],
            player_rotation: [0.0, 0.2474, 0.0, 0.9689],
            inventory: ResourceInventory {
                wood: 7,
                stone: 4,
                fiber: 2,
                berries: 9,
                ..Default::default()
            },
            survival: SurvivalStats {
                health: 83.0,
                hunger: 72.0,
                thirst: 64.0,
            },
        }
    }

    #[test]
    fn save_round_trip_preserves_player_inventory_and_survival() {
        let original = sample_save();
        let encoded = serde_json::to_string(&original).unwrap();
        let decoded = decode_save(&encoded).unwrap();

        assert_eq!(decoded, original);
    }

    #[test]
    fn save_rejects_unknown_version() {
        let mut data = sample_save();
        data.version = SAVE_VERSION + 1;
        let encoded = serde_json::to_string(&data).unwrap();

        assert!(decode_save(&encoded).unwrap_err().contains("unsupported save version"));
    }

    #[test]
    fn save_rejects_invalid_rotation() {
        let mut data = sample_save();
        data.player_rotation = [0.0; 4];
        let encoded = serde_json::to_string(&data).unwrap();

        assert!(decode_save(&encoded).unwrap_err().contains("quaternion"));
    }
}
