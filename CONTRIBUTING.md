# Contributing to Symproof

The project language is English for code, documentation, issues, commits and pull requests.

## Prerequisites

Install [rustup](https://rustup.rs). The Rust version and components come from [`rust-toolchain.toml`](rust-toolchain.toml).

## From issue to merge

1. **Issue**: every change starts from a GitHub issue describing a single goal and its acceptance criteria.
2. **Branch**: create it from an up-to-date `main`, named `type/number-description`, for example `feat/12-rational-addition`.
3. **Commits**: keep them small, one topic at a time.
4. **Pull request**: add `Closes #12` to the description to close the issue on merge.
5. **CI**: formatting, Clippy and tests must pass.
6. **Merge**: review the diff, squash and merge, then delete the branch.

`main` must always compile and pass the tests. Do not push to it directly.

The [roadmap](docs/roadmap.md) gives the overall direction. Issues only describe current or upcoming work.

## Commit messages

Format: `type: description`, in the imperative mood, with no trailing period. Example: `feat: add rational addition`.

| Type | Use |
|---|---|
| `feat` | new feature |
| `fix` | bug fix |
| `test` | adding or changing tests |
| `docs` | documentation |
| `refactor` | restructuring without behavior changes |
| `chore` | tooling, CI, dependencies |

## Before pushing

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## Structural choices

Discuss them in an issue first, then record them in [docs/decisions](docs/decisions/README.md).

## License

Contributions are accepted under the project's [MIT License](LICENSE).
