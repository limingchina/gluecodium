# Android/Kotlin static binding oracle

The check builds and runs the same Kotlin/JNI/C++ consumer with output from
both Gluecodium and RusCodium. It compares every generated path and byte in the
separate MAIN and COMMON directories. The cases cover a default configuration
and a second configuration that changes the source package, class, function
signature, parameter name, target packages, C++ namespaces and copyright
header. Both cases exercise the complete emitted runtime, every scalar
mapping, overloads with a shared Kotlin name and overloaded `Void` calls.
Two further comparisons cover repeated inputs with a renamed overload and a
class in the same package as `NativeBase`.

The documentation cases compare plain class, method, parameter and return
descriptions with changes to the prose and line endings. The static functional
case generates five upstream integer, Boolean, floating-point, String and Blob
inputs together and links them with the associated handwritten C++. It runs
47 selected upstream tests with each generator. The two additional tests retain the
original `BlobNulls` declarations, definitions, imports, bodies and assertions
from temporary `Blobs.lime`, `Blobs.cpp` and `BlobsTest.kt` projections. The
projections remove unrelated ArraysByteBuffer and BlobDefaults declarations and
their deferred struct, collection, exception and instance dependencies. The
original `NullableTest.kt` depends on instance and struct APIs and is deferred. The temporary String test
source contains the four in-scope bodies. `stringRef()` depends on the deferred
`CppRefReturnType` model. The temporary Blob LIME, C++ and Kotlin test sources
omit `StructWithBlob`, `reverseBlobInStruct` and its two tests. For host JUnit,
the harness removes Robolectric setup from temporary copies, preserves the
selected bodies, and loads the library directly.
The String probe checks empty and Unicode strings, native modified UTF-8 byte
counts and return data, overloaded method dispatch, `Void` side effects, and
the ordered JNI parameter-name guard. It compares seven output trees and runs
the native generator from a separate directory with an empty `PATH`.
The Blob probe checks all byte patterns, large and empty arrays, native storage
retention, copy isolation and mixed overloads. It checks `[B` descriptors with
`javap`, verifies both naming guards against live upstream output and compares
eight output trees, including a separate-package `ByteArray` class.
The nullable probe compares fresh complete JVM and native output for all 13
previously supported value types, including custom packages, quoted names,
explicit aliases, naming rules, documentation and independent input mutations.
Its Kotlin/C++ consumer tests null and present optionals, zero and boundaries,
unsigned widening, floating-point special values, nullable String modified
UTF-8, Blob copying and null/empty storage, overload dispatch and Void side
effects. It verifies JVM descriptors and Android JNI exports. Live reference
collisions are compiled and checked for duplicate JNI symbols. Generation also
runs in an empty PATH, and rejected nullable inputs must leave both outputs
unchanged.

The property probe compares complete output trees for mutable and read-only
nullable scalar, String and Blob properties. It varies type, nullability,
name, accessor mutability, explicit aliases, naming rules, and custom packages.
Its host and offline Robolectric consumers cycle between null and present
values, check String modified UTF-8, Blob copy isolation and empty values, and
verify accessor names and descriptors. It also links both Android targets and
checks every property JNI export. These setter-only scalar conversions produce
no CheckJNI warnings in the tested JVM and native outputs.

OpenJDK CheckJNI reports a known upstream warning for present boxed scalar
arguments: `Call<Type>MethodV` is followed by JNI work without an intervening
exception check. The harness keeps full JVM and native host and Robolectric
logs and requires an exact fingerprint of warning kind, generated method and
occurrence count. Null-only scalar and nullable String/Blob conversions do not
cause that warning. This is an upstream runtime limitation, and the oracle does
not claim warning-free JNI or device execution.
The static member case compares mutable and read-only properties plus scalar
constants and exercises the emitted JNI accessors and Kotlin fields. It includes
separate property-only and constant-only classes, custom options, and input
changes to an accessor and two constants.
The structured property documentation case compares six output trees, including
LF and CRLF, independent changes to the value, accessor and additional
description blocks, and a setter parameter naming rule. A separate consumer
calls the documented accessors through JNI.
The platform documentation case compares six output trees with single and
shared platform labels, entirely nonselected prose, and bare Kotlin tags for
nonselected parameter and return descriptions. It changes Kotlin, C++ and
other-platform text independently and checks both generated source sets.
The inline Markdown case compares seven output trees with asterisk and
underscore emphasis, single-backtick code, platform selections, and structured
property comments. It verifies exact delimiter spelling, code spaces, aliases,
setter parameter names, and changes to common, selected and ignored text.
The Kotlin naming fixture applies both name-only annotation forms across the
supported declarations. It runs the renamed API and checks class filenames,
JNI underscore escaping and overload suffixes, renamed parameter documentation,
and C++ output stability when Kotlin names change.
The naming-rule case reads the upstream functional project's properties file
and runs the resulting scalar API. It also compares custom files with bare CR
and CRLF line endings, continuations, escapes, duplicate properties, empty
Boolean prefixes and explicit Kotlin aliases.
The quoted-name case compares backticked LIME package components and scalar
declarations, with overloads, accessors and a constant exercised through a
Kotlin consumer. It also checks a source and naming-rule mutation and compares
ordinary identifiers with and without backticks.

The named-type case compares direct aliases of all 13 supported built-ins and
plain enums, including nullable and non-null static methods and properties.
It exercises enum values and alias conversions through host JNI and checks
compiled JVM descriptors and Android exports. A separate cross-package fixture
runs enum versus scalar-alias overloads with explicit Kotlin enum and entry
names. Variants change alias targets, nullability, enum values and names,
options, and naming rules. A second enum exercises signed 32-bit limits,
documented entries and mixed overloads. Mixed-input negatives cover alias chains, nullable
targets, enum aliases, duplicate values, overflow, and signature collisions.

The struct fixture compares complete live output trees for cross-package struct
references, all 13 supported builtins, direct aliases and enums. It checks
required and nullable fields, implicit required-field and zero-argument
constructors, Kotlin field and struct renames and documentation. The consumer
round-trips mutable structs through nullable and required methods, overloads
and static properties, including copies. Variants exercise type and nullability
mutations, naming rules and custom options. Mixed-input negatives verify clean
rejection of unsupported struct shapes and signature collisions. A separate
constructor fixture compares default and custom trees and mutations of defaults,
names, immutable fields and constructor order. It covers finite numeric,
Boolean and simple String defaults, builtin aliases and nullable null defaults;
empty, partial and reordered full field constructors; and immutable implicit,
partial and reordered constructors. Distinct same-typed field values expose JNI
argument order errors. Kotlin and native consumers check omitted defaults and
round trips; javap checks descriptors and final fields, and both Android links
check exports. Mixed-input negatives verify unsupported defaults and constructor
errors preserve outputs. Struct-valued fields and complex defaults remain deferred.

Run from the repository root on Linux x86-64 with Rust, Python 3, Java 17, a
host C++17 compiler, Android SDK API 31 and Android NDK 24.0.8215888. Build the
JVM distribution with `./gradlew :gluecodium:installDist`. Pass the directory
containing the Kotlin compiler and its dependencies, such as the Gradle 8.9
`lib` directory. The check records the Kotlin compiler and stdlib used.

```sh
cargo build --locked --release --manifest-path ruscodium/Cargo.toml
ruscodium/tools/android-kotlin-oracle/check \
  --kotlin-lib "$KOTLIN_COMPILER_LIB" \
  --evidence /tmp/android-kotlin-oracle.json
```

The script reads `JAVA_HOME`, `ANDROID_HOME`, `ANDROID_NDK_HOME` and `CXX`.
Pass `--help` for the equivalent command options and custom JVM distribution
or Rust binary locations. In the provisioned workspace, source
`/workspace/.android-env/activate` and `/workspace/.ruscodium-env/activate`.
The cached compiler libraries are in the Gradle 8.9 distribution under
`/workspace/.gluecodium-env/gradle/wrapper/dists`. The check uses JUnit 4 and
Hamcrest from the same directory by default. Supply standalone jars with
`--junit-jar` and `--hamcrest-jar` when needed.

After running the upstream Robolectric suite once, use its cached dependencies
to run the 47 selected upstream tests and the static-member, property-documentation,
platform-documentation, inline-documentation, String, Blob, explicit-name,
configured naming-rule, quoted-name, nullable, property, named-type, struct, and constructor consumers under Robolectric.
The oracle compiles the selected tests and application with a temporary
`BuildConfig` pointing at each host library. From the repository root, set
`FUNCTIONAL_MAVEN_LOCAL` to the Maven local repository used for the upstream
run and `ROBOLECTRIC_SDK_JARS` to a directory containing the cached
`android-all-instrumented-*.jar` files.

```sh
./functional-tests/gradlew -p functional-tests --offline \
  -Dmaven.repo.local="$FUNCTIONAL_MAVEN_LOCAL" \
  -Druscodium.robolectric.classpath=/tmp/ruscodium-robolectric.classpath \
  -I "$PWD/ruscodium/tools/android-kotlin-oracle/robolectric-classpath.init.gradle" \
  -Pandroid-kotlin -PhostOnly -PgluecodiumVersion=14.3.0 \
  :functional:ruscodiumRobolectricClasspath

ruscodium/tools/android-kotlin-oracle/check \
  --kotlin-lib "$KOTLIN_COMPILER_LIB" \
  --robolectric-classpath /tmp/ruscodium-robolectric.classpath \
  --robolectric-sdk-jars "$ROBOLECTRIC_SDK_JARS"
```

The check requires every packaged JVM template to match the source template.
It compiles all generated Kotlin and C++/JNI translation units, compares JVM
signatures, runs JNI with `-Xcheck:jni`, and links the native output for
`arm64-v8a` and `x86_64` at API 24. The NDK results verify linking, ELF
architecture and JNI exports. The consumer runs on the host JVM. Device or
emulator execution is a separate gate.

The check also runs the native command with an empty `PATH` and tests that
rejected inputs and options preserve both output directories. The Kotlin
compiler checks the conflicting `Short` signatures emitted by the JVM
generator for a `UByte`/`Short` overload pair. RusCodium rejects the pair
during generation, before writing any output. The optional JSON evidence
records tool versions, output hashes, source identities and commands.
The checked-in evidence covers the [initial scalar release](results/a1-evidence.json),
[static overloads](results/a2a-evidence.json),
[scalar documentation and functional tests](results/a2b-evidence.json),
[static members and offline Robolectric](results/a2c-evidence.json),
[explicit Kotlin names](results/a2d-evidence.json),
[Kotlin naming-rule files](results/a2e-evidence.json),
[quoted LIME source names](results/a2f-evidence.json),
[structured property documentation](results/a2g-evidence.json),
[platform-specific documentation](results/a2h-evidence.json),
[inline Markdown documentation](results/a2i-evidence.json),
[non-null String methods](results/a3a-evidence.json),
[non-null Blob methods](results/a3b-evidence.json),
[nullable built-in static methods](results/a3c-evidence.json),
[built-in static property accessors](results/a3d-evidence.json),
[top-level aliases and enums](results/a3e-evidence.json),
[mutable structs and implicit constructors](results/a3f-evidence.json), and
[defaults, field constructors and immutable structs](results/a3g-evidence.json).
