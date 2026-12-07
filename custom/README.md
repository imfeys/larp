# perf-custom

A local fork of `larpcity/larp` for one PC: Ryzen 7 9800X3D, RTX 5080, 64 GB
RAM, 1440p. The `larp.exe` it builds needs a Zen 5 class CPU.

## What differs from upstream

| Change | Where | Evidence |
|---|---|---|
| Zen 5 tuning without AVX, fat LTO, one codegen unit | `.cargo/config.toml`, `Cargo.toml` | texture detiling benchmarks: no clear change; not measured in game |
| Command lists translated on worker threads (PR 2766), off unless `LARP_DEFER_RECORD=worker` | `list.rs` | author: 41.5 to 33.5 ms in heavy scenes (AMD card). A similar PR (2837): +14.5% fps on a 9800X3D with an AMD card, but 20-25% slower on an RTX 3060 |
| Two fixes to PR 2766 | `list.rs`, `draw.rs` | indirect argument buffers are kept alive; render target views are read at the call, not later on a worker |
| `LARP_COPY_MEMO` is ignored with the workers on | `descriptor/host.rs` | its cache belongs to one thread |
| Heap-view spans keep their ends (PR 3028) | `draw.rs` | author: 6.1-8.1 to 4.0-4.8 ms per pass (RTX 3060) |
| Fewer allocations per draw (PRs 2165, 2337) | `draw.rs`, `primitive.rs`, `pipeline/host.rs` | small, not measured in game |

Do not turn AVX on for the whole build: `.cargo/config.toml` says why.

## Playing

`Play-Custom.bat [kbm|xbox|ps] [nodefer]`, from the Larp folder.

To see whether the workers help, stand in the same busy spot of the same save
with and without `nodefer` for a few minutes each, and compare the F9 panel or
the `fps` lines in `logs\`. If `nodefer` is faster, or only the worker mode
crashes or shows glitches, set `LARP_DEFER_RECORD=0` in the launcher.

## Updating from upstream

    git fetch upstream
    git merge upstream/main
    cargo test --release --workspace --locked
    cargo build --release -p larp --locked

Then copy `larp.exe` to `Larp\bin\` and `target\shader-replace\` to
`Larp\bin\shader-replace\`.
