---
name: decision
description: Helps settle a Symproof technical choice and records it in docs/decisions. Use for an open question, a structural choice or a decision to change.
---

1. Read `docs/decisions/README.md` and `docs/open-questions.md`.
2. Explain the problem, compare two or three options using a concrete example from the project, then recommend one.
3. Wait for the user's explicit approval. Record nothing before that.
4. Once approved:
   - create the next record in `docs/decisions/` from `template.md`;
   - add it to the table in the decisions `README.md`;
   - remove the question from `docs/open-questions.md`;
   - update the spec if it is affected;
   - if it supersedes a decision, change the old one's status.
