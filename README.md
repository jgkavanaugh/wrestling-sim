# wrestling-sim

A small wrestling-management simulation written in Rust, as a learning project.
Goal: learn Rust by building a simplified sim, then use rayon to take advantage of multiple cores.

## Milestones

- [ ] 1. Data model: `Wrestler`, `Promotion`, `World`, ID newtypes
- [ ] 2. Single-threaded `advance_day` (compute-then-apply)
- [ ] 3. Match simulation with seeded RNG, plus unit tests
- [ ] 4. Shows and simple AI booking
- [ ] 5. Persistence with serde
- [ ] 6. Benchmark (criterion), then parallelize with rayon

## Dev loop

    cargo fmt
    cargo clippy
    cargo test
    cargo run
