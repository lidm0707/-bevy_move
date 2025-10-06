# Project: bevy_move

## 1. Project Overview

`bevy_move` is a small 2D game developed using the Bevy game engine in Rust. The game demonstrates basic player movement and animation. The player can be controlled using the WASD or arrow keys to move up, down, left, and right. The player character has corresponding animations for each direction.

The project is configured to use Bevy version 0.16 and the `bevy_spritesheet_animation` crate for handling sprite animations.

## 2. How to Run

To run the project, you need to have Rust and Cargo installed.

1.  Open a terminal in the project's root directory.
2.  Run the following command:

    ```bash
    cargo run
    ```

This will build and run the game. A window should appear displaying the player character.

## 3. Project Structure

The project follows a standard Rust project layout. Here are the most important files and directories:

*   `Cargo.toml`: The manifest file for the Rust project. It contains metadata and a list of dependencies.
*   `src/main.rs`: The main source file containing all the game logic.
*   `assets/`: This directory contains the game's assets, such as sprite sheets.
    *   `me.sprite.png`: The sprite sheet for the player character.
*   `plan.markdown`: This file contains a plan for updating the project to Bevy version 0.16. It can be useful for understanding the recent changes in the codebase.
*   `context.md`: This file (the one you are reading).

## 4. Codebase Overview

The entire game logic is contained within `src/main.rs`. Here's a breakdown of the code:

### Components and Resources

*   `Player`: A marker component to identify the player entity.
*   `Velocity`: A component to store the player's velocity as a `Vec2`.
*   `CurrentDirection`: A component that holds the player's current direction (`Dir` enum).
*   `Dir`: An enum representing the four cardinal directions: `Up`, `Down`, `Left`, `Right`.
*   `Animations`: A resource that stores a `HashMap` of `AnimationId`s for each `Dir`.

### Systems

*   `main`: The main function that initializes the Bevy application, adds plugins, and registers systems.
*   `setup`: This system runs once at startup. It is responsible for:
    *   Loading the player sprite sheet (`me.sprite.png`).
    *   Creating a `TextureAtlasLayout` from the sprite sheet.
    *   Defining animations for each direction (`Up`, `Down`, `Left`, `Right`) using `bevy_spritesheet_animation`.
    *   Spawning the 2D camera.
    *   Spawning the player entity with the necessary components, including the initial animation.

    Here is how the player is spawned:

    ```rust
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
    ```

*   `player_input`: This system runs on every frame (in the `Update` schedule). It checks for keyboard input (WASD and arrow keys) and updates the player's `Velocity` and `CurrentDirection`. It also changes the player's animation based on the new direction.
*   `move_player`: This system also runs on every frame. It updates the player's `Transform` (position) based on its `Velocity` and the time delta.

## 5. Asset Specifications

This section details the specifications of the assets used in the project and how they are configured in Bevy.

### Sprite Sheet

*   **File:** `me.sprite.png`
*   **Grid:** The sprite sheet is treated as a grid of 12 columns by 17 rows. This is defined in `src/main.rs` with the line:
    ```rust
    let spritesheet = Spritesheet::new(12, 17);
    ```
*   **Sprite Size:** Each individual sprite in the grid is 64x64 pixels. This is used to create the `TextureAtlasLayout`:
    ```rust
    let atlas_layout = atlas_layouts.add(spritesheet.atlas_layout(64, 64));
    ```

### Player Entity

*   **Scaling:** The player entity is scaled up by a factor of 2.0. This makes the 64x64 sprite appear as 128x128 pixels in the game world.
    ```rust
    Transform::from_scale(Vec3::splat(2.0))
    ```
*   **Image Filtering:** To maintain a crisp, pixelated look, the `ImagePlugin` is configured to use nearest-neighbor scaling. This is done in the `main` function:
    ```rust
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
    ```

## 6. Future Development

The `plan.markdown` file indicates that the project has been recently updated to Bevy 0.16. While the current implementation is functional, here are some potential areas for future development:

*   **Code Refactoring:** The `main.rs` file contains all the game logic. Consider splitting the code into multiple modules for better organization (e.g., a `player` module, an `animation` module).
*   **Collision Detection:** Implement collision detection with walls or other objects.
*   **More Gameplay Features:** Add more gameplay elements, such as enemies, collectibles, or a scoring system.
*   **Improved Animations:** The current animations are basic. The `bevy_spritesheet_animation` crate offers more advanced features that could be explored to create more fluid and complex animations.
*   **State Management:** For more complex games, a state machine could be implemented to manage different game states (e.g., main menu, playing, game over).
