# Bevy 0.16 Upgrade Plan for `bevy_move`

This document outlines the steps to upgrade the `bevy_move` project to Bevy 0.16.

## Plan

1.  **Update `Cargo.toml`:** Change the `bevy` dependency to `0.16`.
2.  **Review `src/main.rs`:** Analyze the existing code for Bevy 0.15 (or earlier) patterns, especially `Bundle` usage, `Query::single` calls, and parent-child relationships.
3.  **Refactor `src/main.rs`:**
    *   Replace `Bundle`s with direct component insertion.
    *   Update `Query::single` calls to handle `Result` types.
    *   Adjust parent-child entity spawning/despawning as per Bevy 0.16 ECS relationship changes.
    *   Address any other breaking changes identified in `context.md`.
4.  **Run `cargo check` and `cargo build`:** Resolve compilation errors.
5.  **Test:** Run `cargo run` to verify the application functions as expected.
