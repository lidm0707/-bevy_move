use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_map);
    }
}

#[derive(Component)]
pub struct Wall;

#[derive(Component)]
pub struct Tile;

#[derive(Resource)]
pub struct Map(pub Vec<Vec<char>>);

fn spawn_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
) {
    let map_data = vec![
        vec!['#', '#', '#', '#', '#', '#', '#', '#', '#', '#'],
        vec!['#', '.', '.', '.', '.', '.', '.', '.', '.', '#'],
        vec!['#', '.', '.', '.', '.', '.', '.', '.', '.', '#'],
        vec!['#', '.', '.', '#', '#', '#', '#', '.', '.', '#'],
        vec!['#', '.', '.', '.', '.', '.', '#', '.', '.', '#'],
        vec!['#', '.', '.', '.', '.', '.', '#', '.', '.', '#'],
        vec!['#', '#', '#', '#', '#', '#', '#', '#', '#', '#'],
    ];

    let map = Map(map_data);

    let tile_size = 64.0;
    let texture_handle = asset_server.load("me.sprite.png");

    // ✅ Correct Bevy 0.16+ syntax
    let atlas_layout = TextureAtlasLayout::from_grid(
        UVec2::splat(tile_size as u32), // integer pixel size
        1,                              // columns
        1,                              // rows
        None,                           // padding
        None,                           // offset
    );
    let atlas_layout = texture_atlases.add(atlas_layout);

    for (y, row) in map.0.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            let position = Vec3::new(x as f32 * tile_size, -(y as f32) * tile_size, 0.0);

            if ch == '#' {
                commands.spawn((
                    Sprite::from_atlas_image(
                        texture_handle.clone(),
                        TextureAtlas {
                            layout: atlas_layout.clone(),
                            index: 0,
                        },
                    ),
                    Transform::from_translation(position),
                    Wall,
                    Tile,
                    Collider::cuboid(tile_size / 2.0, tile_size / 2.0),
                ));
            }
        }
    }

    commands.insert_resource(map);
}
