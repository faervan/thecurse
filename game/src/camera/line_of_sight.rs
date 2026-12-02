use crate::{camera::CameraControllerSettings, prelude::*};

/// TODO: toggle player visibility
pub(super) fn enforce(
    time: Res<Time>,
    spatial_query: SpatialQuery,
    mut anchor: Single<(&mut ShapeCaster, &ShapeHits), With<CameraControllerAnchor>>,
    mut camera: Single<(
        &mut Transform,
        &GlobalTransform,
        Ref<Projection>,
        &mut CameraController,
    )>,
    settings: Res<CameraControllerSettings>,
    // mut player: Query<&mut Visibility, With<MainCharacterM>>,
) {
    let (caster, hits) = &mut *anchor;
    let (camera_pos, camera_global_pos, camera_projection, controller) = &mut *camera;

    caster.max_distance = controller.distance;
    if let Ok(direction) = Dir3::new(camera_pos.translation - controller.origin) {
        caster.direction = direction;
        caster.shape_rotation = camera_pos.rotation * Quat::from_axis_angle(Vec3::Y, PI / 2.);
    }

    if camera_projection.is_changed()
        && let Projection::Perspective(projection) = &**camera_projection
    {
        let height = 2. * projection.near * ops::tan(projection.fov * 0.5);
        let width = height * projection.aspect_ratio;
        caster.shape = Collider::cuboid(width * 2., height * 2., 2.);
    }

    if let Some(hit) = hits.first() {
        if hit.distance == 0. {
            if spatial_query
                .cast_shape(
                    &caster.shape,
                    camera_global_pos.translation(),
                    Quat::from_rotation_arc(Vec3::Z, hit.point1 - camera_global_pos.translation())
                        * Quat::from_axis_angle(Vec3::Y, PI / 2.),
                    Dir3::new_unchecked((hit.point1 - camera_global_pos.translation()).normalize()),
                    &ShapeCastConfig::default()
                        .with_max_distance((hit.point1 - camera_global_pos.translation()).length()),
                    &SpatialQueryFilter::from_mask(GameLayer::ENVIRONMENT),
                )
                .is_none_or(|hit| hit.distance == 0.)
            {
                camera_pos.translation = Vec3::ZERO;
                controller.origin = camera_pos.rotation * Vec3::NEG_Z;
                // if let Ok(mut visibility) = player.single_mut()
                //     && *visibility != Visibility::Hidden
                // {
                //     *visibility = Visibility::Hidden;
                // }
            }
            return;
        }
        camera_pos.translation =
            (camera_pos.translation - controller.origin).normalize() * hit.distance;
        controller.origin = Vec3::ZERO;
        // if let Ok(mut visibility) = player.single_mut()
        //     && *visibility != Visibility::Visible
        // {
        //     *visibility = Visibility::Visible;
        // }
    } else if camera_pos.translation.length() < controller.distance {
        let direction = (camera_pos.translation - controller.origin).normalize();
        camera_pos.translation = (camera_pos.translation
            + direction * controller.distance * time.delta_secs() * settings.zoom_recovery_speed)
            .clamp_length_max(controller.distance);
        controller.origin = Vec3::ZERO;
        // if let Ok(mut visibility) = player.single_mut()
        //     && *visibility != Visibility::Visible
        // {
        //     *visibility = Visibility::Visible;
        // }
    }
}
