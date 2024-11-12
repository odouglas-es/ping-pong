use bevy::{math::*, prelude::*, sprite::collide_aabb::*};

// Constants for paddle
const PADDLE_START_Y: f32 = 0.0;
const PADDLE_SIZE: Vec2 = Vec2::new(120.0, 20.0);
const PADDLE_COLOR: Color = Color::rgb(0.3, 0.3, 0.7);
const PADDLE_SPEED: f32 = 500.0;

// constants for ball
const BALL_STARTING_POSITION: Vec3 = Vec3::new(0.0, -50.0, 1.0);
const BALL_SIZE: Vec2 = Vec2::new(30.0, 30.0);
const BALL_COLOR: Color = Color::rgb(1.0, 0.5, 0.5);
const BALL_SPEED: f32 = 400.0;
const BALL_INITIAL_DIRECTION: Vec2 = Vec2::new(0.5, -0.5);

// wall
const RIGHT_WALL: f32 = 450.0;
const LEFT_WALL: f32 = -450.0;
const TOP_WALL: f32 = 300.0;
const BOTTOM_WALL: f32 = -300.0;

const WALL_THICKNESS: f32 = 10.0;
const WALL_COLOR: Color = Color::rgb(0.8, 0.8, 0.8);
const WALL_BLOCK_HEIGHT: f32 = TOP_WALL - BOTTOM_WALL;
const WALL_BLOCK_WIDTH: f32 = RIGHT_WALL - LEFT_WALL;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::rgb(0.9, 0.9, 0.9)))
        .add_systems(Update, bevy::window::close_on_esc)
        .add_systems(Startup, setup)
        .add_systems(
            FixedUpdate,
            (
                move_paddle,
                apply_velocity,
                check_ball_collision.after(apply_velocity),
            ),
        )
        .run();
}

#[derive(Component)]
struct Paddle;

#[derive(Component)]
struct Ball {
    size: Vec2,
}

#[derive(Component, Deref, DerefMut)]
struct Velocity(Vec2);

#[derive(Component)]
struct Collider {
    size: Vec2,
}

#[derive(Bundle)]
struct WallBundle {
    sprite_bundle: SpriteBundle,
    collider: Collider,
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Camera
    commands.spawn(Camera2dBundle::default());

    commands
        .spawn(SpriteBundle {
            sprite: Sprite {
                color: PADDLE_COLOR,
                custom_size: Some(PADDLE_SIZE),
                ..default()
            },
            transform: Transform {
                translation: Vec3::new(0.0, PADDLE_START_Y, 0.0),
                ..default()
            },
            ..default()
        })
        .insert(Paddle)
        .insert(Collider { size: PADDLE_SIZE });

    let ball_texture = asset_server.load("textures/image.png");
    commands
        .spawn(SpriteBundle {
            sprite: Sprite {
                color: BALL_COLOR,
                custom_size: Some(BALL_SIZE),
                ..default()
            },
            texture: ball_texture,
            transform: Transform {
                translation: BALL_STARTING_POSITION,
                ..default()
            },
            ..default()
        })
        .insert(Ball { size: BALL_SIZE })
        .insert(Velocity(BALL_INITIAL_DIRECTION.normalize() * BALL_SPEED));

    {
        // walls
        let vertical_wall_size = Vec2::new(WALL_THICKNESS, WALL_BLOCK_HEIGHT + WALL_THICKNESS);
        let horizontal_wall_size = Vec2::new(WALL_BLOCK_WIDTH + WALL_THICKNESS, WALL_THICKNESS);

        // left wall
        commands.spawn(WallBundle {
            sprite_bundle: SpriteBundle {
                transform: Transform {
                    translation: Vec3::new(LEFT_WALL, 0.0, 0.0),
                    ..default()
                },
                sprite: Sprite {
                    color: WALL_COLOR,
                    custom_size: Some(vertical_wall_size),
                    ..default()
                },
                ..default()
            },
            collider: Collider {
                size: vertical_wall_size,
            },
        });

        // right wall
        commands.spawn(WallBundle {
            sprite_bundle: SpriteBundle {
                transform: Transform {
                    translation: Vec3::new(RIGHT_WALL, 0.0, 0.0),
                    ..default()
                },
                sprite: Sprite {
                    color: WALL_COLOR,
                    custom_size: Some(vertical_wall_size),
                    ..default()
                },
                ..default()
            },
            collider: Collider {
                size: vertical_wall_size,
            },
        });

        // top wall
        commands.spawn(WallBundle {
            sprite_bundle: SpriteBundle {
                transform: Transform {
                    translation: Vec3::new(0.0, TOP_WALL, 0.0),
                    ..default()
                },
                sprite: Sprite {
                    color: WALL_COLOR,
                    custom_size: Some(horizontal_wall_size),
                    ..default()
                },
                ..default()
            },
            collider: Collider {
                size: horizontal_wall_size,
            },
        });

        // bottom wall
        commands.spawn(WallBundle {
            sprite_bundle: SpriteBundle {
                transform: Transform {
                    translation: Vec3::new(0.0, BOTTOM_WALL, 0.0),
                    ..default()
                },
                sprite: Sprite {
                    color: WALL_COLOR,
                    custom_size: Some(horizontal_wall_size),
                    ..default()
                },
                ..default()
            },
            collider: Collider {
                size: horizontal_wall_size,
            },
        });
    }
}

fn move_paddle(
    keyboard_input: Res<Input<KeyCode>>,
    time: Res<FixedTime>,
    mut query: Query<&mut Transform, With<Paddle>>,
) {
    let mut paddle = query.single_mut();
    let mut direction = 0.0;

    if keyboard_input.pressed(KeyCode::A) {
        direction -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::D) {
        direction += 1.0;
    }

    let mut new_x = paddle.translation.x + direction * time.period.as_secs_f32() * PADDLE_SPEED;
    new_x = new_x.min(RIGHT_WALL - (WALL_THICKNESS + PADDLE_SIZE.x) / 2.0);
    new_x = new_x.max(LEFT_WALL + (WALL_THICKNESS + PADDLE_SIZE.x) / 2.0);

    paddle.translation.x = new_x;
}

fn apply_velocity(mut query: Query<(&mut Transform, &Velocity)>, time: Res<FixedTime>) {
    let dt = time.period.as_secs_f32();
    for (mut transform, velocity) in query.iter_mut() {
        transform.translation += velocity.0.extend(0.0) * dt;
    }
}

fn check_ball_collision(
    mut query: Query<(&mut Velocity, &Transform, &mut Ball)>,
    wall_query: Query<(&Transform, &Collider)>,
) {
    for (mut velocity, transform, ball) in query.iter_mut() {
        for (wall_transform, collider) in wall_query.iter() {
            let collision = collide(
                transform.translation,
                ball.size,
                wall_transform.translation,
                collider.size,
            );

            if collision.is_none() {
                continue;
            }

            let mut reflect_y = false;
            let mut reflect_x = false;
            match collision.unwrap() {
                Collision::Left => reflect_x = velocity.0.x > 0.0,
                Collision::Right => reflect_x = velocity.0.x < 0.0,
                Collision::Top => reflect_y = velocity.0.y < 0.0,
                Collision::Bottom => reflect_y = velocity.0.y > 0.0,
                Collision::Inside => (),
            }

            if reflect_x {
                velocity.0.x *= -1.0;
            }
            if reflect_y {
                velocity.0.y *= -1.0;
            }
        }
    }
}
