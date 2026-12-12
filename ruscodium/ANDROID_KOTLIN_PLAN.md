# Native Android/Kotlin generator plan

## Goal and baseline

Start the Android/Kotlin backend on branch `ruscodium/android-kotlin`, based on
the verified native C++ port at
`daca74e8e83f8378725770a14432c1da248ff4ea`. Keep the existing JVM compiler
usable as the independent reference. All committed port code, fixtures,
tooling, evidence and documentation stay under `ruscodium/`.

The destination is the existing `android-kotlin` generator: Kotlin public API,
JNI bridges and conversion/runtime code that call the already ported C++ API.
The first increment is deliberately bounded and end to end. Completion of that
increment must not be described as complete Android, Kotlin, Java or JNI parity.
The Java `android` generator is a later, separate backend even though it shares
the JNI templates.

Preserve Mustache. Render the original production templates without edits;
derive names, predicates, imports, signatures and file inventories in Rust.
The compiler must run without Java, Gradle, an Android SDK, an NDK, captured
oracle answers or a network connection. Those tools belong to verification.

The user-requested roles remain Sol 6.1 at max effort for this plan, Terra 6.1
at xhigh effort for implementation and Sol 6.1 at xhigh effort for independent
review. Commit the plan and task list before implementing the backend. Follow
the [task list](ANDROID_KOTLIN_TASKS.md) and update it with actual evidence.

## Findings from the source

- [`KotlinGenerator.kt`](../gluecodium/src/main/java/com/here/gluecodium/generator/kotlin/KotlinGenerator.kt)
  is the entry point. It performs Kotlin overload/interface validation, creates
  separate Kotlin and JNI filtered models, renders public Kotlin files and
  common Kotlin helpers, then delegates JNI generation to
  [`JniTemplates.kt`](../gluecodium/src/main/java/com/here/gluecodium/generator/jni/JniTemplates.kt).
- There are 30 Kotlin templates and 51 JNI templates in the 315-template
  production corpus. Kotlin/JNI also depend on shared templates such as
  `java/CopyrightHeader` and `common/Include`. This is a shared renderer
  extension, not a second template engine.
- The Kotlin default base package is `com.example`; its internal package suffix
  defaults to empty. Runtime class paths use the base plus internal packages.
  C++ root and internal namespaces are independent settings and must agree
  with the accompanying C++ generation.
- Upstream always emits `NativeBase.kt`, `AbstractNativeList.kt` and
  `time/Duration.kt` as COMMON files. It also always emits 13 pairs of JNI
  utility headers/implementations and four header-only utilities: 30 COMMON
  JNI files. Preserve these files even when the input uses only primitives.
- A class containing only static primitive functions still extends
  `NativeBase`, has a generated disposer and receives JNI bridge and instance
  conversion files. A one-class fixture therefore has five MAIN and 33 COMMON
  Android/Kotlin files. Generating C++ for that fixture adds 20 C++ files.
- `JniBase.cpp` supplies `JNI_OnLoad` by default and initializes the class cache.
  Its `GLUECODIUM_JNI_ONLOAD` customization hook is available to applications;
  the first test consumer needs only to load the generated shared library.
- There are 49 smoke directories, 40 with checked-in `android-kotlin` output.
  Discover all scenarios for the eventual completion inventory: lack of stored
  output is not a reason to exclude a live-JVM comparison.
- The functional suite already has Kotlin tests, handwritten implementations
  and LIME inputs for static integers, booleans and floating point, followed by
  objects, strings, arrays, nullability, callbacks, inheritance and other
  features. Its Gradle configuration uses NDK `24.0.8215888`, API 31 compilation,
  minimum API 24 and Java/Kotlin target 17. It also supports host native builds.

The native frontend, model graph, C++ resolver and prepared Mustache renderer
are reusable. Their current generation entry points and filtered model views
are C++ specific. In particular, do not apply C++ `@Skip` decisions to a Kotlin
model, or use C++ overload equivalence as Kotlin/JVM equivalence. The first
increment excludes those features; later increments must introduce the actual
Kotlin/JNI rules before accepting them.

## A1: first end-to-end slice

Implement generation from real LIME for top-level, final public classes whose
only members are non-throwing, non-overloaded static functions over non-null
primitive scalars. The acceptance fixture starts with one class and covers
zero, one and multiple parameters and both value and `Void` returns.

| LIME type | Kotlin type | JNI type | JVM descriptor |
| --- | --- | --- | --- |
| `Byte` | `Byte` | `jbyte` | `B` |
| `UByte`, `Short` | `Short` | `jshort` | `S` |
| `UShort`, `Int` | `Int` | `jint` | `I` |
| `UInt`, `Long`, `ULong` | `Long` | `jlong` | `J` |
| `Boolean` | `Boolean` | `jboolean` | `Z` |
| `Float` | `Float` | `jfloat` | `F` |
| `Double` | `Double` | `jdouble` | `D` |
| `Void` (return only) | `Unit` | `void` | `V` |

Match the widened unsigned representation already used upstream. Do not switch
to Kotlin unsigned types or invent range checks absent from Gluecodium.
Exercise upper unsigned values and the `ULong`/signed `Long` bit representation
against the reference on the tested platforms.

The supported option surface is small but real: base Kotlin packages, internal
Kotlin package suffix, C++ root/internal namespaces and copyright contents.
Support the upstream defaults and one custom configuration. Use the existing
default C++ export settings and name rules for accompanying C++ generation.
Custom Kotlin/C++ name-rule files, annotations, tags and documentation options
remain outside A1 unless separately added to the plan and live oracle.

A1 accepts simple ASCII source identifiers only, under the implemented default
naming rules, with explicit reserved-name and name/output-collision guards.
Test a name change and an underscore where supported so naming and JNI mangling
are exercised. Reject unsupported names explicitly instead of emitting broken
Kotlin or C++.
Normal ignored `#` source comments are harmless; nonempty API documentation
is deferred until Kotlin comment processing is ported.

A1 rejects nullable or reference-valued parameters/results, aliases,
collections, strings/blobs, structs/enums/lambdas/interfaces/exceptions,
constructors, instance methods, properties/constants, nested declarations,
inheritance/open classes, external bindings, annotations, overloads, default
values and nonempty API documentation. Unknown or unsupported option fields
also fail. Keep the scope check before any output write; never silently discard
a declaration, annotation, comment or option. Unsupported valid LIME is a
bounded-backend diagnostic, not a claim that the LIME is invalid upstream.

### Implementation shape

1. Add a reusable Android/Kotlin generation module returning the existing
   `GeneratedFile { path, source_set, contents }` representation. Load and
   resolve native LIME facts; no JVM snapshots or computed getter replays are
   inputs to the production path. Reuse the graph adapter only where its
   C++-specific behavior is provably irrelevant under the A1 guard; factor a
   neutral adapter boundary when that assumption stops holding.
2. Extend renderer dispatch to native Kotlin and JNI resolver and predicate
   providers. A1 reaches default names, `mangled`, `C++` and `C++ FQN`.
   Reuse existing C++ derivation for the C++ selectors. The JNI `signature`
   selector is part of overload support. Derive Kotlin names, visibility,
   imports and the reached predicates from source facts. Preserve the
   existing C++ dispatch and caches.
3. Construct the file contexts and complete inventories used by
   `KotlinGenerator` and `JniTemplates`. Render `KotlinFile`/`KotlinClass`, JNI
   bridge and instance conversion pairs, and every unconditional common helper.
   These incidental class conversion files are required output; their presence
   does not expand A1 to accepting object parameters or lifecycle features.
4. Expose one direct native CLI route, preferably `compile-android-kotlin`,
   with repeated `--input`, `--templates`, `--output`, optional
   `--common-output` and strict versioned `--options`. If no common directory
   is given it may share the main output root, as upstream permits. Preserve
   source-set metadata in the library and oracle even with shared roots.
   Accompanying C++ files can be generated through the existing C++ library;
   a new snapshot command or a full Gluecodium-compatible CLI is not needed.
5. Validate inputs/options and render every file before beginning writes.
   Reject duplicate/unsafe output paths and preserve unrelated existing files.
   Input, configuration and template failures must leave output untouched.
   Document the existing writer's write-phase I/O limits instead of claiming
   transactional filesystem writes.

### A1 acceptance gates

Create a reproducible oracle under `tools/android-kotlin-oracle/`. Invoke the
installed, unchanged JVM distribution in fresh processes with the same LIME,
auxiliary inputs where applicable, options and templates. Capture MAIN and
COMMON outputs separately or use the real `GeneratedFile.sourceSet`; do not
infer source sets from filenames. Compare all paths, source sets and exact bytes
for the Android/Kotlin output and the accompanying native C++ output. Expected
files/manifests belong to the verifier and must never feed generation.

The first oracle must include default and custom package/namespace/copyright
cases, all primitive mappings, differing parameter counts, `Void`, and live
source mutations. Changing a type, function/class/parameter name or option
must produce the independently observed reference changes. Use independently
loaded JVM models and whole outputs, not native contexts or stitched fragments.
Check every production template against the installed jar before comparisons.

Compile all emitted Kotlin, including COMMON helpers, with a recorded Kotlin
compiler/stdlib and Android API 31 classpath. Inspect emitted JVM signatures
where useful; then call the generated API from Kotlin through the actual
shared JNI library into handwritten C++ and back. Use the generated
`JNI_OnLoad` and load the library from the test consumer. Build every generated
JNI/C++ implementation and link with undefined symbols forbidden; do not
discard runtime translation units because the consumer does not use them.

Run the host JVM round trip against both the reference and native outputs
using the same consumer and handwritten C++. Cover all scalar types, signed
boundaries, widened unsigned maxima, true/false, representative floats/doubles,
and an observable `Void` side effect. Identity functions can cover infinities,
NaN and signed zero without introducing C++ arithmetic overflow. Compare
outcomes, not JVM bytecode bytes.

Cross-compile and link the same generated JNI/runtime and implementations with
NDK `24.0.8215888` for at least `arm64-v8a` at API 24. Record the target triple,
compiler, sysroot, flags and ELF architecture. This is Android native build
evidence; the host JVM result is host JNI runtime evidence. Do not label either
as Android device execution. A device/emulator test is a later gate when a
runnable target is available; `/dev/kvm` is absent in the current environment.

Test unsupported features and malformed options explicitly. For each expected
failure assert a nonzero result, a useful diagnostic and unchanged pre-existing
output, including a mixed supported/unsupported input. Retain an invocation
from a different working directory with Java absent from `PATH` to demonstrate
that generation is independent of the oracle/toolchain.

The aggregate check must fail for any missing/extra path, source-set or byte
difference, unexpected acceptance/rejection, compiler/linker failure or runtime
failure. If upstream itself fails a compilation, retain its precise failure
and investigate before changing flags; any compatibility run must be separately
labeled with evidence, as in the completed C++ work.

Record tested source revision, native executable hashes, all input/option and
template hashes, installed JVM jar hashes, compiler versions, complete manifests
and exact build/runtime commands. Do not overwrite historical C++ evidence.

## Subsequent increments

| Stage | Added behavior | Required evidence before widening the claim |
| --- | --- | --- |
| A2: names and scalar API breadth | Kotlin name rules and platform names, escaped/duplicate names, nonempty documentation, static properties/constants, valid overloads and Kotlin/JVM collision validation | Exact live JVM files plus unmodified static integer/boolean/floating-point functional inputs, their handwritten C++ and Kotlin calls; negative overload collisions after widening/erasure |
| A3: value conversions | String/blob, nullable/boxed scalars, aliases, enums, structs and field constructors/defaults, lists/sets/maps, Date/Duration/Locale | Whole smoke comparisons for each added feature and host/NDK build plus boundary/null/collection round trips; preserve actual converter includes and runtime file sets |
| A4: object ownership | Constructors, instance methods/properties, classes/interfaces, nested types, inheritance, wrapper cache/no-cache, equality and type repository | Existing functional object tests, identity/cache/disposal behavior and repeated native/JVM crossings; complete class-cache and descendant conversion coverage |
| A5: callbacks and advanced bindings | Listeners/lambdas/proxies, exceptions, external converters, optimized lists, serialization, async decorators and Kotlin coroutines | Callback return/error/thread paths, ownership and throwable behavior, Android APIs where required, actual coroutine cancellation/result/error tests and dependency/version recording |
| A6: platform semantics and completion | Full Kotlin/JNI two-model filtering, tags/skip/internal visibility/opt-in annotations, auxiliary ownership, options/name-rule files, warnings and build integration | Every smoke scenario classified and compared with the live JVM, coherent functional/namerules suites on native output, Kotlin/NDK/host and available Android execution, independent review and final provenance |

These stages describe increasing accepted surface, not a requirement to postpone
essential shared infrastructure. Implement Kotlin/JNI's distinct filtering and
signature rules before the first dependent feature, even if that moves a piece
of A6 earlier. Each expansion needs its own bounded guards, oracle cases and
updated capability statement. Keep Java source generation deferred until it is
explicitly planned and verified.

### A2a: static primitive overloads

Expand the A1 static function contract to overloads with distinct ordered
parameter descriptors after Kotlin's unsigned widening. Group functions by
their emitted Kotlin name within each class. Only ordered parameter types
distinguish overloads. Keep the class, type, name, annotation and visibility
guards that make the Kotlin, JNI and C++ source models equivalent for this slice.

Derive JNI overload membership from the native model and emit long JNI names
through the original Mustache templates. Verify the empty suffix for the
zero-argument member, unsigned widening and ordered multi-parameter suffixes.
The JVM generator may emit a collision between otherwise distinct LIME types
that map to the same Kotlin type. Confirm that failure with the Kotlin
compiler and reject such inputs before RusCodium writes any output.

Extend the live JVM oracle to compare the full output trees and exercise
overload dispatch through Kotlin and C++ on the host JVM. Verify the exported
symbols when linking for both Android ABIs. The remaining A2 milestones
cover custom and platform names, documentation, static properties, constants
and the unchanged upstream functional fixtures.

### A2b: scalar API documentation and functional tests

Support plain documentation on the static scalar API using the native LIME
comment data and the existing Kotlin and C++ Mustache templates. Compare
class and method prose and structured parameter and return prose with the
live JVM generator. Keep a scope guard for markup, references and platform
directives until their Kotlin formatting and resolution are ported.

Generate the upstream integer, Boolean and floating-point functional inputs
together. Compare the complete MAIN and COMMON trees, compile them with the
upstream handwritten C++, and run the upstream scalar assertions through host
JNI with JUnit. The host harness loads the shared library directly and
adapts the Robolectric setup in temporary copies of the tests. Link the native
output for both Android ABIs at API 24.

For complete Android/Kotlin parity, dynamically inventory the actual smoke and
functional configurations, including options files, shared runtime files,
external support sources and both source sets. Run the existing functional
Kotlin tests rather than replacing them with a smaller invented suite. Retain
all expected strict-validation failures and distinguish upstream failures from
native regressions. Existing Java-test-against-Kotlin and Java-generated-JNI
compatibility modes are separate eventual integration checks, not evidence
provided by A1.

### A2c: static scalar properties and constants

Extend the static class API to scalar properties with default or explicit
getter/setter lists and class constants initialized with primitive literals.
Use the canonical model's accessor functions and constant values with the
unchanged Kotlin, JNI and C++ templates. Match accessor names and scalar
widening, and validate emitted names before generation. Keep the first
property implementation scoped to public, uncached accessors with default
naming rules. Validate any additional accepted literal forms against the JVM.

Compare complete generated trees against Gluecodium 14.3.0. Compile Kotlin
and JNI, execute reads and writes and inspect constants on the host, and link
both Android architectures. Exercise the generated API under the cached
Robolectric runtime. Include mixed-input failures for unsupported declarations
and emitted name collisions.

### A2d: explicit Kotlin names

Accept the upstream name-only `@Kotlin("name")` and
`@Kotlin(Name = "name")` forms on supported classes, static methods,
parameters, property accessors and class constants. Start with ordinary
ASCII Kotlin identifiers and preserve their exact spelling in the emitted
API. Derive Kotlin and JNI names from the canonical model. Continue deriving
C++ names from the LIME declarations.

Validate the emitted Kotlin names, widened overload signatures, accessor
symbols and file paths before writing. Compare full generated trees against
Gluecodium, including file paths after class renames and JNI underscore
escaping. Exercise the renamed API through host JNI and offline Robolectric
and link both Android ABIs. Keep escaped identifiers, name-rule files and
Kotlin attributes beyond naming as later work.

### A2e: Kotlin naming-rule files

Add `--kotlin-name-rules FILE` to `compile-android-kotlin`. Read the upstream
Java properties format and apply the supplied rules over Kotlin defaults.
Reuse the name formatter for the admitted scalar declarations and their
accessors. Explicit Kotlin names take precedence. C++ naming continues to
follow its own rules.

Use effective names consistently for validation, Kotlin and JNI output paths,
overload grouping, and JNI locals. Compare complete trees with upstream
`-kotlinnamerules`, using the project's existing Kotlin rules file and a case
with rule mutations and explicit aliases. Compile and call the renamed API
through host JNI and offline Robolectric, and link both Android ABIs.

### A2f: bounded quoted source identifiers

At the completed A2e baseline `da540c5f6`, admit LIME backticks around source
identifier spellings matching `[A-Za-z][A-Za-z0-9_]*` within the existing
static scalar contract. This includes quoted package components, class and
member names, and parameter names. Keep the existing emitted-name, package,
type, collision and reserved-symbol guards. A quoted source keyword is usable
only when the normal naming rules or an already supported explicit Kotlin
name yield valid Kotlin and C++ identifiers. This slice adds no Kotlin
backtick emission, arbitrary Unicode or punctuation names, C++ name overrides,
new annotation forms, or new accepted type/declaration states.

The upstream Kotlin resolver and original templates emit names directly;
they do not automatically add backticks around Kotlin keywords. The JNI
resolver applies its existing underscore, semicolon, bracket, dollar and
package separator substitutions, and its filename rules do not make arbitrary
source punctuation safe. Reuse those derivations unchanged for admitted names.
The existing C++ graph adapter already consumes unquoted name facts and has
separate support for broader quoted names with explicit C++ aliases; that
broader C++ contract does not widen this Android/Kotlin increment.

Preserve enough lexical provenance to reject every quoted identifier whose
interior falls outside the admitted ASCII spelling. Do not merely remove the
file-level quoted-name guard: `package sample.quoted` and
`package \`sample.quoted\`` currently flatten to the same native package
string, while upstream gives them different output paths. Retain the former
structured package representation and reject the latter quoted component
before output. Keep quoted built-in type references distinct from primitive
types. Also reject quoted annotation names and keys before the adapter:
upstream rejects `@\`Kotlin\`` and `@Kotlin(\`Name\` = "name")`, while the
native parser currently removes those backticks. The retained annotation raw
source is sufficient for that guard within the admitted name-only annotation
forms; a general annotation parser change is unnecessary.

Extend the whole-output live JVM oracle with a fixture containing quoted
ordinary package components, `class`, overloaded static `fun` members renamed
to `do_read`, `null` parameters renamed to `value_arg`, `property`, and `const`.
The independently generated reference has `Class.kt`, the C++ `Class.h`, JNI
`do_1read__I` and `do_1read__J` exports, primitive accessors and a constant.
Compare every MAIN/COMMON path, source set and byte, including accompanying
C++ output and the complete common runtime. Add source/name-rule mutations,
an explicit-name precedence case, and an equivalent ordinary quoted/unquoted
source pair. Continue rendering the unchanged production Mustache templates.

Compile all generated Kotlin and JNI/C++ sources and exercise both overloads,
property reads/writes and the constant through host JNI with `-Xcheck:jni` and
offline Robolectric for both generators. Link the native result for NDK r24
`arm64-v8a` and `x86_64` at API 24 and check the mangled exports. Retain the
original scalar functional tests and all prior oracle cases. Rejections must
leave existing MAIN and COMMON trees untouched, including mixed inputs with
quoted punctuation, dotted package/import components, whitespace, Unicode,
leading underscores, quoted metadata, invalid emitted Kotlin names, C++
keywords, JNI local collisions, widened overload collisions and unsupported
quoted reference types. Complete the existing Rust/Python, template and C++
regression gates and an independent Sol 6.1 xhigh review before marking A2f
complete. General escaped output and duplicate type disambiguation remain
future A2 work.

### A2g: structured static scalar property documentation

At the completed A2f baseline `583fe30c4`, extend documentation only on the
already supported public, uncached static scalar properties. Admit the
property-level `@value`, `@description`, `@get` and `@set` blocks, with a
nonempty `@value` required whenever any structured property block is present.
Each allowed tag may occur once, has no bracketed argument, begins a comment
line and carries nonempty plain prose on that line. Continuation lines use the
existing plain-documentation whitespace, spacing and markup restrictions.
Do not combine leading property prose with structured blocks. Retain the
existing ordinary property and attached accessor prose forms.

Reject `@set` on a read-only property and an accessor documented both by its
property-level block and its own attached prose. Reject unknown, repeated,
empty or parameterized block tags and structured blocks on attached accessor
comments. Preserve the existing rejection of Markdown, references, platform
directives, suppression, unsafe delimiters and unsupported whitespace across
every admitted block. Keep all existing class, method, parameter, return and
constant documentation rules and all scalar, declaration, naming, annotation
and collision guards. Valid upstream forms outside this bounded contract
remain unsupported diagnostics before any output write.

Reuse the canonical adapter's property comment projection: `@value` supplies
the getter return and setter parameter comments, `@get` and `@set` supply the
accessor descriptions, and `@description` remains the property's additional
description. Render the original Kotlin, JNI and C++ Mustache files unchanged.
The upstream static Kotlin template renders accessor functions: it includes
value and accessor text, including an empty description line when only value
text exists, but omits the additional `@description`. The C++ accessor comments
include that additional description. Preserve these independently observed
upstream behaviors instead of changing templates or synthesizing Kotlin prose.

Extend the whole-output live JVM oracle with default-accessor mutable
properties, explicit getter/setter lists, read-only properties, integer and
Boolean values, property-level accessor blocks, and attached accessor prose.
Include `@value` alone and `@value` with only `@description`, multiline and
block comments, LF/CRLF equivalents, explicit Kotlin accessor aliases and a
custom parameter naming rule so setter `@param` uses the actual emitted name.
Mutate value, accessor and additional-description text independently and assert
the matching Kotlin/C++ changes or upstream omissions. Compare every MAIN and
COMMON path, source set and byte, including accompanying C++ and the complete
common runtime; expected files remain verifier inputs only.

Compile every generated Kotlin and JNI/C++ source. Execute property reads and
writes through host JNI with `-Xcheck:jni` and offline Robolectric for both
generators; link the native result for NDK r24 `arm64-v8a` and `x86_64` at API
24 and check the accessor exports. Retain the original scalar functional suite
and all prior oracle cases. Add mixed-input no-write rejections for every new
documentation guard and retain all earlier negative cases. Pass the existing
Rust/Python, template and C++ regression gates and an independent Sol 6.1 xhigh
review, then record fresh A2g evidence and the tested capability statement.
Commit this plan and the unchecked task list before implementation.

### A2h: bounded platform-specific scalar API documentation

At the completed A2g baseline `446c15ce7`, admit inline platform selection in
the existing plain scalar API documentation and structured property blocks.
Support exactly the case-sensitive labels `Cpp`, `Kotlin`, `Java`, `Swift`
and `Dart`, using `{@Kotlin Kotlin text}` or a shared list such as
`{@Cpp @Kotlin Shared text}`. Each inline body must contain nonempty plain
prose on the same line as its opening and closing delimiters. A shared list
contains distinct labels separated by one ASCII space. The space after the
final label is the delimiter, and subsequent spaces are part of the prose.
Repeated inline sections are
allowed, including adjacent sections and sections mixed with untagged
prose. Preserve multiline and block source comments and LF/CRLF equivalents;
multiline inline sections remain deferred.

Apply the extension to class and constant prose, static method descriptions,
structured and attached parameter/return prose, ordinary property and attached
accessor prose, and A2g's `@value`, `@description`, `@get` and `@set` blocks.
Keep the existing allowed block locations, required property `@value`,
nonempty source bodies, duplicate-documentation rules and read-only setter
guard. An otherwise nonempty source description may select no text for either
or both generated targets. Documentation owned by a nonselected platform is
valid within this bounded syntax; it must not be copied into Kotlin or C++.
Java and Swift/Dart labels select prose only and add no corresponding backend.

Inspect the retained source before adapter projection. Reject unknown or
wrong-case labels, duplicate labels within one inline list, empty inline
bodies, nested or unterminated inline tags, escapes, placeholders, suppression,
and block directives outside the existing contract. Keep Markdown, references,
unsafe comment delimiters and unsupported control/whitespace characters
rejected even inside a section ignored by Kotlin and C++. Apply the existing
plain-prose character restrictions to every section's text, then validate the
assembled Kotlin and C++ projections with the existing paragraph, spacing,
indentation and list guards. Removing platform branches can create a Markdown
or whitespace form absent from an individual section; reject those cases
before any output write. Retain all declaration, scalar, naming, annotation,
signature and collision guards.

Reuse the canonical adapter's ordered tagged comment sections and the existing
native `selected_for` behavior: concatenate untagged and exactly matching
platform sections in source order, preserving their internal whitespace, then
trim the result as upstream `LimeComment.getFor` does. Render the original
Kotlin, JNI and C++ Mustache templates unchanged. Target selection controls
`hasAnyComment`; entirely nonselected class, method, property or constant
documentation emits no target comment. When another method description or
parameter/return remains visible, preserve the original templates' empty
description line and bare `@param`/`@return` lines for nonselected child prose.
Preserve the static Kotlin omission of a property's additional `@description`
and its inclusion in the C++ accessors, selecting each target independently.

Extend the whole-output live JVM oracle with every canonical single label,
shared lists, adjacent and repeated sections, mixed common and target prose,
and entirely Cpp-only, Kotlin-only or other-platform-only descriptions. Cover
class and constant comments, methods and overloads, structured and attached
parameter/return prose, properties with default/explicit/read-only accessors,
A2g's value/additional/accessor blocks, explicit Kotlin aliases and a setter
parameter naming rule. Include multiline comments, block comments, LF/CRLF
equivalence and empty target projections with visible sibling documentation.
Mutate Kotlin-only, Cpp-only and ignored-platform text independently and assert
the exact changed or unchanged trees, including expected upstream omissions.
Compare every MAIN and COMMON path, source set and byte, including accompanying
C++ and the complete common runtime; expected files remain verifier inputs.

Compile every generated Kotlin and JNI/C++ source. Execute the documented
static API through host JNI with `-Xcheck:jni` and offline Robolectric for
both generators, then link the native result for NDK r24 `arm64-v8a` and
`x86_64` at API 24 with checked JNI exports. Retain the original scalar
functional suite and all previous positive cases. Add mixed-input no-write
failures for the new syntax guards, forbidden prose in ignored branches and
unsupported projections created by concatenation; retain earlier failures,
updating only cases deliberately admitted by A2h. Pass the existing formatting,
offline all-target Clippy, Rust/Python tests, release build, live template and
C++ regression gates and an independent Sol 6.1 xhigh review. Record fresh A2h
evidence and update the tested capability statement before claiming completion.
Commit this plan and the unchecked task list before Terra 6.1 xhigh
implementation. Markdown/reference formatting, general platform documentation
and non-documentation platform semantics remain separate increments.

### A2i: bounded inline Markdown in scalar API documentation

At the completed A2h baseline `efdca86b8`, admit a bounded subset of inline
Markdown in the existing scalar API documentation: emphasis spelled `*text*`
or `_text_`, strong emphasis spelled `**text**` or `__text__`, and code spans
spelled with one opening and one closing backtick. Each span must be complete
on one source line and wholly contained in one common or platform-selected
comment section. Emphasis bodies contain nonempty plain prose with no leading
or trailing ASCII space and no emphasis or code delimiters. Code bodies contain
at least one non-space character, may include ASCII spaces and literal `*` or
`_`, and contain no backticks. Preserve all code-payload spaces and the user's
choice of delimiter; do not normalize underscores into asterisks or trim code
payloads. Multiple spans may occur in prose, separated by prose or spaces.

Use explicit prose boundaries rather than a general CommonMark delimiter
algorithm. An opening delimiter begins a line or follows an ASCII space or
ASCII punctuation other than `*`, `_` or backtick; a closing delimiter ends a
line or precedes the same boundary characters. Earlier forbidden prose
characters other than the admitted span markers remain forbidden at boundaries
and in every payload. Reject
intraword delimiter forms, touching span delimiters, unmatched or empty spans,
delimiter runs longer than two asterisks/underscores outside code, nested or
mixed emphasis, code nested in emphasis, multiline spans and multiple-backtick
code. These valid upstream forms remain unsupported in this increment. A bare asterisk,
underscore or backtick outside an admitted span remains unsupported.

Apply the extension to class and constant prose, static method descriptions,
structured and attached parameter/return prose, ordinary property and attached
accessor prose, and A2g's `@value`, `@description`, `@get` and `@set` blocks.
Retain the existing locations, nonempty source body and required value rules,
duplicate-documentation and read-only setter guards. Keep A2h's exact labels,
same-line platform syntax, ordered selection and empty target projections.
Inspect every retained common and platform section, including ignored Java,
Swift and Dart sections, before adapter projection can discard source text.
Then validate each of the five assembled platform projections with the same
span grammar and existing paragraph, spacing, indentation and list guards.
Removing branches must not create touching delimiters, intraword spans,
unbalanced markup or a block construct. Spans split across section boundaries
remain unsupported even when a particular final projection would be valid.

Continue rejecting Markdown links and references, including `[Type]`, inline
and reference links, images and autolinks; HTML, entities, headings, lists,
quotes, tables, thematic breaks, fenced/indented code and general escaping;
placeholders, suppression, unsafe comment delimiters and unsupported controls
or whitespace. The inline code scope does not relax these restrictions.
Preserve all existing scalar, declaration, naming, annotation, signature and
collision guards and fail before any output write for unsupported input.

Render the original Kotlin, JNI and C++ Mustache templates unchanged. Upstream
Kotlin and C++ use the same default Flexmark 0.64.8 formatter for this admitted
markup. Live probes preserve the exact single/double emphasis delimiters,
single-backtick spelling and code-payload spaces, while removing paragraph
continuation indentation. Keep the existing Kotlin native rendering path if
these measured semantics suffice; add only native normalization required by
fresh parity evidence. Reuse the established C++ native comment renderer and
guard its wider supported behavior against regressions. Preserve target
comment presence, empty description and bare parameter/return lines, and the
static Kotlin omission/C++ inclusion of property `@description` independently
of its formatting.

Extend the whole-output live JVM oracle with every admitted delimiter form,
multiple separated spans, punctuation boundaries, literal code asterisks and
underscores, code-payload spacing and `null`, paragraph continuation,
multiline/block source comments and LF/CRLF equivalents. Cover each existing
documentation location and structured property block, all accessor forms,
explicit Kotlin aliases and setter naming rules. Combine spans with every A2h
label/shared list, repeated sections, common prose, target-only and ignored-only
comments, and empty target projections with visible sibling prose. Mutate
formatted Kotlin-only, Cpp-only and ignored-platform payloads independently
and assert exact changed or unchanged trees and upstream omissions. Compare
every MAIN and COMMON path, source set and byte, including accompanying C++ and
the complete common runtime; expected files remain verifier inputs only.

Compile every generated Kotlin and JNI/C++ source. Exercise the documented
static API through host JNI with `-Xcheck:jni` and offline Robolectric for both
generators, then link native output for NDK r24 `arm64-v8a` and `x86_64` at API
24 with checked exports. Retain the original scalar functional suite and all
prior positives. Add mixed-input no-write failures for each new span guard,
invalid ignored-platform payloads and invalid projections created by A2h
concatenation, and retain prior negatives except exact forms admitted here.
Pass formatting, offline all-target Clippy, Rust/Python tests, release build,
live template and retained C++ regression gates and an independent Sol 6.1
xhigh review. Record fresh A2i evidence and update the tested capability
statement before claiming completion. Commit this plan and the unchecked task
list before Terra 6.1 xhigh implementation; broader Markdown and reference
formatting remain separate increments.

Duplicate type disambiguation remains deferred. Upstream
`KotlinNameResolver.buildDuplicateNames()` groups emitted nested type names
across packages, and its results qualify non-basic type references and suppress
their imports. The current top-level static scalar API reaches neither path;
duplicate simple class names in distinct packages do not themselves need
qualification. Implement and verify the actual disambiguation with the first
accepted named type references in A3/A4, retaining current emitted-path and
same-package collision guards in the meantime.

### A3a: non-null String static method conversions

At the verified A2i baseline `6327fa771`, add non-null built-in `String` to
parameters and results of the existing non-throwing static methods. Permit
String-only signatures, zero-argument String results, multiple Strings and
ordered mixtures of String and the admitted primitive scalars, including
String parameters on `Void` methods. Preserve all earlier scalar methods,
properties and constants. String properties and constants remain unsupported;
make the type guard depend on declaration position so this expansion cannot
admit them accidentally. Nullable String, blobs, type aliases, named values,
collections, constructors, instance APIs, external converters and additional
annotations, including `@Cpp(Ref)`, remain deferred. Existing explicit Kotlin
name aliases, Kotlin naming rules, bounded quoted source names and the A2g–A2i
documentation grammar continue to apply to the admitted methods and their
parameters. This slice begins A3 without claiming completion of A2 or general
value conversion parity.

Render the original production Kotlin, JNI and C++ Mustache templates without
edits. Derive String as Kotlin `String`, JNI `jstring`, JVM descriptor
`Ljava/lang/String;` and the established C++ `::std::string`. Replace the
scalar-only constant result for `isJniPrimitive` with the actual non-null
numeric/Boolean/`Void` test used upstream; String must take the reference
conversion branch. Keep the shared descriptor derivation consistent between
scope validation, overloaded-member grouping and rendering. Compare and run
overloads distinguished by String versus a primitive, empty and multi-argument
suffixes, argument ordering and explicit Kotlin names containing underscores.
The original mangling rules must produce the String overload suffix
`Ljava_lang_String_2`. Keep the prior widened-scalar, emitted-name, Kotlin/JVM,
C++ signature and output-path collision guards, including collisions that mix
String and scalar parameters. Type aliases remain rejected even though
name-only Kotlin aliases are supported.

The reached JNI ownership path already exists in
`jni/Implementation.mustache`: wrap an incoming `jstring` with
`make_non_releasing_ref`, call `convert_from_jni` with
`TypeId<::std::string>{}`, then return the converted local reference using
`convert_to_jni(...).release()`. Do not replace these calls with an identity
cast or a new hand-written converter. String conversion is supplied by the
unconditionally emitted COMMON `JniCppConversionUtils.h/.cpp`; the normal
`ArrayConversionUtils.h` include exposes its declarations. Preserve the full
existing MAIN/COMMON inventories and all runtime translation units rather than
adding a fixture-specific helper or omitting runtime sources that the new API
does not call. Ordinary String adds neither a separate conversion file nor a
named-type import/disambiguation requirement.

Validate generated JNI parameter declarations in order. An earlier parameter
whose effective Kotlin name is `string` emits a variable named `jstring` and
can hide the JNI typedef needed by a later String parameter. Reject that
compile-breaking case before writing, including when an explicit Kotlin name
or naming rule creates it. Confirm the failure on unchanged JVM output with
the C++ compiler. Keep ordinary uses of `string` accepted where no later
String declaration is hidden, and retain every existing parameter/local name
guard. Check any other newly reached collision against real generated sources
before extending a reserved-name rule.

Preserve the upstream encoding behavior. `JniCppConversionUtils.cpp` obtains
incoming bytes with `GetStringUTFChars`, releases them with
`ReleaseStringUTFChars`, and creates the result with
`NewStringUTF(nvalue.c_str())`. These are JNI modified UTF-8 operations, not a
new ordinary UTF-8 contract. Exercise empty and ASCII strings, non-ASCII BMP
characters, embedded JVM U+0000 and supplementary characters, plus
concatenation and repeated calls under `-Xcheck:jni`. Inspect native byte
counts or byte values independently of a simple echo: U+0000 occupies two
bytes, U+03BB occupies two, and a supplementary character occupies six through
its UTF-16 surrogate pair. Return independently constructed valid modified
UTF-8 from C++ and compare the resulting JVM UTF-16 content for both generators.
Record any observed platform limits without changing the production runtime.
Do not claim conversion of arbitrary native bytes, standard four-byte UTF-8
supplementary sequences, malformed encodings or nullable values from these
checks. The C-string terminator used by `NewStringUTF` also remains upstream
behavior rather than an invented binary-string guarantee.

Extend the live JVM oracle with the unchanged upstream
`StaticStringMethods.lime` and its handwritten C++ alongside the three retained
scalar functional inputs. Compare every MAIN/COMMON path, actual source set
and exact byte, including accompanying C++ and all common runtime files. The
upstream `StaticStringMethodsTest.kt` has four in-scope tests and a fifth
`stringRef()` test that depends on the deferred `CppRefReturnType` model,
`@Cpp(Ref)`, a String property and a struct. Run a documented temporary
projection that removes only that fifth test, preserving the four admitted
test bodies, imports and assertions. Use the existing temporary host setup
adaptation and offline Robolectric application setup. Keep upstream sources
unchanged; do not supply a stub for the deferred API or call the projection the
complete original String suite. Together with the original 37 scalar tests,
this combined model must pass 41 host JUnit and offline Robolectric tests for
each generator. Retain the deferred test explicitly for later parity work.

Add a separate bounded String probe and shared Kotlin/C++ consumer for the
encoding checks, String/scalar overload dispatch, String `Void` side effects,
argument order, explicit Kotlin aliases and existing scalar properties and
constants in the same model. Compare default and custom package/namespace
options, a naming-rule case, and independent source mutations of a String
type, declaration/parameter name and alias. Check exact changed and unchanged
trees against fresh JVM generation; verifier expectations must never feed the
native generation path. Exercise a String generation case from a different
working directory with an empty `PATH` so the new conversion path retains the
Java-free compiler contract.

Compile every emitted Kotlin source and every generated JNI/C++ implementation
for both generators. Run the combined functional tests and the probe through
host JNI and offline Robolectric with `-Xcheck:jni`. Link complete native
output with undefined symbols forbidden using NDK r24 at API 24 for
`arm64-v8a` and `x86_64`; verify architecture and the String/overload JNI
exports. Keep host execution, Android native links and actual Android device
execution labeled separately. The current environment still provides no new
device-execution evidence.

Add mixed-input no-write failures for nullable String parameters and returns,
String properties/constants, blobs/collections/type aliases, unsupported
String annotations and newly reached signature/name collisions. Retain every
earlier negative except the exact non-null method-String cases admitted here.
Pass formatting, offline all-target Clippy, Rust/Python tests, release build,
live template identity and retained C++ comparison gates. Obtain independent
Sol 6.1 xhigh review, resolve material findings and record fresh A3a provenance
and evidence before updating the tested capability claim. Commit this plan and
the unchecked A3a task list before Terra 6.1 xhigh implementation; commit
implementation and verification separately and update the stacked PR for
`ruscodium/android-kotlin` after the requested review.

### A3b: non-null Blob static method conversions

At the verified A3a baseline `0a4ed6b73`, add non-null built-in `Blob` to
parameters and results of the existing non-throwing static methods. Permit
Blob-only signatures, zero-argument Blob results, multiple Blobs and ordered
mixtures with the admitted scalars and String, including Blob parameters on
`Void` methods. Preserve all earlier methods, scalar properties/constants,
explicit Kotlin names, naming rules, bounded quoted identifiers and admitted
documentation. Blob properties/constants remain unsupported; keep the type
guard dependent on declaration position. Nullable Blob, type aliases,
structs/named values, collections, constructors, instance APIs, external
conversion and additional annotations remain deferred. This slice does not
complete A3 or general value conversion parity.

Render the original production Kotlin, JNI and C++ Mustache templates without
edits. Derive Blob as Kotlin `ByteArray`, JNI `jbyteArray`, JVM descriptor
`[B` and the established C++
`::std::shared_ptr< ::std::vector< uint8_t > >`. Blob takes the existing
non-primitive JNI conversion branch. Extend the shared descriptor derivation
used by validation, overload grouping and rendering; preserve every widened
scalar, emitted-name, Kotlin/JVM, C++ signature and output-path collision
guard. Compare and run overloads distinguished by Blob, String and scalars,
including empty suffixes, argument ordering, repeated Blobs and effective
Kotlin names containing underscores. JNI mangling must encode the Blob
descriptor as `_3B`; inspect actual JVM `[B` descriptors and exported JNI
names, rather than relying only on matching generated text.

Use the ownership path already present in `jni/Implementation.mustache`:
wrap incoming `jbyteArray` values with `make_non_releasing_ref`, invoke
`convert_from_jni` with the native Blob `TypeId`, and return the converted
local reference using `convert_to_jni(...).release()`. The unconditionally
emitted COMMON `JniCppConversionUtils.h/.cpp` supplies the converter through
the normal `ArrayConversionUtils.h` include. Blob adds no separate conversion
file or named-type import. Preserve all MAIN/COMMON files, converter includes
and generated runtime translation units; do not introduce a fixture-specific
converter or runtime replacement.

Preserve the actual byte-copy contract of that runtime. Incoming conversion
uses `GetArrayLength`, allocates an owned `shared_ptr<vector<uint8_t>>`, and
copies with `GetByteArrayRegion`. Outgoing conversion allocates a new
`NewByteArray` and copies with `SetByteArrayRegion`. It does not pin or retain
JVM array storage. A null native shared pointer returns an empty non-null
array through `NewByteArray(0)`; preserve and verify that upstream behavior
without expanding the accepted LIME surface to nullable Blob. Exercise empty,
all 256 byte patterns, signed Kotlin Byte boundaries, the upstream 100,000-byte
case, independently constructed native bytes and repeated calls under
`-Xcheck:jni`. Prove copy independence in both directions: mutate native input
storage without changing the caller's array, retain it beyond the JNI call
while mutating the caller's array, and mutate a returned array without
changing retained native storage or later returned arrays. Check that results
are separate JVM arrays even when C++ returns the same shared pointer. Keep
the original runtime's allocation/error/size behavior; these checks do not
claim support for arrays beyond JVM/JNI limits or nullable Kotlin arguments.

Validate generated JNI parameter declarations in order. An earlier effective
Kotlin parameter name `byteArray` emits a variable named `jbyteArray`, which
can hide the typedef required by a later Blob parameter. Reproduce the C++
failure with unchanged live JVM output, then reject it before writes for
default names, explicit aliases and naming rules. Retain harmless uses of
`byteArray` when they hide no later Blob declaration, the corresponding
String ordering guard, and all existing JNI parameter/local-name guards.

Also guard package-local Kotlin type shadowing before output. A generated
class whose effective name is `ByteArray` in a package containing admitted
Blob parameters/results can bind the unqualified generated `ByteArray` type
to that class, changing JVM signatures away from `[B`. Determine affected
packages across the complete input model using emitted package names,
including underscore normalization, and effective class names from explicit
aliases or naming rules. Reproduce the upstream signature mismatch with
compiled Kotlin and `javap`, and reject the conflict even when the class and
Blob method appear in separate input files. Keep `ByteArray` class names
accepted in packages without Blob method types. Do not solve this bounded
case by editing templates, globally reserving the name or claiming general
named-type disambiguation.

Extend the existing combined `static_functional` live JVM oracle with the
upstream `StaticByteArrayMethods` API. Its source contains the deferred nested
`StructWithBlob` and `reverseBlobInStruct`, and its Kotlin suite contains two
tests for that struct. Make documented temporary projections of the LIME,
handwritten C++ and Kotlin test that remove only those declarations,
definitions and two tests. Preserve the four admitted Blob methods, their
documentation and all four remaining Kotlin test bodies, imports and
assertions. Keep the upstream files unchanged, hash the originals and
projections, use the same projections for both generators, and retain the
struct cases explicitly for later parity work. Do not stub the deferred API
or describe this as the complete original Blob suite. With the original 37
scalar tests and four retained String tests, the combined model must pass
45 host JUnit and offline Robolectric tests per generator through the existing
temporary host/application setup adaptations.

Add a separate bounded Blob probe and shared Kotlin/C++ consumer covering the
copy/lifetime behavior, exact byte patterns, native empty/null-pointer
results, mixed Blob/String/scalar overload dispatch, multiple ordered Blob
arguments, Blob `Void` side effects, aliases and retained scalar
properties/constants. Compare every MAIN/COMMON path, actual source set and
exact byte with fresh JVM generation, including accompanying C++ and all
common runtime files. Cover default/custom package and namespace options,
explicit names and naming rules, plus independent Blob type,
declaration/parameter-name and alias mutations with matching changed and
unchanged trees. Expected files and manifests must never feed generation.
Run a Blob case from another working directory with an empty `PATH` to retain
the Java-free compiler contract.

Compile every emitted Kotlin source and every generated JNI/C++ implementation
for both generators. Run combined functional and probe consumers through host
JNI and offline Robolectric with `-Xcheck:jni`. Link complete native output
with undefined symbols forbidden using NDK r24 at API 24 for `arm64-v8a` and
`x86_64`; verify architecture and Blob/ordered-overload exports. Keep host
execution, Android native links and actual device execution labeled
separately. This slice supplies no new device-execution evidence.

Add mixed-input no-write failures for nullable Blob parameters/results, Blob
properties/constants, Blob aliases/structs/collections, unsupported
annotations, ordered `jbyteArray` shadowing and package-local `ByteArray`
shadowing. Retain earlier negatives except the exact non-null method-Blob
cases admitted here, including String-property/constant and nullable-String
failures. Pass formatting, offline all-target Clippy, Rust/Python tests,
release build, live template identity and retained C++ comparison gates.
Obtain independent Sol 6.1 xhigh review, resolve material findings and record
fresh A3b provenance and evidence before updating the tested capability claim.
Commit this Sol 6.1 max plan and the unchecked A3b task list before Terra 6.1
xhigh implementation. Commit implementation and verification separately, then
update stacked PR #15 for `ruscodium/android-kotlin` after the requested
review. All committed changes and evidence remain under `ruscodium/`.

### A3c nullable built-in static method conversions

At the verified A3b baseline `49afbefa6`, admit nullable forms of all 13
currently supported built-in value types on the existing non-throwing static
method parameters and results. Cover Byte, UByte, Short, UShort, Int, UInt,
Long, ULong, Boolean, Float, Double, String and Blob together. Permit
zero-argument nullable results, multiple nullable arguments, mixtures with
their non-null forms and earlier admitted types, and nullable parameters on
`Void` methods. Preserve the existing scalar properties/constants, explicit
Kotlin names, naming rules, bounded quoted identifiers and documentation.
Keep nullable properties/constants, `Void?`, parameter defaults, type aliases,
named types, collections, constructors, instance APIs, external converters and
additional annotations unsupported. This increment leaves broader A3 parity
open.

Use the canonical native `TypeRef.nullable` and graph
`LimeBasicTypeRef.isNullable` facts throughout validation and rendering. Keep
the underlying `LimeBasicType` unchanged. Kotlin type references append `?`,
JNI nullable scalar references become `jobject`, and the existing C++ resolver
supplies the configured internal `optional<T>` spelling and includes. A
`LimeReturnType` delegates to its type reference. Preserve the upstream rule
that only a non-null `Void` result is void. Reject `Void?` before output even
though live JVM generation accepts it and emits C++ `optional<void>` that
fails compilation. Render the original production Kotlin, JNI and C++
Mustache templates without edits. The reference rules are in
[KotlinNameResolver](../gluecodium/src/main/java/com/here/gluecodium/generator/kotlin/KotlinNameResolver.kt),
[JniNameResolver](../gluecodium/src/main/java/com/here/gluecodium/generator/jni/JniNameResolver.kt)
and [LimeReturnType](../lime-runtime/src/main/java/com/here/gluecodium/model/lime/LimeReturnType.kt).

| Nullable LIME type | Kotlin type | JNI type | JVM descriptor |
| --- | --- | --- | --- |
| `Byte?` | `Byte?` | `jobject` | `Ljava/lang/Byte;` |
| `UByte?`, `Short?` | `Short?` | `jobject` | `Ljava/lang/Short;` |
| `UShort?`, `Int?` | `Int?` | `jobject` | `Ljava/lang/Integer;` |
| `UInt?`, `Long?`, `ULong?` | `Long?` | `jobject` | `Ljava/lang/Long;` |
| `Boolean?` | `Boolean?` | `jobject` | `Ljava/lang/Boolean;` |
| `Float?` | `Float?` | `jobject` | `Ljava/lang/Float;` |
| `Double?` | `Double?` | `jobject` | `Ljava/lang/Double;` |
| `String?` | `String?` | `jstring` | `Ljava/lang/String;` |
| `Blob?` | `ByteArray?` | `jbyteArray` | `[B` |

Derive descriptors with nullability once and share that derivation between
scope validation, JNI signatures and overload rendering. Include nullability
in the C++ parameter signature key so valid scalar/non-null and nullable
overloads remain distinct. Verify actual Kotlin descriptors and exported JNI
names for these pairs, zero-argument overload suffixes and ordered mixtures.
For example `Int` and `Int?` permit distinct `I` and
`Ljava/lang/Integer;` suffixes, with the latter mangled to
`Ljava_lang_Integer_2`. Exercise dispatch with explicitly typed nullable
locals and typed non-null values. Preserve collision rejection after unsigned
widening, including `UByte?` versus `Short?`, `UShort?` versus `Int?` and the
nullable Long group. Reject return-only differences and reference-nullability
overloads such as `String` versus `String?` or `Blob` versus `Blob?`, whose
JVM descriptors are identical. For the widened nullable and reference
nullability cases, the unchanged JVM generator emits duplicate JNI symbols
and the Kotlin compiler confirms the clashes. Keep the existing
effective-name, C++, JNI symbol and output-path guards.

Keep the existing ordered JNI typedef check using each parameter's actual
nullable JNI type. Live JVM output with an earlier effective Kotlin name
`object` hides the `jobject` typedef required by a later boxed scalar
parameter, but `object` is already a rejected Kotlin hard keyword for default
names, explicit aliases and naming rules. Preserve that existing rejection
without inventing a new admission or diagnostic requirement. The C++
reverse-order and same-parameter cases establish the typedef's lexical
behavior without making `object` a supported Kotlin identifier. Exercise
the corresponding supported positive and negative order cases with
`string` and `byteArray` when the later parameter is nullable String or Blob.
Retain all parameter/local name guards and the package-local `ByteArray`
shadow guard across separate inputs, including packages normalized from
underscores and class aliases or rules. Nullable Blob uses the same
unqualified Kotlin `ByteArray` spelling and needs the same package analysis.

Nullable values take the existing non-primitive JNI conversion branch.
Incoming references use `make_non_releasing_ref` and `convert_from_jni` with
the native optional `TypeId`. Results use `convert_to_jni(...).release()`.
The already emitted COMMON `BoxingConversionUtils.h/.cpp` handles the eleven
scalar mappings. Its nullable conversion returns an absent optional for a
null JVM reference, otherwise calls the wrapper's primitive-value method.
An absent native optional returns a null reference and a present optional
boxes its value with the existing unsigned widening. String and Blob use the
optional overloads in the already emitted `JniCppConversionUtils.h/.cpp`.
The normal `ArrayConversionUtils.h` include exposes all these converters.
Preserve the complete MAIN/COMMON inventories, converter includes, optional
headers and every runtime translation unit. Add no nullable-specific
conversion file or handwritten runtime replacement.

The live planning probe compiled every generated Kotlin and C++/JNI/runtime
source and executed null and present round trips for all 13 types with the
unchanged JVM output. It also exposed an upstream CheckJNI limitation on
present boxed scalar arguments. `convert_optional_from_jni` invokes
`call_java_method`, which performs `Call<Type>Method` without checking for a
pending exception before later JNI work. OpenJDK 17 with `-Xcheck:jni` reports
`JNI call made without checking exceptions when required to from
Call<Type>MethodV`. The result assertions still pass. Isolated null-only
scalar calls and nullable String/Blob calls produced no such warnings.
Preserve and document this runtime behavior while porting the unchanged
templates. Capture full runtime logs and derive a bounded warning fingerprint
from clean live reference runs, including the warning kind, responsible
generated method and occurrence count. Compare native runs against that
baseline and fail for unexpected warnings, fatal JNI diagnostics, failed assertions or nonzero
exits. Do not suppress `-Xcheck:jni`, alter the runtime or describe this
slice as warning-free JNI. Source provenance and both generators' logs must
make the limitation reviewable. The relevant runtime paths are in
[BoxingConversionUtilsImplementation.mustache](../gluecodium/src/main/resources/templates/jni/utils/BoxingConversionUtilsImplementation.mustache)
and [JniCallJavaMethodHeader.mustache](../gluecodium/src/main/resources/templates/jni/utils/JniCallJavaMethodHeader.mustache).

Use one bounded nullable probe and shared Kotlin/C++ consumer covering every
scalar mapping with null, present zero, signed boundaries, widened unsigned
maxima and the `ULong`/signed Long bit representation. Cover both Boolean
values, ordinary floating values, infinities, NaN and signed zero using
appropriate value/bit assertions. Prove that present zero and false remain
engaged optionals. Include independently constructed native present and
absent results, multiple ordered nullable arguments, nullable/non-null scalar
overloads, mixed String/Blob/scalar signatures and observable `Void` side
effects. Exercise repeated crossings without depending on boxed-object
identity or adding range checks absent from upstream.

For nullable String, distinguish null from a present empty string in both
directions and retain the established JNI modified UTF-8 checks for embedded
U+0000, BMP and supplementary characters. For nullable Blob, distinguish an
absent optional returning null, a present empty vector returning a non-null
empty array, and a present optional containing a null native shared pointer
also returning a non-null empty array through the existing Blob converter.
Verify that incoming null becomes an absent optional and incoming empty
arrays become present storage. Retain the byte-pattern and copy/lifetime
checks for present values. These checks add no arbitrary native-string
encoding, allocation-failure, exception-propagation or oversized-array
guarantees.

Add the existing `BlobNulls` API to the combined `static_functional` model
through documented temporary projections of `Blobs.lime`, `Blobs.cpp` and
`BlobsTest.kt`. Retain its exact two static declarations, C++ definitions and
the original `blobNullsBreakingNull` and `blobNullsValidNull` test bodies,
imports and assertions. Remove only the unrelated ArraysByteBuffer and
BlobDefaults portions and their dependencies from this projection. Hash
originals and projections and use identical projected sources for both
generators. Preserve upstream files and keep their deferred struct,
collection, exception and instance tests explicitly recorded. Together with
the 45 retained scalar/String/Blob tests, require 47 host JUnit and offline
Robolectric tests per generator, plus the new nullable probe and every
earlier consumer. `NullableTest.kt` still depends on instance and struct APIs
and remains deferred. Do not relabel an invented static version as the
original nullable suite.

Compare every MAIN/COMMON relative path, actual source set and exact byte
against fresh independent JVM processes, including accompanying C++ and the
full common runtime. Cover default/custom packages and namespaces, explicit
aliases, naming rules, quoted identifiers and admitted documentation in the
nullable probe. Mutate nullability, underlying type, declaration/parameter
name and alias independently and verify the corresponding changed and
unchanged trees. Expected files and manifests must never feed generation.
Run a nullable case from another working directory with an empty `PATH`.
The native compiler retains its Java-free generation contract even though
its emitted JNI runtime is executed by a JVM consumer during verification.

Compile all emitted Kotlin and every generated C++/JNI implementation for
both generators. Run the combined functional model and nullable consumer
under host JNI and offline Robolectric with `-Xcheck:jni`, recording the
reference warning limitation above. Link the complete native output with
undefined symbols forbidden using NDK r24 at API 24 for `arm64-v8a` and
`x86_64`. Verify architecture and nullable/ordered-overload JNI exports.
Keep host execution, Android native links and actual device execution
separate. This increment provides no new device-execution evidence.

Add mixed-input no-write failures for nullable properties/constants,
`Void?`, nullable aliases/named types/collections and Date/Duration/Locale,
unsupported annotations/defaults, widened or reference-nullability
collisions, rejected `object` names, ordered JNI typedef shadowing and
nullable ByteArray package shadowing. Retain every earlier negative except
the exact nullable method types admitted here. Pass formatting, offline all-target Clippy,
Rust/Python tests, release build, live template identity and retained C++
comparison gates. Obtain independent Sol 6.1 xhigh review, resolve material
findings and record fresh A3c provenance and evidence before updating tested
capability claims. Commit this Sol 6.1 max plan and the unchecked A3c task
list before Terra 6.1 xhigh implementation. Commit implementation and
verification separately, then update stacked PR #15 after the requested
review. All committed changes and evidence remain under `ruscodium/`.

### A3d: built-in static property conversions

At the verified A3c baseline `ca7df55f8`, extend the existing public, uncached
static properties to non-null String/Blob and nullable forms of all thirteen
supported built-in value types. Cover default mutable accessors, explicit
`{ get set }` and read-only `{ get }` properties, including property-only
classes. Preserve earlier scalar properties, constants, static methods,
effective Kotlin names, naming rules, quoted identifiers and admitted
documentation. Keep constants restricted to their existing non-null scalar
literal contract; nullable, String and Blob constants remain unsupported.
Also retain guards for cached/instance/throwing accessors, property defaults,
`Void`/`Void?`, aliases, named types, collections, Date/Duration/Locale and
additional annotations. This is a bounded property increment, not full A3.

The source paths are already shared: the native adapter builds a getter
return and setter `value` parameter from the property's type reference;
`KotlinStaticProperty` emits external accessor functions, and JNI's
`jniPropertyHeader`/`jniPropertyImpl` use the same conversion bodies as
methods. `NameRules.getGetterName` tests the underlying Boolean type even
when nullable, so `Boolean?` retains the Boolean getter prefix. A live
Gluecodium 14.3.0 planning probe generated mutable/read-only nullable
properties for every supported type and compiled all emitted Kotlin with
Kotlin 1.9.23. Host JNI and Android linking remain implementation gates.

Separate property type admission from constant admission in
`android_kotlin::validate_type`; do not broadly relax `ScalarValue` and
thereby accept new constant forms. Reuse canonical nullability, the existing
Kotlin/JNI descriptor derivation and C++ optional/type/include resolution.
Preserve boxed nullable scalar `jobject`, String `jstring` and Blob
`jbyteArray` mappings, unsigned widening and the original production Mustache
templates without edits. Verify property-only conversion includes and the
complete MAIN/COMMON runtime inventory. Add no alternate converter/runtime.

Extend Blob package-use discovery beyond methods to property types, including
nullable Blob and read-only/property-only classes. Apply the existing
package-local `ByteArray` shadow guard across separate inputs, normalized
packages, class aliases and naming rules. Retain accessor/method/constant
name and JNI symbol collision guards, source-name disambiguation, output-path
guards and effective setter-parameter safety under naming rules. The setter
has one value parameter; keep the existing lexical JNI typedef rules rather
than rejecting harmless same-parameter typedef names.

Extend `tools/android-kotlin-oracle/check` and its existing shared generation,
build and runtime helpers with one property probe and common Kotlin/C++
consumer. Compare fresh independent JVM and native complete MAIN/COMMON trees
and accompanying C++ for default/custom options, explicit accessor aliases,
naming rules (including setter parameter names), quoted names and structured
property documentation. Mutate property nullability, type, source/accessor
name and read-only/mutable shape independently; check changed and unchanged
trees. Inspect compiled getter/setter descriptors and Android JNI exports,
including the absent setter on read-only properties. Retain the empty-PATH,
different-working-directory native generation check and template identity.

Exercise mutable storage through generated setters/getters and read-only
native results for every added mapping. Cover absent/present scalar optionals,
present zero/false, boundaries and unsigned widening/ULong bits, floating
NaN/infinities/signed zero, repeated writes and reset to null. String checks
retain null-versus-empty and modified UTF-8 behavior. Blob checks retain
null-versus-empty engagement, present null native shared pointers, byte
patterns, retained native storage and copy isolation after both setter input
and getter output mutation. Include independently initialized native results
so a shared conversion error cannot pass solely by round trip.

Run both generators' complete Kotlin/JNI/C++ output through host JNI and
offline Robolectric with `-Xcheck:jni`. Reuse A3c warning verification with an
explicit property consumer fingerprint derived from clean reference runs:
present boxed scalar setters may reach the same upstream unchecked-unboxing
warning, while null-only and String/Blob paths must retain their observed
behavior. Record full logs and compare warning kind, accessor and occurrence
count; fail unexpected warnings/fatal diagnostics without suppressing checks
or altering templates. Preserve the existing 47 upstream functional tests
and all earlier consumers; no expansion of the instance-dependent nullable
suite is claimed. Link all generated/runtime/native sources with undefined
symbols forbidden using NDK r24 at API 24 for arm64-v8a and x86_64, and verify
ELF architecture and accessor exports. Keep host execution, Android native
links and device execution distinct.

Replace only negative cases for the exact admitted property types. Require
mixed-input no-write failures for retained constant/declaration/type guards,
accessor collisions, invalid setter names and property-only Blob shadowing.
Pass formatting, offline all-target Clippy, Rust/Python tests, release build,
live template identity and retained C++ gates. Commit this Sol 6.1 max plan
and unchecked checklist before Terra 6.1 xhigh implementation, obtain
independent Sol 6.1 xhigh review, resolve material findings, and record fresh
A3d evidence and tested capability documentation. Keep implementation and
verification commits separate, update stacked PR #15 after review, and keep
all committed changes under `ruscodium/`.

### A3e top-level type aliases and enumerations

Start at `4bee622f5`. The Sol 6.1 max planning probe with Gluecodium 14.3.0
showed that a builtin alias emits its own Kotlin typealias file. Kotlin
signatures and JVM descriptors use the expanded builtin, including unsigned
widening, Boolean getter prefixes and use-site nullability. C++ preserves
the alias spelling. Generate these files with the original Mustache
templates and the existing model graph. Admit direct, non-null targets
among the thirteen supported builtin value types. Keep chained aliases,
nullable alias targets, enum aliases and named constants deferred.

Support top-level plain enums with distinct signed 32-bit numeric values,
including implicit increments. Emit Kotlin enum classes and JNI conversion
headers and implementations. Use the effective Kotlin package and type for
imports, JNI class registration, overload descriptors and exports. Reuse
the existing C++ enum values and names. Cover explicit Kotlin names,
naming rules, nullable and non-null static method and property references,
cross-file references and conversion includes. Reject unsupported types,
ambiguous names, integer overflow, unsupported value aliases and collisions
before writing either output tree.

Compare complete MAIN and COMMON paths and bytes with fresh JVM runs.
Exercise null and present values, enum identity, aliases, overload dispatch
and property access through host JNI and offline Robolectric. Inspect
compiled descriptors, both NDK API 24 architectures and JNI exports. Check
name and model mutations, empty-PATH generation, mixed-input failures,
Rust and Python tests, templates and retained C++ parity. Use Terra 6.1
xhigh for implementation and Sol 6.1 xhigh for independent review.

### A3f top-level structs and implicit constructors

Start at `fb242fdc6`. The Sol 6.1 max planning pass identified the existing
KotlinStruct and JNI StructConversion templates and the missing structure
metadata. Use the original Mustache templates. Fresh Gluecodium 14.3.0
runs show that a mutable field-only struct becomes a Kotlin class with
public `@JvmField` variables. Its implicit constructor takes required fields
in declaration order. Nullable fields default to null and an all-nullable
struct gets a zero-argument constructor. Derive both field groups from
the canonical graph and retain the existing C++ constructor behavior.

Support nonempty public top-level structs with builtin scalar, String,
Blob, direct builtin alias and plain enum fields, including nullable uses.
Carry field names, supported comments, explicit Kotlin names, naming rules,
package imports and conversion includes through both backends. Support
nullable and non-null struct parameters, returns and static properties
on classes, including overloads and cross-package references. Reject
unsupported shapes and collisions before writing. Defer explicit defaults,
explicit constructors, nested or struct-valued fields, immutability,
methods on structs, external converters and serialization.

Use Terra 6.1 xhigh for implementation and Sol 6.1 xhigh for review.
Compare both output trees to fresh JVM runs, including custom options,
mutations and generation with no Java on PATH. Inspect compiled fields
and constructors and exercise actual Kotlin/JNI calls, nullable values,
copy semantics and overloads on the host and offline Robolectric. Link
for Android API 24 on arm64-v8a and x86_64, check exports and retain
the complete C++, template, Rust and Python regression checks.

### A3g defaults, field constructors and immutable structs

Start at `61a1aed53`. Sol 6.1 max planning identified the constructor
predicates and missing ordered field metadata in the existing KotlinStruct
and JNI StructConversion templates. Keep those templates unchanged. Fresh
Gluecodium 14.3.0 probes show that an explicit field constructor takes
arguments in its declared order and initializes omitted fields from defaults.
Without explicit constructors Kotlin accepts the required fields in source
order, as in A3f.

Support finite numeric and Boolean literals, simple String literals and
explicit null for nullable fields, including compatible builtin aliases.
Bound literal spellings to values that render safely in C++ and Kotlin.
Keep enum and constant references, complex expressions, non-null Blob
defaults, escaped or interpolated strings and positional defaults deferred.
Support public `field constructor(...)` declarations, including empty
argument lists when every field has a default. Validate missing, repeated
and unknown fields and check the effective JVM and C++ overloads.

Support `@Immutable` on the same top-level structs. Emit Kotlin `val`
fields and retain the C++ const fields. When no explicit constructor
covers every field, generate the additional all-fields constructor that
the default, non-strict upstream configuration provides. For an explicit
all-fields constructor preserve its order in the JNI call to C++. Check
immutable and mutable round trips through static functions. Defer custom
native constructors, visibility and platform attributes beyond the
existing supported Kotlin names.

Use Terra 6.1 xhigh for implementation and Sol 6.1 xhigh for review.
Compare complete fresh JVM output trees including naming and option changes.
Exercise constructor overloads, omitted values and immutable fields with
compiled Kotlin, host JNI and offline Robolectric. Check both Android
API 24 links and exports, Java-free generation, failure atomicity, and
the existing Rust, Python, template and C++ regression suites.

## Environment observations and limits

The workspace activation script `/workspace/.android-env/activate` points at
the retained JDK/Gradle environment, SDK, API 31 platform and NDK r24. The live
reference launcher is `gluecodium/build/install/gluecodium/bin/gluecodium`.
The environment contains an embeddable Kotlin 1.9.23 compiler in the Gradle 8.9
distribution and cached project Kotlin 1.9.22 artifacts. Pin and record whichever
compiler is actually used; do not silently treat the two versions as identical.

Before implementation, the integrator exercised an unmodified upstream
three-method scalar fixture in `/workspace/scratch/android-kotlin-first`:
5 MAIN + 33 COMMON Android/Kotlin files, complete Kotlin compilation, a host
JNI shared library and Kotlin round trip, and an `arm64-v8a` API 24 link passed.
The release oracle subsequently passed the first native acceptance gates.
See the verified scope and exact source revision in the
[task list](ANDROID_KOTLIN_TASKS.md#evidence-log).

Keep the completed C++ checks green when changing shared graph/rendering code.
Use focused retained C++ byte oracles and strict consumers during implementation;
run the established formatting, Clippy, Rust/Python tests, release build and
relevant full C++ completion gate on the final integrated source. An independent
Sol 6.1 xhigh review must assess native derivation, scope guards, oracle
independence, complete output/compile coverage and the accuracy of the claims.
