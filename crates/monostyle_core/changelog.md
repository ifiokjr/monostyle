# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.30](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.30) (2026-12-29)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.30 as part of group `release`.**

## [0.3.29](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.29) (2026-11-29)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.29 as part of group `release`.**

## [0.3.28](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.28) (2026-11-02)

### Features

#### Measure each file's units once and stop copying the findings

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #97](https://github.com/ifiokjr/monostyle/pull/97)

Seven rules each built their own set of measured units per file, so unit detection and the per-unit cyclomatic, cognitive, Halstead, and maintainability figures ran seven times over every file. The run context now holds one `UnitSet` shared by the rules and the report, and rules that never look at units never pay for them.

Findings borrow their text: the rule name is a registry constant and most suggestions are fixed sentences, so a rule name is no longer copied into every finding and a fixed suggestion owns nothing. Project-wide ranking and scoring work from references instead of cloning every finding and its path, and the worst-offender location for a rule is built only when a finding actually wins that title.

Attributing findings to units is now a binary search per unit rather than a scan of every finding for every unit, and rules are matched by name through a hash map rather than a linear scan of the registry. `f64` ordering uses `total_cmp` throughout, and the rule table is a static rather than a per-file allocation.

Deleting the orphaned `metrics_bridge.rs` removes the last copy of the address-keyed unit cache whose wrong-by-construction keying was documented as unsound when `UnitSet` replaced it.

## [0.3.27](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.27) (2026-10-23)

### Features

- **score YAML and properties files and Ruby podspecs.** YAML (.yaml/.yml) and Java properties (.properties, including gradle.properties) join the scored languages with indentation-based block detection: no decision points, but comments, strings, line length, and blank-line structure are scored. Ruby now resolves .podspec files, and yaml fences in Markdown are scored instead of skipped as unanalyzed. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #88](https://github.com/ifiokjr/monostyle/pull/88)

## [0.3.26](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.26) (2026-10-07)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.26 as part of group `release`.**

## [0.3.25](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.25) (2026-10-05)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.25 as part of group `release`.**

## [0.3.24](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.24) (2026-10-01)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.24 as part of group `release`.**

## [0.3.23](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.23) (2026-10-01)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.23 as part of group `release`.**

## [0.3.22](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.22) (2026-10-01)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.22 as part of group `release`.**

## [0.3.21](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.21) (2026-10-01)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.21 as part of group `release`.**

## [0.3.20](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.20) (2026-09-29)

### Fixes

#### Measure what the author chose, not the formatter

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #69](https://github.com/ifiokjr/monostyle/pull/69)

Rolling monostyle across ten real repositories produced more than 40,000 findings, and the largest clusters were the tool being wrong rather than the code: the formatter's own layout punished as nesting, valid fence tags called misspellings, and names that belong to the language reported as naming problems. Each is fixed here.

**Indentation and line width.** A call's arguments, a chained call, an operator continuation, a closing bracket, and a match arm's label and body all sit deeper than the statement they belong to because the formatter put them there. Only a line that opens something is measured now, and a new `tab-width` key measures columns the way the project's formatter draws them — dprint's common TypeScript setting writes two-column tabs, and charging four made every multi-level line report as both over-indented and over-long.

**Magic numbers.** A literal is named when the thing beside it names it: an enum variant's discriminant, a named field's value, a type's own parameter (`[u8; 32]`, `String<64>`), and a row of a data table. Those four covered the overwhelming majority of the 6,380 findings lootbox reported and the 8,233 solana_kit reported, none of which any author could act on.

**Short identifiers.** `Ok`, `Err`, `u8`, `i32`, `V1`, and the coordinate conventions (`dx`, `dy`, `rx`, `ry`) are vocabulary rather than choices, and a numeric literal is never an identifier.

**Markdown.** `toml`, `yaml`, `json`, `text` and thirty more are valid fence tags that monostyle simply does not analyze; only a tag naming no language at all is reported now, which is what makes the rule able to catch a real typo. A `title:` in frontmatter counts as the document's title, so a docs site's pages are no longer reported for having none.

**Two rules corrected.** A same-line Swift `} catch { result(error) }` was reported as an empty handler because the non-empty body fell through to the next line — the enclosing brace. And `case`/`when`/`default` left the nesting keyword lists: an arm label is a branch of a decision already counted, and its body sits at the arm's level rather than a level deeper.

## [0.3.19](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.19) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.19 as part of group `release`.**

## [0.3.18](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.18) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.18 as part of group `release`.**

## [0.3.17](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.17) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.17 as part of group `release`.**

## [0.3.16](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.16) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.16 as part of group `release`.**

## [0.3.15](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.15) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.15 as part of group `release`.**

## [0.3.14](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.14) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.14 as part of group `release`.**

## [0.3.13](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.13) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.13 as part of group `release`.**

## [0.3.12](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.12) (2026-09-28)

### Fixes

- **Anchored ignore patterns match under absolute roots.** Patterns are root-relative by gitignore semantics, but the directory walker handed the whole absolute path to the matcher, whose leading segments are the machine's directory names — so `content/**` silently ignored nothing when monostyle was invoked with an absolute path, while `**/`-prefixed patterns masked the bug by matching anywhere. The walker now strips the root before pattern matching; the generated-header and bundle checks keep the full path because they read the file. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #52](https://github.com/ifiokjr/monostyle/pull/52)

## [0.3.11](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.11) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.11 as part of group `release`.**

## [0.3.10](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.10) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.10 as part of group `release`.**

## [0.3.9](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.9) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.9 as part of group `release`.**

## [0.3.8](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.8) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.8 as part of group `release`.**

## [0.3.7](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.7) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.7 as part of group `release`.**

## [0.3.6](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.6) (2026-09-28)

### Fixes

#### Fixer safety net and raw-string lexing

Three rules could edit bytes they did not understand. Each now stands on a guarantee.

`blank-line-before-control-flow` padded `} else if`, `} catch`, and bare `else` — the middle of a single decision chain — and `blank-line-after-control-flow` inserted blanks inside function-call argument lists after a `match` used as an expression. Both now read the shape before firing: a line that continues the statement above is not a new decision, and a line starting inside an open expression is not a statement.

The detached-comment fix spanned from its blank through the comment _below_ the gap, so applying it could erase the comment (the structural check caught this downstream and reverted whole files, silently withholding every other fix). The fix now spans the blank run only, and a comment below the gap starts its own block.

The fixer itself gained four guards. A fix may not land inside a literal's bytes or a comment's; a file whose scan hit an unterminated construct is skipped outright, because the lexer was guessing where its constructs end; a whitespace-only rewrite is re-lexed and compared structurally before it is written, and any mismatch throws the whole rewrite away; and a pure-CRLF file stays pure-CRLF.

The scanner learned two constructs it flattened into plain strings. C++'s `R"(…)"` and `R"delim(…)delim"` — braces, quotes, and parens inside are data, and the closer joins the custom delimiter. Java text blocks, where a `"""` block's braces and single quotes are content until the closing triple.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #35](https://github.com/ifiokjr/monostyle/pull/35)

## [0.3.5](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.5) (2026-09-27)

### Fixes

#### Fixer safety net and raw-string lexing

Three rules could edit bytes they did not understand. Each now stands on a guarantee.

`blank-line-before-control-flow` padded `} else if`, `} catch`, and bare `else` — the middle of a single decision chain — and `blank-line-after-control-flow` inserted blanks inside function-call argument lists after a `match` used as an expression. Both now read the shape before firing: a line that continues the statement above is not a new decision, and a line starting inside an open expression is not a statement.

The detached-comment fix spanned from its blank through the comment _below_ the gap, so applying it could erase the comment (the structural check caught this downstream and reverted whole files, silently withholding every other fix). The fix now spans the blank run only, and a comment below the gap starts its own block.

The fixer itself gained four guards. A fix may not land inside a literal's bytes or a comment's; a file whose scan hit an unterminated construct is skipped outright, because the lexer was guessing where its constructs end; a whitespace-only rewrite is re-lexed and compared structurally before it is written, and any mismatch throws the whole rewrite away; and a pure-CRLF file stays pure-CRLF.

The scanner learned two constructs it flattened into plain strings. C++'s `R"(…)"` and `R"delim(…)delim"` — braces, quotes, and parens inside are data, and the closer joins the custom delimiter. Java text blocks, where a `"""` block's braces and single quotes are content until the closing triple.

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #35](https://github.com/ifiokjr/monostyle/pull/35)

## [0.3.4](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.4) (2026-09-25)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.4 as part of group `release`.**

## [0.3.3](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.3) (2026-09-24)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.3 as part of group `release`.**

## [0.3.2](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.2) (2026-09-23)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.2 as part of group `release`.**

## [0.3.1](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.1) (2026-09-23)

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.3.1 as part of group `release`.**

## [0.3.0](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.0) (2026-09-23)

### Breaking changes

#### Padding is symmetric, and comments stay attached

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

### Changed

- **No package-specific changes were recorded; `monostyle_core` was updated to 0.2.1 as part of group `release`.**

## [0.2.0](https://github.com/ifiokjr/monostyle/releases/tag/v0.2.0) (2026-09-21)

### Breaking changes

#### Fix five rule-correctness defects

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

## [0.1.0](https://github.com/ifiokjr/monostyle/releases/tag/v0.1.0) (2026-09-20)

### Breaking changes

#### First release

monostyle scores the complexity and readability of a codebase, a file, or a function, out of 100. Every point lost is traced to a named rule with an explanation and a suggested fix, so a report is a worklist rather than a grade.

**Two scores.** Readability measures how the code looks: whether complex sections have room to breathe, whether sequential control flow is separated, how deeply logic nests, and whether comments explain the hard parts. Complexity measures how hard the code is to follow and to test, using cyclomatic complexity, cognitive complexity, NPath, exit counts, and a maintainability index.

**Twenty-three languages**, described by data profiles rather than parsers, so adding one is a data edit.

**Per-path cutoffs.** A repository is not one uniform standard, so `[[section]]` entries hold tests, vendored code, and generated clients to their own bars.

**Actionable output.** Findings rank by the share of penalty each accounts for, name their worst offender as `path:line`, and carry a suggested fix. `monostyle fix` applies the one edit that is safe to automate.

**Fast.** A 2,198-file repository with 232,000 lines of code completes in about a second.
