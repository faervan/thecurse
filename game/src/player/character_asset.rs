use std::collections::HashSet;

use bevy::{
    animation::{AnimatedBy, AnimationTargetId},
    world_serialization::WorldInstanceReady,
};

use crate::{
    assets::gltf_loading::{GltfAssetPath, GltfLoadingHandle},
    player::animation::MOVEMENT_ANIMATION_SPEED,
    prelude::*,
};

pub(super) fn plugin(app: &mut App) {
    app.load_assets_with(load_player_assets);
}

#[derive(Resource, TypePath)]
pub(super) struct PlayerCharacterHandle {
    _scene: Handle<WorldAsset>,
    idle_clip: Handle<AnimationClip>,
    run_clip: Handle<AnimationClip>,
}

#[derive(Reflect, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PlayerAnimationLabel {
    #[default]
    Idle = 0,
    Running = 1,
}

#[derive(Resource)]
pub(super) struct PlayerCharacterAnimations {
    pub animations: [AnimationNodeIndex; 2],
}

impl PlayerCharacterAnimations {
    pub const ARMS_MASK: u32 = (1 << MASK_GROUP_LEFT_ARM) | (1 << MASK_GROUP_RIGHT_ARM);
    pub const LEGS_MASK: u32 = (1 << MASK_GROUP_LEFT_LEG) | (1 << MASK_GROUP_RIGHT_LEG);
    pub const FULL_MASK: u32 =
        (1 << MASK_GROUP_MAIN_BODY) | (1 << MASK_GROUP_HEAD) | Self::ARMS_MASK | Self::LEGS_MASK;
}

impl GltfAssetPath for PlayerCharacterHandle {
    const PATH: &'static str = "models/Player.glb";
}

fn load_player_assets(
    handle: GltfLoadingHandle<PlayerCharacterHandle>,
    world: &mut World,
) -> PlayerCharacterHandle {
    let gltf = handle.get_gltf(world);

    #[cfg(debug_assertions)]
    info!("Player animations:\n{:#?}", gltf.named_animations.keys());

    let scene = gltf
        .default_scene
        .clone()
        .expect("No default scene in the gltf");

    PlayerCharacterHandle {
        _scene: scene,
        idle_clip: gltf.named_animations["Idle"].clone(),
        run_clip: gltf.named_animations["Run"].clone(),
    }
}

//
// See <https://bevy.org/examples/animation/animation-masks/>
//
const MASK_GROUP_HEAD: u32 = 0;
const MASK_GROUP_LEFT_ARM: u32 = 1;
const MASK_GROUP_RIGHT_ARM: u32 = 2;
const MASK_GROUP_LEFT_LEG: u32 = 3;
const MASK_GROUP_RIGHT_LEG: u32 = 4;
const MASK_GROUP_MAIN_BODY: u32 = MASK_GROUP_PATHS.len() as _;

/// Bones are separated with a '/'. Bone chains belonging to the same mask group are separated with
/// a ':'.
const MASK_GROUP_PATHS: [&str; 5] = [
    "CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-spine.004/DEF-spine.005",
    "CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.L:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-breast.L",
    "CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.R:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-breast.R",
    "CharacterArmature/DEF-spine/DEF-thigh.L:CharacterArmature/DEF-spine/DEF-pelvis.L",
    "CharacterArmature/DEF-spine/DEF-thigh.R:CharacterArmature/DEF-spine/DEF-pelvis.R",
];

pub(super) fn instance_ready_setup_masks(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    mut animation_graphs: ResMut<Assets<AnimationGraph>>,
    player_character: Res<PlayerCharacterHandle>,
    mut animation_player: Query<&mut AnimationPlayer>,
    query: Query<(Option<&Children>, &Name, Option<&AnimationTargetId>)>,
) {
    let this = query
        .get(event.entity)
        .expect("PlayerCharacter already despawned?");
    let Some(scene_entity) = this.0.and_then(|c| c.iter().next()) else {
        panic!("No scene child");
    };
    let Ok((scene_children, scene_name, _)) = query.get(scene_entity) else {
        panic!("Scene despawned");
    };
    assert_eq!(&**scene_name, "Scene");

    let mut bone_leaves = HashSet::new();
    let mut child_entities = HashSet::new();

    let Some(children) = scene_children else {
        panic!("No Player armature");
    };
    let animation_player_entity = children.iter().next().expect("No Player armature");

    // Build a collection of all "leaf" bones, including their ancestor path.
    traverse_bone_hierarchy(
        &mut bone_leaves,
        &query,
        vec![],
        children,
        &mut child_entities,
    );

    // A mask group may be composed of multiple disjoint bone chains.
    let mask_group_prefixes: Vec<(u32, Vec<Name>)> =
        MASK_GROUP_PATHS
            .iter()
            .enumerate()
            .fold(vec![], |mut acc, (index, prefix)| {
                prefix.split(':').for_each(|prefix| {
                    let prefix: Vec<_> = prefix.split('/').map(Name::new).collect();
                    acc.push((index as u32, prefix));
                });
                acc
            });

    let mut animation_graph = AnimationGraph::new();
    // Should this be add_blend? or an additive blend node?
    let blend_node = animation_graph.add_blend(1.0, animation_graph.root);

    let clips = [&player_character.idle_clip, &player_character.run_clip];
    let animation_nodes = std::array::from_fn(|node_id| {
        let mask = if node_id == 0 { 0 } else { 0x3f };
        let weight = 1.0;
        animation_graph.add_clip_with_mask(clips[node_id].clone(), mask, weight, blend_node)
    });

    let mut all_animation_target_ids = HashSet::new();
    // Add all bones to their mask group.
    'outer: for leave in bone_leaves {
        for (mask_group_index, prefix) in &mask_group_prefixes {
            if leave.starts_with(prefix) {
                for chain_length in prefix.len()..=leave.len() {
                    let animation_target_id =
                        AnimationTargetId::from_names(leave[..chain_length].iter());

                    animation_graph
                        .add_target_to_mask_group(animation_target_id, *mask_group_index);

                    all_animation_target_ids.insert(animation_target_id);
                }
                continue 'outer;
            }
        }
    }

    // Add "prefix bones", which are bones that are in none of the normal mask groups, as they are
    // the roots of the bones in the mask groups.
    for (_, prefix_chain) in mask_group_prefixes {
        for i in 0..prefix_chain.len() {
            let animation_target_id = AnimationTargetId::from_names(prefix_chain[..i].iter());

            if all_animation_target_ids.insert(animation_target_id) {
                animation_graph.add_target_to_mask_group(animation_target_id, MASK_GROUP_MAIN_BODY);

                all_animation_target_ids.insert(animation_target_id);
            }
        }
    }

    let animation_graph = animation_graphs.add(animation_graph);
    commands
        .entity(animation_player_entity)
        .insert(AnimationGraphHandle(animation_graph));

    commands.insert_resource(PlayerCharacterAnimations {
        animations: animation_nodes,
    });

    // Remove animation targets that aren't in any of the mask groups. If we
    // don't do that, those bones will play all animations at once, which is
    // ugly.
    for entity in child_entities {
        if let Ok((_, _, Some(animation_target_id))) = query.get(entity)
            && !all_animation_target_ids.contains(animation_target_id)
        {
            commands
                .entity(entity)
                .remove::<AnimationTargetId>()
                .remove::<AnimatedBy>();
        }
    }

    let mut player = animation_player.get_mut(animation_player_entity).unwrap();

    // Play the animation.
    for (index, animation_graph_node) in animation_nodes.into_iter().enumerate() {
        let speed = match index {
            _ if index == PlayerAnimationLabel::Idle as usize => 0.5,
            _ if index == PlayerAnimationLabel::Running as usize => MOVEMENT_ANIMATION_SPEED,
            _ => unreachable!(),
        };
        player.play(animation_graph_node).set_speed(speed).repeat();
    }

    // Remove this observer
    commands.entity(event.observer()).despawn();
}

fn traverse_bone_hierarchy(
    leaves: &mut HashSet<Vec<Name>>,
    query: &Query<(Option<&Children>, &Name, Option<&AnimationTargetId>)>,
    parents: Vec<Name>,
    children: &Children,
    entities: &mut HashSet<Entity>,
) {
    for child_entity in children {
        entities.insert(*child_entity);

        if let Ok((children, name, target)) = query.get(*child_entity) {
            let mut parents = parents.clone();
            parents.push(name.clone());
            if let Some(children) = children {
                traverse_bone_hierarchy(leaves, query, parents, children, entities);
            } else if target.is_some() {
                leaves.insert(parents);
            }
        }
    }
}
