use bevy::prelude::*;

use crate::game::{
    player::{PLAYER_ROTATION_SPEED, Player},
    projectile::FireProjectile,
};

pub struct GamepadPlugin;

impl Plugin for GamepadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, gamepad_system);
    }
}

fn gamepad_system(
    mut commands: Commands,
    gamepads: Query<(Entity, &Gamepad)>,
    player: Single<(&mut Transform, &Player)>,
    time: Res<Time>,
) {
    let (mut transform, _) = player.into_inner();

    for (entity, gamepad) in &gamepads {
        if gamepad.just_pressed(GamepadButton::South) {
            info!("{} just pressed South!", entity);
        }
        if gamepad.just_pressed(GamepadButton::East) {
            info!("{} just pressed East!", entity);
        }
        if gamepad.just_pressed(GamepadButton::West) {
            info!("{} just pressed West!", entity);
        }
        if gamepad.just_pressed(GamepadButton::North) {
            info!("{} just pressed North!", entity);
        }

        if gamepad.just_pressed(GamepadButton::RightTrigger) {
            commands.trigger(FireProjectile);
        }

        let (left_stick_x, left_stick_y) = (
            gamepad.get(GamepadAxis::LeftStickX).unwrap(),
            gamepad.get(GamepadAxis::LeftStickY).unwrap(),
        );
        transform.translation.x += left_stick_x * 150. * time.delta_secs();
        transform.translation.y += left_stick_y * 150. * time.delta_secs();

        let right_stick_x = gamepad.get(GamepadAxis::RightStickX).unwrap();

        transform.rotate_z(-1. * right_stick_x * PLAYER_ROTATION_SPEED * time.delta_secs());
    }
}
