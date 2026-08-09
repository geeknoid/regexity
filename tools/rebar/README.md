# Regexity rebar adapter

This standalone crate generates one Regexity matcher for every supported
benchmark in rebar's `curated` corpus. It deliberately is not a workspace
member: its build script requires the benchmark definitions and regex corpus,
and a normal workspace build must not depend on an external checkout.

Use the pinned rebar revision so benchmark definitions, the KLV protocol, and
the reference `regex` runner stay reproducible:

```sh
git clone https://github.com/BurntSushi/rebar.git /tmp/rebar
git -C /tmp/rebar checkout 463d00f31887
tools/rebar/icount.sh /tmp/rebar
```

The script builds both runners for `x86-64-v3`, warms each matcher before
Callgrind instrumentation, verifies that Regexity and `regex` report the same
answer, and rejects regressions in the recorded relative instruction advantage
or selected strategy. It does not impose the competitive floor tracked by TODO
B2. `--write` regenerates
`rebar_icount_baseline.tsv`; use it only after reviewing every absolute count,
strategy change, and competitive loss.

The adapter embeds each definition's expected count and checks it before
instrumentation, so an incorrect answer fails even when the binary is invoked
directly. `--inventory` lists supported cases with their `CodegenFacts` and
generated source size. Unsupported compile-time, multi-pattern, and dynamic
per-line models are listed separately with reasons.
