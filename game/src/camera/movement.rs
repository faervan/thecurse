use bevy::{
    input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{camera::CameraControllerSettings, player::InnerMainCharacter, prelude::*};

pub(super) fn zoom(
    mut wheel_event: MessageReader<MouseWheel>,
    settings: Res<CameraControllerSettings>,
    mut camera: Single<(&mut Transform, &mut CameraController)>,
) {
    for scroll in wheel_event.read() {
        let (camera_pos, controller) = &mut *camera;
        let y = match scroll.unit {
            MouseScrollUnit::Line => scroll.y,
            MouseScrollUnit::Pixel => scroll.y * settings.touch_scroll_speed,
        };
        let change = camera_pos.translation.normalize() * -y * settings.zoom_speed;
        // The following is needed because else it is possible for pixel values to be big enough
        // for the camera to wrap to the other side
        // It is also needed to prevent scrolling when the player is so close to an obstacle that
        // the camera origin is offset.
        if camera_pos.translation.x.abs() > change.x.abs() {
            camera_pos.translation = (camera_pos.translation + change)
                .clamp_length(settings.distance.start, settings.distance.end);
            controller.distance = camera_pos.translation.length();
        }
    }
}

pub(super) fn rotate(
    mut move_event: MessageReader<MouseMotion>,
    mouse_key: Res<ButtonInput<MouseButton>>,
    settings: Res<CameraControllerSettings>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mut camera: Single<(&mut Transform, &mut CameraController)>,
) {
    if mouse_key.just_pressed(MouseButton::Right) {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    } else if mouse_key.just_released(MouseButton::Right) {
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }

    if mouse_key.pressed(MouseButton::Right) {
        let (camera_pos, controller) = &mut *camera;
        for motion in move_event.read() {
            let yaw = -motion.delta.x * 0.002 * settings.rotation_speed.x;
            let pitch = -motion.delta.y * 0.002 * settings.rotation_speed.y;
            let offset_from_origin = camera_pos.translation - controller.origin;
            let rotation = (
                // horizontal change
                Quat::from_axis_angle(Vec3::Y, yaw)
                // vertical change
                * Quat::from_axis_angle(
                    -(offset_from_origin)
                        .with_y(0.)
                        .any_orthogonal_vector(),
                    pitch
                )
            ) * camera_pos.rotation;

            let origin = controller.origin;
            let mut direction = rotation * Vec3::Z;
            direction.y = direction
                .y
                .clamp(settings.y_range.start, settings.y_range.end);

            if controller.origin == Vec3::ZERO {
                camera_pos.translation = direction.normalize() * camera_pos.translation.length();
            } else {
                controller.origin = -direction.normalize();
            }
            camera_pos.look_at(origin, Vec3::Y);
        }
    }
}

pub(super) fn follow_player(
    main_character: Single<&Transform, With<MainCharacter>>,
    inner_character: Single<&Transform, With<InnerMainCharacter>>,
    mut camera: Single<
        &mut Transform,
        (
            With<CameraControllerAnchor>,
            Without<MainCharacter>,
            Without<InnerMainCharacter>,
        ),
    >,
) {
    camera.translation =
        main_character.translation + main_character.rotation * inner_character.translation;
}
