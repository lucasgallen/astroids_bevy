use bevy::prelude::*;
use rand::RngExt;
use std::f32::consts::PI;

use crate::game::{collisions::Collider, physics::Velocity};

pub struct AstroidPlugin;

impl Plugin for AstroidPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spawn_astroid)
            .add_observer(handle_astroid_collision)
            .add_observer(break_astroid);
    }
}

const ASTROID_RADIUS: f32 = 40.;
pub const ASTROID_COLLIDER_RADIUS: f32 = 32.;
const ASTROID_COLLIDER_TIMEOUT: f32 = 0.2;
const ASTROID_SPEED: f32 = 50.;
const ASTROID_BREAK_MULTIPLIER: f32 = 4.;
const MAX_ASTROID_SPEED: f32 = 80.;
const NUM_ASTROID_VERTICES: u16 = 12;

#[derive(Event)]
pub struct BreakAstroid {
    pub astroid_entity: Entity,
}

#[derive(Event)]
pub struct AstroidCollision {
    pub entity: Entity,
    pub other_entity: Entity,
    pub other_velocity: Vec2,
}

#[derive(Resource)]
pub struct AstroidSpawnConfig {
    pub timer: Timer,
}

#[derive(Eq, PartialEq, Clone)]
pub enum AstroidSize {
    Nil,
    Small,
    Medium,
    Large,
}

#[derive(Component)]
pub struct Astroid {
    pub collision_timer: Timer,
    pub previous_collision: Option<Entity>,
    pub size: AstroidSize,
}

fn spawn_astroid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    time: Res<Time>,
    mut config: ResMut<AstroidSpawnConfig>,
) {
    config.timer.tick(time.delta());
    if !config.timer.is_finished() {
        return;
    }

    let rand_x = rand::rng().random_range((-500.)..500.);
    let rand_y = rand::rng().random_range((-500.)..500.);

    if let Some(polygon) = create_random_convex_polygon(ASTROID_RADIUS, NUM_ASTROID_VERTICES) {
        commands.spawn((
            Mesh2d(meshes.add(polygon)),
            MeshMaterial2d(materials.add(Color::WHITE)),
            Collider,
            Astroid {
                collision_timer: Timer::from_seconds(ASTROID_COLLIDER_TIMEOUT, TimerMode::Once),
                previous_collision: None,
                size: AstroidSize::Large,
            },
            Velocity(vec2(
                rand::rng().random_range((-ASTROID_SPEED)..(ASTROID_SPEED)),
                rand::rng().random_range((-ASTROID_SPEED)..(ASTROID_SPEED)),
            )),
            Transform::from_xyz(rand_x, rand_y, 0.),
        ));
    }
}

fn break_astroid(
    break_event: On<BreakAstroid>,
    mut astroids: Query<(&mut Astroid, &mut Velocity, &Transform)>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let astroid_result = astroids.get_mut(break_event.astroid_entity);

    let Ok((astroid, velocity, transform)) = astroid_result else {
        return;
    };

    let rotation_offset_rad = 0.15;
    let rotation = vec2(rotation_offset_rad * PI, -rotation_offset_rad * PI);

    let rotation_vec = (Vec2::from_angle(rotation.x), Vec2::from_angle(rotation.y));
    let new_vel = if velocity.0.distance(vec2(0., 0.)) > MAX_ASTROID_SPEED {
        (
            rotation_vec.0.rotate(velocity.0),
            rotation_vec.1.rotate(velocity.0),
        )
    } else {
        (
            rotation_vec.0.rotate(velocity.0) * ASTROID_BREAK_MULTIPLIER,
            rotation_vec.1.rotate(velocity.0) * ASTROID_BREAK_MULTIPLIER,
        )
    };

    let new_size = match astroid.size {
        AstroidSize::Large => Some(AstroidSize::Medium),
        AstroidSize::Medium => Some(AstroidSize::Small),
        AstroidSize::Small => Some(AstroidSize::Nil),
        AstroidSize::Nil => None,
    };

    if new_size.is_none() || new_size.as_ref().unwrap() == &AstroidSize::Nil {
        commands.entity(break_event.astroid_entity).despawn();
        return;
    }

    let new_radius = match new_size.as_ref().unwrap() {
        AstroidSize::Large => ASTROID_RADIUS,
        AstroidSize::Medium => ASTROID_RADIUS / 2.,
        AstroidSize::Small => ASTROID_RADIUS / 4.,
        AstroidSize::Nil => 0.,
    };

    if let Some(polygon) = create_random_convex_polygon(new_radius, NUM_ASTROID_VERTICES) {
        let translate_delta = new_vel.0.normalize() * new_radius;
        let transform = vec2(
            transform.translation.x + translate_delta.x,
            transform.translation.y + translate_delta.y,
        );
        commands.spawn((
            Mesh2d(meshes.add(polygon)),
            MeshMaterial2d(materials.add(Color::WHITE)),
            Collider,
            Astroid {
                collision_timer: Timer::from_seconds(
                    ASTROID_COLLIDER_TIMEOUT * 2.,
                    TimerMode::Once,
                ),
                previous_collision: None,
                size: new_size.as_ref().unwrap().clone(),
            },
            Velocity(new_vel.0),
            Transform::from_xyz(transform.x, transform.y, 0.),
        ));
    }
    if let Some(polygon) = create_random_convex_polygon(new_radius, NUM_ASTROID_VERTICES) {
        let translate_delta = new_vel.1.normalize() * new_radius;
        let transform = vec2(
            transform.translation.x + translate_delta.x,
            transform.translation.y + translate_delta.y,
        );
        commands.spawn((
            Mesh2d(meshes.add(polygon)),
            MeshMaterial2d(materials.add(Color::WHITE)),
            Collider,
            Astroid {
                collision_timer: Timer::from_seconds(
                    ASTROID_COLLIDER_TIMEOUT * 2.,
                    TimerMode::Once,
                ),
                previous_collision: None,
                size: new_size.unwrap(),
            },
            Velocity(new_vel.1),
            Transform::from_xyz(transform.x, transform.y, 0.),
        ));
    }
}

fn handle_astroid_collision(
    astroid_collision: On<AstroidCollision>,
    mut astroids: Query<(&mut Astroid, &mut Velocity)>,
) {
    let mut other_size = AstroidSize::Nil;
    if let Ok(other_astroid) = astroids.get_mut(astroid_collision.other_entity) {
        other_size = other_astroid.0.size.clone();
    }

    if let Ok(astroid) = astroids.get_mut(astroid_collision.entity) {
        let (mut astroid_component, mut velocity) = astroid;

        velocity.0 = match (&astroid_component.size, other_size) {
            (AstroidSize::Small, AstroidSize::Medium) => astroid_collision.other_velocity * 2.,
            (AstroidSize::Small, AstroidSize::Large) => astroid_collision.other_velocity * 4.,
            (AstroidSize::Medium, AstroidSize::Small) => astroid_collision.other_velocity / 2.,
            (AstroidSize::Medium, AstroidSize::Large) => astroid_collision.other_velocity * 2.,
            (AstroidSize::Large, AstroidSize::Small) => astroid_collision.other_velocity / 4.,
            (AstroidSize::Large, AstroidSize::Medium) => astroid_collision.other_velocity / 2.,

            (x, y) if x == &y => astroid_collision.other_velocity,
            _ => vec2(0., 0.),
        };
        astroid_component.collision_timer.reset();
        astroid_component.previous_collision = Some(astroid_collision.other_entity);
    }
}

fn create_random_convex_polygon(radius: f32, num_vertices: u16) -> Option<ConvexPolygon> {
    let mut retry: bool = true;
    let mut result: Option<ConvexPolygon> = None;

    while retry {
        let mut sample_vertices = Vec::new();
        let mut current_index = 0;
        let mut previous_deg = 0.;

        while current_index < num_vertices {
            let upper_deg = (2. * PI / f32::from(num_vertices)) * f32::from(current_index + 1);
            let angle_deg = rand::rng().random_range(previous_deg..upper_deg);

            let new_x = radius * f32::cos(angle_deg);
            let new_y = radius * 0.8 * f32::sin(angle_deg);

            sample_vertices.push(vec2(new_x, new_y));

            previous_deg = angle_deg;
            current_index += 1;
        }

        let try_poly = ConvexPolygon::new(sample_vertices);
        match try_poly {
            Ok(convex) => {
                retry = false;
                result = Some(convex)
            }
            Err(_) => retry = true,
        }
    }

    result
}

pub fn get_astroid_collider_radius(size: &AstroidSize) -> f32 {
    match size {
        AstroidSize::Nil => 0.,
        AstroidSize::Small => ASTROID_COLLIDER_RADIUS / 4.,
        AstroidSize::Medium => ASTROID_COLLIDER_RADIUS / 2.,
        AstroidSize::Large => ASTROID_COLLIDER_RADIUS,
    }
}
