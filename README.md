# Stateful testing, Rust vs Blood

The code behind "Bytes, Rust vs Blood, Stateful Testing" on [sympatheticengineering.com](https://sympatheticengineering.com).

A game shop takes gold and gives refunds. It should never give back more than was paid, but it has a bug: each refund is compared with the payment, and earlier refunds are forgotten.

**The bug is left in on purpose, so most of these tests fail until you fix it.**

## Rust, with proptastic

```zsh
cd rust
cargo test --no-fail-fast -- --nocapture
```

| Test | How it runs |
| --- | --- |
| `one_refund` | An ordinary property test. It passes, bug and all. |
| `random_steps` | Random payments and refunds. |
| `every_state` | `.omnistatewise`: every state the shop can reach. |
| `follows_the_rules` | Random steps, the shop beside a model in plain Rust, `Rules`. |
| `follows_the_rules_in_every_state` | The same, in every state. |
| `follows_the_spec` | Random steps, each checked against [`Shop.tla`](rust/models/tla/Shop.tla). |
| `follows_the_spec_in_every_state` | The same, in every state. |

`omnistatewise` is new in proptastic 1.4.0, which isn't released yet, so `Cargo.toml` points at a commit.

`Shop.dot` is every state of `Shop.tla` and every step between them, as TLA+'s model checker found them. Tests read it, so they don't need Java. After changing the spec, write it again with Java and [tla2tools.jar](https://github.com/tlaplus/tlaplus/releases):

```zsh
PROPTASTIC_TLC=path/to/tla2tools.jar cargo run --example models
```

## Blood, with its verify package

```zsh
cd blood
blood test
```

| Test | How it runs |
| --- | --- |
| `random steps` | `campaign`: random payments and refunds. |
| `every step` | `explore`: every state the shop can reach. |
| `follows the rules` | `conform`: the shop beside a separate model, `Rules`. |

## Fix it, or break it differently

Run these from the top of the repository. `git checkout rust blood` puts the bug back.

```zsh
git apply fix.patch         # compare with what is left: everything passes
git apply refuse-all.patch  # refuse every refund: only some of the tests notice
```

Run with proptastic at `edd2dbb` (after 1.3.0) on rustc 1.100.1, and Blood 0.0.26. What each one printed is in [`output/`](output).
