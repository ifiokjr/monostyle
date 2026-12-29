# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.30](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.30) (2026-12-29)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.30 as part of group `release`.**

## [0.3.29](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.29) (2026-11-29)

### Fixes

- **Count cognitive nesting the way the specification does.** The depth counter treated the unit's own body, every match-arm block, and every `} else {` as a nesting level, so a function paid points the SonarSource specification never charges. Nesting now rises only for `if`, loops, `match`/`switch`, `catch`, nested functions, and closures. `else if` chains, including Ruby's `elsif`, stay flat, and a block that opens and closes on one line no longer leaves its level behind. Scores for nested code drop to the spec's numbers: four sequential top-level `if`s score 4, and a three-arm `match` of `if`/`else` scores 10. _Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #93](https://github.com/ifiokjr/monostyle/pull/93) · _Closed issues:_ [#85](https://github.com/ifiokjr/monostyle/issues/85)

## [0.3.28](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.28) (2026-11-02)

### Fixes

#### The line model borrows the source instead of copying it

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #98](https://github.com/ifiokjr/monostyle/pull/98)

The scanner made one heap allocation per character: it read the rest of the line into a string for every code character to look for a heredoc, collected a lookahead window for every character before checking whether a literal could begin there, and cloned the open literal — owned closer included — for every character inside a string. Each of those is now a slice or a borrowed profile string. On this repository's largest file, lexing went from 146,116 allocations to 6,822 (64 per line to 3), and a plain code line now allocates exactly once.

`LexedFile` and `LexedLine` carry the source's lifetime: a line's text and indentation are slices of the source, its decision and nesting keywords are the profile's own static strings, the keyword pass tokenizes into slices rather than owned words, and the masked view is the text's own prefix until a literal or comment forces it apart. `LexedLine::comment_body` returns a slice rather than a copy, and the unused `markdown::lexed_lines` helper is gone.

Every CRLF-terminated line's byte range ended one byte early, and a blank CRLF line's range ran backwards, because the line was closed one byte too soon. The copied text hid it; the borrowed text exposed it. The range is now exact.

#### Preserve Shell and YAML literal boundaries

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #103](https://github.com/ifiokjr/monostyle/pull/103)

Recognize Shell here-strings without opening a heredoc from their operator suffix. Keep complete quoted heredoc openers and every body character inside their correct literal boundaries, including Unicode byte ranges.

Treat YAML literal and folded block payloads as data until dedent or EOF. Embedded quotes and comments no longer hide later mappings or create false diagnostics.

End braced Shell function metrics at their closing brace while preserving the language's decision and nesting rules.

#### Preserve function declarations and brace ownership

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #95](https://github.com/ifiokjr/monostyle/pull/95)

Recognize Rust functions after restricted visibility and qualifiers, while keeping constant tables and function-pointer data out of function metrics. Preserve real function names, boundaries, decisions and parameter findings.

Walk braces in reverse character order when locating an enclosing group. Nested objects and blocks no longer overflow or lose the required whitespace findings.

Keep Rust lifetime parameters, references and labels visible to unit metrics, while preserving character and byte literal masking.

Separate Halstead token classification from cursor advancement without changing operator or operand streams.

#### The rule pipeline stops copying what it reads

_Owner:_ [@ifiokjr](https://github.com/ifiokjr) · _Review:_ [PR #101](https://github.com/ifiokjr/monostyle/pull/101)

Halstead's distinct-token sets allocated a copy of every token before inserting it — one heap allocation per token, tens per line — and unit detection copied every code line's masked text twice per line. Both borrow now, and the measurement stage allocates a fraction of what it did.

The quality rules borrow their findings' material as well: numeric literals, assigned and declared names, and handler keywords are slices of the line rather than owned strings, keyword comparison no longer lowercases into a heap string, and literal parsing skips separators through a stack buffer. Unit reports carry their risk bands as the static strings they already were, and the group-separation depth table counts all four bracket kinds in one pass over a line instead of four.

Analyzing this repository's largest source file went from 11.1 to 7.3 heap allocations per line, with every test, the allocation ceilings, and the dogfood floor unchanged.

## [0.3.27](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.27) (2026-10-23)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.27 as part of group `release`.**

## [0.3.26](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.26) (2026-10-07)

### Fixes

- **An else-if is one decision, not three.** The lexer recorded "if", "else if", and "else" as three nesting keywords for a single `} else if x {` line, so cognitive complexity charged one construct three times, once at full nesting depth. A function whose honest score is 12 measured 17. The else-if count is now subtracted from the bare "if" and "else" counts, which charged every else-if-bearing codebase the tool has scored. _Owner:_ Ifiok Jr. · _Introduced in:_ [c732f6e](https://github.com/ifiokjr/monostyle/commit/c732f6e0642bd6c55803f998a76a38378c2e8d68)

## [0.3.25](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.25) (2026-10-05)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.25 as part of group `release`.**

## [0.3.24](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.24) (2026-10-01)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.24 as part of group `release`.**

## [0.3.23](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.23) (2026-10-01)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.23 as part of group `release`.**

## [0.3.22](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.22) (2026-10-01)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.22 as part of group `release`.**

## [0.3.21](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.21) (2026-10-01)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.21 as part of group `release`.**

## [0.3.20](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.20) (2026-09-29)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.20 as part of group `release`.**

## [0.3.19](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.19) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.19 as part of group `release`.**

## [0.3.18](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.18) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.18 as part of group `release`.**

## [0.3.17](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.17) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.17 as part of group `release`.**

## [0.3.16](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.16) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.16 as part of group `release`.**

## [0.3.15](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.15) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.15 as part of group `release`.**

## [0.3.14](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.14) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.14 as part of group `release`.**

## [0.3.13](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.13) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.13 as part of group `release`.**

## [0.3.12](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.12) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.12 as part of group `release`.**

## [0.3.11](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.11) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.11 as part of group `release`.**

## [0.3.10](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.10) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.10 as part of group `release`.**

## [0.3.9](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.9) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.9 as part of group `release`.**

## [0.3.8](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.8) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.8 as part of group `release`.**

## [0.3.7](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.7) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.7 as part of group `release`.**

## [0.3.6](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.6) (2026-09-28)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.6 as part of group `release`.**

## [0.3.5](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.5) (2026-09-27)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.5 as part of group `release`.**

## [0.3.4](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.4) (2026-09-25)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.4 as part of group `release`.**

## [0.3.3](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.3) (2026-09-24)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.3 as part of group `release`.**

## [0.3.2](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.2) (2026-09-23)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.2 as part of group `release`.**

## [0.3.1](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.1) (2026-09-23)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.1 as part of group `release`.**

## [0.3.0](https://github.com/ifiokjr/monostyle/releases/tag/v0.3.0) (2026-09-23)

### Changed

#### No package-specific changes were recorded; `monostyle_metrics` was updated to 0.3.0 as part of group `release`.

## [0.2.1](https://github.com/ifiokjr/monostyle/releases/tag/v0.2.1) (2026-09-22)

### Changed

- **No package-specific changes were recorded; `monostyle_metrics` was updated to 0.2.1 as part of group `release`.**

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

## [0.1.0](https://github.com/ifiokjr/monostyle/releases/tag/v0.1.0) (2026-09-20)

### Breaking changes

#### First release

monostyle scores the complexity and readability of a codebase, a file, or a function, out of 100. Every point lost is traced to a named rule with an explanation and a suggested fix, so a report is a worklist rather than a grade.

**Two scores.** Readability measures how the code looks: whether complex sections have room to breathe, whether sequential control flow is separated, how deeply logic nests, and whether comments explain the hard parts. Complexity measures how hard the code is to follow and to test, using cyclomatic complexity, cognitive complexity, NPath, exit counts, and a maintainability index.

**Twenty-three languages**, described by data profiles rather than parsers, so adding one is a data edit.

**Per-path cutoffs.** A repository is not one uniform standard, so `[[section]]` entries hold tests, vendored code, and generated clients to their own bars.

**Actionable output.** Findings rank by the share of penalty each accounts for, name their worst offender as `path:line`, and carry a suggested fix. `monostyle fix` applies the one edit that is safe to automate.

**Fast.** A 2,198-file repository with 232,000 lines of code completes in about a second.
