use dreamgame_core::player::PLAYER_MOVEMENT_SPEED;

use crate::{
    player::character_asset::{PlayerAnimationLabel, PlayerCharacterAnimations},
    prelude::*,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        update_player_animations.run_if(in_state(Connected(true))),
    );
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
pub struct PlayerAnimationController {
    animation_player: Entity,
    current: PlayerAnimationLabel,
    next: Option<PlayerAnimationLabel>,
}

impl ChildEntityPointer for PlayerAnimationController {
    type Target = AnimationPlayer;
    fn new(entity: Entity) -> Self {
        Self::new(entity)
    }
}

impl PlayerAnimationController {
    pub fn new(animation_player: Entity) -> Self {
        Self {
            animation_player,
            current: PlayerAnimationLabel::default(),
            next: None,
        }
    }

    pub fn set_to_idle(&mut self) {
        self.next = Some(PlayerAnimationLabel::Idle);
    }

    pub fn set_to_running(&mut self) {
        self.next = Some(PlayerAnimationLabel::Running);
    }
}

// Whatever that is.
pub(super) const MOVEMENT_ANIMATION_SPEED: f32 = 1. + PLAYER_MOVEMENT_SPEED * 0.1;

fn update_player_animations(
    character: Res<PlayerCharacterAnimations>,
    controllers: Query<&mut PlayerAnimationController>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut animation_players: Query<(&AnimationGraphHandle, &mut AnimationPlayer)>,
) {
    for mut controller in controllers {
        let next = controller.next.take();
        if let Some(next) = next
            && next != controller.current
        {
            controller.current = next;
            if let Ok((graph_handle, _)) = animation_players.get(controller.animation_player)
                && let Some(mut graph) = graphs.get_mut(graph_handle)
            {
                for (index, animation_node_index) in character.animations.iter().enumerate() {
                    let Some(animation_node) = graph.get_mut(*animation_node_index) else {
                        continue;
                    };
                    match next {
                        PlayerAnimationLabel::Idle => {
                            set_mask(
                                index,
                                PlayerAnimationLabel::Idle,
                                PlayerCharacterAnimations::FULL_MASK as u64,
                                animation_node,
                            );
                        }
                        PlayerAnimationLabel::Running => {
                            set_mask(
                                index,
                                PlayerAnimationLabel::Running,
                                PlayerCharacterAnimations::FULL_MASK as u64,
                                animation_node,
                            );
                        }
                    }
                }
            }
        }

    }
}

#[inline]
fn set_mask(
    index: usize,
    animation: PlayerAnimationLabel,
    mask: u64,
    node: &mut AnimationGraphNode,
) {
    if index == animation as usize {
        node.mask &= !mask;
    } else {
        node.mask |= mask;
    }
}
