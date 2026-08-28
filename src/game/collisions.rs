use bevy::{
    math::bounding::{Aabb2d, BoundingCircle, IntersectsVolume},
    platform::collections::HashMap,
    prelude::*,
};

use crate::game::{
    astroid::{Astroid, AstroidCollision, BreakAstroid, get_astroid_collider_radius},
    physics::Velocity,
    projectile::{Projectile, get_projectile_collision},
};

pub struct CollisionsPlugin;

#[derive(Component)]
pub struct Collider;

impl Plugin for CollisionsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, check_collisions);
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
