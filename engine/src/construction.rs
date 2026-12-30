use bevy::prelude::*;

use crate::{
    config::EngineConfig,
    interaction::ResourceInventory,
    player::PlayerCharacter,
    world::{WorldObstacle, height_at},
};

const TILE_SIZE: f32 = 4.0;
const CAMPFIRE_SPACING: f32 = 3.5;

#[derive(Component)]
struct PlacedCampfire;
#[derive(Component)]
struct CampfireGlow { phase: f32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StructureKind { Foundation, Wall, Doorway, Window, Roof }

impl StructureKind {
    fn title(self) -> &'static str {
        match self {
            Self::Foundation => "Фундамент",
            Self::Wall => "Стена",
            Self::Doorway => "Дверной проём",
            Self::Window => "Оконный проём",
            Self::Roof => "Крыша",
        }
    }
    fn cost(self) -> (u32, u32, u32) {
        match self {
            Self::Foundation => (5, 3, 0),
            Self::Wall => (4, 0, 0),
            Self::Doorway => (4, 2, 0),
            Self::Window => (3, 0, 1),
            Self::Roof => (5, 0, 2),
        }
    }
    fn uses_wall_edge(self) -> bool {
        matches!(self, Self::Wall | Self::Doorway | Self::Window)
    }
}

#[derive(Resource)]
pub struct BuildMode {
    enabled: bool,
    selected: StructureKind,
    rotation: u8,
}
impl Default for BuildMode {
    fn default() -> Self {
        Self { enabled: false, selected: StructureKind::Foundation, rotation: 0 }
    }
}
#[derive(Component)]
struct BuildHud;

#[derive(Component, Clone, Copy, Debug)]
struct PlacedStructure { cell_x: i32, cell_z: i32, slot: u8, kind: StructureKind }

#[derive(Resource)]
struct StructureAssets {
    foundation: Handle<Mesh>,
    wall: Handle<Mesh>,
    post: Handle<Mesh>,
    beam: Handle<Mesh>,
    window_pane: Handle<Mesh>,
    roof_panel: Handle<Mesh>,
    wood: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
}

pub fn prepare_build_assets(
    mut commands: Commands,
    config: Res<EngineConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let sky = config.rendering.style == "sky";
    let wood = materials.add(StandardMaterial {
        base_color: if sky { Color::srgb(0.57, 0.39, 0.24) } else { Color::srgb(0.35, 0.20, 0.11) },
        perceptual_roughness: 0.9,
        ..default()
    });
    let stone = materials.add(StandardMaterial {
        base_color: if sky { Color::srgb(0.54, 0.56, 0.57) } else { Color::srgb(0.31, 0.32, 0.31) },
        perceptual_roughness: 0.98,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.42, 0.72, 0.86, 0.30),
        perceptual_roughness: 0.12,
        metallic: 0.05,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.insert_resource(StructureAssets {
        foundation: meshes.add(Cuboid::new(TILE_SIZE, 0.24, TILE_SIZE)),
        wall: meshes.add(Cuboid::new(TILE_SIZE, 2.8, 0.22)),
        post: meshes.add(Cuboid::new(0.26, 2.8, 0.28)),
        beam: meshes.add(Cuboid::new(TILE_SIZE, 0.26, 0.28)),
        window_pane: meshes.add(Cuboid::new(2.75, 1.45, 0.045)),
        roof_panel: meshes.add(Cuboid::new(4.25, 0.2, 2.35)),
        wood, stone, glass,
    });
}

pub fn spawn_build_hud(mut commands: Commands) {
    commands.spawn((
        Text::new("СТРОИТЕЛЬСТВО\nT — включить режим"),
        TextFont { font_size: FontSize::Px(15.0), ..default() },
        TextColor(Color::srgb(0.96, 0.94, 0.86)),
        Node {
            position_type: PositionType::Absolute,
            right: px(14), bottom: px(92), padding: UiRect::all(px(11)),
            max_width: Val::Px(330.0), ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.055, 0.045, 0.78)),
        BuildHud,
    ));
}

pub fn update_build_mode_and_place(
    keyboard: Res<ButtonInput<KeyCode>>,
    config: Res<EngineConfig>,
    players: Query<&Transform, With<PlayerCharacter>>,
    structures: Query<&PlacedStructure>,
    mut mode: ResMut<BuildMode>,
    mut inventory: ResMut<ResourceInventory>,
    assets: Res<StructureAssets>,
    mut commands: Commands,
) {
    if keyboard.just_pressed(KeyCode::KeyT) {
        mode.enabled = !mode.enabled;
        info!("Kromka Engine: build mode {}.", if mode.enabled { "enabled" } else { "disabled" });
    }
    if keyboard.just_pressed(KeyCode::Escape) { mode.enabled = false; }
    if !mode.enabled { return; }

    if keyboard.just_pressed(KeyCode::Digit1) { mode.selected = StructureKind::Foundation; }
    if keyboard.just_pressed(KeyCode::Digit2) { mode.selected = StructureKind::Wall; }
    if keyboard.just_pressed(KeyCode::Digit3) { mode.selected = StructureKind::Doorway; }
    if keyboard.just_pressed(KeyCode::Digit4) { mode.selected = StructureKind::Window; }
    if keyboard.just_pressed(KeyCode::Digit5) { mode.selected = StructureKind::Roof; }
    if keyboard.just_pressed(KeyCode::KeyR) { mode.rotation = (mode.rotation + 1) % 4; }
    if !keyboard.just_pressed(KeyCode::Enter) { return; }

    let Ok(player) = players.single() else { return; };
    let forward = player.rotation * Vec3::NEG_Z;
    let target = player.translation + forward * TILE_SIZE;
    let cell_x = snap_to_cell(target.x);
    let cell_z = snap_to_cell(target.z);
    let kind = mode.selected;
    let (wood_cost, stone_cost, fiber_cost) = kind.cost();

    if inventory.wood < wood_cost || inventory.stone < stone_cost || inventory.fiber < fiber_cost {
        info!("Kromka Engine: {} needs {} wood, {} stone and {} fiber.",
            kind.title(), wood_cost, stone_cost, fiber_cost);
        return;
    }

    if kind != StructureKind::Foundation {
        let has_foundation = structures.iter().any(|piece| piece.cell_x == cell_x
            && piece.cell_z == cell_z && piece.kind == StructureKind::Foundation);
        if !has_foundation {
            info!("Kromka Engine: place a foundation in this tile first.");
            return;
        }
    }
    if kind == StructureKind::Roof {
        let wall_count = structures.iter().filter(|piece| piece.cell_x == cell_x
            && piece.cell_z == cell_z && piece.kind.uses_wall_edge()).count();
        if wall_count < 2 {
            info!("Kromka Engine: add at least two wall sections before the roof.");
            return;
        }
    }

    let (x, z, yaw, slot) = structure_anchor(cell_x, cell_z, kind, mode.rotation);
    let edge_limit = (config.world.shore_radius - 6.0).max(4.0);
    if Vec2::new(x, z).length() > edge_limit {
        info!("Kromka Engine: this building tile is too close to the shoreline.");
        return;
    }
    let ground = height_at(x, z, &config.world);
    if ground <= config.world.water_level + 0.2 {
        info!("Kromka Engine: cannot build on water.");
        return;
    }
    if structures.iter().any(|piece| piece.cell_x == cell_x && piece.cell_z == cell_z && piece.slot == slot) {
        info!("Kromka Engine: this building edge or tile is already occupied.");
        return;
    }

    inventory.wood -= wood_cost;
    inventory.stone -= stone_cost;
    inventory.fiber -= fiber_cost;

    let mut root = commands.spawn((
        Transform::from_xyz(x, ground, z).with_rotation(Quat::from_rotation_y(yaw)),
        PlacedStructure { cell_x, cell_z, slot, kind },
    ));
    if matches!(kind, StructureKind::Wall | StructureKind::Window) {
        root.insert(WorldObstacle { radius: 2.1 });
    }
    root.with_children(|parent| match kind {
        StructureKind::Foundation => {
            parent.spawn((Mesh3d(assets.foundation.clone()), MeshMaterial3d(assets.stone.clone()),
                Transform::from_xyz(0.0, 0.12, 0.0)));
        }
        StructureKind::Wall => {
            parent.spawn((Mesh3d(assets.wall.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(0.0, 1.4, 0.0)));
        }
        StructureKind::Doorway => {
            parent.spawn((Mesh3d(assets.post.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(-1.86, 1.4, 0.0)));
            parent.spawn((Mesh3d(assets.post.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(1.86, 1.4, 0.0)));
            parent.spawn((Mesh3d(assets.beam.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(0.0, 2.66, 0.0)));
        }
        StructureKind::Window => {
            parent.spawn((Mesh3d(assets.post.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(-1.86, 1.4, 0.0).with_scale(Vec3::new(1.0, 0.72, 1.0))));
            parent.spawn((Mesh3d(assets.post.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(1.86, 1.4, 0.0).with_scale(Vec3::new(1.0, 0.72, 1.0))));
            parent.spawn((Mesh3d(assets.beam.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(0.0, 2.55, 0.0)));
            parent.spawn((Mesh3d(assets.beam.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(0.0, 0.36, 0.0)));
            parent.spawn((Mesh3d(assets.window_pane.clone()), MeshMaterial3d(assets.glass.clone()),
                Transform::from_xyz(0.0, 1.46, 0.0)));
        }
        StructureKind::Roof => {
            parent.spawn((Mesh3d(assets.roof_panel.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(0.0, 3.35, -0.95).with_rotation(Quat::from_rotation_x(0.42))));
            parent.spawn((Mesh3d(assets.roof_panel.clone()), MeshMaterial3d(assets.wood.clone()),
                Transform::from_xyz(0.0, 3.35, 0.95).with_rotation(Quat::from_rotation_x(-0.42))));
        }
    });
    info!("Kromka Engine: placed {}.", kind.title());
}

pub fn update_build_hud(
    mode: Res<BuildMode>,
    inventory: Res<ResourceInventory>,
    mut labels: Query<&mut Text, With<BuildHud>>,
) {
    if !mode.is_changed() && !inventory.is_changed() { return; }
    let Ok(mut text) = labels.single_mut() else { return; };
    if !mode.enabled {
        text.0 = "СТРОИТЕЛЬСТВО\nT — включить режим".into();
        return;
    }
    let (wood, stone, fiber) = mode.selected.cost();
    text.0 = format!(
        "СТРОИТЕЛЬСТВО: {}\n1 фундамент | 2 стена | 3 дверь\n4 окно | 5 крыша | R поворот\nEnter — поставить | Esc — выход\nЦена: дерево {}  камень {}  волокно {}\nВ наличии: {} / {} / {}",
        mode.selected.title(), wood, stone, fiber, inventory.wood, inventory.stone, inventory.fiber
    );
}

fn snap_to_cell(value: f32) -> i32 { (value / TILE_SIZE).round() as i32 }

fn structure_anchor(cell_x: i32, cell_z: i32, kind: StructureKind, rotation: u8) -> (f32, f32, f32, u8) {
    let center_x = cell_x as f32 * TILE_SIZE;
    let center_z = cell_z as f32 * TILE_SIZE;
    if matches!(kind, StructureKind::Foundation | StructureKind::Roof) {
        return (center_x, center_z, rotation as f32 * std::f32::consts::FRAC_PI_2,
            if kind == StructureKind::Foundation { 4 } else { 5 });
    }
    match rotation % 4 {
        0 => (center_x, center_z - TILE_SIZE * 0.5, 0.0, 0),
        1 => (center_x + TILE_SIZE * 0.5, center_z, std::f32::consts::FRAC_PI_2, 1),
        2 => (center_x, center_z + TILE_SIZE * 0.5, 0.0, 2),
        _ => (center_x - TILE_SIZE * 0.5, center_z, std::f32::consts::FRAC_PI_2, 3),
    }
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
    if !keyboard.just_pressed(KeyCode::KeyB) || inventory.campfires == 0 { return; }
    let Ok(player) = players.single() else { return; };
    let forward = player.rotation * Vec3::NEG_Z;
    let target = player.translation + forward * 3.0;
    let flat_position = Vec2::new(target.x, target.z);
    let edge_limit = (config.world.shore_radius - 10.0).max(4.0);

    if flat_position.length() > edge_limit {
        info!("Kromka Engine: too close to the shoreline to place a campfire.");
        return;
    }
    if existing.iter().any(|transform| Vec2::new(transform.translation.x, transform.translation.z)
        .distance(flat_position) < CAMPFIRE_SPACING) {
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
        base_color: Color::srgb(0.22, 0.24, 0.23), perceptual_roughness: 0.98, ..default()
    });
    let log_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.105, 0.045), perceptual_roughness: 0.96, ..default()
    });
    let flame_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.31, 0.035),
        emissive: Color::srgb(4.0, 0.75, 0.08).to_linear(),
        unlit: true, ..default()
    });

    commands.spawn((Mesh3d(stone_mesh), MeshMaterial3d(stone_material),
        Transform::from_xyz(target.x, ground + 0.09, target.z), PlacedCampfire));
    commands.spawn((Mesh3d(log_mesh.clone()), MeshMaterial3d(log_material.clone()),
        Transform::from_xyz(target.x, ground + 0.26, target.z)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))));
    commands.spawn((Mesh3d(log_mesh), MeshMaterial3d(log_material),
        Transform::from_xyz(target.x, ground + 0.30, target.z)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
                * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))));
    commands.spawn((Mesh3d(flame_mesh), MeshMaterial3d(flame_material),
        Transform::from_xyz(target.x, ground + 0.72, target.z)
            .with_scale(Vec3::new(0.8, 1.0, 0.8))));
    commands.spawn((
        Transform::from_xyz(target.x, ground + 0.95, target.z),
        PointLight {
            color: Color::srgb(1.0, 0.39, 0.12), intensity: 780.0, range: 11.0, radius: 0.32,
            shadow_maps_enabled: false, ..default()
        },
        CampfireGlow { phase: target.x * 0.7 + target.z * 0.3 },
    ));
    inventory.campfires -= 1;
    info!("Kromka Engine: campfire placed.");
}

pub fn animate_campfires(time: Res<Time>, mut lights: Query<(&mut PointLight, &CampfireGlow)>) {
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
        assert!(Vec2::new(2.0, 3.0).distance(Vec2::new(4.0, 3.0)) < CAMPFIRE_SPACING);
    }
    #[test]
    fn campfire_spacing_accepts_separated_positions() {
        assert!(Vec2::new(2.0, 3.0).distance(Vec2::new(8.0, 3.0)) >= CAMPFIRE_SPACING);
    }
    #[test]
    fn building_grid_snaps_to_four_meter_tiles() {
        assert_eq!(snap_to_cell(3.8), 1);
        assert_eq!(snap_to_cell(-4.2), -1);
    }
    #[test]
    fn wall_edges_have_four_distinct_sides() {
        let placements: Vec<_> = (0..4)
            .map(|side| structure_anchor(2, -1, StructureKind::Wall, side).3)
            .collect();
        assert_eq!(placements, vec![0, 1, 2, 3]);
    }
}
