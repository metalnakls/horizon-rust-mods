# AppleSkin HUD

Horizon injects `src/hunger.rs` into the game. The snapshot helper reads the current
player and held stack before the health layer callback. The callback in `src/lib.rs`
consumes that snapshot once on the render thread. `preview.rs` owns the estimates and
`bar.rs` draws them in GUI pixels on every platform. `food.rs` reads tooltip values.

With the pinned SDK linked in `.horizon/sdk`, run `cargo test --lib` in this folder.
Build the full native set to check the game-side helper. In survival, compare an empty
hand to held food with low hunger. Check the strip disappears on a remote server.
