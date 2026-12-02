use crate::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, button_interaction.run_if(in_state(AppState::Menu)));
}

#[derive(Component)]
pub struct ButtonInteraction {
    pub normal: Color,
    pub hovered: Color,
    pub pressed: Color,
}

fn button_interaction(
    query: Query<(
        &Hovered,
        Has<Pressed>,
        &ButtonInteraction,
        &mut BackgroundColor,
    )>,
) {
    for (is_hovered, is_pressed, button, mut color) in query {
        match (is_hovered.0, is_pressed) {
            (_, true) => color.0 = button.pressed,
            (false, false) => color.0 = button.normal,
            (true, false) => color.0 = button.hovered,
        }
    }
}
