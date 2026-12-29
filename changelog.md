# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.30](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.30) (2026-12-29)

Grouped release for `release`.

### Fixes

- **The action honors version pins with a leading v.** Using `ifiokjr/monostyle@v0.3.17` or setting `version: v0.3.17` now downloads the pinned binary. Branch names such as `1.2.3-fix` resolve to the latest release. _Packages:_ 🟢 _monostyle_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #114](https://github.com/ifiokjr/monostyle/pull/114)
- **Keep `monostyle fix` from replacing file symlinks.** When you pass a file symlink explicitly, `monostyle fix` now reports the path and exits before editing any files, including in `--dry-run` mode. Pass the target path directly to fix it. _Packages:_ 🟢 _monostyle_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #116](https://github.com/ifiokjr/monostyle/pull/116)
- **Recognize numeric codes named by Dart enum entries.** `readability/magic-number` now treats the single numeric argument in a Dart enum entry such as `jsonRpcParseError(-32700)` as named by the entry. Numbers in nested calls, arithmetic expressions, and enum methods remain subject to the rule. _Packages:_ 🟢 _monostyle_rules_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #117](https://github.com/ifiokjr/monostyle/pull/117)
- **Preserve fallback behaviour when flattening decisions.** The rewritten function now preserves read access for invited users outside the admin and member roles, even when suspended. The skill also explains how to check fallback paths and review paragraph breaks. _Packages:_ 🟢 _@monostyle-rs/skill_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #115](https://github.com/ifiokjr/monostyle/pull/115)

## [0.3.29](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.29) (2026-11-29)

Grouped release for `release`.

### Fixes

- **Mask JavaScript regex literals beyond the opener peek.** The scanner looked for a regex closer inside the six-character delimiter peek. A literal longer than that window, such as one whose character class contains a backtick, left the opening slash as code, and the backtick opened a template that was never closed. Every score after that point in the file was then wrong. The closer is now found on the rest of the line, and the literal counts as a value so the next slash still divides. _Packages:_ 🟢 _monostyle_lexer_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #107](https://github.com/ifiokjr/monostyle/pull/107)
- **Count cognitive nesting the way the specification does.** The depth counter treated the unit's own body, every match-arm block, and every `} else {` as a nesting level, so a function paid points the SonarSource specification never charges. Nesting now rises only for `if`, loops, `match`/`switch`, `catch`, nested functions, and closures. `else if` chains, including Ruby's `elsif`, stay flat, and a block that opens and closes on one line no longer leaves its level behind. Scores for nested code drop to the spec's numbers: four sequential top-level `if`s score 4, and a three-arm `match` of `if`/`else` scores 10. _Packages:_ 🟢 _monostyle_metrics_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #93](https://github.com/ifiokjr/monostyle/pull/93) · _Closed issues:_ [#85](https://github.com/ifiokjr/monostyle/issues/85)

## [0.3.28](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.28) (2026-11-02)

Grouped release for `release`.

### Features

#### The line model borrows the source instead of copying it

_Packages:_ 🟢 _monostyle_, 🟢 _monostyle_metrics_, 🟠 _monostyle_lexer_, 🟠 _monostyle_rules_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #98](https://github.com/ifiokjr/monostyle/pull/98)

The scanner made one heap allocation per character: it read the rest of the line into a string for every code character to look for a heredoc, collected a lookahead window for every character before checking whether a literal could begin there, and cloned the open literal — owned closer included — for every character inside a string. Each of those is now a slice or a borrowed profile string. On this repository's largest file, lexing went from 146,116 allocations to 6,822 (64 per line to 3), and a plain code line now allocates exactly once.

`LexedFile` and `LexedLine` carry the source's lifetime: a line's text and indentation are slices of the source, its decision and nesting keywords are the profile's own static strings, the keyword pass tokenizes into slices rather than owned words, and the masked view is the text's own prefix until a literal or comment forces it apart. `LexedLine::comment_body` returns a slice rather than a copy, and the unused `markdown::lexed_lines` helper is gone.

Every CRLF-terminated line's byte range ended one byte early, and a blank CRLF line's range ran backwards, because the line was closed one byte too soon. The copied text hid it; the borrowed text exposed it. The range is now exact.

#### Measure each file's units once and stop copying the findings

_Packages:_ 🟠 _monostyle_, 🟠 _monostyle_core_, 🟠 _monostyle_rules_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #97](https://github.com/ifiokjr/monostyle/pull/97)

Seven rules each built their own set of measured units per file, so unit detection and the per-unit cyclomatic, cognitive, Halstead, and maintainability figures ran seven times over every file. The run context now holds one `UnitSet` shared by the rules and the report, and rules that never look at units never pay for them.

Findings borrow their text: the rule name is a registry constant and most suggestions are fixed sentences, so a rule name is no longer copied into every finding and a fixed suggestion owns nothing. Project-wide ranking and scoring work from references instead of cloning every finding and its path, and the worst-offender location for a rule is built only when a finding actually wins that title.

Attributing findings to units is now a binary search per unit rather than a scan of every finding for every unit, and rules are matched by name through a hash map rather than a linear scan of the registry. `f64` ordering uses `total_cmp` throughout, and the rule table is a static rather than a per-file allocation.

Deleting the orphaned `metrics_bridge.rs` removes the last copy of the address-keyed unit cache whose wrong-by-construction keying was documented as unsound when `UnitSet` replaced it.

#### A Ruby append is no longer read as a heredoc

_Packages:_ 🟠 _monostyle_languages_, 🟢 _monostyle_lexer_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #100](https://github.com/ifiokjr/monostyle/pull/100)

Ruby's `<<` is also its append operator, and spacing is what tells the two apart: a heredoc's delimiter follows the marker immediately, so `list << item` appends and `class << self` opens a singleton class. Reading those as heredoc openers swallowed every line after them as string content, which mis-scored any Ruby file that appends to an array.

The heredoc syntax now says whether whitespace may separate the marker from the delimiter. Shell and PHP allow it (`cat << EOF`), so their behavior is unchanged; Ruby does not.

### Fixes

#### Benchmarks and an allocation ceiling for the hot paths

_Packages:_ 🟢 _monostyle_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #99](https://github.com/ifiokjr/monostyle/pull/99)

`cargo bench --package monostyle` runs Criterion micro-benchmarks for each stage a file goes through — lexing as bytes per second in ten languages, unit measurement for each block style, the rule set, and the whole analysis — over a corpus written to exercise the scanner's hardest paths. The pull-request benchmark workflow runs two new scenarios on the same corpus: a mixed-language tree, which the all-Rust corpora never reached, and a single seven-thousand-line file, the size at which every quadratic path so far first showed.

The scanner is also held to an allocation ceiling per line for each line shape, counted through a wrapping global allocator, so a per-character allocation returning to it fails a test rather than the next profiling session. The benches and their corpus are excluded from the published crate.

#### The rule pipeline stops copying what it reads

_Packages:_ 🟢 _monostyle_, 🟢 _monostyle_metrics_, 🟢 _monostyle_rules_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #101](https://github.com/ifiokjr/monostyle/pull/101)

Halstead's distinct-token sets allocated a copy of every token before inserting it — one heap allocation per token, tens per line — and unit detection copied every code line's masked text twice per line. Both borrow now, and the measurement stage allocates a fraction of what it did.

The quality rules borrow their findings' material as well: numeric literals, assigned and declared names, and handler keywords are slices of the line rather than owned strings, keyword comparison no longer lowercases into a heap string, and literal parsing skips separators through a stack buffer. Unit reports carry their risk bands as the static strings they already were, and the group-separation depth table counts all four bracket kinds in one pass over a line instead of four.

Analyzing this repository's largest source file went from 11.1 to 7.3 heap allocations per line, with every test, the allocation ceilings, and the dogfood floor unchanged.

#### Preserve Shell and YAML literal boundaries

_Packages:_ 🟢 _monostyle_lexer_, 🟢 _monostyle_metrics_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #103](https://github.com/ifiokjr/monostyle/pull/103)

Recognize Shell here-strings without opening a heredoc from their operator suffix. Keep complete quoted heredoc openers and every body character inside their correct literal boundaries, including Unicode byte ranges.

Treat YAML literal and folded block payloads as data until dedent or EOF. Embedded quotes and comments no longer hide later mappings or create false diagnostics.

End braced Shell function metrics at their closing brace while preserving the language's decision and nesting rules.

#### Preserve function declarations and brace ownership

_Packages:_ 🟢 _monostyle_lexer_, 🟢 _monostyle_metrics_, 🟢 _monostyle_rules_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #95](https://github.com/ifiokjr/monostyle/pull/95)

Recognize Rust functions after restricted visibility and qualifiers, while keeping constant tables and function-pointer data out of function metrics. Preserve real function names, boundaries, decisions and parameter findings.

Walk braces in reverse character order when locating an enclosing group. Nested objects and blocks no longer overflow or lose the required whitespace findings.

Keep Rust lifetime parameters, references and labels visible to unit metrics, while preserving character and byte literal masking.

Separate Halstead token classification from cursor advancement without changing operator or operand streams.

## [0.3.27](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.27) (2026-10-23)

Grouped release for `release`.

### Features

- **score YAML and properties files and Ruby podspecs.** YAML (.yaml/.yml) and Java properties (.properties, including gradle.properties) join the scored languages with indentation-based block detection: no decision points, but comments, strings, line length, and blank-line structure are scored. Ruby now resolves .podspec files, and yaml fences in Markdown are scored instead of skipped as unanalyzed. _Packages:_ 🟠 _monostyle_core_, 🟠 _monostyle_languages_, 🟠 _monostyle_markdown_, 🟠 _monostyle_rules_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #88](https://github.com/ifiokjr/monostyle/pull/88)

## [0.3.26](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.26) (2026-10-07)

Grouped release for `release`.

### Features

- **An else-if is one decision, not three.** The lexer recorded "if", "else if", and "else" as three nesting keywords for a single `} else if x {` line, so cognitive complexity charged one construct three times, once at full nesting depth. A function whose honest score is 12 measured 17. The else-if count is now subtracted from the bare "if" and "else" counts, which charged every else-if-bearing codebase the tool has scored. _Packages:_ 🟠 _monostyle_lexer_, 🟢 _monostyle_metrics_, 🟢 _monostyle_rules_ _Owner:_ Ifiok Jr. · _Introduced in:_ [c732f6e](https://github.com/ifiokjr/monostyle/commit/c732f6e0642bd6c55803f998a76a38378c2e8d68)
- **Two more cases for the evals.** A twenty-statement run whose seams hide at first glance joins the suite, and a five-level if/else tree where no blank placement helps: the second allows the shape change that actually reads better. The skill also states the converse the runs surfaced: a clean score does not mean the paragraphs are right, because no rule measures where a concept starts. _Packages:_ 🟠 _@monostyle-rs/skill_ _Owner:_ Ifiok Jr. · _Introduced in:_ [1115b96](https://github.com/ifiokjr/monostyle/commit/1115b9682395cdef1437bc871b51162ae6db0231)

### Fixes

- **JSDoc blocks are documentation, not prose.** A `/** */` block comment is documentation the same way Rust's `///` is, but only line comments carried the style, so every line of a JSDoc block was keyword-judged as a casual inline comment. The style now travels with the block. `step_literal` also reads as the ordering rule it documents: each check is a named helper that consumes what it matched, which took its cognitive complexity from 21 to under the limit. _Packages:_ 🟢 _monostyle_lexer_, 🟢 _monostyle_rules_ _Owner:_ Ifiok Jr. · _Introduced in:_ [1115b96](https://github.com/ifiokjr/monostyle/commit/1115b9682395cdef1437bc871b51162ae6db0231)

## [0.3.25](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.25) (2026-10-05)

Grouped release for `release`.

### Features

- **Blank lines are paragraphs.** The skill now teaches the grouping its `group-separation` rule is a proxy for: a blank line starts a new paragraph, a paragraph is one concept, and a declaration and the lines that complete it stay together. When the rule fires, the fix is the nearest concept boundary — not a blank wherever the statement count lands. Five evals pin the guidance: four grade regrouping answers against content-anchored checks plus the real binary, and the fifth keeps the skill's own Before/After example honest. The evals run in CI and ship with the package. _Packages:_ 🟠 _@monostyle-rs/skill_ _Owner:_ Ifiok Jr. · _Introduced in:_ [2876964](https://github.com/ifiokjr/monostyle/commit/2876964f0fc379ed421b424fef88af8f68b2cbe2)

## [0.3.24](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.24) (2026-10-01)

Grouped release for `release`.

### Fixes

- **A multiline ternary is one statement.** A ternary spread over lines carries no brackets for the depth table to see, so `group-separation` read its `?` and `:` arms as separate statements and split one — inserting a blank between a condition and its arm that the project's formatter removes. Continuation openers now join the statement above them. _Packages:_ 🟢 _monostyle_, 🟢 _monostyle_rules_ _Owner:_ Ifiok Jr. · _Introduced in:_ [83d0c3a](https://github.com/ifiokjr/monostyle/commit/83d0c3a36c9583a0dd0ec766e6b471c3f6976f33)

## [0.3.23](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.23) (2026-10-01)

Grouped release for `release`.

### Fixes

- **Import headers are not a statement run.** A header of `use`, `import`, or `using` lines is one block the formatter owns — rustfmt orders it, ktlint forbids blanks inside it — so `group-separation` no longer counts directives as statements and no longer splits the header. The split had been inserting blanks the project's own formatter or linter rejects. _Packages:_ 🟢 _monostyle_, 🟢 _monostyle_rules_ _Owner:_ Ifiok Jr. · _Introduced in:_ [fea18ba](https://github.com/ifiokjr/monostyle/commit/fea18ba6c95486b66affcac38b1d40bf5c01cb91)

## [0.3.22](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.22) (2026-10-01)

Grouped release for `release`.

### Fixes

- **Test data is not magic.** An assertion's literal is the value it claims — `expect(disc(ix), 12)` and `assert_eq!(len, 3)` state what the code must produce, and naming the number would hide the claim the test makes. A collection whose members are all literals is a data table wherever it sits, not only alone on a line: `Uint8List.fromList([1, 2, 3, 4, 5])` is a byte fixture. A named field holds a constructor call of numbers — `unixTimestamp: BigInt.from(123)` — the field names the value and the constructor names the type, and `Ident::new(120, 80)` stays two unnamed arguments because a path operator is not a field separator. `on`, `eq`, and `ne` join the language vocabulary: the event-registration name the web exports and the two methods an equality impl must carry are not choices an author can unmake. _Packages:_ 🟢 _monostyle_, 🟢 _monostyle_rules_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #74](https://github.com/ifiokjr/monostyle/pull/74)

## [0.3.21](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.21) (2026-10-01)

Grouped release for `release`.

### Features

- **Group separation becomes fixable.** `group-separation` now carries a fix: a blank line above the run's next group — the (limit + 1)-th statement — with the blank opening above an attached comment rather than stranding it from its code. The edit is the same one the other blank-line rules make, which is the argument for its safety: formatters keep blank lines between statements. A run longer than twice the limit takes one blank per `fix` invocation, each the same instruction. _Packages:_ 🟠 _monostyle_, 🟠 _monostyle_rules_ _Owner:_ Ifiok Jr. · _Introduced in:_ [dd79b9f](https://github.com/ifiokjr/monostyle/commit/dd79b9fea3006b62f78d862a0d1d8d453f734cfe)

#### Breathing room is uniform; nesting is measured again

_Packages:_ 🟠 _monostyle_, 🟠 _monostyle_rules_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #72](https://github.com/ifiokjr/monostyle/pull/72)

Rolling the relaxed rules across the corpus showed three places where the tool had gone quiet on real findings. Each is restored here, and the false-positive guards stay.

**Breathing room applies uniformly.** A decision written on one line (`if (a > b) return 1;`) and a single-line binding followed by the return that uses it were exempted from the blank-line rules; both now separate like any other statement. What stays exempt is everything that is not a statement at all: continuations, value-form expressions, attributes, block declarations, and — new here — match and switch arms in every syntax (`case x:`, `default:`, `=>`, and Java's `->`), which are alternatives within one decision rather than a sequence. Ruby's `def`/`class`/`module` openers are recognized as block declarations, so a modifier-if guard no longer takes a blank as the first statement of a method.

**Deep nesting inside expressions is measured again.** The indentation rule exempted every line inside an unclosed call, which silenced it on callback bodies and widget trees — the exact shape it exists to flag. The exemption now covers only the formatter's own layout: continuation lines, closers, and arm labels. A line inside an expression that opens a block, carries a decision, or returns is the author's nesting, and a multi-line arm body is measured like any other block — only its label is conventional.

**The short-identifier vocabulary is trimmed.** Single letters beyond the loop-and-coordinate conventions (`d`, `e`, `s`, `o`, …) and ad-hoc abbreviations (`op`, `ar`, `ir`, `fd`, `rc`, `ch`) are choices again; the coordinates (`dx`, `dy`, `rx`, `ry`, …), the time units (`ms`, `ns`, `us`), and the language's own names (`Ok`, `Err`, `u8`, `T`, `V1`) stay, because no author can rename those.

## [0.3.20](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.20) (2026-09-29)

Grouped release for `release`.

### Features

#### Measure what the author chose, not the formatter

_Packages:_ 🟠 _monostyle_, 🟠 _monostyle_rules_, 🟢 _monostyle_core_, 🟢 _monostyle_languages_

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #69](https://github.com/ifiokjr/monostyle/pull/69)

Rolling monostyle across ten real repositories produced more than 40,000 findings, and the largest clusters were the tool being wrong rather than the code: the formatter's own layout punished as nesting, valid fence tags called misspellings, and names that belong to the language reported as naming problems. Each is fixed here.

**Indentation and line width.** A call's arguments, a chained call, an operator continuation, a closing bracket, and a match arm's label and body all sit deeper than the statement they belong to because the formatter put them there. Only a line that opens something is measured now, and a new `tab-width` key measures columns the way the project's formatter draws them — dprint's common TypeScript setting writes two-column tabs, and charging four made every multi-level line report as both over-indented and over-long.

**Magic numbers.** A literal is named when the thing beside it names it: an enum variant's discriminant, a named field's value, a type's own parameter (`[u8; 32]`, `String<64>`), and a row of a data table. Those four covered the overwhelming majority of the 6,380 findings lootbox reported and the 8,233 solana_kit reported, none of which any author could act on.

**Short identifiers.** `Ok`, `Err`, `u8`, `i32`, `V1`, and the coordinate conventions (`dx`, `dy`, `rx`, `ry`) are vocabulary rather than choices, and a numeric literal is never an identifier.

**Markdown.** `toml`, `yaml`, `json`, `text` and thirty more are valid fence tags that monostyle simply does not analyze; only a tag naming no language at all is reported now, which is what makes the rule able to catch a real typo. A `title:` in frontmatter counts as the document's title, so a docs site's pages are no longer reported for having none.

**Two rules corrected.** A same-line Swift `} catch { result(error) }` was reported as an empty handler because the non-empty body fell through to the next line — the enclosing brace. And `case`/`when`/`default` left the nesting keyword lists: an arm label is a branch of a decision already counted, and its body sits at the arm's level rather than a level deeper.

## [0.3.19](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.19) (2026-09-28)

Grouped release for `release`.

### Fixes

- **A return on a continuation line is a clause, not an exit.** `) return null;` closes a multi-line `if (` condition and carries the return as a clause of that statement, but the before-return rule read it as an exit crowded against work and placed a blank above it, which dprint removed. The rule now applies the same continuation guards as the before-control-flow rule. _Packages:_ 🟢 _monostyle_rules_ _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #67](https://github.com/ifiokjr/monostyle/pull/67)

## [0.3.18](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.18) (2026-09-28)

Grouped release for `release`.

### Fixes

- 🟢 **monostyle**: **The action normalizes the version tag.** The action resolved its binary version from the latest-release redirect, whose URL ends in the tagged name — `v0.3.17` — and then built a download URL that prefixed another `v`, 404ing on every run that took the fallback path. The leading `v` is now stripped once, after resolution, on every path. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #64](https://github.com/ifiokjr/monostyle/pull/64)

## [0.3.17](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.17) (2026-09-28)

Grouped release for `release`.

### Features

- 🟠 **monostyle**: **A composite action for CI annotations.** The repository now ships a GitHub Actions composite action at its root, so a workflow needs two lines to render findings as inline pull-request annotations. The action downloads the release binary matching the tag the action was referenced at, which pins the action and the binary together; branch and SHA references fall back to the latest release. The platform detection and download that each consumer previously carried in its workflow live here now. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #62](https://github.com/ifiokjr/monostyle/pull/62)

## [0.3.16](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.16) (2026-09-28)

Grouped release for `release`.

### Fixes

- 🟢 **monostyle_rules**: **A do-while tail is the same statement.** `} while (…);` closes the loop the lines above opened, but its `while` read as a new decision and the restored before-control-flow fix padded a blank before it, which dart format removed. Only the braced form is exempt — a bare `while (…) {` is still a statement of its own. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #60](https://github.com/ifiokjr/monostyle/pull/60)

## [0.3.15](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.15) (2026-09-28)

Grouped release for `release`.

### Fixes

- 🟢 **monostyle_rules**: **A match-arm guard continues its arm.** A pattern split from its guard — `[root, module, name]` then `if root == "core" && … =>` — puts an `if` at the start of a line that belongs to the arm above it. The restored before-control-flow fix padded a blank between the pattern and its guard, which rustfmt removed. A line whose decision ends with `=>` is an arm clause, never a statement of its own. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #58](https://github.com/ifiokjr/monostyle/pull/58)

## [0.3.14](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.14) (2026-09-28)

Grouped release for `release`.

### Features

#### Breathing room around control flow returns as a fix

_Packages:_ 🟠 _monostyle_, 🟠 _monostyle_rules_

Reviewer guidance made the rule precise: there should always be a blank line around a control-flow statement, with two exceptions. A decision written on one line — `if (a > b) return 1;` or a ternary — is a clause of its surroundings and reads fine crowded. And a single-line binding followed by the single-line return that uses it is one thought, so the blank between them is gone: `const entries = readdirSync(dir);` then `return entries.some(…)` stands as a pair, while a multi-line return or one unrelated to the binding keeps its gap.

The before-control-flow fix returns with the guards it was missing when it was demoted — continuations, directives, attribute blocks, and the single-line shapes above — and anchors above any attribute the statement carries.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #56](https://github.com/ifiokjr/monostyle/pull/56)

## [0.3.13](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.13) (2026-09-28)

Grouped release for `release`.

### Fixes

- _Packages:_ 🟢 _monostyle_, 🟢 _monostyle_languages_ **Rust plain strings may span lines.** A Rust `"…"` can legally contain a bare newline, but the plain quote was registered as a single-line literal, so an opening quote with no closer on its line was treated as a mis-read and the string's first line was scanned as code — the `return` inside an embedded JavaScript mock fired the before-return rule, and the inserted blank landed inside the literal where rustfmt removed it. The plain quote is now a multiline rule; the char-literal quote stays single-line, where an unterminated one really is a mis-read. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #54](https://github.com/ifiokjr/monostyle/pull/54)

## [0.3.12](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.12) (2026-09-28)

Grouped release for `release`.

### Fixes

- _Packages:_ 🟢 _monostyle_, 🟢 _monostyle_core_ **Anchored ignore patterns match under absolute roots.** Patterns are root-relative by gitignore semantics, but the directory walker handed the whole absolute path to the matcher, whose leading segments are the machine's directory names — so `content/**` silently ignored nothing when monostyle was invoked with an absolute path, while `**/`-prefixed patterns masked the bug by matching anywhere. The walker now strips the root before pattern matching; the generated-header and bundle checks keep the full path because they read the file. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #52](https://github.com/ifiokjr/monostyle/pull/52)

## [0.3.11](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.11) (2026-09-28)

Grouped release for `release`.

### Fixes

- 🟢 **monostyle_rules**: **A ternary arm continues its statement.** A switch expression as one arm of a ternary — `? switch (…) { … }` — closes with a brace, and the `: fallback` arm below it continues the binding. The after-rule read that closer as a finished chain and padded a blank before the `:`, which dart format removed. A closer followed by a continuation line now stands down, and `:` joins the continuation openers. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #50](https://github.com/ifiokjr/monostyle/pull/50)

## [0.3.10](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.10) (2026-09-28)

Grouped release for `release`.

### Fixes

- 🟢 **monostyle_rules**: **Attribute and condition closers keep their statements whole.** Two more placements the local formatter gates caught before anything was pushed: a blank line landed between `#[cfg(test)]` and the `return` it configures (a clippy error under `-D warnings`), so the before-return rule now anchors above the attribute block the way the before-control-flow rule does. And a condition ending in a braced expression — `} == compare(target)` — opens its body on the next line, so the after-rule treats a closer sitting above a body brace as unfinished rather than as a finished chain. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #48](https://github.com/ifiokjr/monostyle/pull/48)

## [0.3.9](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.9) (2026-09-28)

Grouped release for `release`.

### Fixes

- 🟢 **monostyle_rules**: **A destructuring closer is not a finished statement.** `if let Some(Segment { .. }) = classify_vec(inner)` closes its pattern on one line and opens its body on the next; the after-rule read the `})` as a finished chain and padded a blank before the `{`, which rustfmt removed. A closer whose remainder continues into a binding now stands down. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #46](https://github.com/ifiokjr/monostyle/pull/46)

## [0.3.8](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.8) (2026-09-28)

Grouped release for `release`.

### Features

#### Blank lines land only where formatters keep them

_Packages:_ 🟠 _monostyle_, 🟠 _monostyle_rules_, 🟢 _monostyle_lexer_

Three fixer defects came out of running `monostyle fix` across real repositories, each one a blank line a formatter removed or a build rejected.

`impl From<X> for Y` counted `for` as a loop decision and `Address::default()` counted `default` as a switch arm, so keywords are now validated in position: a loop `for` needs the loop after it, an arm `default` needs arm punctuation. Complexity scores stop inventing decisions from trait calls.

Method chains, boolean-operator chains, and Dart conditional imports continue a statement with no enclosing brackets, so the blank-line rules now recognise a continuation line directly and stand down. A blank line also never lands between an outer attribute and its item — that one was a hard clippy error under `-D warnings`.

`blank-line-before-control-flow` now reports without fixing. Auto-padding before branches dominated real diffs — 97% of one rollout PR's thousand added lines were blank lines — and where the break belongs is the one placement formatters argued with. The fixable set is the edits every formatter agrees with.

`--format github` caps annotations at the ten per level GitHub renders and prints one notice for the remainder, instead of flooding the log with commands the interface discards. A new formatter-agreement test tier runs the fixer over formatter-clean input and asserts rustfmt and `dart format` still accept the result.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #44](https://github.com/ifiokjr/monostyle/pull/44)

## [0.3.7](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.7) (2026-09-28)

Grouped release for `release`.

### Fixes

#### Value-form decisions stay unpadded

_Packages:_ 🟢 _monostyle_, 🟢 _monostyle_rules_

A decision written as a value is not a statement. Three shapes proved it downstream, each by making the fixer's output fail a repository's formatter.

`final fill = color ?? switch (icon) { … };` assigns a decision's result, so both blank-line rules now walk up through continuation lines to the binding that is still unfinished and stand down. `} else if (name.startsWith('h') ||` reopens a chain that continues onto the next line, so the after-rule requires the chain to actually be finished. `final m = { for (…) …, if (…) … };` puts a `for` or `if` on element lines of one map value, and the enclosing opener is inspected directly because the depth table deliberately ignores braces.

Two rules anchoring a blank at the same byte — a `return [for (…) …];` is both a return and a control-flow statement — both applied and wrote two blanks where one was asked for. The fix engine now collapses identical insert anchors into the single edit they agree on.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #42](https://github.com/ifiokjr/monostyle/pull/42) · _Related issues:_ [#41](https://github.com/ifiokjr/monostyle/issues/41)

## [0.3.6](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.6) (2026-09-28)

Grouped release for `release`.

### Features

#### Fixer safety net and raw-string lexing

_Packages:_ 🟠 _monostyle_, 🟠 _monostyle_lexer_, 🟠 _monostyle_rules_, 🟢 _monostyle_core_

Three rules could edit bytes they did not understand. Each now stands on a guarantee.

`blank-line-before-control-flow` padded `} else if`, `} catch`, and bare `else` — the middle of a single decision chain — and `blank-line-after-control-flow` inserted blanks inside function-call argument lists after a `match` used as an expression. Both now read the shape before firing: a line that continues the statement above is not a new decision, and a line starting inside an open expression is not a statement.

The detached-comment fix spanned from its blank through the comment _below_ the gap, so applying it could erase the comment (the structural check caught this downstream and reverted whole files, silently withholding every other fix). The fix now spans the blank run only, and a comment below the gap starts its own block.

The fixer itself gained four guards. A fix may not land inside a literal's bytes or a comment's; a file whose scan hit an unterminated construct is skipped outright, because the lexer was guessing where its constructs end; a whitespace-only rewrite is re-lexed and compared structurally before it is written, and any mismatch throws the whole rewrite away; and a pure-CRLF file stays pure-CRLF.

The scanner learned two constructs it flattened into plain strings. C++'s `R"(…)"` and `R"delim(…)delim"` — braces, quotes, and parens inside are data, and the closer joins the custom delimiter. Java text blocks, where a `"""` block's braces and single quotes are content until the closing triple.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #35](https://github.com/ifiokjr/monostyle/pull/35)

## [0.3.5](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.5) (2026-09-27)

Grouped release for `release`.

### Features

#### Fixer safety net and raw-string lexing

_Packages:_ 🟠 _monostyle_, 🟠 _monostyle_lexer_, 🟠 _monostyle_rules_, 🟢 _monostyle_core_

Three rules could edit bytes they did not understand. Each now stands on a guarantee.

`blank-line-before-control-flow` padded `} else if`, `} catch`, and bare `else` — the middle of a single decision chain — and `blank-line-after-control-flow` inserted blanks inside function-call argument lists after a `match` used as an expression. Both now read the shape before firing: a line that continues the statement above is not a new decision, and a line starting inside an open expression is not a statement.

The detached-comment fix spanned from its blank through the comment _below_ the gap, so applying it could erase the comment (the structural check caught this downstream and reverted whole files, silently withholding every other fix). The fix now spans the blank run only, and a comment below the gap starts its own block.

The fixer itself gained four guards. A fix may not land inside a literal's bytes or a comment's; a file whose scan hit an unterminated construct is skipped outright, because the lexer was guessing where its constructs end; a whitespace-only rewrite is re-lexed and compared structurally before it is written, and any mismatch throws the whole rewrite away; and a pure-CRLF file stays pure-CRLF.

The scanner learned two constructs it flattened into plain strings. C++'s `R"(…)"` and `R"delim(…)delim"` — braces, quotes, and parens inside are data, and the closer joins the custom delimiter. Java text blocks, where a `"""` block's braces and single quotes are content until the closing triple.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #35](https://github.com/ifiokjr/monostyle/pull/35)

## [0.3.4](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.4) (2026-09-25)

Grouped release for `release`.

### Fixes

#### Single-line control-flow statements read as a sequence

_Packages:_ 🟢 _monostyle_, 🟢 _monostyle_rules_

Two rules asked for padding where the code already reads as one shape.

`blank-line-before-control-flow` fired on the second `if` in a pair like `if (a > b) return 1;` / `if (c < d) return 0;` — both single-line, both guards, no blank between them. That is a tight guard sequence, the same structure the return rule already exempts, and it now reads as one too: a control-flow statement whose braces balance and which opens no block is single-line, and two of those in a row need no blank between them. A multi-line block still asks for the blank, because its body is a group.

`blank-line-before-return` fired on `Err(tokens) => return tokens,` inside a match arm, which is what made the fixer insert a blank between two single-line arms. A return inside a match or switch arm is an alternative — a case of one decision — and padding between the arms is the formatter's call.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #32](https://github.com/ifiokjr/monostyle/pull/32)

## [0.3.3](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.3) (2026-09-24)

Grouped release for `release`.

### Features

#### Inline annotations on GitHub pull requests

_Packages:_ 🟠 _monostyle_

`monostyle check . --format github` now emits every finding as a GitHub Actions workflow command. GitHub renders those as inline annotations on the pull request diff — the same surface an ESLint or Clippy annotation uses — so a reviewer sees where the improvements are without opening the full report.

Severity maps to the annotation level: `Minor` findings are warnings and `Major` and `Critical` findings are errors. The `%`, `\r`, and `\n` characters in the message are encoded, so a message containing a percent sign or a newline cannot truncate the annotation.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #30](https://github.com/ifiokjr/monostyle/pull/30)

## [0.3.2](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.2) (2026-09-23)

Grouped release for `release`.

### Features

#### `blank-line-before-return` is now auto-fixable

_Packages:_ 🟠 _monostyle_, 🟠 _monostyle_rules_

The return rule asked for a blank line but carried no fix, which made the largest single finding class in every repository a manual chore. The fix inserts the blank above the return — the same edit, and the same formatter-safety argument, as the blank-line insertion the before-control-flow rule has always carried: Rustfmt, Prettier, Black, and `dart format` all preserve blank lines between statements and none of them add one.

`monostyle rules --fixable` now lists five fixable rules, and the discovery sample fires on every one of them. The idempotence property holds: a second `monostyle fix` run changes nothing.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #28](https://github.com/ifiokjr/monostyle/pull/28)

## [0.3.1](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.1) (2026-09-23)

Grouped release for `release`.

### Fixes

#### Fix Dart raw strings swallowing the rest of the file

_Packages:_ 🟢 _monostyle_, 🟢 _monostyle_lexer_, 🟢 _monostyle_rules_

In Dart, `r'...'` is a raw string: the backslash is an ordinary character, not an escape. The scanner honored `\'` inside `r'...'` anyway, so a raw string holding a backslash never closed. Every following line was classified as blank string content, with two consequences: the layout rules went blind for the rest of the file, and the blank-line fixer deleted the "blank" lines — real code — as formatting. On a downstream repository the fixer removed seven lines of live Dart from a build script this way.

Raw prefixed forms no longer honor escapes, and a backslash at the end of a raw line no longer continues the literal. The file now lexes as code, and the fixer leaves it alone.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #26](https://github.com/ifiokjr/monostyle/pull/26)

## [0.3.0](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.0) (2026-09-23)

Grouped release for `release`.

### Breaking changes

#### Padding is symmetric, and comments stay attached

_Packages:_ 🔴 _monostyle_, 🔴 _monostyle_core_, 🔴 _monostyle_rules_

Reviewing the fixes from this release cycle on real pull requests surfaced two one-sided rules.

##### New: `readability/blank-line-after-control-flow`

The existing rule puts a blank line before a branch; nothing put one after its block. A `}` crowded against the next `let` reads as though the branch were still open, so the new rule asks for the same gap on the way out — when statements follow in the same scope. It stays quiet at the end of an enclosing body, where closing punctuation asks for nothing, and leaves the blanks its sibling rules already report to them, so one missing line is never counted twice.

##### New: `readability/detached-comment`

A comment above a line describes that line, so the blank the old remediation runs inserted between a comment and its `if` did not make the comment breathe — it orphaned it. Comments belong downward: padding goes above the comment, never between the comment and its code. The rule reports the detachment with a fix that re-attaches it, which repairs the mdt damage directly: the `// Position at
end of line` comment the report came from is now flagged and fixed by the tool itself.

Both rules carry fixes, are formatter-safe, and are on by default. The `--fixable` discovery sample now exercises all four fixable shapes, so `monostyle rules --fixable` lists them.

##### Why major before 1.0

Two new on-by-default rules change what a run reports on unchanged code. Under the pre-1.0 semver convention monochange applies, `major` moves the minor digit: 0.2.1 to 0.3.0.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #24](https://github.com/ifiokjr/monostyle/pull/24)

## [0.2.1](https://github.com/ifiokjr/monostyle/releases/tag/v0.2.1) (2026-09-22)

Grouped release for `release`.

### Fixes

#### List every fixable rule in `monostyle rules --fixable`

_Packages:_ 🟢 _monostyle_

The listing worked by running each rule over a hard-coded sample and keeping the ones that produced an edit. The sample contained a crowded control-flow statement but no stacked blank lines, so the blank-line collapse added in this release never appeared in the list: `monostyle rules --fixable` reported one fixable rule where there were two.

The sample now holds one problem of every fixable shape. The approach itself — discovering fixability by running the rule rather than declaring it — is unchanged, and is the right one: a declared flag is a second place to forget, as this bug demonstrates.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #22](https://github.com/ifiokjr/monostyle/pull/22)

## [0.2.0](https://github.com/ifiokjr/monostyle/releases/tag/v0.2.0) (2026-09-21)

Grouped release for `release`.

### Breaking changes

#### Fix five rule-correctness defects

_Packages:_ 🔴 _monostyle_, 🔴 _monostyle_core_, 🔴 _monostyle_lexer_, 🔴 _monostyle_metrics_, 🔴 _monostyle_rules_

Running monostyle across thirteen real repositories surfaced five defects that made a score misleading or made the advice impossible to follow. The unsatisfiable `blank-line-before-return` rule found in the same run is fixed separately.

- **A configuration section discarded the repository-wide rules.** A section's rules replaced `[rules]` instead of layering onto it, so every threshold a section did not restate silently reverted to its default for the paths that section matched. The file read correctly, which made the effect invisible.
- **The code rules ran against Markdown prose.** A Markdown file lexes as one language, so `magic-number` read a numbered list's `5.` as a numeric literal and `group-separation` read the list as an unbroken statement run. A prose list scored 86.6 where it should score 100.
- **A bodyless declaration ran to the end of the file.** A trait method ending in `;` never opened a body, so the unit stayed open until the file did, and a one-line declaration was reported as an oversized unit with a low maintainability index.
- **A rustdoc `# Errors` list was read as commented-out code.** The rule treats `::` as proof of code, and a doc comment listing variants writes them as `Error::Variant`.
- **A keyword inside an attribute was read as control flow.** `#[serde(default, rename_all = "kebab-case")]` was reported as a `default` branch missing its blank line, so the finding asked for a blank line inside an attribute list. A decorator or annotation has the same shape.

**Added:** `readability/excessive-blank-lines`. Every layout rule asks for a gap and none capped one, so following the tool's own advice could grow a gap without limit; five blank lines between two `match` arms satisfied every rule that asked for a separation. The rule takes the larger of the configured maximum and the language's own convention, so PEP 8's two blank lines before a top-level Python definition are respected.

These fixes change scores, which is why this is a major bump before 1.0 (monochange applies the pre-1.0 convention, where `major` moves the minor digit): fewer findings are reported on the same code, and a repository that was failing a threshold may now pass it.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #18](https://github.com/ifiokjr/monostyle/pull/18) · _Related issues:_ [#12](https://github.com/ifiokjr/monostyle/issues/12)

#### Make grouping measurable, and document what the rules are

_Packages:_ 🔴 _monostyle_, 🔴 _monostyle_core_, 🔴 _monostyle_rules_

##### `group-separation` now measures what it claims to

The rule never looked inside a function body. A single flag was set by a type declaration and never cleared, and every statement in a function was classified as a new item, so the runs the rule exists to find went unreported while a struct's fields were counted as statements.

Splitting a long run could not clear the finding either. Each half of a long run stays over the limit, and because the finding points at the run's start, a fixer that inserted a blank line there added whitespace outside the measured run and re-triggered itself on the next pass. That loop is what stacked five and eight consecutive blank lines in downstream repositories.

- The limit is now `max-statements-per-group` (default 8) instead of a hard-coded constant, and a run only violates it when it is longer than the limit, so a run of exactly 8 is legal.
- The finding names both the run length and the limit, so a run can be split until it clears.
- Function and control-flow bodies are measured; type bodies, `switch` and `match` arms, and literals are not. A struct's fields are one item, an arm is one alternative, and a twelve-field constructor is data.
- A body closes when its own block ends, so a declaration nested inside a function no longer silences the statements after it.

##### `excessive-blank-lines` is now auto-fixable

`monostyle fix` deletes the blank lines past the allowance and keeps exactly that many — one in Rust, Go, and TypeScript, two in Python and Dart. The number kept is the one the finding measured against, so the fix cannot disagree with the rule and a second run changes nothing.

Together with the blank-line insertion the tool already had, this closes the loop the stacking came from: every other layout rule asks for a gap without bounding it, and this pair supplies both the gap and the ceiling.

##### Four Markdown rules can be disabled

`markdown/fence-without-language`, `markdown/fence-language-unknown`, `markdown/no-title`, and `markdown/skipped-heading-level` were documented as rules while being emitted from inside another one, so naming any of them in `disabled-rules` did nothing and `monostyle rules` never listed them. Each is a registry entry now. `markdown/heading-structure` is kept as an alias so configuration written against it still disables both heading rules.

##### Checked-in bundles are skipped

A committed esbuild or webpack bundle is a dependency's code, and scoring it describes the dependency rather than the project. A bundle's banner on the first line is now recognized; a hand-written file that merely mentions a build tool in a comment is still analyzed.

##### Faster on large files

The expression-depth check walked every earlier line for every line, which made analysis quadratic in file size: a twenty-thousand-line file took sixteen seconds and a forty-thousand-line file took sixty. The depth is now computed once per file and each lookup is constant. The same inputs take about a second.

##### The rule table is complete and guarded

Five registered rules were missing from the documentation (`magic-number`, `short-identifier`, `empty-handler`, `commented-out-code`, and `excessive-blank-lines`), and the two new configuration keys are now documented with the per-language blank-line floor explained. Tests check both directions — every registered rule appears in the table, and every name in the table has a registry entry — so the drift that made four rules impossible to disable cannot return.

##### Why this is a `major` bump before 1.0

The changeset is `major` because monochange applies the pre-1.0 semver convention, where a `major` bump on `0.y.z` moves the minor digit. For a package below 1.0 that is how you say "the numbers a user sees will change, and a threshold that was failing may now pass" without claiming an API break that has not happened. A `minor` bump under the same convention would produce `0.1.1`, which reads as a patch and would understate the change.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #19](https://github.com/ifiokjr/monostyle/pull/19)

### Fixes

- 🟢 **monostyle_rules**: **Count multiline continuations as one statement.** The group-separation rule now ignores lines that begin inside an open expression or continue a formatted method chain. Multiline calls and collections no longer inflate the statement count, while genuine eight-statement runs remain reportable. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #15](https://github.com/ifiokjr/monostyle/pull/15) · _Closed issues:_ [#13](https://github.com/ifiokjr/monostyle/issues/13)
- 🟢 **monostyle_rules**: **Honor blank separators before returns.** The return-spacing rule now checks the physical separation above a return before looking for the previous code line, so a blank line satisfies the rule instead of being skipped. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #14](https://github.com/ifiokjr/monostyle/pull/14) · _Closed issues:_ [#12](https://github.com/ifiokjr/monostyle/issues/12)

## [0.1.0](https://github.com/ifiokjr/monostyle/releases/tag/v0.1.0) (2026-09-20)

Grouped release for `release`.

### Breaking changes

#### First release

_Packages:_ 🔴 _monostyle_, 🔴 _monostyle_core_, 🔴 _monostyle_languages_, 🔴 _monostyle_lexer_, 🔴 _monostyle_markdown_, 🔴 _monostyle_metrics_, 🔴 _monostyle_rules_, 🔴 _@monostyle-rs/cli_, 🔴 _@monostyle-rs/cli-darwin-arm64_, 🔴 _@monostyle-rs/cli-darwin-x64_, 🔴 _@monostyle-rs/cli-linux-arm64-gnu_, 🔴 _@monostyle-rs/cli-linux-arm64-musl_, 🔴 _@monostyle-rs/cli-linux-x64-gnu_, 🔴 _@monostyle-rs/cli-linux-x64-musl_, 🔴 _@monostyle-rs/cli-win32-arm64-msvc_, 🔴 _@monostyle-rs/cli-win32-x64-msvc_, 🔴 _@monostyle-rs/skill_

monostyle scores the complexity and readability of a codebase, a file, or a function, out of 100. Every point lost is traced to a named rule with an explanation and a suggested fix, so a report is a worklist rather than a grade.

**Two scores.** Readability measures how the code looks: whether complex sections have room to breathe, whether sequential control flow is separated, how deeply logic nests, and whether comments explain the hard parts. Complexity measures how hard the code is to follow and to test, using cyclomatic complexity, cognitive complexity, NPath, exit counts, and a maintainability index.

**Twenty-three languages**, described by data profiles rather than parsers, so adding one is a data edit.

**Per-path cutoffs.** A repository is not one uniform standard, so `[[section]]` entries hold tests, vendored code, and generated clients to their own bars.

**Actionable output.** Findings rank by the share of penalty each accounts for, name their worst offender as `path:line`, and carry a suggested fix. `monostyle fix` applies the one edit that is safe to automate.

**Fast.** A 2,198-file repository with 232,000 lines of code completes in about a second.
