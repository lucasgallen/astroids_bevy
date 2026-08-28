use bevy::prelude::*;

pub struct TimeoutPlugin;

impl Plugin for TimeoutPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, timeout_system);
    }
}

#[derive(Component, Deref, DerefMut, PartialEq)]
pub struct Timeout(pub f32);

fn timeout_system(
    mut commands: Commands,
    time: Res<Time>,
    mut timeouts: Query<(Entity, &mut Timeout)>,
) {
    for item in timeouts.iter_mut() {
        let (timeout_entity, mut timeout) = item;
        timeout.0 = timeout.0 - time.delta_secs();

        if timeout.0 < 0. {
            commands.entity(timeout_entity).despawn();
        }
    }
}
