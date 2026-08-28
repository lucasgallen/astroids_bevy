use bevy::{
    math::bounding::{Aabb2d, BoundingCircle, IntersectsVolume},
    prelude::*,
};

use crate::game::{collisions::Collider, physics::Speed, player::Player, timeout::Timeout};

pub const LAZER_SPEED: f32 = 3000.;
pub const LAZER_TIMEOUT: f32 = 1.5;

#[derive(Component)]
pub struct Projectile;

#[derive(Event)]
pub struct FireProjectile;

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(spawn_projectile)
            .add_systems(Update, projectile_system);
    }
}

fn spawn_projectile(
    _fired: On<FireProjectile>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    player: Single<(&Transform, &Player)>,
) {
    let (transform, _) = player.into_inner();
    let mut projectile_transform = transform.clone();
    projectile_transform.translation += *projectile_transform.forward();

    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(4., 26.))),
        MeshMaterial2d(materials.add(Color::hsl(198., 0.792, 0.555))),
        projectile_transform,
        Projectile,
        Collider,
        Speed(LAZER_SPEED),
        Timeout(LAZER_TIMEOUT),
    ));
}

fn projectile_system(projectiles: Query<(&Projectile, &mut Transform, &Speed)>, time: Res<Time>) {
    for (_, mut transform, Speed(speed)) in projectiles {
        let direction = transform.rotation * vec3(0., 1., 0.);
        transform.translation += direction * speed * time.delta_secs();
    }
}

pub fn get_projectile_collision(bounding_box: Aabb2d, bounding_circle: BoundingCircle) -> bool {
    if !bounding_box.intersects(&bounding_circle) {
        return false;
    }

    true
}
