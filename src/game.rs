mod astroid;
mod collisions;
mod gamepad;
mod physics;
mod player;
mod projectile;
mod timeout;

use crate::game::astroid::{AstroidPlugin, AstroidSpawnConfig};
use crate::game::collisions::CollisionsPlugin;
use crate::game::physics::PhysicsPlugin;
use crate::game::projectile::ProjectilePlugin;
use crate::game::timeout::TimeoutPlugin;
use bevy::camera::Camera2d;
use bevy::prelude::*;

use crate::game::gamepad::GamepadPlugin;
use crate::game::player::Player;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(GamepadPlugin)
            .add_plugins(PhysicsPlugin)
            .add_plugins(CollisionsPlugin)
            .add_plugins(ProjectilePlugin)
            .add_plugins(TimeoutPlugin)
            .add_plugins(AstroidPlugin)
            .add_systems(Startup, startup);
    }
}

fn startup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);
    commands.spawn((
        Mesh2d(meshes.add(Triangle2d::new(
            vec2(-15., 0.),
            vec2(15., 0.),
            vec2(0., 40.),
        ))),
        MeshMaterial2d(materials.add(Color::WHITE)),
        Player,
        Transform::from_xyz(0., 0., 0.),
    ));
    commands.insert_resource(AstroidSpawnConfig {
        timer: Timer::from_seconds(1., TimerMode::Repeating),
    });
}
