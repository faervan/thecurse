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
    weight_fade: Timer,
    last: Option<PlayerAnimationLabel>,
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
            weight_fade: Timer::new(Duration::from_millis(100), TimerMode::Once),
            last: None,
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
    time: Res<Time>,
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
            controller.last = Some(controller.current);
            controller.current = next;
            if let Ok((graph_handle, _)) = animation_players.get(controller.animation_player)
                && let Some(mut graph) = graphs.get_mut(graph_handle)
            {
                for (index, animation_node_index) in character.animations.iter().enumerate() {
                    let Some(animation_node) = graph.get_mut(*animation_node_index) else {
                        continue;
                    };
                    let mask = PlayerCharacterAnimations::FULL_MASK as u64;
                    if Some(index) == controller.last.map(|i| i as _) || index == next as usize {
                        animation_node.mask &= !mask;
                    } else {
                        animation_node.mask |= mask;
                    }
                }
            }
            controller.weight_fade.reset();
        }

        if !controller.weight_fade.is_finished() {
            controller.weight_fade.tick(time.delta());

            if let Ok((_, mut player)) = animation_players.get_mut(controller.animation_player) {
                if let Some(last) = controller.last
                    && let Some(animation) =
                        player.animation_mut(character.animations[last as usize])
                {
                    animation.set_weight(1. - controller.weight_fade.fraction());
                }

                if let Some(animation) =
                    player.animation_mut(character.animations[controller.current as usize])
                {
                    animation.set_weight(controller.weight_fade.fraction());
                }
            }

            if controller.weight_fade.just_finished() {
                controller.last = None;
                if let Ok((graph_handle, _)) = animation_players.get(controller.animation_player)
                    && let Some(mut graph) = graphs.get_mut(graph_handle)
                {
                    for (index, animation_node_index) in character.animations.iter().enumerate() {
                        let Some(animation_node) = graph.get_mut(*animation_node_index) else {
                            continue;
                        };
                        let mask = PlayerCharacterAnimations::FULL_MASK as u64;
                        if index == controller.current as usize {
                            animation_node.mask &= !mask;
                        } else {
                            animation_node.mask |= mask;
                        }
                    }
                }
            }
        }
    }
}
