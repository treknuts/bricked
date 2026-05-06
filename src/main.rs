use bevy::prelude::*;
use rand::Rng;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins).add_systems(Startup, setup);
    app.add_systems(Update, move_paddle);
    app.run();
}

#[derive(Component)]
struct Paddle;

// const X_EXTENT: f32 = 1000.;
// const Y_EXTENT: f32 = 150.;

const PADDLE_WIDTH: f32 = 100.;
const PADDLE_HEIGHT: f32 = 10.;
const PADDLE_SPEED: f32 = 500.;
const PADDLE_COLOR: Color = Color::hsl(195., 0.83, 0.38);

const BRICK_WIDTH: f32 = 50.;
const BRICK_HEIGHT: f32 = 100.;
const BRICK_GAP: f32 = 2.;
const BRICK_COUNT: i32 = 20;

const BALL_RADIUS: f32 = 12.5;
const BALL_COLOR: Color = Color::hsl(164., 0.95, 0.43);

// --bubblegum-pink: hsla(346, 84%, 61%, 1);
// --golden-pollen: hsla(42, 100%, 70%, 1);
// --emerald: hsla(164, 95%, 43%, 1);
// --ocean-blue: hsla(195, 83%, 38%, 1);
// --dark-teal: hsla(195, 83%, 16%, 1);

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window_query: Query<&Window>,
) {
    let window = window_query.single();
    // Bevy's default origin is the center of the screen
    let origin = Vec3::new(0., 0., 0.);
    let paddle_y = -window.unwrap().height() / 2.0 + 30.0 + PADDLE_HEIGHT / 2.0;
    let mut rng = rand::thread_rng();

    commands.spawn(Camera2d);

    // Spawn ball in the center of the screen
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(BALL_RADIUS))),
        MeshMaterial2d(materials.add(BALL_COLOR)),
        Transform::from_xyz(origin.x, origin.y, origin.z),
    ));

    let brick_colors = vec![
        Color::hsl(42., 1., 0.7),
        Color::hsl(195., 0.83, 0.38),
        Color::hsl(346., 0.84, 0.61),
    ];

    for i in 1..BRICK_COUNT + 1 {
        let color = brick_colors.get(rng.gen_range(0..brick_colors.len()));
        println!("Creating brick {} with color {}", i, color.to_string());
    }

    // let shapes = [
    //     meshes.add(Circle::new(BALL_RADIUS)),
    //     meshes.add(Rectangle::new(BRICK_HEIGHT, BRICK_WIDTH)),
    // ];

    // let num_shapes = shapes.len();

    // for (i, shape) in shapes.into_iter().enumerate() {
    //     let color = Color::hsl(360. * i as f32 / num_shapes as f32, 0.95, 0.7);
    //
    //     commands.spawn((
    //         Mesh2d(shape),
    //         MeshMaterial2d(materials.add(color)),
    //         Transform::from_xyz(
    //             -X_EXTENT / 2. + i as f32 / (num_shapes - 1) as f32 * X_EXTENT,
    //             Y_EXTENT / 2.,
    //             0.0,
    //         ),
    //     ));
    // }

    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(PADDLE_WIDTH, PADDLE_HEIGHT))),
        MeshMaterial2d(materials.add(PADDLE_COLOR)),
        Transform::from_xyz(origin.x, paddle_y, origin.z),
        Paddle,
    ));

    let text = "Move paddle with `A`/`D' or `<`/`>'".to_string();
    commands.spawn((
        Text::new(text),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            ..default()
        },
    ));
}

fn move_paddle(
    mut query: Query<&mut Transform, With<Paddle>>,
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    for mut transform in &mut query {
        let mut direction = Vec2::ZERO;
        if keyboard_input.pressed(KeyCode::ArrowLeft) || keyboard_input.pressed(KeyCode::KeyA) {
            direction.x -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowRight) || keyboard_input.pressed(KeyCode::KeyD) {
            direction.x += 1.0;
        }

        transform.translation += direction.extend(0.0) * PADDLE_SPEED * time.delta_secs();
    }
}
