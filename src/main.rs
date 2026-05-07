use bevy::{prelude::*, window::WindowResolution};
use rand::{RngExt, rng};

const ORIGIN: Vec3 = Vec3::new(0., 0., 0.);
const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 720.0;

const PADDLE_WIDTH: f32 = 100.;
const PADDLE_HEIGHT: f32 = 10.;
const PADDLE_SPEED: f32 = 500.;
const PADDLE_COLOR: Color = Color::hsl(195., 0.83, 0.38);

const BRICK_COUNT_X: i32 = 8;
const BRICK_COUNT_Y: i32 = 4;
const BRICK_GAP: f32 = 2.;
const BRICK_WIDTH: f32 = 150.;
const BRICK_HEIGHT: f32 = 75.;

const BALL_RADIUS: f32 = 12.5;
const BALL_COLOR: Color = Color::hsl(164., 0.95, 0.43);

const PADDING: f32 = 12.;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            resolution: WindowResolution::new(WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32),
            title: "BRICKED UP".into(),
            ..default()
        }),
        ..default()
    }))
    .add_systems(Startup, setup);
    app.add_systems(Update, move_paddle);
    app.run();
}

#[derive(Component)]
struct Paddle;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Bevy's default ORIGIN is the center of the screen
    let paddle_y = -WINDOW_HEIGHT / 2.0 + PADDING + PADDLE_HEIGHT / 2.0;
    let mut r = rng();

    commands.spawn(Camera2d);

    // Spawn ball in the center of the screen
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(BALL_RADIUS))),
        MeshMaterial2d(materials.add(BALL_COLOR)),
        Transform::from_xyz(ORIGIN.x, ORIGIN.y, ORIGIN.z),
    ));

    let brick_colors = vec![
        Color::hsl(42., 1., 0.7),
        Color::hsl(195., 0.83, 0.38),
        Color::hsl(346., 0.84, 0.61),
        Color::hsl(164., 0.95, 0.43),
        Color::hsl(197., 1., 0.72),
        Color::hsl(337., 1., 0.72),
        Color::hsl(16., 1., 0.72),
        Color::hsl(43., 1., 0.72),
        Color::hsl(69., 1., 0.72),
    ];

    let grid_start_x = -WINDOW_WIDTH / 2. + BRICK_WIDTH / 2. + PADDING;
    let grid_start_y = WINDOW_HEIGHT / 2. - BRICK_HEIGHT / 2. - PADDING;

    for row in 0..BRICK_COUNT_Y {
        for col in 0..BRICK_COUNT_X {
            let color = brick_colors[r.random_range(0..brick_colors.len())];

            let brick_x = grid_start_x + col as f32 * (BRICK_WIDTH + BRICK_GAP);
            let brick_y = grid_start_y - row as f32 * (BRICK_HEIGHT + BRICK_GAP);

            commands.spawn((
                Mesh2d(meshes.add(Rectangle::new(BRICK_WIDTH, BRICK_HEIGHT))),
                MeshMaterial2d(materials.add(color)),
                Transform::from_xyz(brick_x, brick_y, 0.0),
            ));
        }
    }

    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(PADDLE_WIDTH, PADDLE_HEIGHT))),
        MeshMaterial2d(materials.add(PADDLE_COLOR)),
        Transform::from_xyz(ORIGIN.x, paddle_y, ORIGIN.z),
        Paddle,
    ));
}

fn move_paddle(
    mut query: Query<&mut Transform, With<Paddle>>,
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    window_query: Query<&Window>,
) {
    for mut transform in &mut query {
        let window = window_query.single();
        let width = window.as_ref().unwrap().width();
        let left_bound = -(width / 2.) - (PADDLE_WIDTH / 2.);
        let right_bound = (width / 2.) + (PADDLE_WIDTH / 2.);

        let mut direction = Vec2::ZERO;
        if keyboard_input.pressed(KeyCode::ArrowLeft) || keyboard_input.pressed(KeyCode::KeyA) {
            direction.x -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowRight) || keyboard_input.pressed(KeyCode::KeyD) {
            direction.x += 1.0;
        }

        transform.translation += direction.extend(0.0) * PADDLE_SPEED * time.delta_secs();

        if transform.translation.x < left_bound {
            transform.translation.x = right_bound;
        } else if transform.translation.x > right_bound {
            transform.translation.x = left_bound;
        }
    }
}
