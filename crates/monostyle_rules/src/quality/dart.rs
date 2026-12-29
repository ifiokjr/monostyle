//! Numeric arguments named by Dart enhanced enum entries.

use monostyle_core::Language;
use monostyle_lexer::LexedFile;
use monostyle_lexer::LexedLine;
use monostyle_lexer::ProtectedKind;

use super::last_identifier;
use super::parsed_literal;

/// Positions in masked code where a Dart enum entry names its single numeric argument.
/// Only commas outside argument lists separate entries. The first semicolon starts the
/// enum's ordinary members, where calls have no special meaning.
pub(super) fn enum_codes(file: &LexedFile) -> Vec<usize> {
	let mut codes = Vec::new();

	if file.language != Language::Dart
		|| !file
			.lines
			.iter()
			.any(|line| line.masked_code.contains("enum"))
	{
		return codes;
	}

	let mut tokens = file.lines.iter().flat_map(tokens_on_line);

	while tokens.any(|(word, _)| word == "enum") && tokens.any(|(word, _)| word == "{") {
		collect_entries(file, &mut tokens, &mut codes);
	}

	codes
}

/// Consume just the entry list, leaving the iterator ready to find another enum.
fn collect_entries<'a>(
	file: &LexedFile,
	tokens: &mut impl Iterator<Item = (&'a str, usize)>,
	codes: &mut Vec<usize>,
) {
	let mut entry = Vec::new();
	let mut depth = 0_usize;

	for (word, position) in tokens {
		match word {
			"(" => depth += 1,
			")" => depth = depth.saturating_sub(1),
			_ => {}
		}

		if depth > 0 || !matches!(word, "," | ";" | "}") {
			entry.push((word, position));
			continue;
		}

		codes.extend(entry_code(file, &entry));
		entry.clear();

		if word != "," {
			break;
		}
	}
}

/// Match the entire entry, so neither a nested call nor part of an expression qualifies.
fn entry_code(file: &LexedFile, entry: &[(&str, usize)]) -> Option<usize> {
	let [(name, _), ("(", _), arguments @ .., (")", close)] = entry else {
		return None;
	};

	if last_identifier(name) != Some(*name) {
		return None;
	}

	let arguments = match arguments {
		[("-" | "+", _), rest @ ..] => rest,
		_ => arguments,
	};

	let arguments = match arguments {
		[rest @ .., (",", comma)] if trailing_comma(file, *comma, *close) => rest,
		_ => arguments,
	};

	let [(number, position)] = arguments else {
		return None;
	};

	parsed_literal(number).map(|_| *position)
}

/// Borrow words and individual punctuation marks across formatted enum entries.
fn tokens_on_line<'a>(line: &'a LexedLine<'_>) -> impl Iterator<Item = (&'a str, usize)> {
	let mut rest = line.masked_code.as_ref();

	std::iter::from_fn(move || {
		rest = rest.trim_start();
		let first = rest.chars().next()?;
		let position = line.start_byte + line.masked_code.len() - rest.len();
		let tail = rest
			.trim_start_matches(|ch: char| ch.is_alphanumeric() || matches!(ch, '_' | '$' | '.'));
		let length = (rest.len() - tail.len()).max(first.len_utf8());
		let (token, remaining) = rest.split_at(length);
		rest = remaining;
		Some((token, position))
	})
}

/// A masked string in `entry(47, "label")` looks just like whitespace after a trailing
/// comma. Check the lexer's ranges before accepting that shape. Masking can shorten a
/// line, so use the original line end as the conservative upper bound.
fn trailing_comma(file: &LexedFile, comma: usize, close: usize) -> bool {
	if close == comma + 1 {
		return true;
	}

	let index = file.lines.partition_point(|line| line.end_byte < close);
	let Some(line) = file.lines.get(index) else {
		return false;
	};

	let start = file
		.protected
		.partition_point(|range| range.end_byte <= comma);
	!file
		.protected
		.iter()
		.skip(start)
		.take_while(|range| range.end_byte <= line.end_byte)
		.any(|range| range.kind == ProtectedKind::Literal)
}
