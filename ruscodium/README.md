# Ruscodium

Ruscodium is an experimental native Rust implementation of part of the LIME compiler. It does not depend on the JVM and is not a drop-in replacement for Gluecodium. See [PLAN.md](PLAN.md) for the migration roadmap and [TEMPLATE_SURFACE.md](TEMPLATE_SURFACE.md) for the existing template and model-access inventory and [REVIEW.md](REVIEW.md) for the independent review.

```sh
cargo build --release
cargo run -- -input ../examples/calculator/lime -validate
cargo run -- -input ../examples/calculator/lime --model > calculator.json
cargo run -- -input path/to/lime -generators json -output out
cargo run -- -input path/to/lime -generators cpp -output out
cargo run -- compile-cpp --input tools/cpp-generation-oracle/default.lime \
  --templates ../gluecodium/src/main/resources/templates --output out-native
cargo run -- generate-cpp --job tests/cpp-generation-goldens/default/job.json \
  --templates ../gluecodium/src/main/resources/templates --output out-cpp
cargo run -- generate-cpp --job tests/cpp-documentation-goldens/docs/job.json \
  --templates ../gluecodium/src/main/resources/templates --output out-docs
cargo run -- render --templates ../gluecodium/src/main/resources/templates \
  --request tests/template-goldens/cpp-enumeration.request.json --output enumeration.txt
cargo test
```

`-input` and `-auxinput` may be repeated and accept files or directories. Discovery is recursive, sorted and deduplicated; auxiliary declarations participate in lookup but are not generated. `--syntax-only` parses without resolution. `--model` writes the model to standard output; the JSON generator writes `model.json`. `-validate` performs no writes. Long spellings `--input`, `--auxinput`, `--output`, `--validate`, and `--generators` are also accepted. Generation requires `-output`. Unknown options and generators fail. Help and version are available via `--help` and `--version`.

The JSON has `schema_version: 1`, ordered source files, declarations, type references and resolved names. It retains source spans, declaration and type annotations, documentation, accessor declarations, external descriptors, and raw literal spelling. Literal expressions, annotation values, and external descriptors include structured nodes and original text. Return and throws documentation are retained separately. This schema describes the Rust preview model, not the Kotlin LimeModel serialization recommended in the migration plan; it should be considered provisional.

| Area | Preview coverage and limitations |
| --- | --- |
| Syntax | All 349 tracked upstream LIME files parse individually in the corpus test. Declarations, generic and nullable types, annotations, descriptors, and literals are parsed; this is not proof of grammar equivalence. The lexer accepts EOF in place of a final newline, as needed by checked-in inputs. Quoted identifiers, including names containing dots, are accepted. Some numeric forms, declaration context restrictions, newline placement and expression details still need stricter grammar validation. |
| Resolution | Global and nested type lookup, explicit imports and all enclosing scopes participate in ambiguity detection. Auxiliary files resolve but are not generated. Duplicate named declarations, duplicate parameter/member names, duplicate signatures including alias equivalents, basic type arity, alias/inheritance cycles, inheritance target kinds, field constructor references, throws target kinds, direct invalid Void positions and non-nullable null defaults are checked. This is a subset of JVM validators; defaults and constant references, platform filtering is incomplete. |
| JSON | Versioned, deterministic output for a fixed set of canonical input paths. Source paths are absolute, so output differs when inputs are located elsewhere. |
| C++ | Experimental single `api.hpp`, using LIME package components as C++ namespaces and LIME names as identifiers. Classes/interfaces use virtual methods, virtual destructors and `shared_ptr` references; named constructors become static factory declarations. Struct fields, enums without explicit values, aliases, lambdas, ordinary properties, primitives, strings, blobs, standard containers and nullable values have standalone C++17 mappings. Top-level cross-file dependencies are ordered. No Gluecodium runtime or ABI compatibility is claimed. |
| Android/Kotlin | `compile-android-kotlin` generates Kotlin, JNI and C++ for the static scalar, String and Blob bindings described below. |
| Remaining targets | Java, Swift/CBridge and Dart/FFI are planned backends. |

The preview C++ generator rejects annotations, external descriptors, throws, inheritance, explicit initializers, runtime types (`Date`, `Duration`, `Locale`), references to auxiliary or nested declarations, C++ reserved identifiers, and cyclic by-value dependencies. Some other constructs such as constants, struct instance methods and field constructors are also rejected. Ordered Set elements and Map keys are limited to non-null primitive, string, and enum types; aliases and value types are rejected because their ordering is not established. It renders before creating the output directory, so a backend diagnostic does not leave generated files. Nested declarations can be emitted, but references to them are currently rejected. The output is an API sketch rather than Gluecodium-compatible generated code. Do not use it for production integration.

The corpus test checks the 345 upstream baseline inputs separately because smoke scenarios reuse names. Additional tests validate the calculator and selected coherent smoke groups, and compile and execute a C++17 consumer as well as two checked-in C++ export fixtures. An independent comparison of 49 smoke scenarios with the JVM found Rust success on 46; three (`defaults_const`, `name_clash_overloads`, and `skip`) encounter duplicate names that require Gluecodium's platform filtering. The JVM `comments` scenario also requires extra documentation configuration. The preview is deliberately stricter than JVM validation in some cases: for example, it rejects duplicate parameters and invalid direct `Void` positions that the JVM validation command can accept. The preview also treats alias nullability as inherited for defaults and overload identity; the JVM currently behaves differently in those cases. Neither corpus acceptance nor these comparisons establish complete frontend or output parity.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `python3 -m unittest discover -s tools/tests` are the local checks. The 349-file corpus count excludes this port’s own `.lime` fixtures. The Rust tests compiling C++ require an available `c++` compiler; the corpus inventory test uses `git ls-files`.

The experimental [JVM reference snapshot tool](tools/reference-model/README.md) records a bounded view of the existing model for migration research. The native template runtime imports its version-1 identity graph and supports measured property overlays and explicitly absent properties. The library exposes `Graph`, `parse`, and `render`; the CLI renders a request against a template root. The snapshot and preview model JSON are distinct formats, and a complete canonical adapter remains future work.

The [native Mustache runtime](TEMPLATES.md) reads the 318 existing templates unchanged and implements a bounded set of Trimou helpers, lookup and whitespace behavior. Requests can select native C++ naming with `"native_cpp": {}` and independently enable its eleven predicates and default declaration sorter with `"predicates": true` and `"sorters": true`. Each enabled provider rejects its recorded hooks; disabled providers retain the replay contract. The native algorithms use model facts, actual enclosing declarations and configurable C++ naming rules. Version-2 generation jobs supply raw documentation for formatting and link resolution. The [JVM oracle](tools/template-oracle/README.md) captures reproducible predicate and sort calls and byte-exact unchanged C++ fragments, including class and fieldful struct partials rendered with all three native providers.

For examples of native naming and all three native providers, see the request
conversion and unchanged `render` CLI examples in [TEMPLATES.md](TEMPLATES.md).
This path is separate from the preview `-generators cpp` backend described above.

[`compile-cpp`](FRONTEND_ADAPTER.md) loads LIME and auxiliary inputs, applies
C++ filtering and naming options, and renders the original Mustache templates.
It supports inheritance and overloads, external bindings, compound values,
async methods, exceptions, and native documentation processing. The
[`generate-cpp`](GENERATION.md) command accepts a versioned reference-model
job and uses the same generator. Both commands run without Java.

The [C++ completion oracle](tools/cpp-completion/README.md) matched both Rust
paths with live Kotlin Gluecodium for all 47 successful smoke scenarios and
the complete 45-feature functional model. Both expected strict validation
failures preserved output. The functional builds reproduced the same known
upstream GCC diagnostics under strict flags, then passed all 216 runtime tests
with the recorded compatibility flags. The [M16 checklist](TASKS.md#m16--p1c-completion-finish-the-native-c-generator-port)
and [evidence](tools/cpp-completion/results/m16-evidence.json) record the scope,
test results and tested revision.

The [adapter oracle](tools/frontend-adapter-oracle/README.md) and
[enum-error oracle](tools/enum-errors-oracle/README.md) retain the earlier
model projections, source mutations and strict C++ consumers as regressions.

## Android/Kotlin

From the `ruscodium` directory, generate Kotlin bindings, JNI and C++ together.

```sh
cargo run --release -- compile-android-kotlin \
  --input tools/android-kotlin-oracle/ScalarProbe.lime \
  --templates ../gluecodium/src/main/resources/templates \
  --output out-android --common-output out-android-common
```

Use `--input` repeatedly for several LIME inputs. With `--common-output`
omitted, both source sets go to `--output`. The command renders the original
Mustache templates and runs without a JVM or the Android SDK.

The command supports top-level final classes with static functions over
primitive scalars, `String` and `Blob`, including nullable parameters and
results and non-null `Void` returns. Static properties accept the same value
types, including nullable values. Constants accept non-null primitive scalars.
Strings use `std::string` carrying JNI modified UTF-8 bytes. `Blob` maps to
Kotlin `ByteArray` and C++ `std::shared_ptr<std::vector<uint8_t>>`. The JNI
converters copy the bytes in both directions. An absent optional String or
Blob produces `null`. A present empty string produces an empty Kotlin string.
A present Blob with a null native pointer produces an empty Kotlin array.
Overloads must have distinct
Kotlin/JVM parameter descriptors after widening unsigned types. For example,
`UByte` and `Short` both map to Kotlin `Short`, and their nullable forms both
map to boxed `Short?`. Scalar and nullable scalar overloads are distinct.
`String` and `String?` (and `Blob` and `Blob?`) share JVM descriptors.

Top-level type aliases may directly name any of the thirteen non-null scalar,
`String`, and `Blob` types. Their uses may be nullable. Kotlin signatures and
JVM overload checks use the expanded type. Top-level enums support distinct
signed 32-bit integer values, including implicit increments, and may appear in
nullable and non-null static method and property types across input files.
Enum type and entry names support the same Kotlin naming rules and explicit
`@Kotlin` names. Alias chains, nullable alias targets, enum aliases, and enum
values that reference constants or use other expressions remain unsupported.

To generate bindings for types in a different package, pass both files
to the same invocation. From the `ruscodium` directory, try the example
used by the [Kotlin consumer](tools/android-kotlin-oracle/NamedUseConsumer.kt).

```sh
cargo run --release -- compile-android-kotlin \
  --input tools/android-kotlin-oracle/NamedTypes.lime \
  --input tools/android-kotlin-oracle/NamedUse.lime \
  --templates ../gluecodium/src/main/resources/templates \
  --output out-named
```

In `out-named/android-kotlin/com/example/app/view/Widget.kt`, the nullable
`Switch` property generates `isPending(): Boolean?` and `setPending(Boolean?)`.
The two `setTone` overloads take `Hue` and `Int` as their first arguments.
`Hue` is the explicit Kotlin name of the LIME enum `Color`. Its nullable
and non-null forms share a JVM descriptor, so nullability alone cannot
distinguish overloads.

### Mutable structs

A top-level struct can contain one or more scalar, String, Blob, direct
builtin alias or enum fields. Use it as a nullable or non-null static method
parameter, result or property. By default Kotlin exposes mutable `@JvmField`
variables. When no constructor is specified, it generates one that takes
only required fields in declaration order. Nullable fields default to
`null` unless an explicit value is supplied. A struct with defaults for
every field gets a zero-argument constructor.

```lime
package sample
struct Point {
    x: Double
    label: String?
    y: Double
}
class Geometry {
    static fun mirror(point: Point): Point
}
```

Save this as `Point.lime` and use `--input Point.lime` with the command
above. After implementing and loading the native library, call it from Kotlin
with the default package settings.

```kotlin
import com.example.sample.Geometry
import com.example.sample.Point

fun mirrorLabeledPoint(): Point {
    val point = Point(1.0, 2.0)
    point.label = "start"
    return Geometry.mirror(point)
}
```

JNI converts these records by value. Changing a returned record does
not update a stored native value. See the
[struct definitions](tools/android-kotlin-oracle/StructTypes.lime) and
[static API](tools/android-kotlin-oracle/StructUse.lime) for a complete example.

### Defaults, field constructors and immutable structs

Use `field constructor(...)` to choose the fields and their order. Each
constructor must include every required field exactly once. Omitted fields
take their defaults. Use `field constructor()` when all fields have defaults
and you want an explicit no-argument overload.

```lime
package sample
@Immutable
struct Span {
    start: Int
    finish: Int = 30
    label: String = "open"
    field constructor(start)
    field constructor(finish, label, start)
}
class Bounds {
    static fun copy(input: Span): Span
}
```

Kotlin exposes the fields of an `@Immutable` struct as `@JvmField val`.
The second constructor above lists every field. Both Kotlin and JNI use
its declared order. If no constructor lists every field, an immutable
struct also gets an all-fields constructor in field declaration order.

```kotlin
import com.example.sample.Bounds
import com.example.sample.Span

fun checkBounds() {
    val short = Span(5)
    check(short.finish == 30 && short.label == "open")
    val full = Bounds.copy(Span(90, "closed", 10))
    check(full.start == 10 && full.finish == 90 && full.label == "closed")
}
```

Defaults support finite decimal numbers, Booleans, simple printable ASCII
strings and `null` on nullable fields, including compatible builtin aliases.
Use a decimal point or exponent for floating-point values. Numeric limits
match the scalar constants below. Strings containing escapes or dollar
signs, enum or constant references, and non-null Blob defaults remain
unsupported. Constructors must have distinct signatures after Kotlin type
widening and JVM erasure. Custom native constructors, positional defaults,
nested structs, struct-valued fields and methods on structs remain deferred.

### Runtime and documentation

The original JNI runtime can emit OpenJDK `-Xcheck:jni` warnings for present
boxed scalar arguments. Its wrapper-value calls do not check for a pending
exception before later JNI work. The live reference generator exhibits the same
behavior. Null scalar arguments and nullable String/Blob calls do not produce
this warning in the reference probe.

Supply the C++ method
implementations when building the JNI library. An optional `--options` JSON
file configures the Kotlin packages, C++ namespaces and copyright text.

Plain API prose is supported on classes and static functions, including
parameter and return descriptions. Start structured descriptions on the same
line as `@param[name]` or `@return`, or attach prose directly to the
parameter or return.
Use `*text*` or `_text_` for emphasis, `**text**` or `__text__` for strong
emphasis, and single backticks for inline code. Each span fits on one line
within a single comment section and is separated from adjacent words or spans
by spaces or punctuation. Code spans preserve payload spaces.

Use `{@Kotlin JVM text}` or `{@Cpp @Kotlin Shared text}` to select
prose by target. Each inline section uses distinct labels and fits on one
line. Supported labels are `Cpp`, `Kotlin`, `Java`, `Swift` and `Dart`.
Each generated target includes untagged prose and sections carrying its label.

Static properties generate explicit Kotlin accessor functions. For
example, `static property count: UInt` generates `getCount(): Long` and
`setCount(value: Long)`. Use `{ get }` for a read-only property. The generator
accepts public, uncached properties and plain prose on properties and their
accessors. A property declared after a function or constant with the same LIME
name requires explicit Kotlin names for its accessors.

Structured property comments can use `@value` for the getter return
and setter parameter, and `@get` and `@set` for accessor descriptions. Each
tag starts a line with plain prose, and structured comments require one
`@value`. Use `@description` for additional C++ accessor prose.

Primitive class constants generate `@JvmField` values with upstream
names and scalar mappings. Use Boolean or decimal numeric literals, or
floating-point `NaN` and infinities. Finite floats and doubles require a decimal
point or exponent. Kotlin's emitted `Long` literal range excludes the
signed minimum and unsigned values above `Long.MAX_VALUE`. Static property
calls retain the full 64-bit representation.

Supported LIME declarations and package components may use backticks around
ASCII names that start with a letter and contain only letters, digits and
underscores. For example, `` static fun `fun`() `` can use `@Kotlin("run")`
to produce a valid Kotlin name. The generated C++ identifier must also be
valid. Quote each package component individually.

Use `@Kotlin("name")` or `@Kotlin(Name = "name")` on a supported class,
type alias, enum, enum entry, struct, field, static function, parameter,
explicit property accessor or class constant.
The new name preserves its spelling, including case and underscores. JNI
uses the corresponding JVM name and C++ generation uses the original LIME
name. The annotation accepts one string containing an unescaped ASCII
Kotlin identifier.

Pass `--kotlin-name-rules FILE` to overlay a Java properties file on the
upstream Kotlin naming defaults. The supported formats are
`UpperCamelCase`, `lowerCamelCase`, `UPPER_SNAKE_CASE`, and
`lower_snake_case`. Properties such as `type.suffix`,
`parameter.prefix`, and `getter.prefix.boolean` configure affixes.
Explicit `@Kotlin` names take precedence over the file. The resulting Kotlin
names must be unescaped ASCII identifiers. A file containing an unpaired
UTF-16 surrogate escape is rejected even if the entry is unused.

```json
{
  "schema": "gluecodium.android-kotlin.options",
  "version": 1,
  "kotlin_base_package": ["com", "example"],
  "kotlin_internal_package": [],
  "cpp_root_namespace": [],
  "cpp_internal_namespace": [],
  "copyright_header": null
}
```

The [Android/Kotlin plan](ANDROID_KOTLIN_PLAN.md) and
[task list](ANDROID_KOTLIN_TASKS.md) define the admitted input and wider
roadmap. The [oracle](tools/android-kotlin-oracle/README.md) compares whole
output trees with the JVM generator and builds and runs the JNI consumer.

## Performance

The [original performance experiment](PERFORMANCE.md) compares real Kotlin/JVM and
release Rust C++ pipelines with matched outputs, fresh-process runtime, CPU and
peak RSS, plus a separate persistent-process API test. It records the native
port's small-input advantage and poor larger-model scaling, with raw samples,
reproduction steps and an independently reviewed method. The follow-up
[optimization comparison](OPTIMIZATION.md) measures the original Rust binary,
the optimized generator and Kotlin/JVM on the same host. The generator now
shares prepared graphs and resolver indexes, indexes class properties and
caches parsed Mustache templates with fresh state for each output file.
Both experiments cover the supported workloads; complete compiler parity
remains future work.
