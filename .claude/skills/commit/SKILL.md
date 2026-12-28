---
name: commit
description: Prepares and creates a clean Symproof commit after running checks.
disable-model-invocation: true
---

Running `/commit` authorizes one local commit. It does not authorize a push, a pull request or a merge.

1. Read `git status`, `git diff HEAD`, untracked files and recent commit messages.
2. Check the branch. On `main`, stop and suggest a branch name that follows `CONTRIBUTING.md`. The only exception is the repository's very first commit.
3. Look for anything that must not be published: secrets, personal data, `target/`, temporary files. Also check that the content is in English. If in doubt, stop and ask.
4. Run the validation commands from `CLAUDE.md`. If one fails, do not commit: explain the error without fixing the code.
5. If the changes cover several topics, suggest splitting them and wait for an answer.
6. Stage the relevant files by name, then commit with a message that follows `CONTRIBUTING.md`.
7. Show the created commit and give the command to push the branch.
