use bevy::prelude::*;
use bevy_spritesheet_animation::prelude::*;
use bevy_rapier2d::prelude::*;

mod player;
mod map;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(SpritesheetAnimationPlugin)
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0))
        .add_plugins(RapierDebugRenderPlugin::default())
        .add_plugins(player::PlayerPlugin)
        .add_plugins(map::MapPlugin)
        .run();
}
