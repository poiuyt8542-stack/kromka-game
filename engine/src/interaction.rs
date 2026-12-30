use bevy::prelude::*;

use crate::{config::EngineConfig, player::PlayerCharacter, world::height_at};

#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ResourceInventory {
    pub wood: u32,
    pub stone: u32,
    pub fiber: u32,
    pub berries: u32,
    pub water: u32,
    pub bandages: u32,
    pub campfires: u32,
}

#[derive(Component)]
struct InventoryHud;

#[derive(Clone, Copy, Debug)]
enum PickupKind {
    Wood,
    Stone,
    Fiber,
    Berries,
    Water,
}

#[derive(Component)]
struct ResourcePickup {
    kind: PickupKind,
    amount: u32,
    active: bool,
    respawn_at: f32,
}

pub fn spawn_pickups(
    mut commands: Commands,
    config: Res<EngineConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let meshes = [
        meshes.add(Cylinder::new(0.22, 0.78)),
        meshes.add(Sphere::new(0.38)),
        meshes.add(Capsule3d::new(0.13, 0.48)),
        meshes.add(Sphere::new(0.25)),
        meshes.add(Sphere::new(0.22)),
    ];

    let materials = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.36, 0.19, 0.08),
            perceptual_roughness: 0.92,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.34, 0.36, 0.35),
            perceptual_roughness: 0.98,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.43, 0.18),
            perceptual_roughness: 0.95,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.12, 0.16),
            perceptual_roughness: 0.55,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.55, 0.82),
            perceptual_roughness: 0.2,
            metallic: 0.08,
            ..default()
        }),
    ];

    let spots: [(PickupKind, f32, f32, u32); 10] = [
        (PickupKind::Wood, -5.0, -5.0, 3),
        (PickupKind::Wood, 6.0, 5.0, 3),
        (PickupKind::Stone, 6.0, -6.0, 2),
        (PickupKind::Stone, -8.0, 3.0, 2),
        (PickupKind::Fiber, -5.0, 8.0, 2),
        (PickupKind::Fiber, 8.0, 3.0, 2),
        (PickupKind::Berries, 10.0, -4.0, 3),
        (PickupKind::Berries, -10.0, -6.0, 3),
        (PickupKind::Water, 3.0, 11.0, 2),
        (PickupKind::Water, -3.0, -11.0, 2),
    ];

    for (kind, x, z, amount) in spots {
        let index = match kind {
            PickupKind::Wood => 0,
            PickupKind::Stone => 1,
            PickupKind::Fiber => 2,
            PickupKind::Berries => 3,
            PickupKind::Water => 4,
        };
        let ground = height_at(x, z, &config.world);

        commands.spawn((
            Mesh3d(meshes[index].clone()),
            MeshMaterial3d(materials[index].clone()),
            Transform::from_xyz(x, ground + 0.42, z),
            Visibility::Visible,
            ResourcePickup {
                kind,
                amount,
                active: true,
                respawn_at: 0.0,
            },
        ));
    }

    info!("Kromka Engine: ten test resource pickups spawned.");
}

pub fn spawn_inventory_hud(mut commands: Commands) {
    commands.spawn((
        Text::new(
            "KROMKA ENGINE\n\
             WASD — движение | Q/E — поворот | Shift — бег | Space — прыжок\n\
             F — собрать ресурс рядом | F5 — сохранить | F9 — загрузить | F5 — сохранить | F9 — загрузить\n\
             Дерево: 0   Камень: 0   Волокно: 0   Ягоды: 0   Вода: 0",
        ),
        TextFont {
            font_size: FontSize::Px(17.0),
            ..default()
        },
        TextColor(Color::srgb(0.94, 0.96, 0.91)),
        Node {
            position_type: PositionType::Absolute,
            top: px(14),
            left: px(14),
            padding: UiRect::all(px(12)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.055, 0.045, 0.78)),
        InventoryHud,
    ));
}

pub fn collect_nearby(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    players: Query<&Transform, With<PlayerCharacter>>,
    mut pickups: Query<(Entity, &Transform, &mut ResourcePickup, &mut Visibility)>,
    mut inventory: ResMut<ResourceInventory>,
) {
    if !keyboard.just_pressed(KeyCode::KeyF) {
        return;
    }

    let Ok(player) = players.single() else {
        return;
    };

    let player_position = Vec2::new(player.translation.x, player.translation.z);

    for (entity, transform, mut pickup, mut visibility) in &mut pickups {
        if !pickup.active {
            continue;
        }

        let pickup_position = Vec2::new(transform.translation.x, transform.translation.z);
        if pickup_position.distance(player_position) > 2.8 {
            continue;
        }

        match pickup.kind {
            PickupKind::Wood => inventory.wood += pickup.amount,
            PickupKind::Stone => inventory.stone += pickup.amount,
            PickupKind::Fiber => inventory.fiber += pickup.amount,
            PickupKind::Berries => inventory.berries += pickup.amount,
            PickupKind::Water => inventory.water += pickup.amount,
        }

        pickup.active = false;
        pickup.respawn_at = time.elapsed_secs() + 45.0;
        *visibility = Visibility::Hidden;

        info!("Collected resource pickup {:?} x{} (entity {:?}).", pickup.kind, pickup.amount, entity);
        break;
    }
}

pub fn update_pickup_respawns(
    time: Res<Time>,
    mut pickups: Query<(&mut ResourcePickup, &mut Visibility)>,
) {
    for (mut pickup, mut visibility) in &mut pickups {
        if !pickup.active && time.elapsed_secs() >= pickup.respawn_at {
            pickup.active = true;
            *visibility = Visibility::Visible;
        }
    }
}

pub fn update_inventory_hud(
    inventory: Res<ResourceInventory>,
    mut labels: Query<&mut Text, With<InventoryHud>>,
) {
    if !inventory.is_changed() {
        return;
    }

    let Ok(mut text) = labels.single_mut() else {
        return;
    };

    text.0 = format!(
        "KROMKA ENGINE\n\
         WASD — движение | Q/E — поворот | Shift — бег | Space — прыжок\n\
         F — собрать ресурс рядом\n\
         Дерево: {}   Камень: {}   Волокно: {}   Ягоды: {}   Вода: {} | Аптечки: {} | Костры: {}",
        inventory.wood,
        inventory.stone,
        inventory.fiber,
        inventory.berries,
        inventory.water,
        inventory.bandages,
        inventory.campfires
    );
}
