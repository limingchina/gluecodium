# Native LIME to C++ compatibility pipeline

`compile-cpp` connects the Rust loader and resolver to the existing whole-file
C++ backend. It reads real LIME and constructs the backend model natively;
generation does not invoke Java or read captured JVM jobs, snapshots or expected
outputs. The original production Mustache templates remain unchanged.

```sh
cargo run -- compile-cpp \
  --input tools/cpp-generation-oracle/default.lime \
  --templates ../gluecodium/src/main/resources/templates \
  --output out-cpp
```

Repeat `--input` and `--auxinput` for additional files or directories. Inputs use
the existing deterministic discovery and deduplication. A main input, template
directory and output directory are required. Scalar options cannot repeat, and
unknown flags or missing values fail. Auxiliary declarations participate in
lookup without owning output files. This command is distinct from the preview
`-generators cpp` API sketch and the snapshot-driven `generate-cpp --job` command.

Use `--options FILE` for a strict JSON document:

```json
{
  "schema": "gluecodium.native-cpp-options",
  "version": 1,
  "root_namespace": ["acme", "api"],
  "internal_namespace": ["acme", "detail"],
  "export": "ACME_API",
  "export_common": "ACME_COMMON",
  "copyright_header": "Copyright 2026 Example\nAll rights reserved.",
  "tags": ["lite"],
  "name_rules": {"field": "lower_snake_case"},
  "werror": ["DocLinks"],
  "strict": false,
  "docs_placeholders": {"Product": "Example API"}
}
```

All settings are optional. The defaults use empty namespaces, the
`_GLUECODIUM_CPP` export macro, an inherited common export, and the upstream C++
name rules. `tags` selects active LIME tags. `name_rules` accepts C++ property
keys and values, and `docs_placeholders` supplies source text for named
documentation substitutions. `werror` can promote unresolved documentation
references to errors with `DocLinks`. The CLI reports nonfatal documentation
warnings on stderr. `strict` enables the native strict checks exercised by the
upstream C++ scenarios. Unknown options, unsupported schema versions and
invalid namespace components or export identifiers fail before writes.

The library exposes `cpp_adapter::build_job(&Model, &Options)`,
`cpp_adapter::generate(&Model, templates, &Options)`, and
`cpp_adapter::generate_with_diagnostics`. The last function returns generated
files and warnings. The adapter builds the graph from source facts, validates
imports and resolves types using the declarations available after filtering.
The graph retains main and auxiliary ownership, overload identities, declared
types, literal trees and raw documentation sections.

The native path covers the upstream C++ functionality exercised by the
[completion oracle](tools/cpp-completion/README.md). That includes classes and
interfaces, inheritance, overloads and constructors, external bindings,
aliases and collections, constant references and compound initializers,
filtering, equality, async and throwing methods, and custom C++ name rules.
The [documentation formatter](DOCUMENTATION.md) resolves scoped references
and applies the C++ platform and placeholder options. The completion
comparisons and remaining gaps are recorded in [TASKS.md](TASKS.md).

Adaptation and all rendering finish before `write_files` starts. Input,
configuration, model and template failures leave existing output intact and
stdout empty. The writer retains its documented write-phase I/O limitations and
unrelated-file behavior; see [GENERATION.md](GENERATION.md).

The [adapter oracle](tools/frontend-adapter-oracle/README.md) independently
loads the same inputs in the JVM and compares every generated path, actual
source set and byte. It also compares an explicitly enumerated semantic model
projection, normalizing traversal IDs and allocation artifacts while preserving
meaningful ordering and model facts. Live source mutations, compiled native
consumers and CLI runs from a temporary directory with an empty `PATH` supplement
the baseline comparisons. These establish the supported slice, not complete
canonical equivalence. The dedicated M12 checklist is in [TASKS.md](TASKS.md).

The baseline jobs contain 90 files: 26 default, 24 custom and 20 for each isolated
upstream documentation input. Live JVM mutation cases exercise additional source
forms and model facts. Documentation model comparisons use fresh JVM loads of
the isolated main files; frozen M11 outputs are compared independently, without
claiming equality to their unrelated auxiliary or placeholder configuration.

The focused [enum-errors oracle](tools/enum-errors-oracle/) compares complete
JVM and native output and semantic model projections, including nested and
cross-root payloads, shared and unused exceptions, auxiliary lookup, custom
namespaces and `@Cpp` names. Void methods return `std::error_code`; value
methods use the configured `Return<T, std::error_code>` helper. Main exception
declarations mark their payload enums for category generation even when unused;
auxiliary exceptions do not independently mark enums, and auxiliary roots do
not own generated files. Exception declarations themselves emit no files.
