---
name: commit
description: Commits Symproof changes after running checks, then opens the pull request and merges it once CI is green.
argument-hint: "[local]"
disable-model-invocation: true
---

Running `/commit` authorizes the whole cycle for the current changes: issue if missing, branch, commit, push, pull request, squash merge into `main` and deletion of the merged branch. `/commit local` stops after the commit.

## Commit

1. Read `git status`, `git diff HEAD`, untracked files, the branch's commits and recent commit messages.
2. Check the branch. On `main`, find the matching open issue or create one, then create a branch that follows `CONTRIBUTING.md`.
3. Look for anything that must not be published: secrets, personal data, `target/`, temporary files. Also check that the content is in English. If in doubt, stop and ask.
4. Run the validation commands from `CLAUDE.md`. If one fails, do not commit: explain the error without fixing the code.
5. If the changes cover unrelated topics, give each its own branch and pull request. Ask only if the split is unclear.
6. Stage the relevant files by name, then commit with a message that follows `CONTRIBUTING.md`.

## Publish and merge

7. If the task is unfinished, stop after the commit and say what remains.
8. Push the branch. Reuse its open pull request if there is one; otherwise create it with `Closes #N`.
9. Wait for CI on the latest commit. If it fails or does not finish, do not merge: report the cause.
10. If CI is green and there is no conflict or unresolved review comment, squash and merge, then delete the branch.
11. Switch to `main`, update it and confirm that the issue is closed.
12. Summarize the result with the pull request link.

Never force-push, bypass branch protection or skip a check.
