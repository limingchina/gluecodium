# Native C++ whole-file generation

`ruscodium generate-cpp --job FILE --templates DIR --output DIR` consumes a
version-1 or version-2 `gluecodium.cpp-generation-job` JSON object. The library
entry point `cpp_generation::generate` returns the complete in-memory inventory, including
relative path, `MAIN` or `COMMON` source set, and contents. The separate
`write_files` step validates paths and existing symlinks before creating any
outputs. An I/O failure during writing can leave a partial update. Existing
unrelated files are retained. The earlier `-generators cpp` preview is a separate
backend and does not consume this job format.

For native LIME input, use [`compile-cpp`](FRONTEND_ADAPTER.md). Its
adapter constructs a version-2 job from the Rust model and calls this same
generator, without importing a JVM snapshot or invoking Java.

Both versions accept `schema`, `version`, `snapshot`, optional
`property_overlays`, `absent_properties`, and `options`. Version 2 also requires
`raw_comments`, a complete map of raw ordered comment sections, and forbids
comment `isEmpty` overlays. Version 1 rejects this field. See
[DOCUMENTATION.md](DOCUMENTATION.md) for the exact boundary and formatting subset.
Options include root and internal namespaces, export macros, copyright text,
active tags, C++ name rules, and documentation warnings. They use the same
generator settings as [`compile-cpp`](FRONTEND_ADAPTER.md). The snapshot carries
the `LimeModel`, main and auxiliary roots, reference map, ownership and builtin
types. Validation checks raw graph shapes and declaration identities. Jobs
cannot supply selected templates, render contexts, generated file inventories,
include decisions or replay hooks.

The measured getter overlay boundary comes from the JVM reference-model oracle
in `tools/cpp-generation-oracle`, using Kotlin frontend getters. Permitted views
are LIME `name` and `fullName` on named elements; `actualType` on types;
`isEmpty` on comments in version 1; `isVoid` on return types; `exception` on functions;
`uniqueEnumerators` on enumerations; `uninitializedFields` on structs; and
`fields` and `struct` on field constructors. Getter values must have the
expected kind and class; supplied exception getters and enum/exception actual-type
views must agree with their underlying graph. Native generation recomputes path names, return void,
uninitialized fields, unique enumerators, type views, function exceptions, and constructor fields and owner from
raw graph facts; it does not use overlays as precomputed C++ names or generator
decisions. Version 1 retains measured comment emptiness because the reference
snapshot does not expose private comment text; nonempty placeholders, excluded
or nonempty comments and unavailable empty-comment views fail its preflight.
Version 2 derives comment views from the raw sections. Absences are restricted
to specific lookup fallback names. The generator supplies its own lexical
fallbacks for header and property partials.

Generation validates C++ skip attributes, applies tags and platform filtering,
and derives C++ signatures, inherited overloads, equality behavior, error enum
categories and external bindings from the model. File selection and ownership
follow the upstream rules, including external and exception declarations that
emit no header. Auxiliary roots participate in lookup without owning outputs.
The generator derives includes and forward declarations, then renders the
upstream headers, implementations and eighteen helper/export files.

The original whole-file JVM regression fixtures cover:

| Fixture | Model cases | Options and output |
| --- | --- | --- |
| `default` | Enum with explicit integer; list alias; lambda; interface with synchronous method, read/write, read-only and static properties; struct with integer and string fields, integer default, nullable integer, map, set and field constructor; nested aliases declared in dependency-reversed order. | Default options; 26 files. |
| `custom` | Renamed class with nested struct and alias, interface and cross-root class forward references, list and nullable class reference, auxiliary root. | Root and internal namespaces, distinct exports, multiline copyright; 24 files. |

Every file's UTF-8 bytes and source set are compared against a fresh JVM
`CppGenerator` capture. The generated C++ implementation files and consumers
are compiled and run with C++17, `-Wall -Wextra -Werror` by
`tools/cpp-generation-oracle/compile-consumers`. The fixtures are evidence for
these combinations, not a claim of full language, frontend, ABI or platform
backend parity. Version-2 documentation fixtures and separately loaded upstream
files are documented in [DOCUMENTATION.md](DOCUMENTATION.md). Focused live
exception and error-enum coverage is in [enum-errors-oracle](tools/enum-errors-oracle/).
The [completion oracle](tools/cpp-completion/README.md) expands this comparison
to the upstream smoke and functional models, including custom name rules and
targeted regressions.
