use bevy::prelude::*;
use bevy_rapier2d::prelude::*;
use bevy_spritesheet_animation::prelude::*;
use std::collections::HashMap;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, player_input);
    }
}

#[derive(Component)]
pub struct Player;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentDirection(pub Dir);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    Down,
    Left,
    Right,
    Up,
}

#[derive(Resource)]
pub struct Animations {
    pub map: HashMap<Dir, AnimationId>,
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut library: ResMut<AnimationLibrary>,
) {
    let texture_handle = asset_server.load("me.sprite.png");
    let spritesheet = Spritesheet::new(12, 17);
    let atlas_layout = atlas_layouts.add(spritesheet.atlas_layout(64, 64));

    let mut animations = HashMap::new();

    let down_clip =
        Clip::from_frames(spritesheet.row(10)).with_duration(AnimationDuration::PerFrame(60));
    let down_clip_id = library.register_clip(down_clip);
    let down_animation = Animation::from_clip(down_clip_id).with_repetitions(AnimationRepeat::Loop);
    let down_animation_id = library.register_animation(down_animation);
    animations.insert(Dir::Down, down_animation_id);

    let left_clip =
        Clip::from_frames(spritesheet.row(9)).with_duration(AnimationDuration::PerFrame(60));
    let left_clip_id = library.register_clip(left_clip);
    let left_animation = Animation::from_clip(left_clip_id).with_repetitions(AnimationRepeat::Loop);
    let left_animation_id = library.register_animation(left_animation);
    animations.insert(Dir::Left, left_animation_id);

    let right_clip =
        Clip::from_frames(spritesheet.row(11)).with_duration(AnimationDuration::PerFrame(60));
    let right_clip_id = library.register_clip(right_clip);
    let right_animation =
        Animation::from_clip(right_clip_id).with_repetitions(AnimationRepeat::Loop);
    let right_animation_id = library.register_animation(right_animation);
    animations.insert(Dir::Right, right_animation_id);

    let up_clip =
        Clip::from_frames(spritesheet.row(8)).with_duration(AnimationDuration::PerFrame(60));
    let up_clip_id = library.register_clip(up_clip);
    let up_animation = Animation::from_clip(up_clip_id).with_repetitions(AnimationRepeat::Loop);
    let up_animation_id = library.register_animation(up_animation);
    animations.insert(Dir::Up, up_animation_id);

    commands.insert_resource(Animations { map: animations });
    commands.spawn(Camera2d::default());

    commands.spawn((
        Sprite::from_atlas_image(
            texture_handle,
            TextureAtlas {
                layout: atlas_layout,
                index: 0,
            },
        ),
        Transform::from_scale(Vec3::splat(2.0)),
        SpritesheetAnimation::from_id(down_animation_id),
        Player,
        Velocity::default(),
        CurrentDirection(Dir::Down), // Initialize with Down direction
    ));
}

fn player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<
        (
            &mut Velocity,
            &mut SpritesheetAnimation,
            &mut CurrentDirection,
        ),
        With<Player>,
    >,
    animations: Res<Animations>,
) {
    for (mut velocity, mut animation, mut current_direction) in &mut query {
        let mut new_dir = current_direction.0;
        let mut new_velocity = Vec2::ZERO;

        if keyboard.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
            new_velocity.x = -100.0;
            new_dir = Dir::Left;
        }
        if keyboard.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
            new_velocity.x = 100.0;
            new_dir = Dir::Right;
        }
        if keyboard.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
            new_velocity.y = 100.0;
            new_dir = Dir::Up;
        }
        if keyboard.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
            new_velocity.y = -100.0;
            new_dir = Dir::Down;
        }

        velocity.linvel = new_velocity;

        if current_direction.0 != new_dir {
            *animation = SpritesheetAnimation::from_id(animations.map[&new_dir]);
            current_direction.0 = new_dir;
        }
    }
}
