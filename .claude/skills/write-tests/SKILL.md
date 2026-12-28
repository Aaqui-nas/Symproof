---
name: write-tests
description: Writes tests for the Rust code the user has just written in Symproof. Use when the user asks to generate, add or complete tests.
argument-hint: "[function or file]"
---

This skill authorizes edits to test code only: `#[cfg(test)]` modules and files in `tests/`. Never edit the code under test.

1. Find the target: the argument if there is one, otherwise the code changed in `git diff HEAD`, untracked files and the current branch's commits. Read existing tests to avoid duplicates.
2. Run `cargo check --locked`. If the code does not compile, stop: explain the error and give a hint, without fixing it.
3. Work out the expected behavior from the issue, `docs/spec/`, `docs/decisions/` and mathematics, **never from what the code currently returns**. If the expected behavior of a case is undecided, do not write that test: ask the user.
4. Write a small set of tests, each with a distinct purpose:
   - typical cases, both positive and negative;
   - edge cases: zero, one, signs, extreme values, whichever apply;
   - invariants and algebraic laws when they make sense;
   - expected errors.
   Compute expected values independently instead of copying the implementation's formula. Use descriptive English names and no new dependency.
5. Run the validation commands from `CLAUDE.md`. Fix mistakes in the tests themselves, but if a test reveals a bug in the code, keep it failing: never weaken, ignore or delete it to get a pass. Explain the failure and give a hint.
6. Summarize for the user: what each test guarantees, the actual results, what is not covered, and any new Rust notion used. Do not commit.
