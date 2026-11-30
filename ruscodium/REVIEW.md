# Independent preview review

Reviewer: Sol 6.1, xhigh effort, as requested. Date: 2026-10-31.
Baseline: `2044ae5c73e8b9521fac6dec6cd6133086dd4136`.
Final reviewed code: `2874511cf651161818e4fd39b919f006118d349b`, including
reference snapshot fixes through `663d840dc`.

This review inspected the Rust frontend, resolver, CLI and C++ backend, Python
inventory/comparison tools, experimental Java snapshot tool, tests and scope
documentation. It used small independent fixtures, JVM validation comparisons,
and compiled C++ consumers. All material findings reported in this review were
fixed or given explicit backend rejection before the final recheck. This is a
review of the documented native preview, not approval of full Gluecodium parity.

## Material findings and disposition

| Priority | Reproduced problem | Final behavior and regression evidence |
| --- | --- | --- |
| High | An ordinary `property p: Int` lost its implicit setter; a quoted user type named `Int` became the primitive integer type. | Default setters are emitted; `TypeRef.builtin` preserves the distinction and `Box.v` resolves to `x.Int`. Covered by `review_regressions` and `quoted_builtins_and_cpp_guards`. |
| Medium | Generation succeeded with invalid C++ for reserved identifiers, methods named after their owner, generated property/member collisions, and package/type namespace collisions. | These cases fail before output writes. Distinct legal method overloads remain accepted. Covered by the C++ guard, overload and namespace regression tests. |
| Medium | Struct instance methods became pure virtual and made value structs abstract; mutually referring classes were rejected as a by-value cycle. | Struct instance methods are explicitly unsupported; forwarded class/interface references no longer create value-dependency edges. |
| Medium | `Set<Key>` and `Map<Key, Int>` with a generated struct key compiled as declarations but failed when a consumer inserted a key. | The backend conservatively accepts only proven ordered key types and rejects the others before emission. A string-set/enum-map consumer compiles and runs. |
| Medium | Several malformed declarations and literals passed syntax checks: constructor return types, missing constant initializers, setter-only properties, invalid literal postfixes, nullable exception payloads, multiline annotation strings and invalid generic arity. | The reported forms now fail parsing, including syntax-only mode. Targeted JVM checks confirmed their rejection. Regression tests cover these forms and CR-only line endings. |
| Medium | Nested `Void` escaped validation, and nullable aliases were handled inconsistently by defaults/signatures. | Recursive `Void` checks and alias normalization are tested. Alias nullability is an explicitly documented preview deviation: the JVM behaves differently for these cases. |
| Medium | The reference snapshot omitted lazy resolved type/element targets, and a missing directory could silently produce an empty model. | Explicit bounded target getters preserve identity edges. Missing/empty sources and real unresolved references fail while preserving existing output. The unresolved test now uses a legal field name. |

## Final verification

- `cargo fmt --check`, offline Clippy for all targets with `-D warnings`, and
  offline Cargo tests passed: 22 integration tests, including all 345 baseline
  tracked LIME inputs, coherent repository models and C++ consumers.
- All four Python tool tests passed.
- The reference exporter passed `bash -n` and its full test script, including
  deterministic snapshots, main/auxiliary target identity, literal preservation,
  unresolved references, invalid discovery and unchanged output on failure.
- An independent final rerun of 44 accumulated fixtures had no unexpected
  outcomes. All ten successful generated headers compiled with
  `-std=c++17 -Wall -Wextra -Werror`.
- Three additional ordered-container fixtures checked two guarded failures and
  compiled/executed a consumer inserting into `Set<String>` and an enum-keyed map.

## Remaining boundaries

No reported material finding remains unresolved within this bounded recheck.
Complete grammar rejection, structured diagnostic objects, full validation and
metadata fidelity remain unfinished. Dotted quoted identifiers are explicitly
rejected; platform filtering, constant/default reference semantics, and all
upstream validators are not implemented.

The C++ backend remains a standalone declaration preview. It rejects runtime
features, initializers/constants, annotations, inheritance, nested/auxiliary
type references and other documented unsupported constructs. Compilation of
selected consumers does not establish output, runtime or ABI parity.

The JVM snapshot is provisional and distinct from Rust model JSON. Its bounded
view still omits comment text and platform descriptor contents as documented;
there is no canonical adapter or Rust snapshot importer. The template inventory
is lexical evidence only. The chosen migration path preserves the existing
Mustache templates and implements their Trimou behavior; that runtime and
byte-for-byte generator compatibility remain deferred.

## Native Mustache continuation review

Reviewer: Sol 6.1, xhigh effort, as requested. Date: 2026-10-31.
Final reviewed runtime: `c8b8d8d7e`, including JVM oracle fixtures through
`185053859`. This section records the subsequent template milestone; the preview
review above remains a historical record of its earlier implementation.

The continuation review covered the native parser, renderer, identity-graph
importer, render CLI, JVM oracle, bounded public snapshot API additions and scope
documentation. Independent probes used the installed, unchanged Trimou engine
and actual helper registrations. The review evaluated the documented P1a slice:
stored and measured model views plus explicit name, predicate and sorter replay.
It did not reopen the standalone C++ preview or require a native C++ resolver.

### Findings and disposition

| Reproduced problem | Final behavior and regression evidence |
| --- | --- |
| Unknown model properties could fall through to an outer context and hide an unavailable getter. | Unknown model views fail immediately. Only explicit, measured `absent_properties` permit outer-context lookup; conflicting absences and overlays are rejected. |
| Helper argument parsing confused quoted equals signs and literal backslashes; null equality, iteration position, repeated defaults and Unicode capitalization diverged from Trimou. | JVM fixtures preserve the measured behavior. Position is zero-based while index is one-based; only the first default executes. Capitalization supports ASCII and the measured `ß` mapping, with other Unicode initials explicitly rejected. |
| Invalid helper counts and tag forms could succeed, including inside inactive branches; missing `setJoin` arguments or delimiter produced invented output. | Parsing validates registered helper forms and required arguments throughout the AST, along with quoted syntax and inline-partial uniqueness. JVM negative checks assert the compile phase and actual Trimou error code. |
| Ordinary tag names such as `true` and `1` were interpreted as literals instead of context keys. String length counted Unicode scalars and an unsupported string `size` property was synthesized. | Ordinary interpolation and sections use property lookup; helper arguments retain literal evaluation. String `length` counts UTF-16 code units and `size` remains absent, matching measured outputs. |
| An empty filter could succeed with an unregistered predicate because no per-element replay lookup occurred. | Filtering requires registry evidence, supplied by measured predicate calls or `hooks.registered_predicates`. The JVM fixture records actual registered names for a legitimate empty filter without fabricating receiver results. |
| Attribute value maps lost case-insensitive lookup, and sorting injected iteration metadata that the JVM helper never supplies. | A reserved internal attribute view preserves case-insensitive access without changing ordinary maps; external input cannot forge that view. Sorting pushes each result without creating iteration metadata. Actual attribute and sorter JVM fixtures cover both cases. |
| Secondary helper arguments converted maps and lists to JSON text, and several null arguments succeeded despite JVM failures. | Unsupported object string conversion and the measured invalid null operations return errors. Dynamic `eval` resolves supplied key segments directly, including keys containing brackets. |
| Helper output could accumulate beyond the output limit before the outer renderer checked it. | Join, joinPartial, prefix, escape and indentation append through size checks; iteration and sorting also check aggregate output. Moderate oversize regressions verify a diagnostic and preserved CLI output. No OOM stress or general security-boundary claim was used. |

### Final independent verification

- All 19 template integration tests passed, including the unchanged 315-template
  parse inventory, graph and hook validation, strict missing-view behavior,
  traversal and symlink rejection, recursion limits, output limits and CLI
  sentinel preservation.
- The JVM oracle independently verified all 315 installed templates against
  source and regenerated 29 byte-identical render requests and outputs, with
  additional negative compile/render checks.
- Forty-two retained independent CLI probes passed with exact measured output
  or an explicit rejection for unsupported/invalid operations. These include
  eager validation, ordinary literal-looking keys, UTF-16 length, attribute
  casing, sort context, empty-filter registration and object conversion guards.
- `cargo fmt --check` and offline all-target Clippy with `-D warnings` passed.
  The final source recheck also confirmed section-form prefix options and
  incremental helper output guards.

No reported material finding remains unresolved within this bounded continuation
recheck. The runtime executes selected fragments and helper behavior with an
imported identity graph. Name resolution, predicates and sorting remain explicit
offline replay; computed getters and verified absent properties remain supplied
observations. Additional Trimou features, complete template views, a canonical
preview-model adapter, whole-file generation and byte-for-byte compiler parity
remain later milestones, as documented in `PLAN.md` and `TEMPLATES.md`.

## Native C++ naming continuation review

Reviewer: Sol 6.1, xhigh effort, as requested. Date: 2026-10-31.
Final reviewed implementation: `12aac6c45`, including JVM differential fixtures
from `931251088`. This section records the bounded M8 increment and preserves
the preceding reviews as historical records.

The review covered native resolver dispatch, namespace configuration, default
ASCII name rules, actual parent context, type and alias traversal, containers
and hash spellings, literals, accessors, supported attributes, replay isolation
and failure output. Kotlin `CppNameResolver`, `CppFullNameResolver`,
`CppNameCache`, `NameRules`, `NameHelper` and `CppLibraryIncludes` remained the
normative implementation. Two focused JVM probes also constructed actual model
objects to check lambda-parameter rejection and false accessor attributes.

### Findings and disposition

| Reproduced problem | Final behavior and regression evidence |
| --- | --- |
| A `LimeLambdaParameter` received ordinary parameter naming even though the JVM default name rules throw; an unavailable `external` fact could be treated as null. | Unsupported named classes fail before applying name overrides, and the required external facts must be present. `unsupported_or_missing_naming_facts_do_not_succeed` covers these guards. |
| A stored `CPP.ACCESSORS` value of false or null enabled field accessor names, contrary to `LimeAttributes.have`. | False and null leave field accessors absent. A real JVM-built false attribute returned null for both modes; the Rust regression checks both false and null. |
| FQN dispatch unwrapped an unknown class solely because its name ended in `TypeRef`, allowing a forged receiver to succeed. | Dispatch accepts the supported concrete model reference classes and rejects foreign model class identities. The regression and independent CLI probes cover both a custom suffix and a foreign class with a familiar short name. |
| Literal naming accepted an unknown basic type ID or foreign enum identity and returned the raw value. | Literal and boolean-accessor type decisions validate the actual basic type enum and supported IDs. `rejects_forged_type_reference_class_and_literal_type_id` covers the literal failures. |

### Final independent verification

- All eight native naming integration tests passed. They inventory all 223
  recorded name calls: 203 native results match the JVM, while 20 fail for the
  explicitly recorded boundaries of missing owner context (14), comment text
  (four) and unsupported C++ attributes (two).
- All 162 calls in the broader native matrix match. The four unchanged
  production C++ partial fixtures render byte-for-byte with name hooks removed;
  an independent complete matrix render also matches with name hooks removed
  and its nonempty root and internal namespace configuration.
- Thirty-six independent CLI probes passed. Twenty-nine rejection cases checked
  both empty stdout and preservation of an existing output sentinel. The probes
  cover malformed configuration/hooks, mixed replay/native mode, selectors,
  missing facts and owners, duplicate owners, alias cycles, unsupported
  attributes/classes, malformed literal IDs, ASCII acronym/digit spellings,
  parent name overrides and accessor activation.
- Three additional acyclic generic chains of 256, 1,024 and 4,096 levels each
  produced a depth-limit diagnostic with empty stdout. They did not crash or
  emit a partial rendering.

No reported material finding remains unresolved within this bounded review.
This increment supplies native C++ names for the documented graph facts and
keeps legacy name replay available when native mode is omitted. Predicates and
sorters still require measured replay; computed views still require supplied
observations. Nonempty comments, external descriptors, custom name rules,
complex values, a complete canonical model adapter, whole-file generation and
full compiler/output parity remain later work.

## Native C++ predicates and sorting continuation review

Reviewer: Sol 6.1, xhigh effort, as requested. Date: 2026-11-01.
Final reviewed implementation and fixture candidate: `8eecc1b3b`, including
oracle evidence from `30562b676`, controls through `2d4302b58`, and the renderer
whitespace correction in `3c81755f5`. Earlier review sections remain historical
records of their respective milestones.

The bounded M9 review covered the public native control APIs, boolean opt-ins,
provider registration and replay isolation, raw model/type/attribute traversal,
constructor decisions, sibling imports, ancestor skips, default declaration
sorting, malformed-input failures and unchanged production fragments. The
normative algorithms were `CppGeneratorPredicates`, `CommonGeneratorPredicates`,
`CppImportsCollector`, `LimeTypeHelper` and `TopologicalSort`. Existing M8 naming
behavior was checked for regressions without reopening its broader deferred
scope.

### Findings and disposition

| Problem found during review | Final behavior and evidence |
| --- | --- |
| Exclusion on an empty return, parameter, thrown-type or owning constructor comment incorrectly established `hasAnyComment`. | Only the receiver's own comment exclusion contributes directly. Actual JVM comment mutations and the native exclusion regression preserve the source distinctions. |
| Unknown classes, malformed reference objects, invalid actual types and null attribute groups could produce ordinary booleans or be filtered from a sort. Constructor references could be counted without checking their resolved fields. | Explicit reference/class/context and attribute-shape checks reject these inputs. Raw field-constructor references resolve to fields belonging to the structure. Canonical wrong receiver kinds retain their source behavior, and resolved positional type references are supported. |
| Malformed struct members could enter unbounded sorter recursion, while long immutable-struct traversals lacked a separate depth bound. | Concrete member checks and bounded traversal reject malformed or excessive graphs. Independent legal recursive-struct and self-dependency probes still succeed. |
| A temporary comment-proof implementation could hide malformed required facts behind another true condition. | Only unsupported nonempty comment text can remain uncertain while an independent term establishes the predicate. Missing return/context facts and malformed classes or attributes remain errors; dedicated regressions cover those cases. Native comment-string rendering remains a separate unsupported boundary. |
| The control inventory initially accepted arbitrary provider errors as measured results. | Tests pin all 1,095 exact predicate matches, four specific nonempty-comment rejections and 15 exact sorter records, and reject every unexpected error. Generic sorting derives children from raw element/key/value edges rather than supplied `childTypes`. |
| Real class rendering emitted extra blank lines around multiline comments and inline definitions. Initial struct fragments also omitted field/constructor rendering and did not exercise the two distinct generic immutable traversals. | The parser correction in `3c81755f5` matches measured Trimou whitespace. Five unchanged production fragments now include defaults, immutable fields and accessors with a field constructor. JVM list/set/map-value partial-constructor cases require all-fields constructors while the immutable map-key-only case does not. |

### Final independent verification

- `cargo fmt --check`, offline all-target Clippy with `-D warnings`, and the
  complete 66-test Rust suite passed at the final candidate. This retains the
  preview corpus and compiled C++ consumers, all baseline naming/runtime tests,
  15 native control tests and two whitespace tests with measured edge cases.
- The JVM oracle independently regenerated all 41 request/output pairs with
  exact bytes and verified all 315 installed production templates against
  unchanged source. Its negative checks include actual sorter cycles and
  repeated identities.
- All five M9 production fragments match JVM bytes with name, predicate and
  sorter hooks removed. These cover actual nested declaration reordering,
  sibling forward declarations, partial defaults, immutable fields and C++
  accessors. Measured template getter overlays remain separate from the native
  predicate and dependency algorithms.
- Independent CLI probes matched the class golden in all four predicate/sorter
  opt-in combinations. Separate direct-API probes checked malformed reference
  rejection, null attribute-group rejection, skips distributed across a
  function and two enclosing classes, legal recursive struct traversal and
  self-dependency removal. Failure regressions check empty stdout and existing
  output sentinel preservation.
- The updated complete naming inventory has 295 exact native matches and the
  same 20 explicitly bounded rejections, with no new naming error category.

No reported material finding remains unresolved within this bounded M9 review.
The increment provides native C++ names, predicates and declaration sorting for
the documented imported graph facts. Nonempty/native documentation processing,
a complete canonical frontend adapter, whole-header/output-set generation and
C++ runtime or other-language ABI parity remain deferred. Measured template
views and successful fragments do not establish complete compiler parity.

## Native C++ whole-file generation continuation review

Reviewer: Sol 6.1, xhigh effort, as requested. Date: 2026-11-01.
Final reviewed candidate: `6b1de023380c77fb9887a4beb9ccf2b17dedcc5c`,
including generator implementation `ea16f63f4`, whitespace corrections through
`682b44479`, frozen whole-file oracle `294ff8835`, and the final raw-mutation
evidence. Earlier review sections remain historical records.

The bounded M10 review covered the distinct `generate-cpp` CLI and library,
strict versioned job and imported model boundary, native roots and ownership,
header/implementation contexts, include and forward collectors, complete helper
inventory and source sets, unchanged-template rendering, output paths and
preflight failure behavior. Source comparison used `CppGenerator`,
`CppNameRules`, `CppImportsCollector`, the header/implementation/forward
collectors, `CppIncludeResolver`, `CppIncludesCache` and `LimeTypeHelper`.
Existing M8/M9 providers were checked for regressions within their retained
scope rather than reopening deferred naming or language features.

### Findings and disposition

| Problem found during review | Final behavior and evidence |
| --- | --- |
| Caller-added stored properties could shadow generator context. Adding `LimeStruct.exportName` and removing its measured absence emitted a forged export macro. Unknown snapshot properties and model classes were also accepted. | A closed, class-specific snapshot field schema runs before overlay import. Unknown document/node/field keys, foreign or unsupported classes, and stored generator context are rejected. The independent context-injection probe now fails before writes. |
| Getter admission checked keys without sufficiently checking values; malformed booleans, arrays and model edges could become truthy template controls or remain unnoticed. | Stored values and measured getters have primitive, collection and reference-target checks. Model edges require actual graph references, not enum-shaped objects. Type references, builtin IDs and supported child lists receive consistency checks. Independent malformed `isStatic`, `isConstructor`, `isOpen`, `childTypes`, path and type-reference probes now fail. |
| A missing field index, a builtin key mapped to the wrong type, and indexed declarations removed from their owner collections could silently generate a reduced model. | The full model/root/reference-map boundary checks builtin mappings, main and auxiliary ownership, parent relationships, and indexed collection membership in both directions. Missing-field and orphan-function probes now reject. Auxiliary roots remain available for lookup without owning generated files. |
| A measured empty-comment flag could hide nonempty placeholders. Unsupported literals and alias cycles in unused auxiliary declarations escaped validation because they were never rendered. | Comment placeholders and exclusion are guarded across the graph. Global value and alias/generic-cycle preflight rejects an auxiliary Date literal and a self-referencing auxiliary alias before writes. Empty comment text remains an explicitly measured frontend fact. |
| Whole headers exposed Trimou whitespace differences inside recursive inline definitions and after a definition closed beside another section. | Lexical container tracking and boundary handling preserve the measured bytes. Eight additional independent probes match the configured JVM exactly, including recursion, indentation, same-line close/open tags and CRLF; four retained whitespace tests pass. |

### Final independent verification

- At the pinned final candidate, `cargo fmt --check`, offline all-target Clippy
  with `-D warnings`, and all 77 Rust tests passed. This includes eight complete
  generation tests, the collector test, the retained preview corpus and compiled
  consumers, and the existing native names, controls and renderer tests.
- The fresh whole-file JVM oracle reproduced both full snapshots, path sets,
  source-set manifests and every generated byte, and checked all 315 installed
  production templates against unchanged source. Default generation has 26
  files: nine `MAIN` and seventeen `COMMON`. Configured generation has 24:
  seven `MAIN` and seventeen `COMMON`. Each group includes all eighteen
  helper/export files, including the `MAIN` export header.
- Independent native CLI runs with an empty `PATH` matched all fifty frozen
  output files byte-for-byte, then produced identical inventories and contents
  on repetition. Both native-generated sets compiled with C++17,
  `-Wall -Wextra -Werror`, and ran their consumers; each compiled six generated
  implementation files. The JVM-generated consumers passed independently.
- The final fixtures exercise defaults, field construction, properties,
  containers including `Set<String>`, nullable values, cross-root references,
  class forwards, nested includes, configured namespaces/exports/copyright and
  actual dependent-before-dependency nested aliases. Raw type/name/path and
  declaration mutations change native files, includes, forwards, qualified
  names and order without updating captured name/order results.
- Twenty saved independent negative probes now reject with empty stdout and
  byte-preserved existing output. A late missing implementation partial also
  preserves existing files. Separate output-root, ancestor and late-target
  symlink probes, plus a model/helper collision, fail during preflight without
  writing generated artifacts. Final write-phase I/O failures are explicitly
  outside transactional rollback guarantees.
- The retained JVM template oracle reproduced all 41 request/output pairs and
  checked the same 315 templates. Four Python tooling tests and the
  reference-model export tests also passed.

No reported material finding remains unresolved within this bounded M10 review.
The result is complete C++ file-set generation for the documented guarded
snapshot subset, not complete frontend, language-feature or runtime/ABI parity.
Private comment text still requires the measured empty-comment admission.
Canonical native frontend adaptation, nonempty documentation, externals,
custom naming rules, inheritance and overload validation, errors, equality,
async, filtering and other platform backends remain deferred or explicitly
rejected. Measured fixtures do not establish unsupported combinations.

## Independent review: M11 native documentation and smoke inventory

Reviewed on 2026-11-01 by the independent Sol 6.1 xhigh reviewer against the
committed M11 contract `1b3151a81`, baseline `d9dc5b901`, native implementation
`84377ae1e`, documentation `956cc0e62`, and final oracle/report tools through
`1dedc2ac8`. No native source changed after the implementation commit. This
review appended only this section; earlier milestone reviews remain historical.

The review compared `LimeComment`, the C++ comment/name/predicate processors,
Flexmark formatting, loader placeholder construction, unchanged documentation
partials and smoke option handling with the new Rust/importer/oracle paths.
It checked complete raw-comment coverage, ordered section types and IDs,
placeholder targets and keys, global cycles, expansion limits, raw versus
selected emptiness, Kotlin whitespace, exclusion rules, lambda parameter names,
per-file graph import and retained version-1 behavior. The version-2 parent
lookup follows the actual reference map, including absent synthetic parents;
indexed declaration ownership remains validated. The comment-only `@` path
allowance cannot authorize declaration paths.

### Findings and disposition

| Finding during independent review | Final behavior and evidence |
| --- | --- |
| An acyclic graph repeatedly referring to an empty placeholder could do exponential work without reaching the output-size bound. | Expansion is memoized, with independently checked depth and size limits. An 80-node duplicated empty DAG and a 128-level chain complete with unchanged output; a 129-level chain and oversized expansion reject. |
| The first plain-text guard admitted unimplemented setext headings and list markers, including tab separators and bare markers. | Conservative checks reject the measured syntax, including marker lines with trailing whitespace. Fresh JVM counterexamples and focused Rust regressions cover the failures. |
| Trailing mixed tabs/spaces, paragraph-final hard breaks and tabs following a paragraph break could produce different Flexmark bytes or admit indented code. | The unproved forms reject. An independent deterministic sample of 7,203 whitespace, Unicode and marker inputs admitted 1,643 cases; every admitted result matched fresh JVM formatter bytes. Another 40 Unicode whitespace-line cases also matched. |

### Final independent verification

- `cargo fmt --check`, offline all-target Clippy with `-D warnings`, and all
  87 Rust tests passed: four library units, fifteen whole-file generation,
  fifteen controls, eight names, twenty-two preview, nineteen template runtime
  and four whitespace tests. The preview corpus and compiled consumer remain
  covered.
- Fresh JVM checks reproduced all 41 template request/output pairs and all
  315 installed production templates. The legacy whole-file oracle reproduced
  both complete version-1 snapshots, source sets and fifty generated files.
  The default reference exporter and legacy fixtures are unchanged from the
  baseline. Four Python tooling tests and the reference-model tests passed.
- The three new real-LIME captures reproduced all 63 complete JVM files and
  actual source sets: 23 for the focused fixture and 20 for each separately
  loaded, unmodified upstream interface/lambda file. Every raw-comment map
  exactly covers its snapshot's comment nodes, with no `isEmpty` overlays;
  the snapshots remain version 1. Each job includes all eighteen helper/export
  files. The native CLI produced identical inventories and bytes twice with
  an empty `PATH`.
- All generated implementations and meaningful consumers compiled and ran
  with C++17, `-Wall -Wextra -Werror`, for both legacy native groups and all
  three native documentation groups. The corresponding fresh JVM consumers
  passed independently. Each legacy group compiled six generated sources;
  the documentation groups compiled five, four and four respectively.
- Thirty-seven saved independent negative CLI probes rejected malformed or
  incomplete raw maps, wrong pairs/IDs/classes/targets, missing placeholders,
  unused cycles, forged comment answers, unsupported expanded text, auxiliary
  documentation, invalid version boundaries and excessive depth/expansion.
  Every rejection had empty stdout and preserved the complete existing output
  inventory and bytes. Aggregate tests also retain late-template/path failure
  and symlink preflight checks.
- An independent fresh fifteen-case matrix reproduced the checked final
  outcomes, effective options, input hashes, complete JVM output hashes and
  source sets. All baseline case/provenance comparisons matched, including
  Java, the installed JVM compiler jar and all 315 templates. Among thirteen
  complete groups, `namespace_basic` is exact and twelve remain guarded
  rejections, with no output mismatch or JVM/export failure. The two separately
  labeled upstream comment files move from rejection to exact match; the full
  comments group remains rejected. Actual native library source sets and CLI
  bytes agree. The final process-failure classification and compiler/helper
  provenance follow-ups were also reviewed.

No reported material finding remains unresolved within the bounded M11 contract.
This establishes the conservative imported raw-comment documentation profile
and the measured acceptance inventory. Full Markdown and scoped links, native
LIME/Limedoc adaptation, filtering, inheritance, externals, additional attributes,
overloads and broader C++ runtime/ABI or platform parity remain deferred or
guarded. Synthetic recursive-placeholder evidence does not imply that the
configured loader supports nested placeholder definitions. Existing write-phase
I/O rollback limitations are unchanged.

## Independent review: M12 native frontend adapter

Reviewed on 2026-11-01 by the independent Sol 6.1 xhigh reviewer against the
M12 contract `a1a75760c` and baseline `d1966f390`. The final implementation is
`231604388`, with source corrections through `b73b483be`, differential tooling
through `0d2fa01fb`, and scope documentation at `4c91e507a`. This review changed
only this appended section. Earlier milestone reviews remain historical.

The review followed real LIME through the native parser, resolver, public-model
preflight, graph construction and existing C++ generator. It compared loader
semantics in `AntlrLimeModelBuilder`, `AntlrTypeMapper`, `AntlrLimeConverter`,
`AntlrLimedocBuilder` and the runtime model classes. It also checked strict
options/CLI parsing, synthetic ownership and comments, model projection,
generation-before-write behavior, and isolation from reference fixtures and JVM
execution. All changes remain under `ruscodium/`; the 315 production Mustache
templates are unchanged. The preview backend and snapshot-driven command remain
separate interfaces.

### Findings and disposition

| Finding during independent review | Final behavior and evidence |
| --- | --- |
| A public mutable model can contain stale targets, inconsistent builtin flags, impossible declaration fields, or literal/annotation source inconsistent with its structured representation. Existing resolution alone does not establish the adapter's admission contract. | The adapter clones, guards and resolves the complete model afresh, including auxiliary and late declarations. Type docs survive in `TypeRef.docs`; unknown kinds, metadata, modifiers, children and incompatible literals reject. Source consistency checks and focused forged-model tests cover the boundary. |
| Field-constructor parameter annotations and forged lambda parameter annotations could be admitted where graph construction did not preserve their actual source semantics. | Those unsupported annotation positions reject explicitly. Ordinary supported parameter annotations are mapped and independently compared with a fresh JVM load. |
| Missing-value CLI parsing could consume another option as a pathname. | Option-like next tokens reject as missing values before loading or writing. Independent probes also cover duplicate scalar options, job injection and invalid strict options documents. |
| The initial semantic projection could overlook changed field-reference attributes or a divergent same-path clone used as a type target. | Constructor links include attributes, and named targets must share the declaration object indexed under their path. Fourteen adversarial projection tests cover identity, membership, ordering, ownership, nullable edges, fragment normalization and fail-closed unknown fields. |
| Documentation normalization could erase NEL before validation, changing accepted output; VT, FF and NEL could also act as inline-tag separators that the JVM grammar rejects. | Retained control characters other than tab reject before normalization. The independent live-JVM counterexamples now reject; eight additional admitted plain-text/platform/escape/Unicode cases match JVM bytes. |
| Property description/value comments and synthetic return/lambda comment paths require their actual loader distinctions even when output bytes coincide. | The adapter preserves the measured public property-comment view while keeping description-only `valueComment` empty, and uses measured synthetic comment paths. Focused Rust tests and live semantic/whole-file comparisons cover these cases. |

### Final independent verification

- `cargo fmt --check`, `cargo clippy --offline --all-targets -- -D warnings`,
  and `cargo test --offline --all-targets` passed. All 100 Rust tests passed:
  nine library units, eight adapter, fifteen whole-file generation, fifteen
  controls, eight names, twenty-two preview, nineteen template runtime and four
  whitespace tests. The preview's 345-input corpus and compiled consumers remain
  covered. An offline binary build also passed.
- `python3 -m unittest discover -s ruscodium/tools/tests -v` passed four tests;
  discovery under `tools/frontend-adapter-oracle` passed fourteen adversarial
  tests. `tools/reference-model/test` passed. The retained template oracle
  reproduced all 41 JVM request/output pairs and directly checked all 315
  installed templates against unchanged source.
- The retained `tools/cpp-generation-oracle/check` reproduced both complete
  version-1 jobs, actual source sets and all fifty JVM files, then compiled and
  ran both consumers. `check-docs` reproduced all 63 version-2 documentation
  files and ran all three strict C++ consumers. These imported-model regressions
  remain separate from native frontend admission.
- The final `tools/frontend-adapter-oracle/check` independently reproduced all
  four native-LIME baseline jobs: 26 default, 24 custom and 20 for each isolated
  upstream interface/lambda documentation input, totaling ninety files. The
  mandatory first fifty files match both live JVM generation and frozen paths,
  actual `MAIN`/`COMMON` source sets and every byte. Each baseline job includes
  all eighteen helper/export files; seventeen files belong to `COMMON`.
- The same full oracle passed twenty-three live source mutations covering
  package/name changes, values and dependency order, generic/nullable/class and
  auxiliary references, open/narrow declarations, constructors, static/struct
  methods, supported name annotations and bounded documentation. Expectations
  come from fresh JVM generation of temporary LIME copies. Production native
  generation never reads a captured job, snapshot, output inventory or helper
  answer.
- Baseline library output repeats deterministically. All four CLI baselines run
  from a temporary directory with empty `PATH` and `JAVA_HOME` removed, receiving
  real LIME, options and templates. Every library/CLI output set compiles all its
  generated implementations with `-std=c++17 -Wall -Wextra -Werror` and runs its
  existing consumer. The integer-separator mutation is byte-parity evidence
  only: both generators retain `1_000`, which is invalid C++. Compilation claims
  apply to the four baseline jobs, not every mutated numeric form.
- Eighteen additional independent CLI rejection probes checked malformed LIME,
  configuration and option sequences, unsupported late/auxiliary facts,
  incompatible defaults, alias cycles, output collisions, missing placeholder
  support, documentation controls and a late common-template failure. Every
  failure had nonzero status, empty stdout and a byte-preserved output sentinel
  with no generated artifacts. Existing write-phase I/O rollback limitations
  remain unchanged.

The semantic comparison preserves ordered roots/member collections, main and
auxiliary membership, declaration paths/kinds, canonical named-reference
identity, attributes, direct nullable and alias edges, generic arguments,
parameters/returns/accessors, defaults, enumerators, constructor links and raw
comment content/exclusions/paths. It normalizes allocation IDs, equivalent
builtin/generic copies, reference-wrapper implementation classes, cached names,
physical source prefixes and spans. Filename ownership is compared by basename
with ambiguous basenames rejected. Adjacent ordinary raw fragments normalize
JVM tokenization while preserving text and tag transitions; placeholders remain
outside this projection. The isolated documentation JVM loads intentionally omit
the original captures' unrelated auxiliary inputs and unused configured
placeholders; frozen output files/source sets are compared separately.

No reported material finding remains unresolved within this bounded M12
contract. Native LIME now reaches the actual compatibility backend with the
fifty-file core gate and a separately measured forty-file documentation slice.
The focused M11 placeholder fixture remains a backend regression: the native
options profile has no placeholder map. Block comments, type-local and directly
attached parameter/accessor/return documentation, full Markdown/scoped links,
inheritance, throws/errors, externals, filtering, arbitrary attributes and
unimplemented forms remain guarded. Complete canonical/frontend validation,
all-feature C++ or runtime/ABI parity and other platform backends remain deferred.

## M13 independent performance review — 2026-11-01

Independent Sol 6.1 xhigh review covers the measurement contract in
`141fe1cd5`, the benchmark implementation through `311528689`, and corrected
results/report in `e8eca0c31`. The measured native executable was rebuilt with
`cargo build --offline --release` from `141fe1cd5`; its production sources are
unchanged from `12e45a188`. Its SHA-256 is
`10585d3f82151cec742b7f5dacbe2b91902901e66df69b583f673f6a6ed8d697`.
The final pilot, fresh and persistent records all identify clean source
`311528689`, and their recorded binary, Java runtime, application/dependency
jars, helper sources, inputs, options and 315 template hashes match the actual
artifacts independently inspected during review. Production Rust sources,
dependencies and templates remain unchanged.

The primary boundary is the actual installed Gluecodium 14.2.2 main with
`-generators cpp` and caching off, versus optimized native `compile-cpp`.
Both receive raw LIME and write every C++ file to fresh destinations. The JVM
runs its normal full validators; native admission remains bounded. The copied
default fixture's required constructor arguments are corrected explicitly,
while the real custom fixture retains auxiliary lookup and custom options.
No reference-model exporter, captured graph or preview generator is timed.
Builds, setup and full output verification are outside the measured boundary.

Review findings and disposition:

- The initial runner's 5 ms polling could inflate short wall times, and a
  Python fork origin could contaminate target RSS with Python's pre-exec
  high-water mark. Both were replaced before formal sampling by a small native
  supervisor using monotonic time and blocking per-child `wait4`. Independent
  probes confirmed a 384 KiB target peak for `/bin/true` even with a touched
  64 MiB Python parent, correct exit/log capture, and process-group timeout
  reporting. Strict C syntax/warning checks pass.
- The persistent driver's missing output parent was fixed outside iteration
  timers; the failed setup record is retained. More materially, the first
  formal experiment's JVM logger could not write its read-only home and emitted
  exception traces, including once per persistent iteration. The complete
  experiment was rerun with pre-created writable `-Duser.home` directories,
  preserving the same workload and eight-pair schedule. Logging failures now
  invalidate runs. Historical records remain under
  `tools/performance/results/initial-logging-error/` and are excluded from final
  statistics. No logger initialization error occurs in the corrected evidence.

Independent checks of the corrected evidence pass:

- All 80 timed outputs, ten filesystem warmups and forty persistent iteration
  outputs are successful and match the complete baseline inventories. Including
  successful pilots, review independently rehashed 141 actual output trees and
  14,018 files, checked per-file bytes/hashes and aggregate inventory hashes,
  and found no mismatch. Committed final and historical JSON copies are
  byte-identical to the original records.
- All 300 fresh scalar statistics and five wall-time ratios were recomputed
  independently using inclusive interpolated quartiles and medians. The forty
  paired rounds have exactly four JVM-first and four Rust-first orders for
  each workload, with eighty unique fresh destinations. All twelve persistent
  statistics and its ratio agree as well. Every displayed fresh table value
  agrees with the corrected raw data at its stated rounding precision.
- The 500-struct native pilot was killed after 60.006 seconds without completed
  output parity. It is retained as censored evidence with no speed ratio. The
  predefined 125-struct fallback was admitted before final sampling. Slower
  native results at both 100 and 125 structs are included.

The conclusions follow the data: fresh native processes win on the two real
fixtures and ten structs; the JVM wins at 100 and 125 structs and in the small
persistent API experiment. Native peak RSS is lower on all completed fresh
workloads. The persistent experiment uses one process per implementation,
ten warmups and ten measured iterations, so those iterations are correlated
and do not establish JIT steady state; it reports no per-iteration CPU/RSS.
Its larger cases are excluded by the declared pilot budget. Fresh-process
filesystem warmup is not warmed JVM code or an OS-cache-cold experiment.

The source visibly repeats whole-graph import and class-wide absence scans
during file rendering, supporting a scaling hypothesis without establishing a
profiled bottleneck. Buffered tmpfs writes, shared-host variation and broader
JVM validation remain explicit limits. These measurements neither isolate
language overhead nor establish full compiler compatibility or statistical
significance. No reported material finding remains unresolved within the M13
measurement contract.

## M14 independent optimization review — 2026-11-02

Independent Sol 6.1 xhigh review covers the M14 contract in `965a9ed96`,
production optimization in `6ccea17bc`, prepared-renderer regressions in
`ec381af93`, measurement harness through `3f90a57a0`, and results/report through
`0cd968bc4`. The measured optimized executable was built from clean
`ec381af93117e66f583c1ea21cb339d9586a1bca`; its SHA-256 is
`10a2e27ce4750bc1e7d961b04bdae204c943722494998d8aa07c8aafcc00f716`.
The separately rebuilt baseline is
`15b1db4c48ef0fbf7a86aefa6750f6ebcd5a5e88`, with SHA-256
`10585d3f82151cec742b7f5dacbe2b91902901e66df69b583f673f6a6ed8d697`,
identical to the M13 executable. Review compared both source trees with their
recorded commits and checked the actual executable identities. All changes
remain under `ruscodium/`; the production templates and original M13 report,
results and measurement implementation remain unchanged.

Source review found no material correctness defect. Generation retains its
original-job validation followed by a separately imported computed rendering
view, including overlay conflicts, exact-class absence conflicts and raw
comments. Reused dependency and naming indexes borrow their corresponding
immutable graph. `Graph::validate` reads the current public node map, so adding
or removing nodes cannot leave a stale ID cache. Class-property unions include
overlays and count null as a stored getter. Schema, native-name/hook, unsupported
feature and late-output rejection responsibilities remain in place; complete
generation still precedes filesystem writes.

The partial cache stores parsed file syntax within one generation. Each output
gets fresh definitions, frames, locals, iteration/switch state and recursion
depth. Inline definitions are checked before the file cache, and definitions
are collected again on every partial encounter, including cached entries.
Template path and canonical-root checks remain on file loading. Independent
render/generation calls own separate caches and observe changed files or roots.
Review requested stronger prepared-path regression coverage for nested forward
definitions, repeated cached definition registration, separate roots,
copyright, iteration and switches; `ec381af93` supplies those cases. This was a
coverage improvement, not a discovered production bug.

Independent correctness verification passed:

- The live template oracle checked all 315 installed/source template identities
  and all 41 JVM render-request/output pairs. Forty-seven focused Rust tests
  passed: 15 whole-file generation, eight native-name, 20 template-runtime and
  four whitespace tests. The final three prepared-renderer unit tests also
  passed independently. The implementation's full 102-test suite, formatting
  and strict all-target Clippy had passed before the two additional prepared
  regressions; final formatting and Clippy passed afterward.
- The complete live frontend-adapter oracle passed default/custom and both
  upstream documentation baselines, covering 90 baseline files, plus all 23
  mutations. It compared complete paths, bytes, source sets and model facts,
  repeated generation and retained captures, and compiled and ran strict C++17
  consumers against library and Java-free CLI output.
- Eighteen additional CLI probes passed. They covered cached inline-definition
  re-registration, nested inactive forward definitions, two roots and changed
  files, traversal/symlink/recursion rejection, unsupported request versions,
  malformed absence entries, different-class independence, overlay-created
  null getters and same-class cross-node stored null/string/false getters.
  Every rejected probe preserved an existing output. The final four harness
  tests passed, including binary/options selection and invalid-output gates.

The operation-count instrumentation is separate from the timed binaries. Its
recorded historical script and instrumented executable hashes match the actual
artifacts. For successful baseline imports, each absence query must exhaust
the node map because any matching getter returns an error; the recorded
`node count × absent-name count` sum therefore correctly counts graph-import
absence-node probes. The 10/100-struct counts of 39/219 imports also equal
38/218 emitted files plus initial preparation. The report correctly limits
these probes to import absence validation and makes no sampled bottleneck or
time-attribution claim.

Independent measurement and report verification passed:

- The saved seeded schedule contains exactly 112 attempts: eight JVM/optimized
  pairs for each of six workloads, three baseline samples for the first five,
  and one capped baseline 500-struct pilot. Each workload has four JVM-first
  and four optimized-first pairs. All 118 destinations, including the six
  reference preflights, are unique; argv selects the intended raw-LIME
  compiler, inputs, options and template root. Preflights are excluded from
  sample statistics.
- Review independently rehashed all 117 completed output trees and 28,786
  files. All six preflights and 111 completed samples match their full JVM
  reference inventories, including common/export files. The five previously
  completed workloads also match M13's inventories, and all six input hashes
  match M13. The committed raw result is byte-identical to the original run.
- All 306 scalar wall/CPU/RSS statistics and eleven wall-median ratios were
  recomputed independently, including interpolated quartiles. All displayed
  wall, CPU and RSS table cells agree at their stated rounding precision.
  Before/after identities are equal and match actual binaries, Java, jars,
  templates, inputs/options, harness and supervisor artifacts. No invocation
  has a JVM logging initialization failure or unreported harness failure.
- The sole incomplete attempt is baseline Rust at 500 structs, killed by
  signal 9 after 60.008794850 seconds, with no output tree. It remains in the
  raw record and supplies neither a parity result nor a numeric baseline
  speed ratio. Supervisor failure diagnostics are retained by the harness.

The reported objective is met for these workloads: current-host baseline to
optimized medians are 20.844 to 0.089 seconds at 100 structs and 44.499 to
0.157 seconds at 125 structs; optimized 500 structs completes at a 1.296-second
median with JVM-equivalent output. Small fixtures and CPU/RSS results remain
visible. The report preserves the unequal three/eight sample counts, shared
host variation, synthetic workload limits, tmpfs buffered-write boundary and
broader JVM validation obligations. Fresh processes do not establish warmed
API behavior, asymptotic bounds, statistical significance, language/runtime
overhead or full compiler compatibility. No reported material finding remains
unresolved within the bounded M14 contract.

## M15 independent enum-error review — 2026-11-02

Sol 6.1 xhigh independently reviewed the bounded contract in `9caabcc88` and
`01d0f1223`, the implementation in `3d07f3232`, the focused oracle in
`b27701d3b`, and the comparative smoke report in `77bdee61e`. The reviewed
increment admits direct nonnullable enum-backed exceptions and ordinary
synchronous throwing methods through the native LIME-to-C++ pipeline. All
changes remain under `ruscodium/`; all 315 production templates are unchanged.
No material finding remains unresolved within this contract.

### Findings and disposition

Pre-commit review identified the risk that admitting `LimeException` as a type
could also admit it in ordinary parameters, returns, aliases or generic
arguments. The final adapter recursively rejects exception value uses, and the
graph boundary checks each stored reference use, including a reference object
also used by a valid throws clause. Throws wrappers must have exactly one
function owner. Payload and throws targets must be canonical indexed objects;
nullable, aliased, non-enum or misplaced forms remain rejected.

Review also required contradictory new getter views to fail instead of being
accepted or silently replaced. The final validator compares supplied
`LimeFunction.exception` and enum/exception `actualType` views with the stored
edges. Missing permitted views are derived for rendering. The oracle exposed
the JVM's function-owned path for an empty throws comment, which the adapter
now reproduces. Review then found that selected C++ text was too weak an
emptiness test: other-platform text and whitespace can select an empty string.
The final guard requires global comment emptiness, no exclusion/placeholders,
the function's path, and an empty raw-section array in version 2. These fixes
landed before the implementation commit.

Upstream source inspection confirmed that global error-enum discovery visits
main roots and nested declarations, including unused exceptions, while
auxiliary exceptions do not independently mark enums. The final implementation
matches that boundary and preserves the owning root's type-traversal order.
Enum-backed throws alone do not introduce a remote payload header; nested
exception declarations can contribute their payload imports. Top-level
exceptions retain model/file ownership but reserve no generated path. Both
default-name collisions and the admitted safe exception `@Cpp` annotation have
fresh JVM evidence. Exception-only input still emits the common/export files.

### Final independent verification

- All 106 Rust tests passed, including the retained whole-file/documentation
  goldens and new native-model/graph rejection cases. Formatting and offline
  all-target Clippy with warnings denied passed. The 14 projection unit tests
  also passed independently.
- The final focused oracle passed all eight fresh JVM/native cases: 196
  complete paths, actual source sets and exact file bytes, with semantic model
  comparisons for exceptions, thrown references/comments and derived targets.
  Twelve strict C++17 consumer builds/runs covered JVM, native library and
  empty-`PATH`, Java-free CLI output for baseline, class/struct owners, actual
  default options and custom namespaces. They exercised category names/messages,
  unknown enum values, enum conversion, void/value success and failure, nullable
  results and static methods. Three live source mutations changed names/values,
  package or throws target. Shared/unused exceptions, ordered nested error
  enums, main/auxiliary discovery and zero-output exception roots were covered.
- Review independently compared the committed focused evidence with its own
  retained run. All 32 source/tool hashes, native executable hashes, JVM library
  identities, 315 template hashes and all eight input/options/file inventories
  agree. All 196 generated-file hashes were independently recomputed. The
  recorded source head `77bdee61e` contains production implementation
  `3d07f3232`; the oracle and fixtures are separately identified by their hashes.
- The complete existing frontend-adapter oracle passed its 90 baseline files
  and 23 live mutations, including model projections, repeated generation,
  frozen captures and strict library/Java-free CLI consumers. Four additional
  independently constructed fresh JVM/native cases matched all 84 files and
  model facts: exception-only main input, documented throwing struct methods,
  cross-root nested payload ownership and a default C++ name collision.
- Forty additional rejected CLI probes preserved the entire pre-existing
  output tree and produced no stdout with Java unavailable. They covered stale
  same-class/null getters, raw throws metadata, bad paths/owners/references,
  stored-field and overlay replay, exception references reused as values,
  absence conflicts, schema errors, payload bounds, throwing constructors and
  unsupported source metadata. Positive omission of derived getters and a
  valid version-1 empty-comment job both reproduced every fresh JVM file.
  A direct public-model probe additionally verified forged payload/throws cache
  clearing, category movement after successive source mutations, and rejection
  of unresolved source names despite previously valid cached targets.

The retained live checks run separately during implementation also passed:
50 whole-file and 63 documentation capture files with their consumers, all 41
JVM template pairs and the 315-template identity gate. These complement the
reviewer's independent native golden, adapter and focused runs.

Review checked the comparative smoke report without rerunning its matrix.
All fifteen input/options/JVM file inventories and source sets match M11's
final report; Java, application-jar and 315-template identities also agree.
The recorded release executable hashes match the actual binaries. Results
remain one exact complete group, twelve rejected complete groups and two exact
isolated documentation files, totaling 64 accepted files, with no mismatch or
provenance failure. Six first guards advance from exceptions to `DART`, three
`LimeValue$Constant` cases, Markdown and `ASYNC`; this does not establish new
whole-group compatibility.

Aliases in the new exception positions, non-enum/external payloads, throwing
constructors/accessors/lambdas, async, full documentation processing and the
remaining model/attribute/value forms remain outside this bounded result.
Neither complete C++/frontend parity nor calculator compatibility is claimed.

## M16 independent native C++ review — 2026-11-29

Sol 6.1 xhigh independently reviewed the full M16 contract from `cee48c815`
and the integrated native C++ implementation at
`9cac6466730478648c0881d153fdae26ea10ace7`. This review covers native LIME loading and adaptation, snapshot/library generation, raw model
and documentation facts, naming, filtering, declaration ordering, collectors,
unchanged-template rendering and complete output writes. It does not extend the
result to other language backends, the complete general-validator roadmap or a
replacement for every upstream compiler interface.

### Findings and their disposition

The review found and required fixes for accepted quoted identifiers (including
dotted names and Unicode), Unicode namespaces, ignored `open` interface syntax,
and ordinary string literals containing actual newlines or tabs. Native imports
now validate against original source declarations before filtering. Original
paths and overload/constructor suffixes survive filtering, including when the
first declaration is removed. Filtered references retain the JVM's actual
ambiguous-alias and ancestor behavior. Quoted path components are treated as
components when deciding ancestry.

Backend review covered C++ skip validation before filtering, actual attribute
presence semantics, conditional signature validation, setter filtering,
multiple inheritance, and constructor/parent remapping after a duplicate is
filtered. Public snapshots must not redirect a field constructor to an unrelated
struct or field. Lazy reference names must agree with their original canonical
reference-map targets before filtering; a contradictory cached target previously
removed a required nested forward declaration. Enum positional resolution is
bounded and follows filtered values, including the JVM's signed integer wrap.

Documentation review expanded from the upstream suites to all 652 CommonMark
examples, mixed quote/list cases, reference-resolution and warning tests, and
additional code-preservation probes. Fixes follow parsed structure and source
ranges rather than fixture identities. Reference-definition/setext precedence
applies before reference resolution as well as formatting. The known-reference
and `DocLinks` error paths are exercised end to end. Unicode setext widths follow
Java UTF-16 units. Rendered text, helper results and recorded include/order data
cannot substitute for source facts.

Independent mutation checks confirmed that supplied name/fullName, actualType,
isVoid, unique-enumerator and uninitialized-field getters cannot freeze native
behavior. Generator-context/order/include overlays are rejected. Contradictory
owners/references fail before writes and preserve existing output and stdout.
The native path was exercised with Java unavailable through an empty `PATH`.
Version-1 empty-comment compatibility remains explicit; full documentation uses
version-2 raw comments.

The retained M14/M15 semantic projection compares canonical resolved targets and
ordered declarations. It accepts the expanded adapter's three ambiguity lookup
fields after checking their shapes, while field-constructor lookup names and
struct references must also agree with resolved fields. The ambiguity inputs
are not themselves part of this historical projection: a mutation of only
`relativePath` can remain invisible there. Complete generated paths, bytes and
source sets are checked separately. This projection is not evidence of full
raw-witness equivalence.

### Final verification

- **Verified:** clean frozen source; formatting; offline all-target Clippy with
  warnings denied; 165 Rust and 53 Python tests; three freshly built release
  executables. Independent review rechecked all 946 recorded source, tool,
  input and JVM-jar hashes and all three executable hashes. All 315 production
  templates remain unchanged and all changes from the M15 baseline are under
  `ruscodium`. Retained generation/documentation, frontend, reference-model
  and 41-render checks passed.
- **Verified:** all 49 upstream smoke directories: 47 validated successful C++
  models with complete snapshot/library and native-LIME path, byte and
  MAIN/COMMON equality, plus the two strict failures with output preservation.
  The additional eleven scenarios have actual C++ results, not inferred success
  from the absence of checked-in C++ references.
- **Verified generation:** coherent 45-feature/115-input functional model: all
  786 generated files and source sets match fresh JVM generation. Separate naming-rule output
  has 26 matching files and the 17 retained regressions add 348; the complete
  19-case generation gate has 1,160 files. The 47 positive smoke cases contain
  1,864 files. Independent review rehashed every JVM/snapshot/native output tree.
  Full consumer checks are listed below.
- **Verified consumer parity:** both JVM and native builds attempted all 493
  functional translation units, including all ten upstream test sources. Strict
  builds retain the same 27 upstream failing units, with identical commands,
  source hashes and full diagnostics after substituting only generated/build
  directory roots. Failures also match the pinned source/line/message catalog.
  Strict success is **false**. Both compatibility builds compile every unit,
  link and pass all 216 independently listed test cases; XML requires every case
  to run and complete, without failures or skips. All `GTEST_*` variables are
  cleared and both list/run commands explicitly select `*`. Compatibility uses
  only the recorded `reorder`, `unused-parameter`, `sign-compare`, `unused-result`
  and `unused-variable` warning exceptions and forced `<cstdint>`. Naming-rule
  consumers separately reproduce the upstream strict unused-parameter failure
  and pass compatibility compilation/runtime.
- **Verified formatter/generation:** all 652 CommonMark and 25 mixed cases;
  targeted reference/warning, Unicode and duplicate/filter regressions. Retained
  frontend and M15 strict C++17 consumers with `-Wall -Wextra -Werror` pass.
- **Verified provenance:** the aggregate completed successfully and binds freshly
  built executables, source/tool/input hashes, templates, JVM jars and all reports
  to one clean source revision. Independent review reran the provenance and
  consumer-verifier functions on the final reports and recomputed the generated
  trees. The retained [evidence summary](tools/cpp-completion/results/m16-evidence.json)
  and [report archive](tools/cpp-completion/results/m16-reports.tar.gz) match the
  completed capture: all 16 archived reports/XML/inventory files have identical
  bytes and recorded hashes. Documentation/evidence edits follow the freeze;
  they do not change the verified production source.

The M15 input-order correction is a test-control change: the JVM receives
explicitly sorted input paths while native loading independently discovers the
same files. Declaration and model order remain observable and a swapped-root
mutation remains detectable. Review independently recomputed all proof root
orders and the matching 26-file output-tree hash, and all 196 files across the
retained eight JVM/native/CLI cases. Historical M11/M15/performance reports are
unchanged.

**Disposition:** the known material findings are resolved and the full M16 C++
completion gates pass under the explicit upstream compatibility policy above.
No unresolved material C++ finding remains from this review. This result does
not claim strict success for upstream failing consumers, raw-witness equality
from the legacy projection, other backend completion or full general validation.
Non-C++ and general-validator work remains separately open.
