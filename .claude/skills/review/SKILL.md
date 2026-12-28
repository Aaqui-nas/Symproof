---
name: review
description: Reviews Symproof's Rust code and tests as a teacher, without editing them. Use when the user asks for feedback on their code or says a task is finished.
---

1. Read the changes with `git status` and `git diff HEAD`, as well as untracked files. If there are none, review the current branch's commits against `main`, or the last commit when on `main`.
2. Run the validation commands from `CLAUDE.md` and report their actual results.
3. Compare the code with the relevant documents in `docs/spec/` and `docs/decisions/`.
4. Reply in this order:
   - what works and why;
   - what must be fixed, most serious first, with `file:line`, a failing example and a hint;
   - missing test cases, which `/write-tests` can add;
   - optional improvements, clearly separated.
5. Conclude: task validated or not. If it is, ask one question to check understanding.

Do not edit the code.
