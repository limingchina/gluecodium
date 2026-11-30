# C++ completion oracle

The smoke runner discovers every upstream smoke directory and captures the real
JVM C++ generator's full file paths, bytes, and MAIN/COMMON source sets. It
checks at least 49 total directories, 38 with C++ references and both expected
strict-validation failures. It also compares both Rust paths against fresh JVM
output for each successfully validated scenario without stored C++ references.
The functional runner captures all 45 C++ feature groups as one coherent model
with 115 LIME sources, plus the custom naming model and focused regression
fixtures. Both compare the complete JVM output against native snapshot and
real-LIME generation, including source sets, without normalizing bytes.

The JVM exporter retains external descriptors, positional enum indexes and
unresolved ambiguous reference facts in its unfiltered model. It does not feed
JVM computed getter overlays into native generation. It saves independent JVM
files before attempting export. Both runners pin their native executables and
record before/after source, template, tool and JVM jar hashes and git identity.
A run exits nonzero if an acceptance case fails or source identity changes.

The aggregate build gate uses M16’s frozen template and strict diagnostic
inventories. To reproduce it, activate Java 17 and the Rust toolchain and use a
clean checkout of the tested source revision in the
[M16 evidence](results/m16-evidence.json).

```sh
ruscodium/tools/cpp-completion/check \
  --gtest-source /workspace/.cpp-test-tools/googletest \
  --capture /tmp/new-empty-cpp-completion \
  --revision "$(git rev-parse HEAD)"
```

The driver builds the release CLI and both inventory examples with the locked
Cargo dependencies in the capture directory. It records the compiler, build
command and executable hashes in `native-build.json` and checks that both
comparisons test those executables.

The driver also runs the retained M15 enum-exception oracle, the pinned
652-example CommonMark formatter comparison and 25 additional mixed
quote/list/code container probes, and
compiles all generated and upstream handwritten functional C++ and all ten
upstream GTest sources. The pinned CommonMark specification attribution is in
`commonmark/ATTRIBUTION.md`. Strict builds and compatibility builds are separate:
the latter record explicit upstream warning exceptions (`reorder`,
`unused-parameter`, `sign-compare`, `unused-result`, `unused-variable`) and forced `<cstdint>` for known JVM output
and source issues. Strict failures remain failures when compatibility succeeds.
The naming consumer similarly records an upstream unused-parameter warning and
runs a separately labeled compatibility compile. The aggregate gate accepts
these strict failures only after `consumer-parity.py` matches the known
source, line, and diagnostic catalog and compares every JVM/native compilation
and runtime result. The strict reports themselves remain failed.

Use `functional-inventory --output DIR` to regenerate the feature/source
inventory and Java-properties manifests. Individual `run`, `functional-check`,
`markdown-check`, `compile-functional.py` and `compile-namerules.py` commands
can be invoked independently. Historical M11/M15 reports remain unchanged.

The strict diagnostic catalog is tied to the recorded compiler executable hash
and version. A different compiler, changed diagnostic, new failing source or
uncompiled translation unit fails the parity gate until independently examined;
the comparator never removes whitespace, source locations, or diagnostic text.
Only the explicitly supplied generated-output and build-root prefixes are mapped
when comparing the JVM and native runs.

Runtime verification strips inherited `GTEST_*` variables, requests an explicit
`--gtest_filter=*`, compares `--gtest_list_tests` with the checked-in 216-case
inventory, and verifies every case ran and completed without a skip.

The aggregate check requires smoke and functional reports to use the same
frozen clean source revision, source and JVM inputs, and pinned native binary
hashes. It fails if those suites were captured from different revisions or if
relevant source files changed during either run.

## Recorded M16 results

The [summary](results/m16-evidence.json) identifies the clean tested revision
and the release executable hashes. The [report archive](results/m16-reports.tar.gz)
contains the complete input/output manifests, source-set comparisons, compiler
commands and per-unit diagnostics, runtime XML, and aggregate provenance.
The summary records the archive and individual report SHA-256 hashes.
