use bevy::{
    prelude::*,
    world_serialization::WorldInstanceReady,
};
use std::{path::Path, time::Duration};

use crate::{
    config::EngineConfig,
    player::PlayerCharacter,
    world::height_at,
};

#[derive(Clone, Copy)]
enum CreatureKind {
    Deer,
    Wolf,
}

#[derive(Component)]
struct Wildlife {
    kind: CreatureKind,
    home: Vec2,
    phase: f32,
    speed: f32,
    alert_radius: f32,
    ground_offset: f32,
}

#[derive(Resource)]
struct DeerGltfHandle(Handle<Gltf>);

#[derive(Resource)]
struct DeerAnimationBank {
    graph: Handle<AnimationGraph>,
    walk: AnimationNodeIndex,
}

pub fn spawn_creatures(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    config: Res<EngineConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let deer_spots = [(18.0, 5.0), (-24.0, 17.0)];

    if Path::new("assets/models/roe-deer.glb").is_file() {
        commands.insert_resource(DeerGltfHandle(asset_server.load("models/roe-deer.glb")));
        info!("Kromka Engine: deer GLB found; waiting for named animation clips.");
    } else {
        for (x, z) in deer_spots {
            spawn_placeholder(
                &mut commands,
                &mut meshes,
                &mut materials,
                &config,
                CreatureKind::Deer,
                x,
                z,
            );
        }
        warn!("Kromka Engine: roe-deer.glb missing; using simple deer placeholders.");
    }

    let wolf_x = 34.0;
    let wolf_z = -22.0;
    if Path::new("assets/models/wolf.glb").is_file() {
        commands.spawn((
            WorldAssetRoot(asset_server.load("models/wolf.glb#Scene0")),
            Transform::from_xyz(
                wolf_x,
                height_at(wolf_x, wolf_z, &config.world),
                wolf_z,
            ),
            Wildlife {
                kind: CreatureKind::Wolf,
                home: Vec2::new(wolf_x, wolf_z),
                phase: 1.7,
                speed: 2.6,
                alert_radius: 16.0,
                ground_offset: 0.0,
            },
        ));
        info!("Kromka Engine: static wolf GLB loaded; patrol/chase AI enabled.");
    } else {
        spawn_placeholder(
            &mut commands,
            &mut meshes,
            &mut materials,
            &config,
            CreatureKind::Wolf,
            wolf_x,
            wolf_z,
        );
        warn!("Kromka Engine: wolf.glb missing; using a placeholder wolf.");
    }
}

fn spawn_placeholder(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    config: &EngineConfig,
    kind: CreatureKind,
    x: f32,
    z: f32,
) {
    let (color, speed, radius, offset) = match kind {
        CreatureKind::Deer => (Color::srgb(0.48, 0.28, 0.13), 1.0, 7.0, 0.62),
        CreatureKind::Wolf => (Color::srgb(0.16, 0.18, 0.19), 2.6, 16.0, 0.56),
    };

    let mesh = meshes.add(Capsule3d::new(0.34, 0.92));
    let material = materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.9,
        ..default()
    });
    let home = Vec2::new(x, z);
    let ground = height_at(x, z, &config.world);

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_xyz(x, ground + offset, z),
        Wildlife {
            kind,
            home,
            phase: x * 0.11 + z * 0.07,
            speed,
            alert_radius: radius,
            ground_offset: offset,
        },
    ));
}

pub fn spawn_deer_when_ready(
    mut commands: Commands,
    deer_handle: Option<Res<DeerGltfHandle>>,
    asset_server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    config: Res<EngineConfig>,
    mut did_spawn: Local<bool>,
) {
    if *did_spawn {
        return;
    }

    let Some(handle) = deer_handle else {
        return;
    };

    if !asset_server.is_loaded_with_dependencies(&handle.0) {
        return;
    }

    let Some(gltf) = gltfs.get(&handle.0) else {
        return;
    };

    let Some(scene) = gltf.default_scene.clone() else {
        warn!("Kromka Engine: deer GLB has no default scene.");
        *did_spawn = true;
        return;
    };

    let Some(walk_clip) = select_walk_animation(gltf) else {
        warn!("Kromka Engine: deer model contains no named animation clips.");
        *did_spawn = true;
        return;
    };

    let (graph, nodes) = AnimationGraph::from_clips([walk_clip]);
    let graph_handle = graphs.add(graph);

    commands.insert_resource(DeerAnimationBank {
        graph: graph_handle,
        walk: nodes[0],
    });

    for (x, z, phase) in [(18.0, 5.0, 0.5), (-24.0, 17.0, 2.3)] {
        commands
            .spawn((
                WorldAssetRoot(scene.clone()),
                Transform::from_xyz(x, height_at(x, z, &config.world), z),
                Wildlife {
                    kind: CreatureKind::Deer,
                    home: Vec2::new(x, z),
                    phase,
                    speed: 1.0,
                    alert_radius: 7.0,
                    ground_offset: 0.0,
                },
            ))
            .observe(setup_deer_animation);
    }

    info!("Kromka Engine: deer animation graph prepared and deer instances spawned.");
    *did_spawn = true;
}

fn select_walk_animation(gltf: &Gltf) -> Option<Handle<AnimationClip>> {
    let mut entries: Vec<_> = gltf.named_animations.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));

    for preferred in ["walk", "trot", "idle", "graze"] {
        for (name, clip) in entries.iter().copied() {
            if name.to_ascii_lowercase().contains(preferred) {
                return Some(Handle::clone(clip));
            }
        }
    }

    entries.first().map(|(_, clip)| Handle::clone(clip))
}

fn setup_deer_animation(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    bank: Res<DeerAnimationBank>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
) {
    // WorldInstanceReady exposes the spawned root as an Entity value.
    // Children iterates by reference, so copy each child into the Entity stack.
    let mut stack = vec![ready.entity];

    while let Some(entity) = stack.pop() {
        if let Ok(child_entities) = children.get(entity) {
            for child in child_entities {
                stack.push(*child);
            }
        }

        if let Ok(mut player) = players.get_mut(entity) {
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut player, bank.walk, Duration::ZERO)
                .repeat();

            commands.entity(entity).insert((
                AnimationGraphHandle(bank.graph.clone()),
                transitions,
            ));
        }
    }
}

pub fn move_wildlife(
    time: Res<Time>,
    config: Res<EngineConfig>,
    players: Query<&Transform, With<PlayerCharacter>>,
    mut wildlife: Query<(&mut Transform, &mut Wildlife), Without<PlayerCharacter>>,
) {
    let dt = time.delta_secs().min(0.05);
    let player_position = players.single().ok().map(|transform| {
        Vec2::new(transform.translation.x, transform.translation.z)
    });

    for (mut transform, mut animal) in &mut wildlife {
        animal.phase += dt * 0.22;

        let current = Vec2::new(transform.translation.x, transform.translation.z);
        let mut target = animal.home
            + Vec2::new(animal.phase.cos(), (animal.phase * 0.83).sin()) * 5.0;

        if let (CreatureKind::Deer, Some(player)) = (animal.kind, player_position) {
            let distance = current.distance(player);
            if distance < 6.0 {
                let away = (current - player).normalize_or_zero();
                target = current + away * 8.0;
            }
        }

        if let (CreatureKind::Wolf, Some(player)) = (animal.kind, player_position) {
            if current.distance(player) < animal.alert_radius {
                target = player;
            }
        }

        let delta = target - current;
        let distance = delta.length();
        let stop_distance = match animal.kind {
            CreatureKind::Deer => 0.35,
            CreatureKind::Wolf => 2.4,
        };

        if distance > stop_distance {
            let direction = delta / distance;
            let step = animal.speed * dt.min((distance - stop_distance) / animal.speed.max(0.01));
            let next = current + direction * step;
            transform.translation.x = next.x;
            transform.translation.z = next.y;
            transform.rotation = Quat::from_rotation_y(direction.x.atan2(-direction.y));
        }

        let edge_limit = (config.world.shore_radius - 10.0).max(4.0);
        let position = Vec2::new(transform.translation.x, transform.translation.z);
        if position.length() > edge_limit {
            let safe = position.normalize() * edge_limit;
            transform.translation.x = safe.x;
            transform.translation.z = safe.y;
        }

        transform.translation.y = height_at(
            transform.translation.x,
            transform.translation.z,
            &config.world,
        ) + animal.ground_offset;
    }
}
