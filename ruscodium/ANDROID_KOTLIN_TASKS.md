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

- [x] Add an Android/Kotlin module returning complete `GeneratedFile` values
  with real MAIN/COMMON source sets from native LIME/model facts.
- [x] Add one usable native CLI route and strict versioned options; include
  repeated inputs, template root, output/common-output roots and default/custom
  Kotlin package and C++ namespace/copyright settings.
- [x] Define and enforce the A1 guard before output: top-level final public
  classes, only non-throwing/non-overloaded static functions, non-null primitive
  scalar parameters/results, and `Void` only as a return type.
- [x] Limit names to guarded simple ASCII identifiers. Reject annotations, API
  documentation, unsupported names/collisions,
  defaults, instance APIs, other declaration/type forms and unknown options
  with useful diagnostics. Never accept by silently dropping source facts.
- [x] Preserve deterministic input discovery, output paths and ownership.
  Validate/render all files before writes; reject duplicate/unsafe output paths.
  Preserve the documented write-phase I/O boundary.

### Native Kotlin/JNI behavior and unchanged Mustache

- [x] Reuse the existing model graph and C++ generation without accidentally
  inheriting C++-only filtering or overload semantics; state any guard-dependent
  reuse explicitly in code/documentation.
- [x] Add native target-aware renderer dispatch while retaining C++ resolver,
  predicate, sorter and parsed-template cache behavior.
- [x] Derive Kotlin default names, visibility, imports and reached predicates
  from model facts; render KotlinFile/KotlinClass and static functions.
- [x] Derive JNI default names, mangling and C++/C++ FQN selectors from model
  facts. Verify JVM descriptors and the documented signed/unsigned widening.
- [x] Derive reached JNI predicates and include/file inventories, including
  the static class's disposer and instance conversion pair.
- [x] Emit all three common Kotlin helpers and all 30 common JNI utilities
  through their original Mustache templates.
- [x] Emit the full one-class Android/Kotlin inventory: 5 MAIN + 33 COMMON
  files; confirm accompanying C++ output using the existing native generator.
- [x] Keep generation independent of Java, Gradle, Android build tools,
  expected files, JVM computed getter overlays and replayed helper answers.
- [x] Keep all 315 production Mustache files and upstream implementation/tests
  unchanged.

### First independent generation oracle

- [x] Add a reproducible `tools/android-kotlin-oracle/` check and README.
  Use unchanged live JVM generation in fresh processes with separate source-set
  roots or actual `GeneratedFile` metadata.
- [x] Verify the full production-template source/jar identity before comparing.
- [x] Compare every relative path, actual source set and exact byte for the
  native Android/Kotlin and accompanying C++ output; no normalizing or partial
  inventories and no expected data passed into generation.
- [x] Cover defaults plus custom base/internal packages, C++ root/internal
  namespaces and copyright contents with independently generated expected files.
- [x] Cover Byte/UByte/Short/UShort/Int/UInt/Long/ULong, Boolean, Float, Double,
  zero/multiple parameters and Void returns.
- [x] Mutate source type/name/parameter facts and options, observe matching
  live-JVM changes and exercise naming/JNI mangling within the supported scope.
- [x] Assert nonzero diagnostic failures and unchanged sentinel output for
  unsupported types/members/annotations/docs/overloads/names, invalid Void
  positions, malformed/unknown options and mixed supported/unsupported inputs.
- [x] Run the native CLI from another working directory with Java absent from
  PATH and compare its output with the normal native run.

### Kotlin, host JNI and Android native acceptance

- [x] Pin and record the Kotlin compiler/stdlib, JDK, Android API 31 classpath,
  host compiler and NDK `24.0.8215888`; inventory all compilation inputs.
- [x] Compile every generated Kotlin file from both MAIN and COMMON sets for
  each default/custom acceptance model; retain relevant emitted JVM signatures.
- [x] Compile all generated C++ and JNI implementations, including all runtime
  units, with the same handwritten C++ used for the reference run.
- [x] Link host shared libraries with undefined symbols forbidden, retaining
  generated JNI_OnLoad; load them from an actual Kotlin/JVM consumer.
- [x] Execute the same Kotlin -> JNI -> handwritten C++ -> Kotlin round trips
  for both independently generated output trees and compare outcomes.
- [x] Cover every scalar mapping, signed boundaries, unsigned widened maxima,
  ULong/Long bit representation, booleans, representative floating values and
  observable Void side effects without undefined C++ arithmetic.
- [x] Build and link both complete native fixtures with NDK r24 for `arm64-v8a`
  and `x86_64` at API 24. Record commands, sysroot, flags and ELF architecture.
- [x] Label host execution and Android cross-build evidence separately. Record
  device/emulator execution as deferred when no runnable target is available;
  do not equate an NDK link with on-device execution.
- [x] Make the aggregate check fail for missing/extra paths, byte/source-set
  differences, unexpected acceptance, compile/link failures or runtime failures.
  Retain any upstream failure before considering a labeled compatibility run.

### Integration, review and evidence

- [x] Run focused retained C++ file-byte comparisons/strict consumers after
  shared adapter/renderer changes, and add useful regressions for material bugs.
- [x] Pass cargo fmt, offline all-target Clippy with warnings denied, Rust and
  Python tooling tests, release build, retained template checks and the C++
  completion smoke and functional output comparisons on the integrated source.
- [x] Record exact source revision/native binary/input/options/template/JVM jar
  hashes, full output/source-set manifests and build/runtime commands in fresh
  A1 evidence; preserve historical C++ reports.
- [x] Obtain independent Sol 6.1 xhigh review of native derivation, first-slice
  boundaries, oracle independence/completeness, negative behavior and evidence.
- [x] Resolve material review findings and rerun affected checks.
- [x] Update capability documentation to the tested A1 contract and remaining
  limitations; commit tested logical increments on the Android/Kotlin branch.

## A2a static primitive overloads

- [x] Distinguish static primitive overloads by emitted Kotlin name and
  ordered JVM parameter descriptors. Render the existing JNI long-name
  template and preserve the C++ overloads.
- [x] Compare complete JVM and Rust output trees. Execute overload
  dispatch through host JNI, check both Android links and exports, and
  verify that widened and return-only collisions leave output untouched.
- [x] Complete independent Sol 6.1 xhigh review and rerun the live template,
  C++ smoke and functional comparisons on the committed source.

## A2b scalar API documentation and functional tests

- [x] Render plain scalar API prose and structured parameter and return
  prose from native LIME comment data using the original templates.
- [x] Compare complete output for the upstream static integer, Boolean and
  floating-point sources. Run the scalar assertions through host JNI and
  link the library for both Android ABIs.
- [x] Compare targeted documentation cases against the live JVM and verify
  that unsupported markup and directives leave output untouched.

## A2c static scalar properties and constants

- [x] Generate static scalar property accessors and scalar literal constants
  through the canonical model and original templates.
- [x] Validate names and types before writing, including emitted accessor
  collisions and unsupported property forms.
- [x] Compare whole JVM and Rust output trees. Execute the generated API under
  host JNI and Robolectric, and link both Android target architectures.
- [x] Run the original 37 scalar tests with both generators under offline
  Robolectric and complete independent Sol 6.1 xhigh review.

## A2d explicit Kotlin names

- [x] Apply name-only Kotlin annotations to supported declarations and
  accessors through the canonical model and original templates.
- [x] Validate emitted names, overload signatures, JNI symbols and file paths
  before writing. Verify that C++ names retain their LIME derivation.
- [x] Compare complete output trees with the live JVM, execute the renamed API
  through host JNI and offline Robolectric, and link both Android ABIs.
- [x] Complete independent Sol 6.1 xhigh review and run the retained C++
  comparisons on the committed implementation.

## A2e Kotlin naming-rule files

- [x] Load a Kotlin properties file and apply its formats, prefixes and
  suffixes to supported declarations and JNI symbols.
- [x] Preserve explicit Kotlin name precedence and validate effective names
  and path collisions before writing output.
- [x] Compare full JVM and Rust trees and run the renamed API through host
  JNI, offline Robolectric and both Android ABI link checks.
- [x] Complete independent Sol 6.1 xhigh review and verify the shared
  properties parser with the retained C++ comparisons.

## A2f bounded quoted source identifiers

- [x] Admit quoted ASCII source names matching `[A-Za-z][A-Za-z0-9_]*`
  within the existing scalar slice, retaining every emitted-name, package,
  type, reserved-symbol and collision guard and the original Mustache files.
- [x] Preserve lexical provenance for out-of-scope quoted spellings, including
  dotted package/import components. Reject quoted annotation names and keys
  from their retained source before stripped metadata reaches generation.
- [x] Compare complete JVM and Rust MAIN/COMMON trees, including accompanying
  C++, for quoted packages/classes/members/parameters, explicit aliases,
  overloads, properties and constants, source/rule mutations, and equivalent
  ordinary quoted/unquoted spellings.
- [x] Compile all emitted Kotlin and JNI/C++, execute both generators through
  host JNI and offline Robolectric, and link both Android API 24 ABIs with
  checked mangled exports. Retain the original scalar functional suite.
- [x] Verify mixed-input no-write failures for unsafe quoted spellings,
  quoted metadata, invalid emitted names and types, and existing Kotlin,
  C++ and JNI collisions; retain all earlier negative cases.
- [x] Pass formatting, offline all-target Clippy, Rust/Python tests, release
  build, live template checks and the retained C++ comparisons. Complete
  independent Sol 6.1 xhigh review, record fresh A2f evidence and update the
  tested capability statement before claiming completion.

## A2g structured static scalar property documentation

- [x] Commit the A2g plan and this unchecked task list before implementation;
  retain the requested Terra 6.1 xhigh implementation and independent Sol 6.1
  xhigh review roles and the unchanged production Mustache templates.
- [x] Admit only property-level `@value`, `@description`, `@get` and `@set`
  blocks on the existing static scalar properties, with a required nonempty
  `@value`, no leading property prose, and one nonempty plain-prose block per
  unparameterized tag. Preserve the existing ordinary property/accessor prose.
- [x] Validate retained source before adapter projection can discard tags:
  reject unknown, repeated or empty blocks, missing values, read-only setter
  blocks, attached-accessor structured blocks and duplicate block/attached
  accessor descriptions. Apply existing markup, platform, suppression,
  delimiter and whitespace restrictions to every admitted description.
- [x] Reuse canonical property/accessor comments and render the original
  templates. Match getter `@return`, setter `@param`, accessor descriptions,
  C++ additional descriptions and the upstream static Kotlin omission of
  `@description`, including its empty description-line behavior.
- [x] Compare complete JVM and Rust MAIN/COMMON trees, including accompanying
  C++ and common runtime, for mutable/default/explicit/read-only accessors,
  integer/Boolean properties, property blocks and attached accessor prose,
  `@value` alone or with `@description` but no accessor descriptions,
  multiline/block comments, LF/CRLF equivalents, explicit aliases and setter
  parameter rules. Mutate value, accessor and additional text independently
  and verify the matching output changes and expected upstream omissions.
- [x] Compile all emitted Kotlin and JNI/C++, execute reads/writes through
  host JNI and offline Robolectric for both generators, and link both Android
  API 24 ABIs with checked accessor exports. Retain the original scalar
  functional tests and all previous acceptance cases.
- [x] Verify mixed-input no-write failures for every new documentation guard
  and retain all previous negative cases. Pass formatting, offline all-target
  Clippy, Rust/Python tests, release build, live template checks and the
  retained C++ comparisons. Complete independent Sol 6.1 xhigh review, record
  fresh A2g evidence and update the tested capability statement before claiming
  completion.

## A2h bounded platform-specific scalar API documentation

- [x] Commit the A2h plan and this unchecked task list before implementation;
  retain the requested Terra 6.1 xhigh implementation and independent Sol 6.1
  xhigh review roles and the unchanged production Mustache templates.
- [x] Admit only same-line, nonempty plain-prose inline sections with the
  canonical case-sensitive `Cpp`, `Kotlin`, `Java`, `Swift` and `Dart` labels,
  including distinct shared label lists, adjacent/repeated sections and
  untagged prose, across the existing scalar documentation locations and
  A2g property blocks. Preserve the existing structured block contract.
- [x] Validate retained source before adapter projection: reject unknown or
  wrong-case labels, duplicate shared labels, empty/nested/unterminated or
  multiline inline sections, escapes, placeholders, suppression, unsafe
  delimiters and unsupported directives, markup and whitespace even in ignored
  sections. Validate assembled Kotlin and C++ prose for unsupported paragraph,
  spacing, indentation or list forms created by branch concatenation.
- [x] Reuse canonical ordered tagged comments and native target selection;
  preserve empty target projections, target-specific comment presence, bare
  parameter/return lines and empty description lines when sibling prose remains
  visible, and the static Kotlin omission/C++ inclusion of `@description`.
  Keep all prior declaration, naming, scalar and collision guards.
- [x] Compare complete JVM and Rust MAIN/COMMON trees, accompanying C++ and
  runtime files for all labels/shared lists, target-only and ignored-only
  comments, class/constant/method and structured/attached parameter/return
  prose, ordinary/structured property and attached accessor prose, all accessor
  forms, explicit aliases, setter naming rules, multiline/block comments and
  LF/CRLF. Mutate Kotlin-only, Cpp-only and ignored-platform prose independently
  and verify exact changed or unchanged outputs and upstream omissions.
- [x] Compile all emitted Kotlin and JNI/C++; execute the documented API for
  both generators through host JNI and offline Robolectric and link both
  Android API 24 ABIs with checked exports. Retain the original scalar tests
  and all previous acceptance cases.
- [x] Verify mixed-input no-write failures for every new documentation guard,
  forbidden ignored prose and invalid assembled projections; retain prior
  negatives except forms explicitly admitted by A2h. Pass formatting, offline
  all-target Clippy, Rust/Python tests, release build, live template checks and
  retained C++ comparisons. Complete independent Sol 6.1 xhigh review, record
  fresh A2h evidence and update the tested capability statement before claiming
  completion.

## A2i bounded inline Markdown in scalar API documentation

- [x] Commit the A2i plan and this unchecked task list before implementation;
  retain the requested Terra 6.1 xhigh implementation and independent Sol 6.1
  xhigh review roles and unchanged production Mustache templates.
- [x] Admit only complete same-line, nonnested `*text*`, `_text_`, `**text**`,
  `__text__` and single-backtick code spans within one common/platform section.
  Enforce the documented ASCII prose boundaries, nonempty payloads and
  emphasis edge-space restrictions. Preserve delimiter spelling and all code
  payload spaces; allow literal asterisks/underscores in code payloads.
- [x] Reject bare/unmatched/empty/touching/intraword delimiters, runs longer
  than two emphasis markers, nesting, mixed emphasis, code inside emphasis,
  multiline and multiple-backtick spans. Keep links/references, images,
  autolinks, HTML/entities, block Markdown, escapes, placeholders, suppression,
  unsafe delimiters and unsupported whitespace rejected, including inside code.
- [x] Validate retained source sections before adapter projection, including
  ignored platform sections, then validate all five assembled A2h projections
  with the same span and existing paragraph/spacing/indentation/list guards.
  Reject spans crossing section boundaries and invalid markup or block forms
  created by branch concatenation. Preserve all prior documentation and API
  declaration, naming, scalar and collision guards.
- [x] Match measured Flexmark inline spelling/spacing and paragraph
  continuation behavior through native Kotlin and established C++ rendering.
  Preserve target-specific comment presence, empty descriptions, bare child
  tags and static Kotlin omission/C++ inclusion of property `@description`.
  Render original Kotlin, JNI and C++ Mustache templates unchanged.
- [x] Compare complete JVM and Rust MAIN/COMMON trees, accompanying C++ and
  runtime files for every delimiter, separated spans, punctuation boundaries,
  code spacing/literal markers/`null`, paragraphs, multiline/block source
  comments and LF/CRLF. Cover every existing documentation location/property
  block, default/explicit/read-only accessors, aliases and setter naming rules.
- [x] Compare formatted prose combined with every A2h label/shared list,
  repeated and common sections, target-only/ignored-only comments and empty
  projections with visible siblings. Mutate Kotlin-only, Cpp-only and ignored
  payloads independently and assert exact changed/unchanged trees and expected
  upstream omissions; expected output remains verifier input only.
- [x] Compile all emitted Kotlin and JNI/C++; execute the documented API for
  both generators through host JNI and offline Robolectric and link both
  Android API 24 ABIs with checked exports. Retain the original scalar tests
  and every prior positive acceptance case.
- [x] Verify mixed-input no-write failures for every new span guard, invalid
  ignored-platform prose and invalid assembled projections. Retain prior
  negatives except exact newly admitted forms. Pass formatting, offline
  all-target Clippy, Rust/Python tests, release build, live template checks and
  retained C++ comparisons. Complete independent Sol 6.1 xhigh review, record
  fresh A2i evidence and update the tested capability statement before claiming
  completion.

## A3a non-null String static method conversions

- [x] Commit the A3a plan and this unchecked task list before implementation
  from verified baseline `6327fa771`. Retain Terra 6.1 xhigh implementation,
  independent Sol 6.1 xhigh review and unchanged production Mustache
  templates. Commit implementation and verification separately and update the
  stacked PR for `ruscodium/android-kotlin` after review.
- [x] Admit only non-null built-in String parameters/results on existing
  non-throwing static methods, including zero/multiple/mixed arguments and
  String parameters on `Void` methods. Preserve scalar properties/constants
  and every prior API, naming and documentation guard. Keep nullable String,
  String properties/constants, blobs, type aliases, named values, collections,
  instance APIs, external conversion and additional annotations rejected.
- [x] Derive Kotlin `String`, JNI `jstring`, `Ljava/lang/String;` signatures
  and established C++ `::std::string` names natively. Derive `isJniPrimitive`
  from actual non-null numeric/Boolean/`Void` facts so String reaches the
  original reference-conversion Mustache branches. Reuse shared descriptor
  validation/grouping/rendering and preserve widened-scalar collision checks.
- [x] Preserve incoming non-releasing references, outgoing local-reference
  release, original converter includes, every MAIN/COMMON file and all
  generated runtime translation units. Use the existing unmodified
  `JniCppConversionUtils` helpers, with no new converter, fixture-supplied
  runtime replacement or omitted common implementation.
- [x] Validate newly reached JNI declaration-order collisions using emitted
  names. Reproduce earlier `jstring` variable/later String typedef shadowing
  with the JVM output and C++ compiler, reject it before writes for default,
  explicit-alias and naming-rule names, and retain harmless `string` parameter
  uses. Investigate any other new collision through generated compilation.
- [x] Compare complete fresh JVM/Rust MAIN/COMMON trees, accompanying C++ and
  common runtime for the unmodified upstream static String input plus the
  three scalar functional inputs. Run the original 37 scalar tests and the
  four in-scope String test bodies as 41 host JUnit/offline Robolectric tests
  per generator. Document the temporary omission of only `stringRef()` and
  retain its `@Cpp(Ref)`/String-property/struct dependency as deferred.
- [x] Add a bounded probe with String/scalar overloads, ordered multiple
  arguments, zero-argument String results, `Void` side effects, aliases,
  scalar properties/constants and Unicode cases. Verify native byte counts
  or bytes for embedded U+0000, BMP and supplementary characters; return
  independently constructed valid JNI modified UTF-8. Exercise empty, ASCII,
  concatenated and repeated calls under `-Xcheck:jni` for both generators.
- [x] Compare default/custom packages and C++ namespaces, explicit Kotlin
  names with underscore mangling, naming rules and independent type/name/
  parameter/alias mutations. Verify String overload suffixes and actual JNI
  dispatch; check exact changed/unchanged trees and Java-free String
  generation from another working directory with an empty `PATH`.
- [x] Compile all emitted Kotlin and JNI/C++ for both generators, execute
  functional/probe consumers through host JNI and offline Robolectric, and
  link all native output for NDK r24 API 24 `arm64-v8a` and `x86_64` with no
  undefined symbols. Check architectures and String/overload exports; label
  host execution, Android links and device evidence accurately.
- [x] Verify mixed-input no-write failures for every new unsupported type,
  declaration, annotation and collision guard; retain prior negatives except
  admitted method-String cases. Pass formatting, offline all-target Clippy,
  Rust/Python tests, release build, live template identity and retained C++
  gates. Complete independent Sol 6.1 xhigh review, resolve findings, record
  fresh A3a evidence and update the tested capability statement.

## A3b non-null Blob static method conversions

- [x] Commit the Sol 6.1 max A3b plan and this unchecked task list before
  implementation from verified baseline `0a4ed6b73`. Retain Terra 6.1 xhigh
  implementation, independent Sol 6.1 xhigh review and unchanged production
  Mustache templates. Commit implementation and verification separately,
  update stacked PR #15 after review, and keep all committed work under
  `ruscodium/`.
- [x] Admit only non-null built-in Blob parameters/results on existing
  non-throwing static methods, including zero/multiple/mixed scalar/String/
  Blob arguments and Blob parameters on `Void` methods. Preserve all prior
  naming/documentation guards and scalar properties/constants. Keep nullable
  Blob, Blob properties/constants, aliases, structs/named values, collections,
  instance APIs, external conversion and additional annotations rejected.
- [x] Derive Kotlin `ByteArray`, JNI `jbyteArray`, JVM `[B` and established
  C++ shared-vector Blob names natively. Reuse shared descriptor validation,
  overload grouping/rendering and the existing non-primitive reference path.
  Verify Blob suffix `_3B`, mixed/ordered/empty overloads, widened-scalar
  collision guards, JVM descriptors with `javap` and actual JNI dispatch.
- [x] Preserve incoming non-releasing references, native `TypeId` conversion,
  outgoing local-reference release, converter includes and all MAIN/COMMON
  files/runtime implementations. Use unchanged `JniCppConversionUtils`
  `GetByteArrayRegion`/`NewByteArray`/`SetByteArrayRegion` copies without a new
  converter, pinning path or fixture-supplied runtime replacement.
- [x] Prove copy/lifetime independence using retained and mutated native
  shared-vector storage and separately mutated JVM inputs/results. Check
  separate result arrays when C++ returns the same shared pointer, empty
  vectors and native null-pointer-to-empty-array behavior. Exercise all 256
  byte patterns, Kotlin signed-byte boundaries, independent native bytes,
  repeated calls and the upstream 100,000-byte input under `-Xcheck:jni`.
- [x] Reproduce earlier effective `byteArray` parameter/later Blob typedef
  shadowing with live JVM output and the C++ compiler. Reject it before
  writes for default, explicit-alias and naming-rule names; retain harmless
  ordering, existing `jstring` guards and all earlier parameter/local guards.
- [x] Reproduce package-local generated `ByteArray` type shadowing with
  compiled JVM output and `javap`. Guard packages containing Blob method
  types across separate inputs, normalized underscore package names and
  effective class aliases/rules before writes. Keep `ByteArray` classes in
  unaffected packages accepted; preserve original templates.
- [x] Extend the combined `static_functional` oracle with documented temporary
  LIME/C++/Kotlin projections of `StaticByteArrayMethods` removing only
  `StructWithBlob`, `reverseBlobInStruct` and its two tests. Preserve the four
  admitted methods and four original test bodies, imports and assertions;
  hash original/projected sources, use identical projections for both
  generators and retain deferred struct tests explicitly. Pass 45 combined
  scalar/String/Blob host JUnit and offline Robolectric tests per generator.
- [x] Add a bounded Blob probe for copy/lifetime and byte checks, zero-argument
  native results, multiple ordered Blobs, mixed overloads, `Void` side
  effects, aliases and retained scalar properties/constants. Compare every
  fresh JVM/Rust MAIN/COMMON path, source set and byte, including accompanying
  C++ and all common runtime files.
- [x] Compare default/custom packages/namespaces, explicit names, naming rules
  and independent Blob type/declaration/parameter/alias mutations. Verify
  exact changed/unchanged trees, checked JNI exports and Java-free Blob
  generation from another working directory with an empty `PATH`.
- [x] Compile all emitted Kotlin and JNI/C++ for both generators; execute
  functional/probe consumers through host JNI and offline Robolectric with
  `-Xcheck:jni`. Link complete native output without undefined symbols for
  NDK r24 API 24 `arm64-v8a` and `x86_64`; check architectures and Blob/ordered
  overload exports, and label device-execution limits accurately.
- [x] Verify mixed-input no-write failures for every newly unsupported type,
  declaration, annotation and collision guard. Retain all earlier negatives
  except admitted non-null method-Blob cases. Pass formatting, offline
  all-target Clippy, Rust/Python tests, release build, live template identity
  and retained C++ gates. Complete independent Sol 6.1 xhigh review, resolve
  material findings, record fresh A3b evidence and update tested capability
  documentation only after verification.

## A3c nullable built-in static method conversions

- [x] Commit the Sol 6.1 max A3c plan and this unchecked task list before
  Terra 6.1 xhigh implementation. Preserve the original production Mustache
  templates and all prior supported behavior.
- [x] Admit nullable parameters/results for all eleven scalar types plus
  String and Blob on existing static methods, including zero/multiple
  arguments, nullable/non-null mixtures and `Void` side-effect methods.
  Retain declaration-position guards for nullable properties/constants,
  `Void?`, defaults, named/aliased/collection types and other deferred APIs.
- [x] Derive nullable Kotlin/JNI names and JVM descriptors from canonical
  native nullability, reuse the existing C++ optional resolver, and share
  descriptor derivation between validation and rendering. Preserve the
  non-null-only void rule and the complete source-set/runtime inventory.
- [x] Include nullability in C++ signature keys and accept actual
  primitive/boxed scalar overloads. Check compiled Kotlin descriptors,
  mangled wrapper descriptors, argument ordering and exported JNI symbols.
  Reject widened nullable scalar, reference-nullability and return-only
  collisions before writes, retaining their live JVM/Kotlin failure evidence.
- [x] Preserve the ordered JNI typedef check using actual nullable JNI
  types. Keep `object` rejected by the existing Kotlin keyword guard for
  default names, aliases and rules. Retain nullable String/Blob positive and
  negative order cases, all parameter/local-name guards and package-local
  ByteArray shadow checks across separate inputs and normalized packages.
- [x] Use only the original non-primitive JNI branch, BoxingConversionUtils
  scalar optional overloads and JniCppConversionUtils String/Blob optional
  overloads. Preserve incoming non-owning references, optional TypeIds,
  outgoing released local references, normal converter includes, common
  runtime files and optional headers without adding runtime replacements.
- [x] Compare full live JVM and Rust MAIN/COMMON trees with accompanying C++
  for default/custom options, explicit aliases, rules, quoted identifiers,
  documentation, and independent nullability/type/name/alias mutations.
  Verify generation from another working directory with an empty `PATH` and
  keep oracle expectations outside the native compiler path.
- [x] Exercise every nullable scalar through shared Kotlin/C++ null and
  present round trips, including zero, false, signed boundaries, unsigned
  maxima, ULong bits, floating values/NaN/infinities/signed zero, independently
  produced native optionals, repeated calls, ordered mixed arguments,
  primitive/boxed overload dispatch and observable `Void` effects.
- [x] Verify nullable String null-versus-empty and retained modified UTF-8
  behavior. Verify nullable Blob absence, present empty storage and present
  null shared pointers, incoming null-versus-empty engagement, byte patterns
  and the retained copy/lifetime behavior for present values.
- [x] Add documented temporary BlobNulls LIME/C++/Kotlin projections retaining
  its two exact declarations/definitions and original two test bodies. Hash
  originals/projections, keep upstream files unchanged and record deferred
  APIs. Require 47 combined upstream host JUnit and offline Robolectric tests
  per generator, plus the nullable probe and all earlier consumers.
- [x] Compile all emitted Kotlin and all generated C++/JNI/runtime sources
  for both generators. Execute host JNI and offline Robolectric under
  `-Xcheck:jni`. Capture full clean-reference and native logs, record the
  upstream present-scalar unboxing warning family and compare bounded
  method/kind/count fingerprints. Fail on unexpected warnings, fatal diagnostics,
  assertion failures and nonzero exits without suppressing checks or changing
  templates. Keep the warning limitation explicit in capability/evidence text.
- [x] Link complete native output with undefined symbols forbidden using NDK
  r24 at API 24 for arm64-v8a and x86_64. Verify ELF architecture and nullable
  overload exports. Label host/runtime, Android link and device-execution
  evidence separately.
- [x] Verify mixed-input no-write failures for all new guards and retain
  every earlier negative except admitted nullable method cases. Pass
  formatting, offline all-target Clippy, Rust/Python tests, release build,
  live template identity and retained C++ comparison gates. Complete
  independent Sol 6.1 xhigh review, resolve material findings, record fresh
  A3c evidence and update tested capability documentation before committing
  verification and updating stacked PR #15.

## A3d built-in static property conversions

- [x] Commit the Sol 6.1 max A3d plan and this unchecked list before Terra
  6.1 xhigh implementation; preserve original production Mustache templates.
- [x] Admit non-null String/Blob and all thirteen nullable built-in property
  types for default/explicit mutable and read-only static accessors, including
  property-only classes. Separate property validation from unchanged non-null
  scalar constant validation and retain all deferred declaration/type guards.
- [x] Reuse canonical accessor type references, existing nullable descriptors,
  Boolean getter naming, JNI conversion bodies and C++ optional/includes.
  Verify property-only converter includes and complete MAIN/COMMON inventory.
- [x] Extend Blob package discovery and ByteArray shadow guards to property
  uses across separate inputs, normalized packages, aliases and naming rules.
  Preserve accessor/method/constant/JNI collisions, source-name disambiguation,
  output paths and effective setter-parameter safety.
- [x] Add a property probe through existing oracle helpers. Compare complete
  live JVM/native Kotlin/JNI/C++ trees for default/custom options, accessor
  aliases, naming rules/setter names, quoted identifiers and property docs.
  Independently mutate nullability, type, source/accessor name and mutability;
  inspect compiled descriptors, read-only setter absence and JNI exports.
- [x] Exercise mutable and independently initialized read-only native values
  for every added type: null/present/zero/false, numeric boundaries, unsigned
  widening/ULong bits, floating special values, repeated writes and null reset.
  Retain String modified UTF-8/null-empty and Blob null-empty/shared-pointer,
  byte-pattern, storage lifetime and setter/getter copy-isolation checks.
- [x] Compile all generated Kotlin/JNI/C++/runtime sources for both generators;
  run host JNI and offline Robolectric with CheckJNI. Extend the existing
  bounded warning verifier with a reference-derived property accessor/kind/count
  fingerprint, retain full logs and reject unexpected diagnostics. Preserve
  all 47 upstream functional tests and earlier consumers.
- [x] Link complete output using NDK r24/API 24 for arm64-v8a and x86_64 with
  undefined symbols forbidden; verify ELF architectures/accessor exports and
  label host, Android link and device-execution evidence separately.
- [x] Replace only newly admitted property negatives; verify mixed-input
  no-write failures for retained constants, unsupported property shapes/types,
  accessor collisions, setter names and property-only Blob package shadows.
  Retain Java-free generation from another working directory with empty PATH.
- [x] Pass formatting, offline all-target Clippy, Rust/Python tests, release
  build, live template identity and retained C++ comparisons. Complete Sol
  6.1 xhigh independent review, resolve material findings, record fresh A3d
  provenance/evidence and capability docs, and commit implementation and
  verification separately before updating stacked PR #15.

## A3e top-level type aliases and enumerations

- [x] Commit the plan and task list before implementation.
- [x] Generate direct builtin aliases and expand their Kotlin/JNI uses while
  preserving nullable references, C++ spellings and overload safety.
- [x] Render plain top-level enums and both JNI conversion files through
  the original templates. Verify numeric values, names and imports.
- [x] Support static methods and properties with aliases and enums, including
  nullable use sites, overloads and cross-package references.
- [x] Guard named type, enum value, output and signature collisions and verify
  rejected mixed inputs preserve both output trees.
- [x] Compare complete live JVM file trees, custom options and mutations.
  Check Java-free generation from a separate directory.
- [x] Verify Kotlin descriptors, host JNI, offline Robolectric and Android
  API 24 links and exports for arm64-v8a and x86_64.
- [x] Complete independent review, release verification, retained C++ checks,
  usage documentation and evidence, then update stacked PR #15.

## A3f top-level structs and implicit constructors

- [x] Commit scope and acceptance checks before implementation.
- [x] Validate fields, supported types, names, imports and signature collisions.
  Keep rejected mixed inputs from modifying either output tree.
- [x] Render mutable Kotlin structs with required-field and zero-argument
  constructors, field documentation, renamed fields and nullable defaults.
- [x] Emit JNI conversion headers and implementations. Support struct references
  in static functions, overloads and properties across packages.
- [x] Compare complete live JVM output trees, variants and empty-PATH output.
- [x] Inspect JVM descriptors and exercise field and constructor semantics,
  round trips, optional values, overloads and copying via host JNI and
  offline Robolectric. Verify both Android links and exports.
- [x] Finish independent review, release and regression checks, documentation,
  evidence and the update to stacked PR #15.

## A3g defaults, field constructors and immutable structs

- [x] Commit scope and acceptance checks before implementation.
- [x] Validate supported literal defaults and render the Kotlin spellings.
  Keep alias expansion and nullable fields consistent with the C++ model.
- [x] Resolve explicit field lists and omitted defaults. Reject missing,
  repeated or unknown fields, erased overloads and invalid slot counts.
- [x] Generate mutable and immutable Kotlin constructors and field visibility.
  Preserve explicit all-fields order during JNI conversion to C++.
- [x] Cover overloads, fields, default values and immutable native round trips
  with JVM comparisons, host JNI, offline Robolectric and both Android links.
- [x] Check empty-PATH generation and rejected mixed inputs. Preserve both
  output trees on failure.
- [x] Complete independent review, regression suites, documentation, evidence
  and the stacked PR update.

## Deferred Android/Kotlin parity

- [ ] Complete A2 with broader escaped identifiers, duplicate type disambiguation,
  broader Markdown and reference formatting, general platform documentation,
  property documentation beyond A2g/A2h, and broader property and constant
  forms. Duplicate type disambiguation depends on named type-reference
  coverage in A3/A4.
- [ ] Complete A3 beyond A3g with nullable, String/Blob and named constants,
  broader nullable and String/Blob APIs, alias chains, nullable alias targets,
  aliases of named types, enum value aliases, enum and Blob field defaults,
  escaped String literals, positional defaults, custom native constructors,
  nested and struct-valued fields,
  collections, Date/Duration/Locale and their converters.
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
- A1 implementation `2164c7978` and review fix `455537df8` are on the
  Android/Kotlin branch. The release run tested the clean `455537df8` source,
  using Kotlin 1.9.23, Java 17.0.16, Android SDK 31 and NDK 24.0.8215888.
  All 315 JVM templates matched the source templates. The default, custom,
  repeated-input and shared-runtime-package models matched 58, 58, 65 and 58
  outputs respectively, including paths, bytes and source sets. Twenty-four
  rejected input, option and destination cases preserved existing files.
  [A1 release evidence](tools/android-kotlin-oracle/results/a1-evidence.json)
- Both static scalar configurations ran with the JVM-generated and
  Rust-generated JNI libraries on the host JVM. Each Rust-generated case
  also linked all 19 generated JNI/C++ translation units with the handwritten
  implementation for Android `arm64-v8a` and `x86_64` at API 24. Android device
  execution remains open.
- Formatting, offline all-target Clippy with warnings denied, 166 Rust tests,
  53 Python tests and the release build passed. Both C++ generation routes
  matched 1,864 outputs across 47 smoke cases and preserved output for both
  expected strict failures. The functional model, naming model and 17
  focused cases matched 1,160 outputs. The retained default and custom adapter
  fixtures also passed their strict C++ consumer builds and executions.
  The release compiler was Rust 1.100.1. The command was
  `cargo build --offline --locked --release --bin ruscodium --example cpp_inventory --example cpp_completion_inventory`.
- Independent Sol 6.1 xhigh review found naming and import gaps. The fixes
  cover Kotlin keywords after normalization, standard type and runtime-helper
  shadowing, C++ keyword checks, JNI parameter collision, inherited JVM method
  names and same-package `NativeBase` imports. The final review verified the
  runtime-helper fixes, and the release oracle exercised the regression cases.
- A2a release checks ran on clean `e28a30f20` against Gluecodium 14.3.0.
  All 239 generated files matched in paths, source sets and bytes across four
  cases. Thirty rejections preserved both output trees. The Kotlin compiler
  reproduced the widened `UByte`/`Short` conflict in JVM-generated code.
  Host Kotlin/JNI dispatch passed, and both Android API 24 libraries linked
  with the expected JNI exports. Device execution remains open.
  [A2a release evidence](tools/android-kotlin-oracle/results/a2a-evidence.json)
- The A2a review found no blockers. An additional live comparison covered
  all 50 pairs of primitive types with distinct JVM descriptors across 150
  methods. The 58 generated files matched and Kotlin compilation passed.
- Formatting, all-target Clippy, 167 Rust tests and 53 Python tests passed.
  All 318 installed templates and 41 render fixtures matched. Both C++
  routes matched 1,878 files across 47 smoke cases, preserved the two strict
  validation failures, and matched 1,160 files across 19 functional cases.
- A2b release checks on clean `42191bd29` matched all 485 output files
  against Gluecodium 14.3.0 across eight cases. Coverage includes prose edits,
  LF and CRLF input, and 40 rejections that preserved both output trees.
  The 72-file upstream scalar case passed 37 host JUnit tests against each
  generator through JNI. The harness changes the test setup in temporary
  copies and retains the original LIME, handwritten C++ and Kotlin test
  bodies. The Rust-generated Android libraries linked for `arm64-v8a` and
  `x86_64` at API 24. The full Gradle/Robolectric project could not resolve
  the published Gluecodium plugin and Android Gradle dependencies offline.
  [A2b release evidence](tools/android-kotlin-oracle/results/a2b-evidence.json)
- Independent Sol 6.1 xhigh review found two guard gaps involving empty
  structured headers and Unicode whitespace. Both have regression coverage.
  Formatting, all-target Clippy, 168 Rust tests and 53 Python tests passed.
  All 318 templates and 41 render fixtures matched. Both C++ generation routes
  matched 1,878 smoke and 1,160 functional files. The C++ matrix retained
  both expected strict-validation failures.
- A2c release checks on clean `ffde5d57e` matched all 701 files across 11
  live JVM comparisons. Fifty-four rejections preserved both output trees.
  The reference compiler probes reproduced the invalid Kotlin `Long` literal
  extremes and the short JNI accessor collision. The new static member
  consumer exercised property reads and writes, widened unsigned values,
  read-only getters and primitive constants. It ran under host JNI and offline
  Robolectric for both generators. Both Rust-generated Android API 24 libraries
  linked with the expected exports.
  [A2c release evidence](tools/android-kotlin-oracle/results/a2c-evidence.json)
- The 37 original scalar tests and their original application ran through
  offline Robolectric for both generators using a temporary build config.
  Independent review found C++ macro names that caused generated declarations
  to fail compilation. RusCodium rejects those names before writing output.
  Formatting, all-target Clippy, 171 Rust tests and 53 Python tests passed.
  All 318 templates and 41 render fixtures matched. Both C++ generation routes
  matched 1,878 smoke files and 1,160 functional files, with the two expected
  strict validation failures preserved.
- A2d release checks on clean `2349c4775` matched all 875 files across 14
  live JVM comparisons. The naming fixture covered both annotation forms,
  Kotlin and JNI file renames, overloaded and non-overloaded JNI symbols,
  renamed parameter documentation, and default and custom output options.
  Changing only the Kotlin names preserved the C++ files byte for byte.
  Seventy-five rejected inputs left both output trees intact.
  [A2d release evidence](tools/android-kotlin-oracle/results/a2d-evidence.json)
- Both generators passed 39 tests under offline Robolectric, including the
  37 original scalar tests and the static-member and renamed-binding tests.
  The renamed Rust-generated libraries linked under NDK r24 at API 24 for
  `arm64-v8a` and `x86_64` with the expected JNI exports.
- Independent review identified accessor/disposer, JNI local name, runtime
  shadowing and class/package collisions. The guards were verified against
  generated JNI and Kotlin builds. Formatting, all-target Clippy, 172 Rust
  tests and 53 Python tests passed. All 318 templates and 41 render fixtures
  matched. Both C++ routes preserved 1,878 smoke and 1,160 functional outputs
  and the two expected strict-validation failures.
- A2e release checks on clean `592ec94c1` matched 1,149 files across 18
  comparisons with the live JVM. The new cases used the upstream Kotlin
  properties file and custom rules with escaped keys, duplicate assignments,
  continuations, CR and CRLF endings, and explicit aliases. Rule changes
  preserved C++ bytes. The configured Rust generator reproduced the same
  tree with an empty `PATH`. All 85 rejection cases preserved both output
  trees. [A2e release evidence](tools/android-kotlin-oracle/results/a2e-evidence.json)
- The configured bindings passed host JNI and offline Robolectric for both
  generators, bringing the offline total to 40 tests per generator. Both
  native NDK r24 API 24 libraries linked with matching JNI exports for
  `arm64-v8a` and `x86_64`. Formatting, all-target Clippy, 176 Rust tests and
  53 Python tests passed. All 318 templates and 41 render fixtures matched.
  Both C++ generation paths matched 1,878 smoke and 1,160 functional files
  and preserved the two expected strict validation failures.
- An independent Sol 6.1 xhigh review verified Kotlin and JNI naming and
  identified a file-format limit. The JVM accepts unpaired UTF-16 surrogate
  escapes in unused properties. RusCodium rejects them. A separate parser
  comparison matched the JDK on 15,125 sampled inputs covering ordinary
  Latin-1 text, escapes, comments, and line continuations.
- A2f release checks on clean `3307cd4f0` matched all 1,381 files across 22
  live JVM comparisons. The new cases included quoted packages, classes,
  methods, parameters, properties and constants. The Kotlin naming rule and
  source mutation checked explicit alias precedence. Ordinary quoted and
  unquoted inputs produced identical trees. All 99 rejection cases preserved
  both output directories.
  [A2f release evidence](tools/android-kotlin-oracle/results/a2f-evidence.json)
- The quoted-name consumer exercised overloads, Boolean calls, accessors and a
  constant through host JNI and offline Robolectric. Both generators passed
  41 tests under offline Robolectric. The generated JNI libraries linked
  for `arm64-v8a` and `x86_64` at API 24 with the expected exports. Formatting,
  all-target Clippy, 178 Rust tests and 53 Python tests passed. All 318
  templates and 41 render fixtures matched. Both C++ generation paths matched
  1,878 smoke and 1,160 functional outputs and preserved the two expected
  strict validation failures.
- The independent Sol 6.1 xhigh review found no material issues. Its separate
  live JVM probe covered 32 classes, quoted keyword and type spellings, alias
  and underscore handling, and backticks inside annotation comments. All 275
  generated paths and file hashes matched.
- A2g release checks on clean `13767f9da` matched 1,729 files across 28 live
  JVM comparisons. The six property documentation cases separated value,
  accessor and additional-description mutations and verified LF and CRLF
  equivalence. The additional-description mutation changed only the C++
  header. The naming-rule case used `nextValue` in both the Kotlin setter
  signature and its `@param` tag. All 116 rejection cases preserved both
  output directories.
  [A2g release evidence](tools/android-kotlin-oracle/results/a2g-evidence.json)
- The property documentation consumer passed host JNI and offline Robolectric
  with each generator. The full offline suite passed 42 tests per generator.
  The native API 24 libraries linked for `arm64-v8a` and `x86_64` with verified
  exports. Formatting, all-target Clippy, 180 Rust tests and 53 Python tests
  passed. All 318 templates and 41 render fixtures matched. Both C++ paths
  matched 1,878 smoke and 1,160 functional files and preserved the two
  expected strict validation failures.
- The independent Sol 6.1 xhigh review found no actionable issues. Complete
  live JVM and Rust output trees matched for 113 additional comment variants,
  including tag ordering, indentation, line endings, Unicode prose,
  read-only accessors and attached accessor comments.
- A2h release checks on clean `6c5ccd647` matched 2,077 files across 34 live
  JVM comparisons. The platform documentation cases covered all five labels,
  shared lists, adjacent sections, empty projections, bare Kotlin tags and
  structured property blocks. Separate mutations verified Kotlin-only and
  C++-only changes, ignored-platform text and CRLF equivalence. All 133
  rejection cases preserved both output directories.
  [A2h release evidence](tools/android-kotlin-oracle/results/a2h-evidence.json)
- The documented API passed host JNI and offline Robolectric for both
  generators, with 43 offline tests per generator overall. The Rust-generated
  libraries linked for `arm64-v8a` and `x86_64` at API 24 with verified JNI
  exports. Formatting, all-target Clippy, 182 Rust tests and 53 Python tests
  passed. All 318 templates and 41 render fixtures matched. Both C++ paths
  matched 1,878 smoke and 1,160 functional files and preserved the two expected
  strict validation failures.
- Independent Sol 6.1 xhigh review matched 247 files across a separate
  platform documentation matrix and identified an upstream Kotlin/JNI name
  divergence for properties that follow same-named members. RusCodium requires
  explicit Kotlin names for those accessors. Three additional comparisons
  matched the live JVM for property-first, fully aliased and read-only aliased
  declarations. Follow-up review passed.
- A2i release checks on clean `fa2c845b5` matched 2,483 files across 41 live
  JVM comparisons. The seven inline documentation cases preserved asterisk
  and underscore delimiters and single-backtick code payload spaces. They
  verified platform selection and LF/CRLF equivalence. The setter rule updated
  its emitted parameter name and KDoc together. All 149 rejection cases
  preserved both output directories.
  [A2i release evidence](tools/android-kotlin-oracle/results/a2i-evidence.json)
- The documented API passed host JNI and offline Robolectric for both
  generators, with 44 offline tests per generator overall. The Rust-generated
  libraries linked for `arm64-v8a` and `x86_64` at API 24 with verified JNI
  exports. Formatting, all-target Clippy, 184 Rust tests and 53 Python tests
  passed. All 318 templates and 41 render fixtures matched. Both C++ paths
  matched 1,878 smoke and 1,160 functional files and preserved the two expected
  strict validation failures.
- Independent Sol 6.1 xhigh review matched 263 files across separate inline
  punctuation and documentation-location matrices. Its 79 mixed-input
  rejection cases preserved both output trees. The review found no issues.
- A3a release checks on clean `639ce0f88` matched 2,896 files across 48 live
  JVM comparisons. The seven String probe cases verified type, declaration,
  parameter and alias changes, custom packages and namespaces, naming rules,
  and generation with an empty `PATH`. The combined static functional model
  matched all 79 files and passed 41 host JUnit and offline Robolectric tests
  per generator. The temporary String test projection preserved four upstream
  test bodies. `stringRef()` depends on the deferred `CppRefReturnType` model.
  [A3a release evidence](tools/android-kotlin-oracle/results/a3a-evidence.json)
- The String probe passed host JNI and offline Robolectric with both
  generators, including repeated calls, overload order, native return bytes
  and JNI modified UTF-8 byte lengths of 2 for U+0000, 2 for U+03BB and 6 for
  U+1F600. The full offline suite passed 49 tests per generator. Rust-generated
  API 24 libraries linked for `arm64-v8a` and `x86_64` with verified exports.
- All 160 rejected inputs preserved both output directories. The live JVM
  compiler probe reproduced the `jstring` typedef shadow, and the independent
  Sol 6.1 xhigh review matched and compiled another 58 files with no material
  findings. Formatting, all-target Clippy, 186 Rust tests and 53 Python tests
  passed. All 318 templates and 41 render fixtures matched. Both C++ paths
  matched 1,878 smoke and 1,160 functional files and preserved the two expected
  strict validation failures.
- A3b release checks on clean `bd6eb6901` matched 3,374 files across 56 live
  JVM comparisons. The eight Blob probe cases verified default and custom
  packages and namespaces, explicit names, naming rules, independent model
  changes and Java-free generation with an empty `PATH`. The combined static
  functional model matched all 86 files and passed 45 host JUnit and offline
  Robolectric tests per generator. The temporary source projection preserved
  the four standalone upstream Blob tests and deferred the two nested-struct
  tests.
  [A3b release evidence](tools/android-kotlin-oracle/results/a3b-evidence.json)
- The Blob probe verified copy isolation in both directions, retained native
  storage, fresh Kotlin results, all 256 byte patterns and the conversion of a
  null native pointer to an empty Kotlin array. The upstream 100,000-byte
  case passed. The full offline suite passed 54 tests per generator. The
  Kotlin JVM descriptor `[B` and JNI overload suffix `_3B` matched, and NDK
  r24 API 24 libraries linked for `arm64-v8a` and `x86_64` with verified exports.
- All 177 rejected inputs preserved both output directories. Live JVM
  generation reproduced the package-local `ByteArray` descriptor mismatch
  and earlier parameter names that shadow JNI typedefs. Independent Sol 6.1
  xhigh review confirmed the ordered typedef guard with additional positive
  and negative cases. Formatting, all-target Clippy, 189 Rust tests and 53
  Python tests passed. All 318 templates and 41 render fixtures matched. Both
  C++ paths matched 1,878 smoke and 1,160 functional files and preserved the
  two expected strict validation failures.
- A3c release checks on clean `2bfc5f419` matched 3,903 files across 65 live
  JVM comparisons. The nine nullable probe cases covered options, names,
  documentation, and independent type and nullability changes. Native
  generation succeeded from a separate directory with an empty `PATH`.
  The combined static functional model matched all 93 files and passed 47
  host JUnit and offline Robolectric tests per generator. The temporary
  BlobNulls projections preserved both upstream declarations, definitions
  and test bodies.
  [A3c release evidence](tools/android-kotlin-oracle/results/a3c-evidence.json)
- The nullable probe passed null and present round trips for all 13 built-in
  static method value types. It checked scalar boundaries, primitive and boxed
  overload dispatch, String and Blob null versus empty cases, and JNI copy
  isolation. The two generators matched the complete CheckJNI warning
  fingerprint for the existing boxed scalar unboxing diagnostic. Each
  nullable host and offline Robolectric run reported 37 warnings across 15
  method and warning kind pairs. The full offline suite passed 57 tests per
  generator. The Rust-generated JNI libraries linked at API 24 for
  `arm64-v8a` and `x86_64` with verified exports.
- All 199 rejected cases preserved both output directories. Five live JVM
  probes produced duplicate JNI names and corresponding Kotlin compiler
  errors for nullable overload collisions. Independent Sol 6.1 xhigh review
  matched two additional 149-file trees, compiled both Kotlin trees and
  checked 58 C++ units and 22 no-write failures. Formatting, all-target
  Clippy, 192 Rust tests and 53 Python tests passed. All 318 templates and 41
  render fixtures matched. Both C++ paths matched 1,878 smoke and 1,160
  functional files and preserved the two expected strict validation failures.
- A3d release verification on clean `c2e18a556` matched 4,425 files across
  74 live JVM comparisons. The nine property cases cover accessor aliases,
  naming rules, custom namespaces, quoted identifiers, and changes to the
  property's name, type, nullability and mutability. The property-only model
  also generated successfully with an empty `PATH`.
  [A3d release evidence](tools/android-kotlin-oracle/results/a3d-evidence.json)
- Both generators passed 58 offline Robolectric tests each, including the 47
  selected upstream tests. The property consumer passed host JNI and offline
  Robolectric with zero CheckJNI diagnostics. It checked independently
  initialized native values, null and empty String and Blob values, copy
  isolation, boxed scalar boundaries and the absence of read-only setters.
  Native output linked for API 24 on `arm64-v8a` and `x86_64` with verified
  accessor exports. All 201 rejected cases preserved both output trees.
- Independent Sol 6.1 xhigh review covered all thirteen property types in
  both nullability forms and all three accessor declarations. Formatting,
  all-target Clippy, 195 Rust tests, 53 Python tests and the 318-template and
  41-render-fixture checks passed. Both C++ paths matched 1,878 smoke and
  1,160 functional files, with the two expected strict validation failures.
- A3e release verification on clean `640d775fb` matched 5,300 files across
  84 live JVM comparisons. Ten cases cover builtin aliases, signed enum
  limits and implicit values, documentation, renamed entries, custom options,
  naming rules, mixed overloads and cross-package imports. Generation also
  passed with an empty `PATH` and all 207 rejected inputs preserved
  both output trees.
  [A3e release evidence](tools/android-kotlin-oracle/results/a3e-evidence.json)
- The two new consumers passed host JNI and offline Robolectric for both
  generators. They check all thirteen alias targets, nullable parameters and
  properties, enum identity and overloaded calls. The boxed scalar alias
  probe reproduced the JVM generator's 11 existing CheckJNI warnings. Both
  generators passed 60 offline tests each, including 47 selected upstream
  tests. Native output linked for API 24 on `arm64-v8a` and `x86_64` with
  verified JNI exports. Device and emulator execution remain open.
- Independent Sol 6.1 xhigh review found Kotlin conflicts involving enum
  name `Companion` and entries named `name`, `ordinal` and `JvmField`.
  Validation and regression tests now cover all four. Test-only commit
  `bd196d084` updates the previous rejection of nullable alias uses and
  checks rendered overload signatures. Formatting, all-target
  Clippy, 201 Rust tests, 53 Python tests, 318 installed templates and 41
  render fixtures passed. Both C++ paths matched 1,878 smoke and 1,160
  functional files, with two expected strict validation failures.
- A3f release verification on clean `cf34acb2c` matched 5,975 files
  across 93 live JVM comparisons. Nine struct cases cover all thirteen
  builtin field types, direct aliases, enums, documentation, naming rules,
  package options and changes to field types, names and nullability. The
  multi-file input also generated with an empty `PATH`. All 219 rejection
  cases preserved both output trees.
  [A3f release evidence](tools/android-kotlin-oracle/results/a3f-evidence.json)
- Kotlin and JNI checks verified required-field and zero-argument constructors,
  field descriptors, nullable values, overloaded static methods, properties
  and copy isolation. Both generators passed 61 offline Robolectric tests
  each, including 47 selected upstream tests. The struct fixture reproduced
  the same seven boxed-scalar CheckJNI warnings at six call sites for both
  generators.
  API 24 links and JNI exports passed on `arm64-v8a` and `x86_64`. Device
  and emulator execution remain open.
- Independent Sol 6.1 xhigh review found no outstanding issues in this scope.
  Separate Kotlin 1.9.23 probes verified all thirteen nullable builtin field
  types in both null and present states and ran the README example via JNI.
  Formatting, all-target Clippy, 206 Rust tests, 53 Python tests,
  318 installed templates and 41 render fixtures passed. Both C++ paths
  matched 1,878 smoke and 1,160 functional files, with two expected strict
  validation failures.
- A3g release verification on clean `3ff942b05` matched 6,785 files
  across 102 live JVM comparisons. Nine constructor cases cover literal
  defaults, nullable aliases, empty and reordered field lists, immutability,
  renames, naming rules and custom options. The constructor model also
  generated with an empty `PATH`. All 225 rejection cases preserved
  both output trees.
  [A3g release evidence](tools/android-kotlin-oracle/results/a3g-evidence.json)
- Compiled Kotlin descriptors and JNI round trips verified mutable and
  final fields, implicit and explicit all-fields constructors and the order
  of same-typed arguments. The constructor consumer reproduced the upstream
  boxed Long CheckJNI warning on both generators. Each generator passed
  62 offline Robolectric tests including 47 selected upstream tests. Native
  libraries linked for API 24 on `arm64-v8a` and `x86_64` with verified
  exports. Device and emulator execution remain open.
- Independent Sol 6.1 xhigh review verified five additional JVM comparisons
  with Kotlin 1.9.23 and C++17 compilation, including floating-point limits
  and reversed field order. The README example passed host JNI. Formatting,
  all-target Clippy, 210 Rust tests, 53 Python tests, 318 installed templates
  and 41 render fixtures passed. Both C++ paths matched 1,878 smoke and
  1,160 functional files, with two expected strict validation failures.
