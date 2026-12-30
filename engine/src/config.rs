use bevy::prelude::Resource;
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Resource, Clone, Debug, Deserialize)]
#[serde(default)]
pub struct EngineConfig {
    pub version: u32,
    pub window: WindowConfig,
    pub world: WorldConfig,
    pub rendering: RenderingConfig,
    pub vegetation: VegetationConfig,
    pub rocks: RockConfig,
    pub player: PlayerConfig,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct WorldConfig {
    pub seed: u32,
    pub island_half_extent: f32,
    pub terrain_segments: usize,
    pub shore_radius: f32,
    pub inland_radius: f32,
    pub base_height: f32,
    pub hill_height: f32,
    pub water_level: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct RenderingConfig {
    pub profile: String,
    pub style: String,
    pub ambient_brightness: f32,
    pub sun_illuminance: f32,
    pub shadows: bool,
    pub water_opacity: f32,
    pub water_roughness: f32,
    pub fog_color: [f32; 3],
    pub fog_start: f32,
    pub fog_end: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct VegetationConfig {
    pub trees: usize,
    pub radius_min: f32,
    pub radius_max: f32,
    pub scale_min: f32,
    pub scale_max: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct RockConfig {
    pub count: usize,
    pub radius_min: f32,
    pub radius_max: f32,
    pub scale_min: f32,
    pub scale_max: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    pub walk_speed: f32,
    pub sprint_speed: f32,
    pub edge_margin: f32,
    pub jump_speed: f32,
    pub gravity: f32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            version: 1,
            window: WindowConfig::default(),
            world: WorldConfig::default(),
            rendering: RenderingConfig::default(),
            vegetation: VegetationConfig::default(),
            rocks: RockConfig::default(),
            player: PlayerConfig::default(),
        }
    }
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self { title: "Kromka Engine 0.2 — Island Runtime".into(), width: 1440, height: 900 }
    }
}
impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            seed: 1042,
            island_half_extent: 112.0,
            terrain_segments: 144,
            shore_radius: 96.0,
            inland_radius: 66.0,
            base_height: -2.15,
            hill_height: 5.8,
            water_level: -1.55,
        }
    }
}
impl Default for RenderingConfig {
    fn default() -> Self {
        Self {
            profile: "balanced".into(),
            style: "natural".into(),
            ambient_brightness: 135.0,
            sun_illuminance: 18_000.0,
            shadows: true,
            water_opacity: 0.88,
            water_roughness: 0.2,
            fog_color: [0.62, 0.70, 0.73],
            fog_start: 28.0,
            fog_end: 130.0,
        }
    }
}
impl Default for VegetationConfig {
    fn default() -> Self {
        Self { trees: 92, radius_min: 14.0, radius_max: 52.0, scale_min: 0.72, scale_max: 1.44 }
    }
}
impl Default for RockConfig {
    fn default() -> Self {
        Self { count: 34, radius_min: 20.0, radius_max: 68.0, scale_min: 0.45, scale_max: 1.60 }
    }
}
impl Default for PlayerConfig {
    fn default() -> Self {
        Self { walk_speed: 5.5, sprint_speed: 8.5, edge_margin: 18.0, jump_speed: 6.4, gravity: 18.0 }
    }
}

impl EngineConfig {
    pub fn load() -> Self {
        let candidates = [
            Path::new("game-data/kromka.json"),
            Path::new("engine/game-data/kromka.json"),
        ];

        for path in candidates {
            if !path.exists() {
                continue;
            }
            match fs::read_to_string(path)
                .map_err(|error| error.to_string())
                .and_then(|raw| serde_json::from_str::<Self>(&raw).map_err(|error| error.to_string()))
            {
                Ok(mut config) => match config.validate() {
                    Ok(()) => {
                        config.apply_quality_profile();
                        println!("[Kromka Engine] Loaded game settings from {}", path.display());
                        return config;
                    }
                    Err(error) => eprintln!("[Kromka Engine] Invalid game settings ({}): {}. Using safe defaults.", path.display(), error),
                },
                Err(error) => eprintln!("[Kromka Engine] Could not read game settings ({}): {}. Using safe defaults.", path.display(), error),
            }
        }

        println!("[Kromka Engine] No game-data/kromka.json found; using built-in defaults.");
        Self::default()
    }

    pub fn apply_quality_profile(&mut self) {
        match self.rendering.profile.as_str() {
            "low" => {
                self.rendering.shadows = false;
                self.world.terrain_segments = self.world.terrain_segments.min(96);
            }
            "balanced" => {}
            "high" => {
                self.rendering.shadows = true;
                self.world.terrain_segments = self.world.terrain_segments.max(192).min(512);
            }
            _ => {
                eprintln!("[Kromka Engine] Unknown quality profile '{}'; using balanced settings.", self.rendering.profile);
                self.rendering.profile = "balanced".into();
            }
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!("unsupported config version {}", self.version));
        }
        if self.window.width < 640 || self.window.height < 360 {
            return Err("window must be at least 640x360".into());
        }
        if !(32.0..=1000.0).contains(&self.world.island_half_extent) {
            return Err("world.island_half_extent must be between 32 and 1000".into());
        }
        if !(24..=512).contains(&self.world.terrain_segments) {
            return Err("world.terrain_segments must be between 24 and 512".into());
        }
        if self.world.inland_radius <= 0.0 || self.world.shore_radius <= self.world.inland_radius {
            return Err("world.shore_radius must be larger than world.inland_radius > 0".into());
        }
        if self.vegetation.radius_max < self.vegetation.radius_min
            || self.rocks.radius_max < self.rocks.radius_min
            || self.vegetation.scale_max < self.vegetation.scale_min
            || self.rocks.scale_max < self.rocks.scale_min
        {
            return Err("spawn max values must be greater than or equal to min values".into());
        }
        if !(0.0..=1.0).contains(&self.rendering.water_opacity)
            || !(0.02..=1.0).contains(&self.rendering.water_roughness)
        {
            return Err("water opacity and roughness must be within supported ranges".into());
        }
        if !matches!(self.rendering.style.as_str(), "natural" | "sky") {
            return Err("rendering.style must be either 'natural' or 'sky'".into());
        }
        if self.rendering.fog_end <= self.rendering.fog_start {
            return Err("rendering.fog_end must be greater than rendering.fog_start".into());
        }
        if self.player.walk_speed <= 0.0
            || self.player.sprint_speed < self.player.walk_speed
            || self.player.edge_margin < 0.0
            || self.player.jump_speed <= 0.0
            || self.player.gravity <= 0.0
        {
            return Err("player speeds, jump_speed and gravity must be positive; sprint_speed >= walk_speed".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_game_data_is_valid() {
        let config: EngineConfig =
            serde_json::from_str(include_str!("../game-data/kromka.json")).unwrap();
        config.validate().unwrap();
    }

    #[test]
    fn defaults_are_valid() {
        EngineConfig::default().validate().unwrap();
    }

    #[test]
    fn low_profile_disables_shadows_and_caps_terrain_detail() {
        let mut config = EngineConfig::default();
        config.rendering.profile = "low".into();
        config.apply_quality_profile();
        assert!(!config.rendering.shadows);
        assert!(config.world.terrain_segments <= 96);
    }

    #[test]
    fn high_profile_raises_terrain_detail_and_enables_shadows() {
        let mut config = EngineConfig::default();
        config.rendering.profile = "high".into();
        config.apply_quality_profile();
        assert!(config.rendering.shadows);
        assert!(config.world.terrain_segments >= 192);
    }

    #[test]
    fn accepts_sky_visual_style() {
        let mut config = EngineConfig::default();
        config.rendering.style = "sky".into();
        config.validate().unwrap();
    }

    #[test]
    fn rejects_unknown_visual_style() {
        let mut config = EngineConfig::default();
        config.rendering.style = "cinematic".into();
        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_invalid_player_physics() {
        let mut config = EngineConfig::default();
        config.player.gravity = 0.0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_invalid_terrain_density() {
        let mut config = EngineConfig::default();
        config.world.terrain_segments = 2_000;
        assert!(config.validate().is_err());
    }
}
