use bevy::{prelude::*};

pub struct PhysicsPlugin;

#[derive(Component)]
pub struct Velocity(pub Vec2);

#[derive(Component)]
pub struct Speed(pub f32);

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_velocity);
    }
}

fn apply_velocity(query: Query<(Entity, &mut Transform, &Velocity)>, time: Res<Time>) {
    for (_entity, mut transform, velocity) in query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

