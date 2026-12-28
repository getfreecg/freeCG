# Parsing and linking

How freeCG reads each language and decides what a name means. [How right the links are](../../baseline/accuracy/README.md) has its own page, and [the checks from the port](port.md) has the comparisons with SpannerCG, the TypeScript program that freeCG started from. "The reference" is that program, and "v63" is a version of the graph, not of freeCG.

1. **Parse.** A Tree-sitter grammar, or a scanner of our own where a grammar does not fit, turns a file into symbols and references. The result is stored by content.
2. **Link.** A resolver for the language follows scopes, imports and types. If several targets remain possible, the reference stays open.

A file with syntax errors keeps what could be recovered. [All languages and their samples](coverage/README.md)

## Frameworks and calls at run time

### Frameworks

Detection uses the source files, not manifests. A framework named only in a
manifest activates nothing, and a handler that cannot be proven stays unresolved.

| Command | Coverage |
|---|---|
| `python baseline/web_frameworks.py` | JavaScript frameworks, including React, React Native, Vue, Svelte, Express and NestJS. |
| `python baseline/server_frameworks.py` | Spring, Django, Flask, FastAPI, Rails, Laravel, Drupal, ASP.NET, Go routers, GoFrame, Play, Rust web frameworks, Vapor, SwiftUI/UIKit, CICS and Swift/Objective-C bridging. |

Both edit and roll back each fixture. The server script fails on any framework
difference without a reason in `baseline/server-frameworks/explained.json`, and
on any reason that no longer applies.

### Run-time dispatch

freeCG also links calls that only happen at run time: event emitters, callbacks,
interface and virtual dispatch, JSX and Vue components, state stores, job queues
and C function pointers. These edges carry `provenance: heuristic` and name the
synthesizer, most with the place of registration. A name match alone is generally
not enough, and an ambiguous call stays unresolved.

`python baseline/synthesizers.py` compares 19 projects with
the saved answers of the reference through an edit and a rollback. SCIP-verified overrides and `.def`
includes for C tables are not ported.

## TypeScript and JavaScript

Calls resolve from declared types, inferred results, imports and CommonJS
exports. A receiver of unknown type stays unresolved. `baseline/ts-audit/audit.cjs`
checks every site against the TypeScript compiler. See its header comment and
[the results](../../baseline/ts-audit/summary.json).

From v57 on, `(c) => c.text()` has a link if the context states what `c` is: the
parameter of the called function, a typed variable, object, array, result, class
property or component attribute. [A second reader](src/resolve/script/reader.rs)
writes the types and values of a file as rows, and
[the checker](src/resolve/script/check.rs) follows them through generics,
overloads, type guards, checks of a discriminant, `Promise` and lists.

- If the signatures that can accept a function disagree about the class of a
  parameter, it has no type. If they agree about the class but not about its type
  arguments, only members that do not depend on them are followed.
- The types of the language itself come from [a short list](src/resolve/script/lib.d.ts).
  Conditional and template literal types are unknown.
- A call of an overloaded member links to the signature that accepts it, if the
  arguments decide.
- `export { a }`, `export { default as a } from` and `export * as a from` have links
  and lead further. A package whose entry is a built `.mjs` leads to its source.
- The rows are dropped after every 1,024 files, since they would add more than 1 GB
  to VS Code.

## Rust and Java

Run `python -B baseline/polyglot.py --jrust` after building the examples.
The v12 scope includes Rust free functions and explicit crate imports,
Java methods and static calls. Each language has its own candidate index.
Cross-language name collisions affect exact-match confidence. The fixture
intentionally reuses helper and twice in both languages and renames twice
to triple before reverting. The test checks target paths, metadata and
both edge directions after process restart. Java, Kotlin and Scala
references resolve from scopes, imports, packages and inferred types.
JDK and standard library signatures supply types but are never a target.
Anything ambiguous stays unresolved. `baseline/jvm-audit` checks them
against javac, kotlinc and scalac.

### Library jars

In `client.newCall(request).execute().use { parse(it) }` the type of `it` can come from a
library. If a build has already downloaded its jar, freeCG reads the signatures in the class
files ([`jars`](src/jars/mod.rs)). They only tell types: a library gets no nodes and no links.

- **Which jars.** Those that the build files name with an exact version: `pom.xml`, Gradle
  files, version catalogs, `gradle.properties`, `gradle.lockfile`,
  `verification-metadata.xml`, sbt and Mill. The caches of Maven, Gradle, Ivy and Coursier
  are searched. freeCG downloads nothing and runs no build. A jar that only another library
  needs is used only if a lock file names it.
- **Who wins.** Code of the project and the built-in signatures of the JDK, Kotlin and Scala
  come before a jar. A jar with a class of the project is an older build of it and is not
  used. Of several versions of a library the newest counts.
- **Jars are not trusted.** All lengths are checked, and sizes, entries and nesting are
  limited. A jar that breaks a rule is left out.
- **Two machines can have different links.** They depend on the jars that each has. A few
  more or less links into the project are the only difference. `freecg_status` shows how
  many jars are used. The graph of a commit and the team server use none, so they are the
  same everywhere.

Rust edges follow imports, workspace crates, declared types, fields and
generics. Standard library names and ambiguous matches stay unresolved, as do
generic trait calls and macro-generated items. Items that are written inside of a macro,
such as `cfg_rt! { pub fn spawn() {} }`, are read like others if the macro holds nothing
but items. Crate names are derived from
directories, not from Cargo.toml. `baseline/rust-audit/audit.py` checks the
edges against rust-analyzer. See its docstring and
[the results](../../baseline/rust-audit/summary.json).

## Python and Go

References are resolved from scopes, imports and types, not by name. A name
with several possible targets stays unresolved.

| Judge | Projects | Precision | Recall | Reference precision | Reference recall |
| --- | --- | --- | --- | --- | --- |
| go/types ([summary](../../baseline/go-audit/summary.json)) | 12 | 100% | 99.7% | 87.5% | 82.3% |
| pyright ([summary](../../baseline/python-audit/summary.json)) | 12 | 99.998% | 99.5% | 77.2% | 71.4% |

Some of these projects led to fixes, so only the last blind set is untouched
evidence: mux and viper for Go, werkzeug for Python. It had no wrong edge and
at least 99% recall. In an earlier blind set, fzf and zerolog first ran at
97.0% and 90.9% precision.

Known gaps: platform variants, unions whose classes declare different methods,
and types known only to third-party code. Go module paths are inferred from
imports, so a nested module whose directory differs from its path can be missed.

## C, C++, Objective-C, PHP and Ruby

Calls and types resolve from declarations, includes, namespaces and inferred
receiver types. Unknown receivers, equal candidates and library names stay
unresolved. The figures add up all projects of a language.

| Language | Judge | Projects | Precision | Recall | Reference precision | Reference recall |
| --- | --- | --- | --- | --- | --- | --- |
| C | clang ([summary](../../baseline/clang-audit/summary.json)) | 4 | 99.98% | 97.8% | 93.8% | 74.9% |
| C++ | clang | 6 | 99.94% | 97.9% | 77.4% | 57.1% |
| Objective-C | clang with stub Apple headers | 2 | 100% | 96.1% | 77.5% | 71.5% |
| PHP | PHPStan ([summary](../../baseline/php-audit/summary.json)) | 5 | 100% | 99.8% | 93.6% | 84.1% |
| Ruby | run-time trace ([summary](../../baseline/ruby-audit/summary.json)) | 5 | 99.98% | 87.8% | 83.9% | 58.8% |

The summaries also hold the first run on 12 projects that were unseen until
then. Known gaps: untyped Ruby parameters and classes built at run time, code in
inactive `#if` branches, and Objective-C types from headers detected as C. The
Ruby trace judges only code that the test suites ran, and no imports.

v55 learns Ruby types from the code around: a parameter has the types that
resolved calls pass, a container those of the values put into it, and a block
runs in the object that evaluates it. More than eight alternatives are unknown.

## More languages

### Objective-C and ArkTS

- v33 adds [Objective-C](vendor/objc/README.md) and [ArkTS](vendor/arkts/README.md). The ArkTS walker uses the TypeScript kernel with its own grammar and ArkUI syntax. The original Node binding keeps its language list.
- Run `python -B baseline/polyglot.py --objc` to [switch a two-label selector](../../baseline/objc.json). Both imports point to the header. All 10 nodes and 10 edges matched on index, edit and rollback. The fixture does not exercise Swift bridging.
- Run `python -B baseline/polyglot.py --arkts` to [switch child components](../../baseline/arkts.json). All 11 nodes and 11 edges matched fresh graphs. TypeScript sync dropped the state callback on edit and rollback. Rust checks the syntax tree for writes to decorated fields.
- Run `python -B baseline/polyglot.py --ark-collision` for the [mixed Svelte and ArkTS case](../../baseline/ark-collision.json). The TypeScript framework matcher redirected `Badge()` to Badge.svelte. Rust resolved Badge.ets. The PostgreSQL replay names the Svelte file StatusBadge.svelte to require exact comparisons across ingestion and offline sync.

### COBOL

- v31 adds the [patched COBOL parser and scanner](vendor/cobol/README.md). Free-format files use the reference column shift. Copybook lookup ignores case, prefers .cpy files and then prefers the same directory.
- Run `python -B baseline/polyglot.py --cobol` to [replay fixed and free format](../../baseline/cobol.json). The program call changed from DEBIT to CREDIT. The copybook and paragraph stayed linked. All 12 nodes and 11 edges matched through rollback and restart parsed zero files.
- The fixtures do not establish CICS transaction resolution. Malformed sources and byte order marks defer to TypeScript.

### VB.NET

- v30 adds the [patched VB.NET grammar](vendor/vbnet/README.md). The parser receives a final newline when the source lacks one, matching TypeScript preprocessing.
- Run `python -B baseline/polyglot.py --vbnet` to [replay the receiver change](../../baseline/vbnet.json). Initial index and rollback matched 16 nodes and 17 edges. On edit both TypeScript paths kept the method from the variable name. Rust used the method declared on the new type. Every other row matched.
- v53 resolves VB.NET by scopes and types, with names in any letter case, root namespaces and imports of the `.vbproj`, modules, extension methods and overloads. All members of a structure are declared, where the reference has only the first. The [comparison with the compiler](../../baseline/accuracy/README.md) has the results.
- v70 makes a `Const`, a `Shared ReadOnly` field and a `ReadOnly` field of a module a `constant`, and links it to the declarations of the same file that use it. The links have the form of those in C#: `references` with `valueRef` and no line. The resolver decides, so a local variable or parameter that hides the constant gets no link. An element, as in `Names(0)`, is not linked. Other fields and uses in other files stay out, as in C#.
- The correction covers simple method-local `As New` declarations with a unique class and method. This is a syntax-based check. Full VB.NET compiler binding and overload resolution remain unverified.

### CFML, CFScript and CFQuery

- v29 adds the [three grammars](vendor/cfml/README.md). Files ending in .cfc, .cfm and .cfs can contain components, tags and scripts. CFQuery runs inside query bodies.
- Run `python -B baseline/polyglot.py --cfml` to [replay four files](../../baseline/cfml.json). All 12 nodes and 13 edges matched in three states. The script switched functions, while the call inside SQL kept its original target. Restart parsed zero files.
- Cross-file calls require a unique top-level function. Ambiguous names and shadowed parameters stay unresolved. Malformed bodies defer the whole file. The deep expression test covers native stack use separately from parity.

### Pascal and Delphi

- v28 adds [Pascal grammar sources](vendor/pascal/README.md), unit imports, receiver types, handler resolution and same-directory form links.
- Run `python -B baseline/polyglot.py --pascal` to [replay](../../baseline/pascal.json) a handler change, form deletion and rollback. Rust matched 20 nodes and 23 edges with both forms and 17 nodes and 19 edges after deletion. TypeScript sync missed the restored Drawing.pas to Drawing.dfm link.
- A Lazarus program parsed natively. A Delphi package with `requires` and `contains` and a project with `uses Colors in 'Colors.pas'` triggered fallback. Both cases are covered by `node baseline/decode.cjs --fallback`.

### Erlang

- v27 adds [Erlang grammar sources](vendor/erlang/README.md) and routes modules, headers, escripts and OTP application resources. The parser matches the WASM ABI, state count, symbol names and field names. The original build revision is unknown.
- Run `python -B baseline/polyglot.py --erlang` for [nine files across three states](../../baseline/erlang.json). All 30 nodes and 33 edges matched on initial index and rollback. During the edit Rust omitted one erroneous reference edge. The reference linked `halk:shade` to `chalk:shade` by suffix. Rust requires the complete module name. All other rows matched. Restart parsed zero files.
- Callback hints come from the same syntax tree as declarations. Resolution requires a single behaviour declaring that callback name and arity. It links exported implementations with a cap of 24 targets. Implementations are still selected by name. The reference merges adjacent clauses with the same name, including overloads with different arities.
- Rust uses token locations for calls at column zero, ignores strings and counts binary expressions as one argument. The reference text matcher can differ. Fuzzy spelling and arbitrary dynamic modules remain unsupported.
- The Unicode probe cuts a signature at 200 UTF-16 units inside an emoji. JavaScript retains a lone high surrogate in memory. Both the TypeScript SQLite index and Rust persist U+FFFD.

### Solidity

- v26 uses the [pinned parser](vendor/solidity/README.md). Run `python -B baseline/polyglot.py --solidity` for [three graph states](../../baseline/solidity.json). All 17 nodes and 19 edges match both fresh and incremental TypeScript, including the base contract, imported file, event, modifier and local call. Restart parsed zero files.
- Explicit relative imports require the actual project path. The reference can guess by basename when a sibling directory contains a similarly named file. The resolver tests cover missing and duplicate names.
- Receiver ranking remains heuristic. Fuzzy name matching and package remapping are unverified. Parser errors defer, including unsupported file-level events. A 200-unit signature ending within a UTF-16 surrogate pair can differ from JavaScript.

### Nix

- v25 adds a [regenerated Nix grammar](vendor/nix/README.md). The extraction comparison checks ABI, node kinds and field names against WASM. Malformed files defer.
- Run `python -B baseline/polyglot.py --nix` to [replay](../../baseline/nix.json) a switch between two directories and rollback. All 30 nodes and 29 edges matched a fresh index in each state. Restart parsed zero files.
- Static imports link to files. Dynamic expressions and channels stay unresolved. A call to a function found only in a different file stays unresolved.
- The fixture links `config.services.agent.enable` to the nested declaration. Two files declare `ports`, so the ambiguous write stays unlinked. The incremental TypeScript index loses the enable link after edit and rollback. The test checks the exact missing edge.
- A signature clipped inside a surrogate pair at 100 UTF-16 units can differ from JavaScript. Rust substitutes U+FFFD. The fixture does not cover extreme nesting or all module systems.

### Jupyter notebooks

- v63 adds `.ipynb`. The Python of the code cells is read by the extractor and resolver of Python, as one module, so that a cell sees the names of earlier cells and the modules of the project. No module can import a notebook.
- **[Lines](src/notebook.rs)** are those of the `.ipynb` file. Its usual form has one string on one line for each line of a cell. So freeCG puts the Python in place of each string and leaves all other lines empty. Answers show this text too: readable Python with the line numbers of the file, but without the quotes and escapes that an edit of the file needs. Columns count in the Python.
- **Cells on one line.** Some programs write a cell with several lines of Python on one line of the file. No line number could tell them apart, so such a cell is left out. In a notebook that is all on one line, only the file itself is indexed, and cells of a single line.
- **Magics.** `%name`, `!command` and `name?` are left out, also in a block. `files = !ls` still declares `files`. The Python behind `%time` and in a `%%time` or `%%capture` cell is read. Cells of `%%bash` and other languages, and notebooks of another kernel, are left out.
- A cell with syntax errors is left out, so that it does not hide the others.
- **Left out:** outputs, Markdown cells, and notebooks over the 2 MB limit for all files.

### HTML and CSS

- v63 adds `.html`, `.htm` and `.css`, each with [a scanner of its own](src/page/mod.rs) and no grammar. `.scss` and `.less` are not read.
- **[Pages](src/page/html.rs)** declare the ids of their elements and the functions and classes of their scripts, read by the extractor of JavaScript. Code in attributes such as `onclick` is read with them. A page has no node for a tag without an id.
- **[Style sheets](src/page/css.rs)** and `<style>` declare classes and ids of selectors, custom properties, keyframes and layers. A class has one node for each sheet, at the rule that is most about it.
- **[Links](src/resolve/page/mod.rs)** follow what a page loads: `<script src>`, `<link href>`, `@import`, links to other pages, `class` and `id` to selectors, `var(--x)`, `animation-name`, `for`, `aria-controls` and `href="#x"` to elements, and calls to functions of the page and of the scripts it loads. In scripts, `getElementById`, `querySelector`, `classList` and the calls of jQuery link to the pages that load the script and to their sheets, if the string is fixed. A custom element links to the class in `customElements.define`.
- **Addresses.** One that starts with `/` counts from the folder around the page that has the file, if only one has it. Addresses of other sites have no link.
- **Templates of Django, Jinja and Flask.** `{% extends %}`, `{% include %}`, `{% static %}` and `url_for('static', ...)` with a fixed path are followed. A page has the sheets of the template that it extends, and a part those of the pages that include it. A name that a tag makes or touches, as in `btn-{{ kind }}`, is left out.
- **Generated files stay out**, so that documentation and coverage reports do not flood the graph: files with `.min.` in the name, with more than 400 bytes per line on average, with a `generator` in `<meta>`, with "generated by" or "do not edit" in a comment of the first 4 KB, with a footer such as "Generated by <a ...", coverage reports by their title, and sheets with a `sourceMappingURL`.
- **Several sheets.** A class, id, custom property or animation leads to its declaration in each sheet that the page loads, since all of them apply. A sheet that no page loads has only those that it imports.
- **Left out:** any other name that several files declare, such as an id that a script looks up in several pages. Also calls of methods in scripts of a page, `className` of JSX, and sheets that a bundler adds.

### Maven and Gradle

- v64 reads the builds of Maven and Gradle: `pom.xml`, `*.gradle`, `*.gradle.kts`, `*.versions.toml` and `gradle.properties`, with [scanners of their own](src/builds/mod.rs) and no grammar. No build runs. A `pom.xml` keeps its file node and a `.gradle.kts` all that the Kotlin extractor finds. The nodes of the build are added to them.
- **[Maven](src/builds/maven.rs)** declares a `module` with the name `artifact` and the qualified name `group:artifact`, and its properties. The group can come from the parent. `callers` of a module answers what depends on it, by either name.
- **[Links of Maven](src/resolve/builds/maven.rs)** go to modules of the same repository: parents by path or by name, `<module>`, dependencies, `dependencyManagement`, imported BOMs, plugins, and the same in profiles. `${...}` leads to the property in the pom or its nearest parent, as in a build without options. A [profile](src/builds/maven.rs) replaces it only if it is active for sure: `activeByDefault`, or a condition such as `!name`. One that needs an option, a JDK, a system or a file does not. If a profile is active by default and one of the machine could turn it off, there is no link. Inside of a profile its own properties come first. Names of modules with `${...}` follow the same rule, also if several declarations have the same value. If a dependency has a version that the module does not have, Maven takes a release from elsewhere, so there is no link.
- **[Gradle](src/builds/gradle.rs)** declares a `module` for each project in the settings (`:a:b`), a `function` for a task that a script registers or creates, a node for a `project(":a") { }` block, and a `constant` for each alias of a [version catalog](src/builds/toml.rs), such as `libs.versions.okio`.
- **[Links of Gradle](src/resolve/builds/gradle.rs)** follow `project(":a")`, `projects.a.b`, `dependsOn`, `finalizedBy`, `mustRunAfter`, `apply from:` with a fixed path, `includeBuild`, convention plugins and classes of plugins by their ID, `libs.a.b` also inside of a text, and `gradle.properties`. Modules with a changed name, folder or build file are followed.
- **Which kind.** What a module needs is `imports`. Lists such as `<module>` or `dependencyManagement`, properties, aliases and mentions outside of `dependencies` are `references`. A task that runs another one `calls` it.
- **Secrets.** The keys of `gradle.properties` are nodes, their values stay out of the graph.
- **Left out:** libraries from outside, names that are computed, loops over modules, what plugins do in code, and names that could mean several things. A `project(":a")` in a script links from the script or the block, not from the module in the settings.

### PowerShell

- v62 adds `.ps1`, `.psm1` and `.psd1`, read with a [parser of its own](src/powershell/mod.rs). The public grammar failed on `{}`, on one-line `switch`, on `??` and on others. See the [accuracy](../../baseline/accuracy/README.md#powershell-and-bash).
- **Declarations.** Functions, filters, classes with methods and properties, enums and `It` tests of Pester.
- **[Commands](src/resolve/powershell/mod.rs)** match in any letter case. A name means the function of the block or function around it, then of the file, of files that it loads, of its module, and last the only one in the project. A function in a script block, as in a Pester test, is known only there. A common command such as `Get-Item` is never linked across the project.
- **Files.** Dot sourcing, `&`, `Import-Module`, `using module` and the manifest settings `RootModule`, `NestedModules` and `ScriptsToProcess`, with a fixed path or `$PSScriptRoot`. Names in `FunctionsToExport` link to their function. Aliases of the project are followed.
- **Members** go by the type that is written: `[Type]::new()`, casts, typed parameters and properties, return types and base classes. An overload is chosen by the number and the types of the arguments.
- **Left out:** `Invoke-Expression`, commands and paths in variables, and members of values whose type is not written.

### Bash and other shell scripts

- v62 adds `.sh`, `.bash` and `.bats`, with [tree-sitter-bash](https://github.com/tree-sitter/tree-sitter-bash) 0.25.1 (MIT). A file without an extension is read if its first line names sh, bash, dash, ksh or bats. For that the first 1,024 bytes of such files are read, except names like `Makefile` and `LICENSE`. Scripts made by Autoconf and Automake are left out.
- **[Declarations](src/bash/mod.rs).** Functions, `readonly` constants and Bats tests.
- **[Names](src/resolve/bash/mod.rs)** mean the function of the same file, of a file that it sources, of a file that is loaded together with it, and last the only one in the project. A function that a test or another function declares serves no other file.
- **Files.** `source`, `.` and `load` of Bats, and scripts that run others. The path must be fixed or start at the folder of the script, as `$(dirname "$0")` and `${BASH_SOURCE[0]%/*}` do.
- `trap`, `complete -F`, `export -f` and `run` of Bats link to the function that they name.
- If the grammar fails, each function is read alone, so one unknown construct does not hide the rest.
- **Left out:** `eval`, commands in variables, functions passed by name to a function of the project, and names that two declarations fit.

### Perl

- v65 adds `.pl`, `.pm`, `.t`, `.psgi` and files whose first line names perl, read with a [parser of its own](src/perl/mod.rs). Only Perl can read all of Perl. This one keeps apart what is code and what is text: manuals, here-documents, formats, quotes with any delimiter, regular expressions and what follows `__END__`. `.pl` can also be Prolog and `.t` or `.pm` Raku, so the content decides. A file that is not Perl is left out.
- **Declarations.** Packages in both forms, subs, `use constant`, variables of `our`, attributes of Moose, Moo, Mojo::Base and `use fields`, and `class`, `method` and `field` of Perl 5.38. A package is a class if it has parents, roles or attributes or calls `bless`. A sub that takes the object is a method.
- **[Functions](src/resolve/perl/mod.rs)** belong to a package. A name is a sub of the package, or one that `use` or `Module->import` brings in by name, by tag or by `@EXPORT`. Export lists are read as an assignment, with `push`, `Readonly`, `%EXPORT_TAGS`, `Exporter::export_ok_tags` and the lists of `Sub::Exporter`. From v66 on that includes its groups with `default` and `-all`, other names by `-as`, and `as_is` of `Moose::Exporter`, but not its `with_meta`. A sub that a generator makes is linked only if the package declares one of that name. Aliases such as `*name = \&other` are followed.
- **Methods** are looked up as Perl does: the class, its roles, its parents. The class of a value is known from `Class->new`, `$self`, and what subs and attributes return. A method that takes `$class` and makes `$self` gives an object of the class, whatever its name. If not, the methods that are called on the variable tell it, as far as only one method of the project fits. That needs two methods, one of them with a name that few libraries use, or a file that loads no library from outside. Methods that the project also calls on classes from outside are no evidence. This part is a rule of thumb.
- **Files.** `use`, `require`, `do FILE`, `use_ok`, with `use lib` and the folders `lib` above the file.
- A sub that a test declares serves no file outside of the tests.
- **Left out:** `eval` of a string, `AUTOLOAD`, symbolic references, method names in variables, source filters, parents that `import` adds, and subs that a program makes while it runs, such as the keywords of Dancer2.

### HCL

- v62 reads `.hcl` with the grammar for Terraform: Terragrunt, Packer, Nomad and tests of Terraform. `.terraform.lock.hcl` is left out. [Links](src/resolve/hcl/mod.rs) lead from `local`, `var`, `dependency`, `include` and `source` to their block, and from `terraform.source`, `config_path` and `read_terragrunt_config` to a local file or folder.
- No compiler has judged these links. 42 random ones from Terragrunt, bento and an example of live infrastructure were read by hand, and all were right.

### Lua and Luau

- v60 reads `.lua` and `.luau` with a [parser of its own](src/lua/mod.rs), for Lua 5.1 to 5.4, LuaJIT and Luau. The Luau grammar of the reference failed on 120 files of one project. See the [accuracy](../../baseline/accuracy/README.md#lua-and-luau).
- **[Names](src/resolve/lua/mod.rs)** follow the blocks of the language. A field leads to what is assigned to it, through variables, returns, arguments, metatables with `__index`, `extend` functions and instances. The type of Luau or an annotation of LuaLS (`@class`, `@type`, `@param`, `@return`) goes first.
- **[Modules](src/resolve/lua/modules.rs).** `require` takes dotted paths, relative paths, aliases of `.luaurc` and `.config.luau`, and Roblox instances such as `script.Parent.A`. Those follow the `*.project.json` files of Rojo.
- A global has a link only if exactly one declaration fits. A file that sets `require`, `setmetatable`, `assert` or `pcall` does not change what they mean.
- **Left out:** fields with a computed name, names that two declarations fit, `loadstring`, environments set with `setfenv`, and files of Luau with `declare`. A question stops after 20,000 steps, and then has no link.

### Elixir

- v59 adds `.ex` and `.exs`, read with the [grammar of the Elixir team](vendor/elixir/README.md). The reference has no Elixir, so the compiler is the judge. See the [accuracy](../../baseline/accuracy/README.md#elixir).
- **Declarations.** Modules, protocols and `defimpl`, structs, functions, macros, guards and `defdelegate`, callbacks, types, module attributes and ExUnit tests. All clauses of a function are one symbol, and `f/1` and `f/2` are two. With default arguments one symbol has several arities. `schema` of Ecto counts as a struct.
- **[Names](src/resolve/elixir/mod.rs)** are looked up by arity. A pipe adds an argument, a `do` block too. `alias` and `import` hold until their block ends. A name without a module is a function of the module around it, or of an import.
- **`use`** links to the module. The imports, aliases and behaviours that its `__using__` quotes are followed. So are `use Web, :html`, `unquote(helpers())` and the `using` of ExUnit.
- **Links.** Calls, captures, struct literals, types in specs, `@behaviour`, and from a function with `@impl` to the callback. A call of a protocol leads to the function of the protocol, not to an implementation. If a module does not write the function that is called, as with `Repo.get`, the link leads to the module.
- Code in `~H` templates is read, with components such as `<.button>`. Files with `.heex` and `.eex` are not indexed.
- **Left out:** `apply` and `module.f()` with a variable, functions that a macro or a loop makes, calls without a module inside of `quote`, routes of Phoenix, and names that two declarations fit, such as a function in both branches of an `if`. Module attributes have no links.

### Emacs Lisp

- v64 adds `.el`. The files `*-pkg.el` and `*-autoloads.el` are left out, since package managers write them. The reference has no Emacs Lisp, so Emacs is the judge. See the [accuracy](../../baseline/accuracy/README.md#emacs-lisp).
- **[A reader of our own](src/elisp/read.rs)** takes the s-expressions apart: texts, characters such as `?\(`, comments, quotes and vectors. If a list does not close, each `(` at the start of a line begins a new form, as Emacs assumes it too. So a broken form hides no other.
- **Declarations.** Functions, macros, generic functions and methods, variables, constants, options, faces, groups, modes, aliases, ERT tests, and the commands of Transient. A `cl-defstruct` or `defclass` is a type, with the functions that it makes: constructors, predicate, copier and accessors.
- **[Names](src/resolve/elisp/mod.rs)** of functions and variables are looked up apart, since a name can be both. Parameters hide a global variable. A name that `let` binds is the global one if the file, or one that it requires, declares it with `defvar`, because such a variable is dynamic.
- **Files.** The own file comes first, then the file that `declare-function` or `autoload` names, then what `require` loads, also through other files. After that a name counts if one file of the project declares it and it starts like the name of that file, as `magit-diff-show-or-scroll` does in `magit-diff.el`. Where two fit there is no link.
- **Quoted names** are linked where a function, variable, type or face is expected: in `mapcar`, `add-hook`, `advice-add`, `define-key` and others, and as an argument of a function of the project whose parameter is named so, such as `predicate` or `sort-fn`. A name in other quoted data has no link.
- **Macros of the project.** A use inside the arguments counts only if the macro evaluates that argument. This is certain if its `(declare (debug ..))` says `form` or `body`, or if its backquoted text puts the parameter where code is evaluated. All else in the arguments is left out, and only the use of the macro itself is linked. Macros of other libraries are read as if they were functions.
- **Left out:** functions, hooks and keymaps that a macro makes under a name of its own, such as `NAME-hook` of a mode, and names built at run time, slots in `oref` and `slot-value`, commands in the vectors of `easy-menu-define`, and code in Org files.

### Haskell

- v61 adds `.hs` and `.lhs`, read with [tree-sitter-haskell](vendor/haskell/README.md). The reference has no Haskell, so GHC is the judge. See the [accuracy](../../baseline/accuracy/README.md#haskell).
- **Declarations.** Modules, functions, values and operators, data types, newtypes, constructors, fields, synonyms, type and data families, classes with their methods, instances with theirs, pattern synonyms and foreign imports. All equations of a name are one symbol, with the signature above them. A type is a struct, or an enum if it has several constructors. A class is a trait, and an instance is a class named after its head, such as `Show (Tree a)`.
- **Local functions** in `let` and `where` have a node if they take arguments. A local value has none, and its code belongs to the function around it.
- **[Names](src/resolve/haskell/mod.rs)** are looked up through the import and export lists: `qualified`, `as`, `hiding`, `T(..)`, `module X` and re-exports. Names bound by patterns, `do`, guards and comprehensions hide the others.
- **Records.** Construction, update, patterns, puns and `C{..}` link to the field. The constructor says which one, if several records share a name.
- **Modules** are searched in the `hs-source-dirs` of the part of the package that has the file, then in its library, then in the packages of the repository that it depends on. [Both `.cabal` and `package.yaml`](src/haskell/cabal.rs) are read.
- A method leads to its class, because the instance depends on types. The method of an instance has an `implements` link to the method of the class.
- **Left out:** what Template Haskell makes, declarations in `[d| |]`, `r.field` with `OverloadedRecordDot`, and names in pragmas. After `#if`, the grammar reads the first branch only. A name that the other branch declares or imports too has no link. A name that two open imports could give has none either. `.hsc` and `.hs-boot` files are not indexed.

### Lean

- v54 adds Lean 4. The reference has no Lean, so there is nothing to compare the graph with but the compiler. See the [accuracy](../../baseline/accuracy/README.md#lean).
- Lean has no fixed grammar: a file can declare notation and use it in the next line. [tree-sitter-lean](https://github.com/Julian/tree-sitter-lean) eb87b4b read 28% of the files of Batteries, 21% of Aesop and 9% of 294 files of Mathlib without an error. It kept 93%, 73% and 88% of their declarations, and its tables add 8 MB to the program. So [a scanner of our own](src/lean/mod.rs) reads the commands of a file by the words that start them, and [the names in terms and proofs](src/lean/terms.rs) without a syntax tree. What it does not know in one command never reaches the next, so a file has no syntax errors.
- Theorems, definitions, axioms, instances and aliases are functions, a structure is a struct, a class a trait and an inductive type an enum with its constructors as members. An instance without a name is shown as `instance` and its type.
- [Names](src/resolve/lean/mod.rs) are looked up as the compiler does it: outwards through the namespaces, `open` in all its forms, `export`, what the imports make visible, and local names first. Where two declarations fit there is no link.
- `x.f` is linked where the type of `x` is written: in a binder, in the result of a declared function, in a field, or through notation that the program declares. Lean infers most other types, and those uses have no link.
- `@[to_additive]`, `@[to_dual]`, `@[simps]`, `@[reassoc]`, `@[elementwise]` and `@[ext]` make declarations that no file shows. A use of one leads to the declaration with the attribute. From v69 on, a search for a name that `to_additive` or `to_dual` makes finds that declaration too, since its comment gets a line with the name. The [words that Mathlib translates](src/resolve/lean/translate.rs) come from its source.
- From v58 on, a Lean declaration does not make the same name in another language ambiguous.
- In a Verso document only the Lean blocks are read after `#doc`.
- If Lake has built the project, the [`.ilean` files](src/lean/compiled.rs) in `.lake/build/lib` add the links that only elaboration finds. The strategy of these links is `compiler`, with confidence 1. They need no setting, and without a build nothing changes.
  - The target is looked up by its full name in the current files, so it is found after it moved, and one that is gone has no link. Where the compiler named something, our own way does not guess as well.
  - The facts of a file are used only while they fit it. Lake's `.trace` has the hash of the source that the compiler read. After an edit the file is read in our own way until it is built again, and the others keep their facts. Modules from `lake exe cache get` do not record that hash. Those are used if the file is not newer than its trace and each recorded place still holds a whole name.
  - A damaged file, one that is not the one of its trace, and an unknown version count as missing. Known are the traces and versions 5 and 6 of Lean 4.31 to 4.38.
  - An unchanged file keeps its facts when something that it imports changes, until Lake builds it again. A name that would mean something else by then can keep its old link if the old target still exists.
  - Not used: builds in another directory than `.lake/build`, and Lean's own repository, which has no such traces. A constant that a macro or an attribute made has no link if its name does not lead to a written declaration.

### SQL

- v57 types callback parameters in [TypeScript and JavaScript](#typescript-and-javascript) from their context.
- v56 adds `.sql` files. The reference does not index them, so a database is the judge. See the [accuracy](../../baseline/accuracy/README.md#sql).
- The dialects differ in quotes, strings, comments, bodies and what ends a statement, and one project can have several. A grammar reads one of them and loses the rest of a file after a statement that it does not know. So [a scanner of our own](src/sql/mod.rs) looks for the words that start a declaration, and what it does not know ends with the statement. It reads PostgreSQL with psql commands, SQLite, MySQL and MariaDB with `DELIMITER`, SQL Server with `GO` and `[names]`, and the backticks of Spanner and BigQuery. Rows of `COPY` and `INSERT` are skipped.
- **Symbols.** A table or view is a struct with its columns as fields. Functions, procedures, aggregates, triggers, rules and events are functions. An enum type is an enum with its values, a composite type a struct, and a domain a type alias. Indexes, policies and named foreign keys of a table in another file are properties, sequences variables and schemas namespaces. The qualified name has the schema if the file states it: `shop::orders::id`. Temporary tables and indexes without a name are no symbols.
- **Links.** A function that is used gives a call, all else a reference: foreign keys, types of columns and arguments, defaults, queries of views, bodies in SQL, PL/pgSQL and T-SQL, and constant texts that `EXECUTE` runs. Outside of a declaration the file is the source, and never for its own tables.
- [Names](src/resolve/sql/mod.rs) of CTEs, aliases, temporary tables, variables and columns never lead to a table. The files nearest to the use count, its own first. Where two declarations are left, there is no link. Overloads are told apart by the number of arguments.
- **Migrations.** Files and folders with numbers are read in their order. A migration means the declaration that was in force when it ran, or the `CREATE OR REPLACE` that replaced it later, up to the next `DROP`. A table that got a new name leads to its `CREATE TABLE`. Down migrations count only if nothing else declares the name. Each `CREATE OR REPLACE` is a symbol of its own. `ALTER TABLE t ADD COLUMN c` makes a field `t::c`, in the table if it is in the same file and in the migration if not.
- `freecg_explore` also reads the start of each SQL statement, such as `CREATE TABLE`. So "where are the PostgreSQL tables created" leads to the schema files.
- **Left out:** names in SQL that another language holds as a text, what `\i` and `SOURCE` include, packages of Oracle, `ref()` of dbt, names that a program builds, the targets of `GRANT` and `COMMENT`, and `KEY` inside a MySQL table. Files over 2 MB are not indexed, as in all languages.

### Terraform

- v24 adds native Terraform extraction and local resolution. See the [grammar source and regeneration instructions](vendor/terraform/README.md). The decode test compares ABI, node kinds and fields with WASM. Malformed input defers.
- `python -B baseline/polyglot.py --tf-source` matched [250 nodes and 805 edges](../../baseline/tf-source.json) across the 11 pinned Terraform files. Restart parsed zero files.
- `python -B baseline/polyglot.py --terraform` matched [17 nodes and 24 edges](../../baseline/terraform.json) before, during and after a switch between two modules with identical contents. The fixture includes nested tfvars and OpenTofu locals. PostgreSQL ingestion verifies a single stored body for identical committed bytes.
- Module hints are transient. Extraction cache hits reread and verify Terraform bytes to avoid storing defaults. The cost is unmeasured.
- Resolution stays within the selected directory. A unique sibling match alone is insufficient, even when the reference accepts it. Remote modules and dynamic paths remain outside this check.

## Threads and memory

`value::Value` stores decoded files instead of `serde_json::Value`: 16 bytes a value, short strings inline, equal strings and key lists of a file shared. Lists and objects read from the cache are in one block each, and the first change gives them the form that can grow. The cached text is unchanged.

`resolve::links` runs on several threads. Files of a language without memory between sites run in small groups. A resolver that remembers types runs on one thread, because its limits can make a result depend on what it already knew. Those that run on several record whether an evaluation met itself or a limit. Sites in a cycle are resolved again in order, and any limit repeats the whole language on one thread. Go, C, Python and others do the same with `Resolver`. PHP forgets the types that it found out before each file. Ruby and Lua stay on one thread. A new resolver with a memo belongs in `Engine` unless it gives the same guarantee.
