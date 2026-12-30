use bevy::prelude::*;

use crate::{
    config::EngineConfig,
    player::PlayerCharacter,
    rendering::SunLight,
};

const DAY_LENGTH_SECONDS: f32 = 600.0;
const WEATHER_LOOP_SECONDS: f32 = 480.0;
const RAIN_START: f32 = 240.0;
const FOG_START: f32 = 360.0;
const CLEAR_AGAIN: f32 = 420.0;
const RAIN_RADIUS: f32 = 21.0;
const RAIN_HEIGHT: f32 = 23.0;

#[derive(Component)]
struct SkyCloud { origin: Vec3, phase: f32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WeatherKind {
    Clear,
    Rain,
    Fog,
}

impl WeatherKind {
    fn label(self) -> &'static str {
        match self {
            Self::Clear => "Ясно",
            Self::Rain => "Дождь",
            Self::Fog => "Туман",
        }
    }
}

#[derive(Resource)]
struct EnvironmentClock {
    elapsed: f32,
    hour: f32,
    daylight: f32,
    weather: WeatherKind,
}

impl Default for EnvironmentClock {
    fn default() -> Self {
        Self {
            elapsed: 0.0,
            hour: 8.0,
            daylight: daylight_at(8.0),
            weather: WeatherKind::Clear,
        }
    }
}

#[derive(Component)]
struct EnvironmentHud;

#[derive(Component)]
struct RainParticle {
    offset: Vec3,
}

pub fn spawn_weather_entities(
    mut commands: Commands,
    config: Res<EngineConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.init_resource::<EnvironmentClock>();

    let count = match config.rendering.profile.as_str() {
        "low" => 70,
        "high" => 220,
        _ => 130,
    };

    let rain_mesh = meshes.add(Cuboid::new(0.018, 0.62, 0.018));
    let rain_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.64, 0.79, 0.96, 0.72),
        emissive: Color::srgb(0.12, 0.2, 0.32).to_linear(),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    let mut seed = config.world.seed ^ 0x92D6_8CA2;
    for _ in 0..count {
        let x = (random01(&mut seed) * 2.0 - 1.0) * RAIN_RADIUS;
        let z = (random01(&mut seed) * 2.0 - 1.0) * RAIN_RADIUS;
        let y = random01(&mut seed) * RAIN_HEIGHT;

        commands.spawn((
            Mesh3d(rain_mesh.clone()),
            MeshMaterial3d(rain_material.clone()),
            Transform::from_xyz(x, y, z),
            Visibility::Hidden,
            RainParticle {
                offset: Vec3::new(x, y, z),
            },
        ));
    }

    if config.rendering.style == "sky" {
        spawn_sky_clouds(&mut commands, &mut meshes, &mut materials, config.rendering.profile == "low");
    }
}

pub fn spawn_environment_hud(mut commands: Commands) {
    commands.spawn((
        Text::new("08:00  |  Ясно"),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.96, 0.91)),
        Node {
            position_type: PositionType::Absolute,
            left: px(14),
            bottom: px(14),
            padding: UiRect::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.055, 0.045, 0.78)),
        EnvironmentHud,
    ));
}

pub fn update_environment(
    time: Res<Time>,
    config: Res<EngineConfig>,
    mut clock: ResMut<EnvironmentClock>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), (With<SunLight>, Without<SkyCloud>, Without<RainParticle>, Without<PlayerCharacter>)>,
    mut fogs: Query<&mut DistanceFog>,
    players: Query<&Transform, With<PlayerCharacter>>,
    mut rain_particles: Query<(&mut Transform, &mut Visibility, &RainParticle), (Without<SkyCloud>, Without<PlayerCharacter>)>,
    mut labels: Query<&mut Text, With<EnvironmentHud>>,
    mut clouds: Query<(&mut Transform, &SkyCloud), Without<PlayerCharacter>>,
) {
    clock.elapsed += time.delta_secs().max(0.0);
    clock.hour = (8.0 + clock.elapsed / DAY_LENGTH_SECONDS * 24.0) % 24.0;
    let solar_elevation = solar_elevation_at(clock.hour);
    clock.daylight = solar_elevation.sin().max(0.0);
    clock.weather = weather_at(clock.elapsed);

    let daylight = clock.daylight;
    let weather = clock.weather;

    let sky_style = config.rendering.style == "sky";
    if let Ok((mut light, mut transform)) = sun.single_mut() {
        light.illuminance = config.rendering.sun_illuminance * daylight.powf(if sky_style { 0.68 } else { 0.82 });
        light.color = if daylight < 0.03 {
            if sky_style { Color::srgb(0.44, 0.55, 0.82) } else { Color::srgb(0.34, 0.43, 0.68) }
        } else if sky_style {
            Color::srgb(1.0, 0.92, 0.78)
        } else {
            Color::srgb(1.0, 0.90 + daylight * 0.08, 0.72 + daylight * 0.26)
        };
        light.shadow_maps_enabled = config.rendering.shadows && daylight > 0.035;
        transform.rotation =
            Quat::from_rotation_y(-0.42) * Quat::from_rotation_x(-solar_elevation);
    }

    ambient.brightness = config.rendering.ambient_brightness
        * if sky_style { 0.22 + daylight * 0.78 } else { 0.075 + daylight * 0.925 };
    ambient.color = if daylight < 0.03 {
        if sky_style { Color::srgb(0.38, 0.45, 0.70) } else { Color::srgb(0.27, 0.34, 0.55) }
    } else if sky_style {
        Color::srgb(0.79, 0.85, 0.98)
    } else {
        Color::srgb(0.73, 0.79, 0.88)
    };

    let mut sky = if sky_style {
        mix_rgb([0.075, 0.10, 0.24], [0.34, 0.69, 0.92], daylight)
    } else {
        mix_rgb([0.012, 0.024, 0.065], [0.56, 0.73, 0.84], daylight)
    };
    if weather == WeatherKind::Rain {
        sky = scale_rgb(sky, 0.72);
    } else if weather == WeatherKind::Fog {
        sky = mix_rgb(sky, [0.48, 0.53, 0.56], 0.58);
    }
    clear_color.0 = Color::srgb(sky[0], sky[1], sky[2]);

    let (fog_start, fog_end, fog_rgb) = match weather {
        WeatherKind::Clear => (
            config.rendering.fog_start,
            if sky_style { config.rendering.fog_end * 1.12 } else { config.rendering.fog_end },
            if sky_style { mix_rgb([0.30, 0.39, 0.65], [0.70, 0.82, 0.93], daylight) }
            else { mix_rgb([0.15, 0.20, 0.34], config.rendering.fog_color, daylight) },
        ),
        WeatherKind::Rain => (
            config.rendering.fog_start * 0.68,
            config.rendering.fog_end * 0.66,
            if sky_style { [0.47, 0.58, 0.72] } else { [0.28, 0.35, 0.41] },
        ),
        WeatherKind::Fog => (
            config.rendering.fog_start * 0.28,
            config.rendering.fog_end * 0.30,
            if sky_style { [0.67, 0.75, 0.82] } else { [0.53, 0.58, 0.59] },
        ),
    };

    for mut fog in &mut fogs {
        fog.color = Color::srgb(fog_rgb[0], fog_rgb[1], fog_rgb[2]);
        fog.falloff = FogFalloff::Linear {
            start: fog_start.max(2.0),
            end: fog_end.max(fog_start + 4.0),
        };
    }

    let player_position = players.single().ok().map(|player| player.translation);
    for (mut transform, mut visibility, particle) in &mut rain_particles {
        if weather != WeatherKind::Rain {
            *visibility = Visibility::Hidden;
            continue;
        }

        let Some(player) = player_position else {
            *visibility = Visibility::Hidden;
            continue;
        };

        let fall = (particle.offset.y - clock.elapsed * 17.5).rem_euclid(RAIN_HEIGHT);
        transform.translation = player
            + Vec3::new(particle.offset.x, 2.0 + fall, particle.offset.z);
        *visibility = Visibility::Visible;
    }

    let elapsed = clock.elapsed;
    for (mut transform, cloud) in &mut clouds {
        transform.translation.x = cloud.origin.x + (elapsed * 0.035 + cloud.phase).sin() * 1.4;
        transform.translation.y = cloud.origin.y + (elapsed * 0.12 + cloud.phase).sin() * 0.22;
    }

    if let Ok(mut label) = labels.single_mut() {
        let hours = clock.hour.floor() as u32;
        let minutes = ((clock.hour.fract() * 60.0).floor() as u32).min(59);
        label.0 = format!("{hours:02}:{minutes:02}  |  {}", weather.label());
    }
}


fn spawn_sky_clouds(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    low_quality: bool,
) {
    let mesh = meshes.add(Sphere::new(1.0));
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.91, 0.95, 1.0),
        emissive: Color::srgb(0.025, 0.04, 0.07).to_linear(),
        perceptual_roughness: 1.0,
        ..default()
    });
    let banks = [
        Vec3::new(-55.0, 19.0, -104.0),
        Vec3::new(0.0, 23.0, -112.0),
        Vec3::new(56.0, 20.0, -103.0),
        Vec3::new(-108.0, 18.0, -28.0),
        Vec3::new(108.0, 20.0, 24.0),
        Vec3::new(-52.0, 22.0, 106.0),
        Vec3::new(48.0, 21.0, 108.0),
    ];
    let puffs = [
        (Vec3::new(-4.2, 0.0, 0.0), Vec3::new(5.8, 2.7, 3.7)),
        (Vec3::new(0.0, 1.2, -1.3), Vec3::new(6.7, 3.6, 4.2)),
        (Vec3::new(4.8, 0.1, 0.8), Vec3::new(5.3, 2.6, 3.5)),
        (Vec3::new(-1.2, -0.4, 3.2), Vec3::new(6.1, 2.4, 3.7)),
        (Vec3::new(2.2, 1.7, -3.4), Vec3::new(4.7, 3.4, 3.1)),
    ];

    for (bank_index, center) in banks.into_iter().enumerate() {
        for (puff_index, (offset, scale)) in puffs.iter().enumerate() {
            if low_quality && puff_index > 2 { continue; }
            let origin = center + *offset;
            let variation = 1.0 + ((bank_index * 7 + puff_index * 3) % 5) as f32 * 0.035;
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(origin).with_scale(*scale * variation),
                SkyCloud { origin, phase: (bank_index * 11 + puff_index * 5) as f32 * 0.31 },
            ));
        }
    }
}

fn solar_elevation_at(hour: f32) -> f32 {
    (((hour - 6.0) / 12.0) * std::f32::consts::PI).sin()
        * std::f32::consts::FRAC_PI_2
}

fn daylight_at(hour: f32) -> f32 {
    solar_elevation_at(hour).sin().max(0.0)
}

fn weather_at(elapsed: f32) -> WeatherKind {
    let phase = elapsed.rem_euclid(WEATHER_LOOP_SECONDS);
    if (RAIN_START..FOG_START).contains(&phase) {
        WeatherKind::Rain
    } else if (FOG_START..CLEAR_AGAIN).contains(&phase) {
        WeatherKind::Fog
    } else {
        WeatherKind::Clear
    }
}

fn mix_rgb(a: [f32; 3], b: [f32; 3], amount: f32) -> [f32; 3] {
    let t = amount.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn scale_rgb(rgb: [f32; 3], scale: f32) -> [f32; 3] {
    [rgb[0] * scale, rgb[1] * scale, rgb[2] * scale]
}

fn random01(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*seed >> 8) as f32) / 16_777_216.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sun_is_high_at_midday_and_below_horizon_at_midnight() {
        assert!((daylight_at(12.0) - 1.0).abs() < 0.0001);
        assert!(daylight_at(0.0) < 0.0001);
        assert!(daylight_at(6.0) < 0.0001);
        assert!(daylight_at(18.0) < 0.0001);
    }

    #[test]
    fn weather_cycle_contains_rain_and_fog_intervals() {
        assert_eq!(weather_at(0.0), WeatherKind::Clear);
        assert_eq!(weather_at(250.0), WeatherKind::Rain);
        assert_eq!(weather_at(370.0), WeatherKind::Fog);
        assert_eq!(weather_at(450.0), WeatherKind::Clear);
    }

    #[test]
    fn sky_color_blending_stays_in_valid_range() {
        let mixed = mix_rgb([0.01, 0.02, 0.03], [0.8, 0.9, 1.0], 0.5);
        assert!(mixed.iter().all(|channel| (0.0..=1.0).contains(channel)));
    }
}
