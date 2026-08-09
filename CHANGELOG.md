# Changelog

All notable changes to the `regexity`, `regexity_macros` and
`regexity_macros_impl` crates are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **Breaking (default features): `unicode-properties` is no longer a default
  feature** of `regexity`, `regexity_macros` or `regexity_macros_impl`. Neither
  are the three categories it covers — `unicode-bool`, `unicode-script` and
  `unicode-age`.

  The property backends are the largest thing a downstream build pays for.
  Measured on a crate with a single `regex!` of `[a-z]+`, cold builds, best of
  two runs:

  | default feature set | cold build | crates in the tree |
  |---|---:|---:|
  | before (`std`, `macros`, `unicode-properties`) | 11.52 s | 43 |
  | after (`std`, `macros`) | 5.33 s | 12 |

  Thirty-one of those forty-three crates existed only to answer `\p{…}`. The
  match-time cost is unchanged either way: properties are resolved during code
  generation and baked into code-point range checks, so no Unicode data crate is
  ever linked into a binary.

  **What still works with no features added.** General categories (`\p{L}`,
  `\p{Lu}`, `\p{Nd}`, …), `Is<Block>` blocks, and the `std`-backed boolean
  properties are resolved by the runtime and never needed these features.

  **What to do if you use `\p{Emoji}`, `\p{Greek}` or `\p{age=…}`.** Name the
  category you use:

  ```toml
  regexity = { version = "0.1", features = ["unicode-script"] }
  ```

  or `features = ["unicode-properties"]` for all three. Nothing narrows
  silently: a `\p{…}` whose category is switched off is a compile error naming
  the feature to add.
