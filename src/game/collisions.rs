use bevy::{
    math::bounding::{Aabb2d, BoundingCircle, BoundingVolume, IntersectsVolume},
    platform::collections::HashMap,
    prelude::*,
};

use crate::game::{
    astroid::{
        ASTROID_COLLIDER_RADIUS, Astroid, AstroidCollision, BreakAstroid,
        get_astroid_collider_radius,
    },
    physics::Velocity,
    player::Player,
    projectile::{self, Projectile, get_projectile_collision},
};

pub struct CollisionsPlugin;

#[derive(Component)]
pub struct Collider;

impl Plugin for CollisionsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (check_collisions, check_boundary_collision));
    }
}

// need to check all projectiles and all astroids for collisions
// does any projectile collide@ith an astroid?
// do any astroids collide with each other?
// do any astroids collide with the player?
fn check_collisions(
    mut commands: Commands,
    time: Res<Time>,
    // player: Single<(&Transform, &Player)>,
    projectiles: Query<(Entity, &Transform), With<Projectile>>,
    mut astroids: Query<(Entity, &mut Astroid, &Transform, &Velocity)>,
) {
    for (projectile, projectile_transform) in &projectiles {
        for (astroid_entity, astroid, astroid_transform, _) in &astroids {
            let collision = get_projectile_collision(
                Aabb2d::new(
                    projectile_transform.translation.truncate(),
                    projectile_transform.scale.truncate(),
                ),
                BoundingCircle::new(
                    astroid_transform.translation.truncate(),
                    get_astroid_collider_radius(&astroid.size),
                ),
            );

            if collision {
                commands.trigger(BreakAstroid { astroid_entity });
                commands.entity(projectile).despawn();
                commands.entity(astroid_entity).despawn();
            }
        }
    }

    let mut queued_collisions: HashMap<Entity, bool> = HashMap::new();

    for (_, mut astroid, _, _) in &mut astroids {
        astroid.collision_timer.tick(time.delta());
    }

    for (current_astroid_entity, current_astroid, current_astroid_transform, current_velocity) in
        &astroids
    {
        if queued_collisions.contains_key(&current_astroid_entity) {
            continue;
        }
        if !current_astroid.collision_timer.is_finished() {
            continue;
        }
        for (astroid_entity, astroid, astroid_transform, velocity) in &astroids {
            if astroid_entity == current_astroid_entity {
                continue;
            }
            if queued_collisions.contains_key(&astroid_entity) {
                continue;
            }
            if !astroid.collision_timer.is_finished() {
                continue;
            }
            if astroid.previous_collision == Some(current_astroid_entity) {
                continue;
            }

            let collision = BoundingCircle::new(
                current_astroid_transform.translation.truncate(),
                get_astroid_collider_radius(&current_astroid.size),
            )
            .intersects(&BoundingCircle::new(
                astroid_transform.translation.truncate(),
                get_astroid_collider_radius(&astroid.size),
            ));

            if collision {
                commands.trigger(AstroidCollision {
                    entity: current_astroid_entity,
                    other_entity: astroid_entity,
                    other_velocity: velocity.0,
                });
                commands.trigger(AstroidCollision {
                    entity: astroid_entity,
                    other_entity: current_astroid_entity,
                    other_velocity: current_velocity.0,
                });

                queued_collisions.insert(astroid_entity, true);
                queued_collisions.insert(current_astroid_entity, true);
            }
        }
    }
}

fn check_boundary_collision(
    camera_query: Query<&Transform, With<Camera>>,
    window: Single<&Window>,
    mut projectiles: Query<
        (&mut Projectile, &mut Transform),
        (Without<Astroid>, Without<Camera>, With<Projectile>),
    >,
    mut astroids: Query<(&mut Astroid, &mut Transform), Without<Camera>>,
) {
    let Ok(camera_transform) = camera_query.single() else {
        return;
    };

    let window_collider = Aabb2d::new(
        vec2(
            camera_transform.translation.x,
            camera_transform.translation.y,
        ),
        vec2(window.width() / 2., window.height() / 2.),
    );

    for (_projectile, mut proj_transform) in &mut projectiles {
        let projectile_collider = Aabb2d::new(
            proj_transform.translation.truncate(),
            proj_transform.scale.truncate(),
        );

        if window_collider.intersects(&projectile_collider) {
            continue;
        }

        if proj_transform.translation.x.abs() > window.width() / 2. {
            if proj_transform.translation.x > 0. {
                proj_transform.translation.x -= window.width();
                continue;
            }
            if proj_transform.translation.x < 0. {
                proj_transform.translation.x += window.width();
                continue;
            }
        } else {
            if proj_transform.translation.y > 0. {
                proj_transform.translation.y -= window.height();
                continue;
            }
            if proj_transform.translation.y < 0. {
                proj_transform.translation.y += window.height();
                continue;
            }
        }
    }

    for (astroid, mut transform) in &mut astroids {
        let astroid_collider = BoundingCircle::new(
            transform.translation.truncate(),
            get_astroid_collider_radius(&astroid.size),
        );

        if window_collider.intersects(&astroid_collider) {
            continue;
        }

        if transform.translation.x.abs() > window.width() / 2. {
            if transform.translation.x > 0. {
                transform.translation.x -= window.width();
                continue;
            }
            if transform.translation.x < 0. {
                transform.translation += window.width();
                continue;
            }
        } else {
            if transform.translation.y > 0. {
                transform.translation.y -= window.height();
                continue;
            }
            if transform.translation.y < 0. {
                transform.translation.y += window.height();
                continue;
            }
        }
    }
}
