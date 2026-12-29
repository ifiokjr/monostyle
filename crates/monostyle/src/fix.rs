//! Applying fixes.
//!
//! # How edits are applied safely
//!
//! Fixes are byte-range replacements over the original source. Applying them in ascending order
//! would invalidate every offset after the first edit, so they are applied in **descending** order
//! by start offset: an edit near the end of the file shifts nothing that a later edit refers to.
//!
//! Four further rules keep the result correct:
//!
//! 1. **Overlapping fixes are dropped, not merged.** Two rules editing the same bytes cannot both
//!    be right, and picking one arbitrarily could produce code that neither rule intended. The
//!    first fix in file order wins and the conflict is reported.
//! 2. **A file is only written when every fix applied cleanly.** A partially fixed file is worse
//!    than an unfixed one, because the reader cannot tell which findings were addressed.
//! 3. **Nothing is edited inside a literal or a comment.** The lexer reports the byte ranges of
//!    strings, heredocs, and comments; a fix whose range enters one is rejected, because changing
//!    those bytes changes the program's data rather than its layout.
//! 4. **A whitespace-only rewrite is checked before it is written.** Moving blank lines cannot
//!    change the code's shape, so the fixed text is re-lexed and compared with the original: the
//!    same lines in the same kinds, the same literal contents, the same unterminated constructs.
//!    A mismatch means a rule mis-saw the file, and the file is left untouched.

use std::path::Path;
use std::path::PathBuf;

use monostyle_core::Fix;
use monostyle_lexer::LexedFile;
use monostyle_lexer::LineKind;
use monostyle_lexer::ProtectedRange;
use monostyle_lexer::lex;

/// The outcome of applying fixes to one file.
#[derive(Debug, Clone)]
pub struct AppliedFixes {
	/// The file that was fixed.
	pub path: PathBuf,
	/// How many fixes were applied.
	pub applied: usize,
	/// How many were skipped because they overlapped another fix.
	pub conflicts: usize,
	/// How many were refused because they would edit inside a literal or comment.
	pub rejected: usize,
	/// Whether the file was written, or only planned.
	pub written: bool,
	/// Whether the rewrite failed the structural check and was thrown away.
	pub reverted: bool,
	/// Whether the file was skipped because its scan hit an unterminated construct.
	pub skipped_untrusted: bool,
}

/// Applies `fixes` to `source`, returning the new text.
///
/// Returns the number of skipped conflicts alongside the text so a caller can report them rather
/// than silently dropping edits.
#[must_use]
pub fn apply_fixes(source: &str, fixes: &[Fix]) -> (String, usize) {
	// Conflicts are resolved before anything is applied, so the winner is decided by file order rather
	// than by the order the edits happen to be applied in. Resolving during application meant the edit
	// starting *latest* won, which contradicts what a reader expects from "the first fix in file
	// order" and would change if the application order ever changed.
	let mut ordered: Vec<&Fix> = fixes.iter().filter(|fix| !fix.is_empty()).collect();
	ordered.sort_by_key(|fix| (fix.span.start_byte, fix.span.end_byte));

	let (accepted, conflicts) = resolve_conflicts(source, ordered);

	// Applying back to front is what keeps the offsets valid: each edit is further from the end than
	// the next one applied, so no earlier offset has moved yet.
	let mut result = source.to_string();

	for fix in accepted.iter().rev() {
		result.replace_range(fix.span.start_byte..fix.span.end_byte, &fix.replacement);
	}

	(result, conflicts)
}

/// Picks the fixes that may be applied together, reporting how many were dropped.
///
/// The winner of a conflict is the first fix in file order, decided here before anything is applied.
fn resolve_conflicts<'a>(source: &str, ordered: Vec<&'a Fix>) -> (Vec<&'a Fix>, usize) {
	let mut accepted: Vec<&Fix> = Vec::new();
	let mut conflicts = 0;
	let mut last_end = 0;

	for fix in ordered {
		let start = fix.span.start_byte;
		let end = fix.span.end_byte;

		// A range outside the file is a rule bug rather than a fixable condition; skipping it is safer
		// than panicking on a slice.
		if end > source.len() || start > end {
			conflicts += 1;
			continue;
		}

		// An edit that reaches past the previous edit's end is a genuine overlap and cannot be
		// merged, so it loses and the winner stands.
		if start < last_end {
			conflicts += 1;
			continue;
		}

		// Two rules may anchor the same blank-line insertion at one byte — a `return` that
		// contains a control-flow keyword is both a return and a branch, and both rules ask
		// for the space above it. The edits agree, so one application satisfies both; applying
		// both wrote two blank lines, which formatters then collapsed.
		if start == end
			&& let Some(previous) = accepted.last()
			&& previous.span.start_byte == previous.span.end_byte
			&& previous.span.start_byte == start
		{
			continue;
		}

		last_end = end;
		accepted.push(fix);
	}

	(accepted, conflicts)
}

/// Whether `fix` would edit bytes strictly inside a protected region.
///
/// An insertion (a zero-width range) is allowed at either boundary of a region — placing a blank
/// line immediately before a string that starts a line is a layout change, not an edit to the
/// string — but not in its interior. Any non-zero-width range that overlaps a region's interior
/// is refused.
#[must_use]
pub fn enters_protected(fix: &Fix, ranges: &[ProtectedRange]) -> bool {
	let start = fix.span.start_byte;
	let end = fix.span.end_byte;

	ranges.iter().any(|range| {
		if start == end {
			range.start_byte < start && start < range.end_byte
		} else {
			start < range.end_byte && range.start_byte < end
		}
	})
}

/// Reading follows a symlink, but renaming the replacement would destroy the link itself.
/// A missing path is valid for a caller supplying source in memory.
fn fix_metadata(path: &Path) -> std::io::Result<Option<std::fs::Metadata>> {
	match path.symlink_metadata() {
		Ok(metadata) if metadata.is_symlink() => {
			Err(std::io::Error::new(
				std::io::ErrorKind::InvalidInput,
				format!("refusing to fix symlink: {}", path.display()),
			))
		}
		Ok(metadata) => Ok(Some(metadata)),
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
		Err(error) => Err(error),
	}
}

/// Writes `fixes` to `path`, or reports what would be written.
///
/// A dry run performs every step except the write, so the reported counts are the ones a real run
/// would produce. Both modes reject symlinks before reading the file.
pub fn fix_file(path: &Path, fixes: &[Fix], dry_run: bool) -> std::io::Result<AppliedFixes> {
	fix_metadata(path)?;

	let source = std::fs::read_to_string(path)?;
	fix_source(path, &source, fixes, dry_run)
}

/// Applies `fixes` to already-read `source` and writes the result to `path`.
/// A symlink is refused even in a dry run, which otherwise needs no file on disk.
///
/// Split from [`fix_file`] so a caller that has already read the file — the `fix` command, whose
/// analysis of that text produced the fixes — passes one buffer instead of reading the file twice.
/// Sharing the buffer also guarantees the byte spans in `fixes` describe exactly the text they are
/// applied to: with two reads, a save between them would apply one run's offsets to another run's
/// bytes.
pub fn fix_source(
	path: &Path,
	source: &str,
	fixes: &[Fix],
	dry_run: bool,
) -> std::io::Result<AppliedFixes> {
	fix_metadata(path)?;

	let scan = scan_of(path, source);

	// A scan that needed recovery means the lexer guessed where the constructs end. Its protected
	// ranges may be wrong in exactly the way that would let a fix corrupt a literal, so the file
	// is left for a human.
	if !scan.as_ref().is_none_or(LexedFile::is_clean) {
		return Ok(outcome(path, 0, 0, 0, false, false, true));
	}

	let ranges = scan
		.as_ref()
		.map(|lexed| lexed.protected.clone())
		.unwrap_or_default();
	let (rejected, fixable) = separate_protected(fixes, &ranges);
	let (rewritten, conflicts) = apply_fixes(source, &fixable);
	let applied = fixable.len().saturating_sub(conflicts);
	let (rewritten, reverted) = checked_rewrite(source, rewritten, &fixable, scan.as_ref());
	let changed = rewritten != source && !reverted;

	if !dry_run && changed {
		write_atomic(path, &rewritten)?;
	}

	Ok(outcome(
		path,
		applied,
		conflicts,
		rejected,
		!dry_run && changed,
		reverted,
		false,
	))
}

/// Writes `text` to `path` so a reader never sees a half-written file.
///
/// A direct write truncates the file first, so a crash or a full disk part-way through leaves the
/// source cut off mid-file — for a tool that rewrites the reader's own code, the worst available
/// failure. The replacement is written beside the target and renamed over it, which the filesystem
/// makes atomic. The original's permissions are copied onto the replacement first, so fixing a
/// script leaves it executable, and a failure anywhere removes the temporary file rather than
/// littering the tree.
fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
	let directory = path.parent().unwrap_or_else(|| Path::new("."));
	let name = path.file_name().map_or_else(
		|| "monostyle".to_string(),
		|name| name.to_string_lossy().into_owned(),
	);
	let temporary = directory.join(format!(".{name}.{}.monostyle-tmp", std::process::id()));

	let attempt = || {
		std::fs::write(&temporary, text)?;

		if let Some(metadata) = fix_metadata(path)? {
			std::fs::set_permissions(&temporary, metadata.permissions())?;
		}

		std::fs::rename(&temporary, path)
	};

	let result = attempt();

	if result.is_err() {
		let _ = std::fs::remove_file(&temporary);
	}

	result
}

/// Scans `source` under the language `path` implies, if it implies one.
fn scan_of<'source>(path: &Path, source: &'source str) -> Option<LexedFile<'source>> {
	crate::analysis::language_for_path(path).map(|language| lex(source, language))
}

/// Builds the record of what one fix run did to `path`.
fn outcome(
	path: &Path,
	applied: usize,
	conflicts: usize,
	rejected: usize,
	written: bool,
	reverted: bool,
	skipped_untrusted: bool,
) -> AppliedFixes {
	AppliedFixes {
		path: path.to_path_buf(),
		applied,
		conflicts,
		rejected,
		written,
		reverted,
		skipped_untrusted,
	}
}

/// Splits `fixes` into those a protected region does not cover, and a count of the rest.
fn separate_protected(fixes: &[Fix], ranges: &[ProtectedRange]) -> (usize, Vec<Fix>) {
	let rejected = fixes
		.iter()
		.filter(|fix| enters_protected(fix, ranges))
		.count();
	let fixable: Vec<Fix> = fixes
		.iter()
		.filter(|fix| !fix.is_empty() && !enters_protected(fix, ranges))
		.cloned()
		.collect();

	(rejected, fixable)
}

/// Returns the text a rewrite would leave behind, and whether it was thrown away.
///
/// The structural check runs over the whole fixed text, so a mismatch is a property of the file
/// rather than of one edit: everything is thrown away, not just the suspicious edit.
///
/// A pure-CRLF file has no bare line feeds of its own, so any the fixes introduced are re-terminated
/// rather than mixed into the file's line endings; writing an unchanged file would touch its
/// modification time, which defeats a build system watching for changes.
fn checked_rewrite(
	source: &str,
	rewritten: String,
	fixable: &[Fix],
	scan: Option<&LexedFile>,
) -> (String, bool) {
	let reverted = whitespace_only(fixable) && !structure_preserved(source, &rewritten, scan);
	let rewritten = if is_pure_crlf(source) {
		normalize_to_crlf(&rewritten)
	} else {
		rewritten
	};

	(rewritten, reverted)
}

/// Whether every fix's replacement is whitespace, which is what the layout rules produce.
fn whitespace_only(fixes: &[Fix]) -> bool {
	fixes
		.iter()
		.all(|fix| fix.replacement.chars().all(char::is_whitespace))
}

/// Whether every line feed in `source` is preceded by a carriage return.
fn is_pure_crlf(source: &str) -> bool {
	let bytes = source.as_bytes();
	bytes
		.iter()
		.zip(bytes.iter().skip(1))
		.all(|(previous, byte)| *byte != b'\n' || *previous == b'\r')
		&& bytes.first() != Some(&b'\n')
}

/// Re-terminates bare line feeds with carriage returns.
fn normalize_to_crlf(text: &str) -> String {
	let mut normalized = Vec::with_capacity(text.len());
	let mut previous = 0u8;

	for byte in text.bytes() {
		if byte == b'\n' && previous != b'\r' {
			normalized.push(b'\r');
		}

		normalized.push(byte);
		previous = byte;
	}

	// Inserting an ASCII byte into a UTF-8 stream cannot invalidate it, so the lossy fallback is
	// unreachable in practice and only keeps the function total.
	String::from_utf8(normalized)
		.unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

/// Whether a whitespace-only rewrite left the code's structure intact.
///
/// Blank lines are invisible to all three comparisons: line kinds are counted over non-blank
/// lines only, the masked skeleton drops whitespace by construction, and literal contents are
/// compared as sorted multisets so a reordering could never mask a change.
fn structure_preserved(source: &str, rewritten: &str, scan: Option<&LexedFile>) -> bool {
	let Some(before) = scan else {
		return true;
	};

	let after = lex(rewritten, before.language);

	if line_kinds(before) != line_kinds(&after) {
		return false;
	}

	if unterminated_counts(before) != unterminated_counts(&after) {
		return false;
	}

	protected_contents(source, before) == protected_contents(rewritten, &after)
}

/// The sorted multiset of kinds over a file's non-blank lines.
fn line_kinds(file: &LexedFile) -> [usize; 4] {
	let mut counts = [0; 4];

	for line in &file.lines {
		match line.kind {
			LineKind::Blank => {}
			LineKind::Comment => counts[0] += 1,
			LineKind::Code => counts[1] += 1,
			LineKind::CodeWithComment => counts[2] += 1,
			LineKind::Literal => counts[3] += 1,
		}
	}

	counts
}

/// The sorted multiset of constructs that were still open at end of file.
fn unterminated_counts(file: &LexedFile) -> [usize; 4] {
	let mut counts = [0; 4];

	for record in &file.unterminated {
		match record.kind {
			monostyle_lexer::UnterminatedKind::BlockComment => counts[0] += 1,
			monostyle_lexer::UnterminatedKind::Literal => counts[1] += 1,
			monostyle_lexer::UnterminatedKind::Heredoc => counts[2] += 1,
			monostyle_lexer::UnterminatedKind::Regex => counts[3] += 1,
		}
	}

	counts
}

/// The sorted raw contents of a file's protected regions, sliced from its own text.
fn protected_contents<'a>(text: &'a str, file: &LexedFile) -> Vec<&'a str> {
	let mut contents: Vec<&str> = file
		.protected
		.iter()
		.filter_map(|range| text.get(range.start_byte..range.end_byte))
		.collect();

	contents.sort_unstable();

	contents
}
