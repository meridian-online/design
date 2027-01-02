# Contributing to the Meridian Design System

Thank you for helping. This repository holds the colours, type, spacing and desktop components that Meridian's website and [Brightfield](https://github.com/meridian-online/brightfield) are built from, so a small change here can show in both.

## What you can send

**Send these directly.** They need no discussion first:

- a bug report, with a screenshot if the problem is one you can see
- a bug fix, with a test
- a documentation fix, or a test
- a request for a dataset, through the [open-analytics issue forms](https://github.com/meridian-online/open-analytics/issues/new/choose)

**[Open an issue](https://github.com/meridian-online/design/issues/new) first for a new feature.** Here that includes a new or changed token value, a new component, and a change to how a component looks. Wait for a maintainer to agree before you write the code. A large feature that arrives without an issue may be closed without a review.

**Report a security problem privately.** The [security policy](https://github.com/meridian-online/.github/blob/main/SECURITY.md) says how.

## Using AI tools

You may use AI tools. We do too. The change is still yours:

- Understand each line you send, and be ready to explain it.
- Run the tests yourself.
- Write the issue or pull request in your own words.

We close fully automated submissions, and changes their author cannot explain.

## Which parts are MIT, and which are not

| Path | Terms |
|---|---|
| `meridian-design/brand/` | **All rights reserved.** The Meridian mark, the wordmark and the animations made from them. [LICENSE-BRAND.md](meridian-design/brand/LICENSE-BRAND.md) says what you may do with them. |
| `meridian-design/fonts/` | **SIL Open Font License 1.1.** Inter and JetBrains Mono, with their licences beside them. |
| Everything else | **MIT**, including both crates' code and the animation generator in `motion/`. |

Please do not edit the files in `brand/` or `fonts/` by hand. If something in them is wrong, open an issue. The animations in `brand/motion/` are generated, so a change to `motion/` can alter them: open an issue for that first too. The one change to `brand/` we take in a pull request is animations regenerated as part of an agreed change. The `.woff2` files in `meridian-design/fonts/` are emitted losslessly from the `.ttf` files beside them via the offline script `uv run scripts/build-fonts-woff2.py` (verified locally with `--check`); CI checks their WOFF2 headers and 1-to-1 pairing with the TTFs in `cargo test`.

## Set up

You need:

- **Rust**, through [rustup](https://rustup.rs). `rust-toolchain.toml` picks the version.
- **Python 3**, for the check on the brand animations. It needs no packages.

## Before you open a pull request

Run the main checks from the repository root:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/check-motion.sh
```

The pull request runs these and also checks the Rust documentation, the licences of dependencies and the published evidence pages.

Then:

- Keep the pull request to one change.
- Read [REVIEW.md](REVIEW.md), the checklist we review against.
- Name the licence of each dependency you add. Permissive licences such as MIT, BSD and Apache-2.0 are fine. We do not accept GPL or AGPL dependencies. The `meridian-design` crate takes no dependencies at all.

## Changing a colour or another token

Token values are defined only in `meridian-design/src/`. Other files are generated from them, and the tests compare those files byte for byte. After an agreed change, regenerate them and commit them with it:

```bash
cd meridian-design
cargo run --example dump_css > tests/snapshots/tokens.css
cargo run --example dump_md > ../reference/tokens.md
cargo run --example dump_palette light > ../reference/palette.svg
cargo run --example dump_palette dark > ../reference/palette_dark.svg
```

The brand animations take their ink and blues from the generated `tokens.css`. If `./scripts/check-motion.sh` fails after your change, regenerate them too, from the repository root, once `tokens.css` is up to date:

```bash
cd motion
python3 build_form.py
python3 build_lockup.py
```

Colours are checked by calculation, in light and dark, each time the tests run:

- **[Chart colours](meridian-design/tests/palette_gate.rs)** must stay in a set range of lightness and strength, and stay distinct from their neighbours, including for people with colour vision deficiency.
- **[Interface colours](meridian-design/tests/chrome_gate.rs)** must have enough contrast for text, controls and the focus ring.

If a colour fails, change the colour and not the limit. [validation/README.md](validation/README.md) explains the method and the scripts that generate the palettes.

## Changing a component

[`components/sheet.html`](components/sheet.html) is the reference for how each component looks, so an agreed change of look is made there first and then in `meridian-egui/`. Each public item in that crate has a row in [INVENTORY.md](meridian-egui/INVENTORY.md), and a test fails if one is missing. To see the components drawn:

```bash
cargo run --example gallery -p meridian-egui
```

## Design records

[`decisions/`](decisions/) records why the system is the way it is, one numbered file for each decision. Read the ones that touch your change. [`guidelines/`](guidelines/) has the short version of the rules.

- **If your change goes against a record**, say so in the issue and say what has changed since it was written.
- **If we agree a new decision**, copy [`_template.md`](decisions/_template.md) to the next free number and include it in the pull request.
- **If we agree to change an existing one**, add a dated update at the end of its file. Do not rewrite or renumber it.

## Licence

There is nothing to sign. You keep the copyright in your work, and you offer it under this repository's [MIT licence](LICENSE).

Everyone taking part follows the [code of conduct](https://github.com/meridian-online/.github/blob/main/CODE_OF_CONDUCT.md).
