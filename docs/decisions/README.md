# Decisions

One structural decision per file. An accepted decision is never changed silently: write a new one and mark the old one "superseded by NNNN".

| No. | Decision | Status |
|---|---|---|
| [0001](0001-mvp-scope.md) | Limit the MVP to `expand` on rational polynomials | accepted |
| [0002](0002-rust.md) | Implement in Rust | accepted, to be confirmed |
| [0003](0003-in-house-symbolic-engine.md) | Develop the symbolic engine within the project | accepted |
| [0004](0004-lean-verifier.md) | Verify equalities with Lean | accepted |
| [0005](0005-textual-syntax.md) | Use a textual syntax | accepted |
| [0006](0006-simple-parser.md) | Start with a simple lexer and parser | accepted |
| [0007](0007-mit-license.md) | Publish under the MIT License | accepted |
| [0008](0008-bigint-rationals.md) | Use `BigInt` for rationals | accepted |
| [0009](0009-polynomial-representation.md) | Represent polynomials as sorted maps of monomials | accepted |
| [0010](0010-expression-tree.md) | Represent source expressions with a mathematical AST | accepted |
| [0011](0011-computation-limits.md) | Limit the size of computations | accepted |
| [0012](0012-syntax-rules.md) | Define the syntax rules and error results | accepted |

To add one, copy [template.md](template.md). Unsettled topics are listed in [open-questions.md](../open-questions.md).
