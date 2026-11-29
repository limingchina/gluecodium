# Android/Kotlin implementation tasks

Planning baseline: `daca74e8e83f8378725770a14432c1da248ff4ea` on
`ruscodium/android-kotlin`. See the [plan](ANDROID_KOTLIN_PLAN.md) for the
supported first slice, architectural boundaries and subsequent roadmap.

Check an item only after its evidence exists. A1 completion means static scalar
Android/Kotlin support with its full emitted runtime, not whole-backend parity.
Keep later-stage items open until their broader acceptance gates pass.

## A0: establish the plan and reference boundary

- [x] Create a dedicated branch from the verified C++ port.
- [x] Inspect KotlinGenerator, Kotlin/JNI name/signature/predicate/file rules,
  the unchanged templates, native adapter and renderer, and functional inputs.
- [x] Record the source inventory: 30 Kotlin + 51 JNI templates within the 315
  production templates; 49 smoke directories, 40 with Kotlin references.
- [x] Confirm that the installed unchanged JVM compiler and retained Android
  toolchain can generate, compile and execute the proposed reference slice:
  all Kotlin, host JNI link/round trip and arm64 API 24 link. This check does
  not count as native generation acceptance.
- [x] Write ANDROID_KOTLIN_PLAN.md and this task list before backend edits.
- [x] Commit the two planning documents before implementation.

## A1: native static scalar generation

### Contract and entry point

- [ ] Add an Android/Kotlin module returning complete `GeneratedFile` values
  with real MAIN/COMMON source sets from native LIME/model facts.
- [ ] Add one usable native CLI route and strict versioned options; include
  repeated inputs, template root, output/common-output roots and default/custom
  Kotlin package and C++ namespace/copyright settings.
- [ ] Define and enforce the A1 guard before output: top-level final public
  classes, only non-throwing/non-overloaded static functions, non-null primitive
  scalar parameters/results, and `Void` only as a return type.
- [ ] Limit names to guarded simple ASCII identifiers. Reject annotations, API
  documentation, unsupported names/collisions,
  defaults, instance APIs, other declaration/type forms and unknown options
  with useful diagnostics. Never accept by silently dropping source facts.
- [ ] Preserve deterministic input discovery, output paths and ownership.
  Validate/render all files before writes; reject duplicate/unsafe output paths.
  Preserve the documented write-phase I/O boundary.

### Native Kotlin/JNI behavior and unchanged Mustache

- [ ] Reuse the existing model graph and C++ generation without accidentally
  inheriting C++-only filtering or overload semantics; state any guard-dependent
  reuse explicitly in code/documentation.
- [ ] Add native target-aware renderer dispatch while retaining C++ resolver,
  predicate, sorter and parsed-template cache behavior.
- [ ] Derive Kotlin default names, visibility, imports and reached predicates
  from model facts; render KotlinFile/KotlinClass and static functions.
- [ ] Derive JNI default names, mangling, JVM descriptors and C++/C++ FQN
  selectors from model facts; handle the documented signed/unsigned widening.
- [ ] Derive reached JNI predicates and include/file inventories, including
  the static class's disposer and instance conversion pair.
- [ ] Emit all three common Kotlin helpers and all 30 common JNI utilities
  through their original Mustache templates.
- [ ] Emit the full one-class Android/Kotlin inventory: 5 MAIN + 33 COMMON
  files; confirm accompanying C++ output using the existing native generator.
- [ ] Keep generation independent of Java, Gradle, Android build tools,
  expected files, JVM computed getter overlays and replayed helper answers.
- [ ] Keep all 315 production Mustache files and upstream implementation/tests
  unchanged.

### First independent generation oracle

- [ ] Add a reproducible `tools/android-kotlin-oracle/` check and README.
  Use unchanged live JVM generation in fresh processes with separate source-set
  roots or actual `GeneratedFile` metadata.
- [ ] Verify the full production-template source/jar identity before comparing.
- [ ] Compare every relative path, actual source set and exact byte for the
  native Android/Kotlin and accompanying C++ output; no normalizing or partial
  inventories and no expected data passed into generation.
- [ ] Cover defaults plus custom base/internal packages, C++ root/internal
  namespaces and copyright contents with independently generated expected files.
- [ ] Cover Byte/UByte/Short/UShort/Int/UInt/Long/ULong, Boolean, Float, Double,
  zero/multiple parameters and Void returns.
- [ ] Mutate source type/name/parameter facts and options, observe matching
  live-JVM changes and exercise naming/JNI mangling within the supported scope.
- [ ] Assert nonzero diagnostic failures and unchanged sentinel output for
  unsupported types/members/annotations/docs/overloads/names, invalid Void
  positions, malformed/unknown options and mixed supported/unsupported inputs.
- [ ] Run the native CLI from another working directory with Java absent from
  PATH and compare its output with the normal native run.

### Kotlin, host JNI and Android native acceptance

- [ ] Pin and record the Kotlin compiler/stdlib, JDK, Android API 31 classpath,
  host compiler and NDK `24.0.8215888`; inventory all compilation inputs.
- [ ] Compile every generated Kotlin file from both MAIN and COMMON sets for
  each default/custom acceptance model; retain relevant emitted JVM signatures.
- [ ] Compile all generated C++ and JNI implementations, including all runtime
  units, with the same handwritten C++ used for the reference run.
- [ ] Link host shared libraries with undefined symbols forbidden, retaining
  generated JNI_OnLoad; load them from an actual Kotlin/JVM consumer.
- [ ] Execute the same Kotlin -> JNI -> handwritten C++ -> Kotlin round trips
  for both independently generated output trees and compare outcomes.
- [ ] Cover every scalar mapping, signed boundaries, unsigned widened maxima,
  ULong/Long bit representation, booleans, representative floating values and
  observable Void side effects without undefined C++ arithmetic.
- [ ] Build/link the complete native fixture with NDK r24 for arm64-v8a API 24;
  record commands, sysroot/target/flags and output ELF architecture.
- [ ] Label host execution and Android cross-build evidence separately. Record
  device/emulator execution as deferred when no runnable target is available;
  do not equate an NDK link with on-device execution.
- [ ] Make the aggregate check fail for missing/extra paths, byte/source-set
  differences, unexpected acceptance, compile/link failures or runtime failures.
  Retain any upstream failure before considering a labeled compatibility run.

### Integration, review and evidence

- [ ] Run focused retained C++ file-byte comparisons/strict consumers after
  shared adapter/renderer changes, and add useful regressions for material bugs.
- [ ] Pass cargo fmt, offline all-target Clippy with warnings denied, Rust and
  Python tooling tests, release build, retained template checks and the relevant
  C++ completion gate on the final integrated source.
- [ ] Record exact source revision/native binary/input/options/template/JVM jar
  hashes, full output/source-set manifests and build/runtime commands in fresh
  A1 evidence; preserve historical C++ reports.
- [ ] Obtain independent Sol 6.1 xhigh review of native derivation, first-slice
  boundaries, oracle independence/completeness, negative behavior and evidence.
- [ ] Resolve material review findings and rerun affected checks.
- [ ] Update capability documentation to the tested A1 contract and remaining
  limitations; commit tested logical increments on the Android/Kotlin branch.

## Deferred Android/Kotlin parity

- [ ] A2: Kotlin/custom/platform names, escaped/duplicate names, documentation,
  static properties/constants and overload validation after Kotlin/JVM widening
  and erasure; exercise the existing static primitive functional sources/tests.
- [ ] A3: String/blob, nullable/boxed values, aliases, enums, structs/defaults/
  field constructors, collections, Date/Duration/Locale and their converters.
- [ ] A4: Constructors/instance APIs, nested types, interfaces/inheritance,
  wrapper-cache/no-cache ownership, equality and type repository behavior.
- [ ] A5: Lambdas/listeners/proxies, errors/exceptions, external converters,
  optimized lists, serialization, async decorators and Kotlin coroutines.
- [ ] Introduce the exact Kotlin/JNI two-model filters, tags/skip/internal
  semantics and signature validators before accepting any dependent feature.
- [ ] A6: Complete options/name-rule files, warning modes, opt-in annotations,
  auxiliary ownership, output/build integration and platform validation.
- [ ] Inventory/classify every upstream smoke scenario and compare every
  successful whole output against the live JVM, including scenarios without
  stored Kotlin output; preserve expected failure boundaries.
- [ ] Generate the full coherent functional and custom-namerules models,
  compile all Kotlin/JNI/native support and run the existing Kotlin tests with
  native output; retain tests involving API-dependent Android runtime behavior.
- [ ] Run available Android device/emulator execution and eventually cover
  Java-tests-against-Kotlin and Java-generated-JNI interoperability modes.
- [ ] Complete independent full-backend review and evidence before claiming
  Android/Kotlin parity; plan the Java source backend separately.

## Evidence log

- Planning baseline: `daca74e8e83f8378725770a14432c1da248ff4ea`.
- Reference-only feasibility probe: `/workspace/scratch/android-kotlin-first`,
  using the unchanged installed JVM CLI and retained Android environment;
  5 MAIN + 33 COMMON Android/Kotlin files, all Kotlin compiled with embeddable
  Kotlin 1.9.23, host JNI linked and Kotlin calls passed, arm64 API 24 linked.
  Native Android/Kotlin generation is not yet covered by this observation.
- Native A1 implementation, comparisons, compile/runtime results and review:
  pending.
