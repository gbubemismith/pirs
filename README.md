# pirs

Learning the [pi](https://github.com/badlogic/pi-mono) coding agent by rebuilding it in Rust, following [pigo](https://github.com/smallnest/pigo) (pi in Go) as a guide.

The starting point is my earlier agent loop, [ralph-rs](https://github.com/gbubemismith/ralph-rs). Each chapter refactors it toward pigo's design.

## Run

```sh
export ANTHROPIC_API_KEY=...
cargo run -- run "read src/main.rs and summarize it"
```

Run `cargo run -- run --help` for the options (`--model`, `--working-dir`, `--system-prompt`, ...).

## Test

```sh
cargo test
```

## Notes

Learning notes live in [`book/`](book/) and are published to GitHub Pages.
