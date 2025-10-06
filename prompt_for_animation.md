# Prompt for Generating 2D Character Animations in Bevy 0.16

## Context

We are working on a 2D game in Bevy 0.16. The game uses the `bevy_spritesheet_animation` crate to handle character animations. We need to create a standardized way to generate the animation code for different characters and their sprite sheets.

## Task

Your task is to act as a Rust code generator for Bevy 0.16. You will be given information about a character's sprite sheet and the desired animations, and you need to generate the Rust code required to implement these animations in a Bevy application.

## Requirements

*   **Bevy Version:** The generated code must be compatible with Bevy 0.16.
*   **Animation Crate:** The code must use the `bevy_spritesheet_animation` crate.
*   **State-driven Animation:** The animations should be triggered by a state, specifically the character's direction, which is represented by a `Dir` enum.
*   **Code Structure:** The generated code should be a Bevy `setup` system that initializes the animations and spawns the character.

## Input

You will receive the following information as input:

*   **Sprite Sheet Path:** The path to the sprite sheet asset (e.g., `"me.sprite.png"`).
*   **Sprite Sheet Grid:** The dimensions of the sprite sheet grid (columns and rows).
*   **Sprite Size:** The size of each individual sprite in pixels.
*   **Animation Mapping:** A mapping of animation directions (e.g., `Up`, `Down`, `Left`, `Right`) to the corresponding rows in the sprite sheet.

## Output

Your output should be a complete Bevy `setup` system in Rust. This system should perform the following actions:

1.  Load the sprite sheet texture.
2.  Create a `TextureAtlasLayout` based on the provided grid and sprite size.
3.  For each animation direction provided:
    *   Create a `Clip` from the corresponding row in the sprite sheet.
    *   Create a looping `Animation` from the `Clip`.
    *   Store the `AnimationId` in a `HashMap` resource, mapping it to the `Dir`.
4.  Spawn the character entity with the following components:
    *   `Sprite` with the `TextureAtlas`.
    *   `Transform` with appropriate scaling.
    *   `SpritesheetAnimation` with the initial animation.
    *   A `Player` marker component.
    *   A `Velocity` component.
    *   A `CurrentDirection` component.

## Example

Here is an example of the expected output for a character with a 12x17 sprite sheet, 64x64 pixel sprites, and animations for four directions.

### Input Example:

*   **Sprite Sheet Path:** `"me.sprite.png"`
*   **Sprite Sheet Grid:** 12 columns, 17 rows
*   **Sprite Size:** 64x64 pixels
*   **Animation Mapping:**
    *   `Dir::Up`: row 8
    *   `Dir::Down`: row 10
    *   `Dir::Left`: row 9
    *   `Dir::Right`: row 11

### Output Code:

```rust
fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut library: ResMut<AnimationLibrary>,
) {
    // Load the sprite sheet
    let texture_handle = asset_server.load("me.sprite.png");

    // Create texture atlas layout
    let spritesheet = Spritesheet::new(12, 17);
    let atlas_layout = atlas_layouts.add(spritesheet.atlas_layout(64, 64));

    // Create animation clips for each direction
    let mut animations = HashMap::new();

    // Down animation
    let down_clip =
        Clip::from_frames(spritesheet.row(10)).with_duration(AnimationDuration::PerFrame(60));
    let down_clip_id = library.register_clip(down_clip);
    let down_animation = Animation::from_clip(down_clip_id).with_repetitions(AnimationRepeat::Loop);
    let down_animation_id = library.register_animation(down_animation);
    animations.insert(Dir::Down, down_animation_id);

    // Left animation
    let left_clip =
        Clip::from_frames(spritesheet.row(9)).with_duration(AnimationDuration::PerFrame(60));
    let left_clip_id = library.register_clip(left_clip);
    let left_animation = Animation::from_clip(left_clip_id).with_repetitions(AnimationRepeat::Loop);
    let left_animation_id = library.register_animation(left_animation);
    animations.insert(Dir::Left, left_animation_id);

    // Right animation
    let right_clip =
        Clip::from_frames(spritesheet.row(11)).with_duration(AnimationDuration::PerFrame(60));
    let right_clip_id = library.register_clip(right_clip);
    let right_animation =
        Animation::from_clip(right_clip_id).with_repetitions(AnimationRepeat::Loop);
    let right_animation_id = library.register_animation(right_animation);
    animations.insert(Dir::Right, right_animation_id);

    // Up animation
    let up_clip =
        Clip::from_frames(spritesheet.row(8)).with_duration(AnimationDuration::PerFrame(60));
    let up_clip_id = library.register_clip(up_clip);
    let up_animation = Animation::from_clip(up_clip_id).with_repetitions(AnimationRepeat::Loop);
    let up_animation_id = library.register_animation(up_animation);
    animations.insert(Dir::Up, up_animation_id);

    // Store animations in a resource
    commands.insert_resource(Animations { map: animations });

    // Spawn 2D camera
    commands.spawn(Camera2d::default());

    // Spawn player entity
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
```
