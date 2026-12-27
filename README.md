# Tower of Exile

Bevy 0.20 (Rust 1.97.1+). Design docs are in [docs/](docs/GDD.md).

```sh
cargo test               # game rules
cargo run --release      # desktop: play on this machine
./web/build.sh           # browser: then serve web/dist
python3 -m http.server --directory web/dist 8124
```

Choices made without review are listed in [docs/ASSUMPTIONS.md](docs/ASSUMPTIONS.md).

## Platforms

| Target | State |
|---|---|
| macOS | builds and starts |
| Browser | builds and plays (mouse checked); see `web/build.sh` for the tools it needs |
| Linux, Windows | same code, not built yet; build on that OS or in CI |
| Android | not set up: needs Android SDK and NDK, `cargo-ndk`, a Gradle GameActivity project |
| iOS | not set up: needs Xcode and an Xcode project |

For mobile, start from Bevy's [mobile example](https://github.com/bevyengine/bevy/tree/v0.20.1/examples/mobile).
