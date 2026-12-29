//! The monostyle command-line tool.

use std::fmt::Write as _;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use monostyle::analysis;
use monostyle::analysis::AnalysisOptions;
use monostyle::analysis::analyze_paths;
use monostyle::analysis::collect_paths;
use monostyle::cli::CheckArgs;
use monostyle::cli::Cli;
use monostyle::cli::Command;
use monostyle::cli::FixArgs;
use monostyle::cli::OutputFormat;
use monostyle::cli::RulesArgs;
use monostyle::config;
use monostyle::config::ConfigExt;
use monostyle::fix;
use monostyle::report;
use monostyle::style;

/// Exit code used when the analysis completed but scores were below the threshold.
const EXIT_BELOW_THRESHOLD: u8 = 1;

/// Source used to discover which rules can produce a fix.
///
/// A rule is fixable when it emits an edit for at least one input, so a source with one problem of each
/// fixable shape is enough to find them all. Every fixable rule has to fire on this sample: `monostyle
/// rules --fixable` works by running each rule over it and keeping the ones that produced an edit, so a
/// shape left out here silently disappears from the list — which is how the blank-line collapse went
/// missing from it once, because the sample contained no stacked blank lines to collapse.
///
/// The shapes: a control-flow statement crowded against the work above it, a stacked blank run,
/// a statement crowded against the block above it, a comment detached from its code by a blank,
/// and a return crowded against work.
const SAMPLE_FOR_FIXABILITY: &str = "fn a() {\n    work();\n    if x {\n        work();\n    }\n    let done = true;\n\n\n\n\n    match run() {\n        Err(_) => {}\n        Ok(v) => use_it(v),\n    }\n    // explains the rebinding below\n\n    let v = use_it(v);\n    log(v);\n    return v;\n}\n";

/// Exit code used when the run itself failed.
const EXIT_FAILURE: u8 = 2;

fn main() -> ExitCode {
	let cli = Cli::parse();

	match run(cli) {
		Ok(code) => code,
		Err(error) => {
			eprintln!("monostyle: {error}");

			ExitCode::from(EXIT_FAILURE)
		}
	}
}

/// Runs the requested command.
fn run(cli: Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
	style::init_color(cli.color, cli.no_color);

	let options = resolve_options(&cli)?;

	match cli.command {
		Command::Check(args) => run_check(&args, options),
		Command::Fix(args) => run_fix(&args, options),
		Command::Rules(args) => run_rules(&args),
		Command::Config { format } => {
			print_config(&options, format);

			Ok(ExitCode::SUCCESS)
		}
	}
}

/// Builds analysis options from the configuration file and command-line flags.
///
/// `--config` wins when given. Otherwise the file is discovered by walking up from the analyzed paths,
/// which is what makes a checked-in `monostyle.toml` take effect with no flag. It previously loaded
/// only when `--config` was passed, so every section, floor, and threshold in a repository's own
/// configuration was silently inert.
fn resolve_options(cli: &Cli) -> Result<AnalysisOptions, Box<dyn std::error::Error>> {
	let mut options = AnalysisOptions::default();

	let configured = match &cli.config {
		Some(path) => Some(path.clone()),
		None => discover_config(cli),
	};

	if let Some(path) = configured {
		options = options.apply_config(&config::load_config(&path)?)?;
	}

	options
		.rules
		.disabled_rules
		.extend(cli.disable.iter().cloned());
	options = config::apply_tolerance(options, cli.strict, cli.lenient);

	Ok(options)
}

/// Finds the configuration file for a command's paths.
///
/// Each analyzed path is searched rather than only the working directory, so `monostyle check some/dir`
/// picks up `some/dir/monostyle.toml` even when the command runs from elsewhere. The first path that
/// resolves a file wins, and an explicit path is preferred over an inferred one.
fn discover_config(cli: &Cli) -> Option<PathBuf> {
	let paths = match &cli.command {
		Command::Check(args) => &args.paths,
		Command::Fix(args) => &args.paths,
		// The remaining commands take no paths, so the working directory is the only starting point.
		Command::Rules(_) | Command::Config { .. } => &Vec::new(),
	};

	// A directory is searched from itself; a file from the directory holding it, since a config beside
	// a single analyzed file is the intent.
	let mut starting_points = paths
		.iter()
		.map(|path| {
			if path.is_dir() {
				path.clone()
			} else {
				path.parent()
					.map_or_else(|| path.clone(), Path::to_path_buf)
			}
		})
		.chain(std::env::current_dir().ok());

	starting_points.find_map(|start| config::find_config(&start))
}

/// Runs the `check` command.
fn run_check(
	args: &CheckArgs,
	options: AnalysisOptions,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
	let options = resolve_check_options(args, options)?;
	let (paths, skipped) = check_paths(args, &options)?;

	if paths.is_empty() {
		return report_nothing(args, &options);
	}

	let mut report = analyze_paths(&paths, &options);
	report.skipped.extend(skipped);
	apply_unit_filters(&mut report, args);

	let rendered = render_report(&report, args)?;
	write_output(&rendered, args.output.as_deref())?;

	if !args.quiet {
		eprintln!(
			"\nmonostyle: readability {:.1}, complexity {:.1}, overall {:.1}",
			report.readability.value,
			report.complexity.value,
			report.overall()
		);
	}

	Ok(exit_code_for(&report, args, &options))
}

/// Returns the score gate the command line sets, if it sets one.
///
/// `--fail-under` is the shorthand that names both categories; the per-category flags name one
/// each. A gate given here replaces the configured `[project]` gate for the run, which is what a
/// CI job wants when it enforces one standard regardless of what the project's configuration says.
fn cli_gate(args: &CheckArgs) -> Option<monostyle::section::ScoreFloor> {
	let named = args.fail_under.is_some()
		|| args.fail_under_readability.is_some()
		|| args.fail_under_complexity.is_some();

	named.then(|| {
		monostyle::section::ScoreFloor {
			readability: args.fail_under.or(args.fail_under_readability),
			complexity: args.fail_under.or(args.fail_under_complexity),
		}
	})
}

/// Applies configuration and command-line overrides to the analysis options.
fn resolve_check_options(
	args: &CheckArgs,
	options: AnalysisOptions,
) -> Result<AnalysisOptions, Box<dyn std::error::Error>> {
	let mut options = options;

	// A config file beside the analyzed paths is picked up automatically, so a project does not have to
	// pass `--config` on every invocation.
	if options.rules == monostyle_rules::RulesConfig::default()
		&& let Some(path) = args
			.paths
			.first()
			.and_then(|path| config::find_config(path))
	{
		options = options.apply_config(&config::load_config(&path)?)?;
	}

	// The generated-file exclusion is a rule default, so overriding it means turning it off before the
	// walk rather than filtering afterwards.
	if args.include_generated {
		options.rules.ignore.generated = false;
	}

	Ok(options)
}

/// Collects the paths to analyze and the ones that were skipped.
fn check_paths(
	args: &CheckArgs,
	options: &AnalysisOptions,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Box<dyn std::error::Error>> {
	let mut paths = Vec::new();
	let mut skipped = Vec::new();

	for path in &args.paths {
		if path.is_dir() {
			paths.append(&mut collect_paths(
				path,
				!args.no_ignore,
				&options.rules.ignore,
			));
		} else if path.is_file() {
			// A single file with an unrecognized extension is reported as skipped rather than rejected, so
			// passing a directory of mixed content is not an error.
			if analysis::language_for_path(path).is_some() {
				paths.push(path.clone());
			} else {
				skipped.push(path.clone());
			}
		} else {
			return Err(format!("path does not exist: {}", path.display()).into());
		}
	}

	filter_by_language(args, &mut paths);
	Ok((paths, skipped))
}

/// Narrows the collected paths to the requested languages.
///
/// Applied after collection so directory walks stay cheap, and so the filter reads as a postcondition
/// rather than a walk parameter.
fn filter_by_language(args: &CheckArgs, paths: &mut Vec<PathBuf>) {
	if args.language.is_empty() {
		return;
	}

	let wanted: Vec<monostyle_core::Language> = args
		.language
		.iter()
		.filter_map(|name| monostyle_core::Language::from_name(name))
		.collect();

	paths.retain(|path| {
		analysis::language_for_path(path).is_some_and(|language| wanted.contains(&language))
	});
}

/// Emits a well-formed empty report when nothing was analyzable.
///
/// A caller asking for JSON still gets JSON. Emitting nothing would make a consumer's parse fail for a
/// reason that has nothing to do with the repository's code, which is the wrong failure to hand back.
fn report_nothing(
	args: &CheckArgs,
	options: &AnalysisOptions,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
	eprintln!("monostyle: no analyzable files found");

	if args.format == OutputFormat::Json {
		let empty = analyze_paths(&[], options);
		let rendered = report::render_project_json(&empty)?;
		write_output(&rendered, args.output.as_deref())?;
	}

	Ok(ExitCode::SUCCESS)
}

/// Renders a report in the requested format.
fn render_report(
	report: &analysis::ProjectReport,
	args: &CheckArgs,
) -> Result<String, Box<dyn std::error::Error>> {
	Ok(match args.format {
		OutputFormat::Json => report::render_project_json(report)?,
		OutputFormat::Github => report::render_project_github(report),
		OutputFormat::Text | OutputFormat::Toml => {
			report::render_project(report, args.explain, args.units)
		}
	})
}

/// Removes files and units excluded by the reporting filters.
fn apply_unit_filters(report: &mut analysis::ProjectReport, args: &CheckArgs) {
	if let Some(threshold) = args.max_unit_score {
		for file in &mut report.files {
			file.units.retain(|unit| unit.score() < threshold);
		}
	}

	if let Some(limit) = args.top {
		for file in &mut report.files {
			file.units
				.sort_by(|left, right| left.score().total_cmp(&right.score()));

			file.units.truncate(limit);
		}
	}
}

/// Writes the rendered report to a file or standard output.
fn write_output(rendered: &str, output: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
	match output {
		Some(path) => {
			std::fs::write(path, rendered)?;
		}
		None => {
			print!("{rendered}");
		}
	}

	Ok(())
}

/// Decides the exit code from the scores.
fn exit_code_for(
	report: &analysis::ProjectReport,
	args: &CheckArgs,
	options: &AnalysisOptions,
) -> ExitCode {
	// The command line wins over the configuration, and a gate set either way wins over the
	// per-file floors: a gate speaks for the whole run, a floor for each file in it.
	let gate = cli_gate(args).or_else(|| {
		options
			.project_fail_under
			.is_set()
			.then_some(options.project_fail_under)
	});

	if let Some(gate) = gate {
		return exit_code_for_gate(report, args, gate);
	}

	if report.floor_violations.is_empty() {
		return ExitCode::SUCCESS;
	}

	report_floor_failures(report, args);

	ExitCode::from(EXIT_BELOW_THRESHOLD)
}

/// Decides the exit code against one gate applied to the whole run.
///
/// Only the categories the gate names are enforced, so `--fail-under-complexity 80` leaves the
/// readability score free to be judged by the floors instead.
fn exit_code_for_gate(
	report: &analysis::ProjectReport,
	args: &CheckArgs,
	gate: monostyle::section::ScoreFloor,
) -> ExitCode {
	let categories = [
		("readability", report.readability.value, gate.readability),
		("complexity", report.complexity.value, gate.complexity),
	];

	let failures: Vec<String> = categories
		.iter()
		.filter_map(|(name, value, required)| {
			required
				.filter(|required| *value < *required)
				.map(|required| {
					format!("{name} {value:.1} is below the required threshold of {required:.1}")
				})
		})
		.collect();

	if !failures.is_empty() && !args.quiet {
		eprintln!("monostyle: {}", failures.join("; "));
	}

	if failures.is_empty() {
		ExitCode::SUCCESS
	} else {
		ExitCode::from(EXIT_BELOW_THRESHOLD)
	}
}

/// Writes the paths that fell below their configured floor, with how far short each fell.
///
/// A failure names what to fix rather than only that something did, and the list is capped so a repository
/// with many violations stays readable.
fn report_floor_failures(report: &analysis::ProjectReport, args: &CheckArgs) {
	/// How many violations to list before summarizing the rest.
	const LIMIT: usize = 5;

	if args.quiet {
		return;
	}

	let count = report.floor_violations.len();

	eprintln!(
		"monostyle: {count} path{} below the configured floor",
		if count == 1 { "" } else { "s" }
	);

	for violation in report.floor_violations.iter().take(LIMIT) {
		eprintln!("  {}: {}", violation.path.display(), violation.summary());
	}

	if count > LIMIT {
		eprintln!("  … and {} more", count - LIMIT);
	}
}

/// One file's fix outcome, with the findings that explain it.
struct FixOutcome {
	/// What the fixer did to the file.
	outcome: fix::AppliedFixes,
	/// The findings that produced an edit, shown so the output is a record rather than a count.
	applied: Vec<monostyle_core::Finding>,
	/// Findings with no fix, which are the reader's work rather than the tool's.
	remaining: Vec<monostyle_core::Finding>,
}

/// Collects the paths a `fix` invocation should act on.
fn fix_paths(
	args: &FixArgs,
	ignore: &monostyle_core::IgnoreConfig,
) -> Result<Vec<PathBuf>, String> {
	let mut paths = Vec::new();

	for path in &args.paths {
		if path.is_dir() {
			paths.append(&mut collect_paths(path, !args.no_ignore, ignore));
		} else if path.is_symlink() {
			return Err(format!("refusing to fix symlink: {}", path.display()));
		} else if path.is_file() {
			paths.push(path.clone());
		} else {
			return Err(format!("path does not exist: {}", path.display()));
		}
	}

	Ok(paths)
}

/// Applies the requested fixes to one file.
///
/// Returns `None` when the file has nothing to fix, which is the common case in a large tree and keeps
/// the caller's output focused on files that changed.
fn fix_one_file(path: &Path, args: &FixArgs, options: &AnalysisOptions) -> Option<FixOutcome> {
	let language = analysis::language_for_path(path)?;

	// A section can exclude a path entirely, and `fix` has to honour that or it rewrites files
	// `check` deliberately skips. A test fixture asserted to score 0 is exactly that case: fixing it
	// silently changed the input the scoring tests depend on.
	if options.is_ignored(path) {
		return None;
	}

	let source = std::fs::read_to_string(path).ok()?;
	let report = analysis::analyze_with_language(path, &source, language, options);

	// A scan that hit an unterminated construct means the lexer guessed where it ends, so the
	// fixes derived from that scan may address the wrong bytes. Leaving the file alone and saying
	// so beats silently editing a file the tool does not understand.
	if !report.unterminated.is_empty() {
		report_untrusted(path);

		return None;
	}

	let applied = fixable_findings(&report, args);

	if applied.is_empty() {
		return None;
	}

	let fixes: Vec<monostyle_core::Fix> = applied
		.iter()
		.filter_map(|finding| finding.fix.clone())
		.collect();

	let outcome = fix::fix_source(path, &source, &fixes, args.dry_run).ok()?;

	if outcome.reverted {
		eprintln!(
			"monostyle: left {} unchanged because the rewrite failed the structural check",
			path.display()
		);

		return None;
	}

	if outcome.skipped_untrusted {
		report_untrusted(path);

		return None;
	}

	if outcome.applied == 0 {
		return None;
	}

	Some(FixOutcome {
		remaining: unfixed_findings(&report),
		outcome,
		applied,
	})
}

/// Reports that a file was skipped because its scan could not be trusted.
fn report_untrusted(path: &Path) {
	eprintln!(
		"monostyle: skipped {} because its scan hit an unterminated construct; fixes would not be safe",
		path.display()
	);
}

/// The findings a `fix` invocation would act on: those with an edit, from a requested rule.
///
/// Only fixes from the requested rules are applied, so a caller can address one class of problem at a
/// time.
fn fixable_findings(report: &analysis::FileReport, args: &FixArgs) -> Vec<monostyle_core::Finding> {
	report
		.findings
		.iter()
		.filter(|finding| finding.fix.is_some())
		.filter(|finding| {
			args.rules.is_empty() || args.rules.iter().any(|rule| rule == finding.rule)
		})
		.cloned()
		.collect()
}

/// The findings no fix exists for, which are the reader's work rather than the tool's.
fn unfixed_findings(report: &analysis::FileReport) -> Vec<monostyle_core::Finding> {
	report
		.findings
		.iter()
		.filter(|finding| finding.fix.is_none() && finding.penalty() > 0.0)
		.cloned()
		.collect()
}

/// Reports one file's fix outcome.
fn report_fix(outcome: &FixOutcome, dry_run: bool) {
	let verb = if dry_run { "would fix" } else { "fixed" };
	let count = outcome.outcome.applied;

	println!(
		"\n{} {} {verb} {count} finding{}:",
		style::cyan(&outcome.outcome.path.display().to_string()),
		style::dim("—"),
		plural(count)
	);

	for finding in &outcome.applied {
		// Showing the edit beside its finding is what makes the output a record of the change rather than
		// a count: a reader can see what was wrong and why the edit is correct.
		println!(
			"  {} {}:{}  {}",
			style::dim("+"),
			outcome.outcome.path.display(),
			finding.span.start_line,
			style::magenta(finding.rule)
		);
		println!("      {}", wrap_text(&finding.message, 74, "      "));
	}

	report_decisions(&outcome.outcome.path, &outcome.remaining);
}

/// Reports the findings that need a decision rather than an edit.
fn report_decisions(path: &Path, remaining: &[monostyle_core::Finding]) {
	/// How many decisions to list before summarizing the rest.
	const LIMIT: usize = 5;

	if remaining.is_empty() {
		return;
	}

	println!(
		"\n  {} {} finding{} need a decision:",
		style::yellow("!"),
		remaining.len(),
		plural(remaining.len())
	);

	for finding in remaining.iter().take(LIMIT) {
		println!(
			"    {}:{}  {}",
			path.display(),
			finding.span.start_line,
			style::magenta(finding.rule)
		);
		println!("        {}", wrap_text(&finding.message, 70, "        "));
		println!(
			"        {} {}",
			style::dim("->"),
			style::dim(&wrap_text(&finding.suggestion, 70, "        "))
		);
	}

	if remaining.len() > LIMIT {
		println!(
			"    {} and {} more",
			style::dim("…"),
			remaining.len() - LIMIT
		);
	}
}

/// Reports the totals for a `fix` run.
fn report_fix_totals(outcomes: &[FixOutcome], args: &FixArgs) {
	let applied: usize = outcomes.iter().map(|outcome| outcome.outcome.applied).sum();
	let conflicts: usize = outcomes
		.iter()
		.map(|outcome| outcome.outcome.conflicts)
		.sum();
	let changed = outcomes
		.iter()
		.filter(|outcome| outcome.outcome.written)
		.count();

	if args.dry_run {
		println!(
			"\n{applied} fixable finding{} across {} file{} (dry run; nothing written)",
			plural(applied),
			outcomes.len(),
			plural(outcomes.len())
		);
	} else {
		println!(
			"\n{applied} finding{} fixed in {changed} file{}",
			plural(applied),
			plural(changed)
		);
	}

	if conflicts > 0 {
		eprintln!(
			"monostyle: {conflicts} fix{} skipped because they overlapped another edit",
			plural_es(conflicts)
		);
	}

	let rejected: usize = outcomes
		.iter()
		.map(|outcome| outcome.outcome.rejected)
		.sum();

	if rejected > 0 {
		eprintln!(
			"monostyle: {rejected} fix{} refused because they would edit inside a string literal or comment",
			plural_es(rejected)
		);
	}
}

/// Returns an `es` for a count other than one, for words that pluralize that way.
fn plural_es(count: usize) -> &'static str {
	if count == 1 { "" } else { "es" }
}

/// Returns an `s` for a count other than one.
fn plural(count: usize) -> &'static str {
	if count == 1 { "" } else { "s" }
}

/// Runs the `fix` command.
///
/// Collects every fixable finding, applies the edits back to front, and reports what changed. A dry run
/// performs every step except the write, so the counts it prints are the ones a real run would produce.
fn run_fix(
	args: &FixArgs,
	options: AnalysisOptions,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
	use rayon::prelude::*;

	let mut options = options;

	if args.include_generated {
		options.rules.ignore.generated = false;
	}

	let paths = fix_paths(args, &options.rules.ignore)?;

	if paths.is_empty() {
		eprintln!("monostyle: no analyzable files found");

		return Ok(ExitCode::SUCCESS);
	}

	let outcomes: Vec<FixOutcome> = paths
		.par_iter()
		.filter_map(|path| fix_one_file(path, args, &options))
		.collect();

	if !args.quiet {
		for outcome in &outcomes {
			report_fix(outcome, args.dry_run);
		}
	}

	report_fix_totals(&outcomes, args);

	Ok(ExitCode::SUCCESS)
}

/// Runs the `rules` command.
fn run_rules(args: &RulesArgs) -> Result<ExitCode, Box<dyn std::error::Error>> {
	let mut rules: Vec<&monostyle_rules::Rule> = monostyle_rules::all_rules().iter().collect();

	// A rule is fixable when running it can produce an edit, which is discovered by running it rather
	// than declared alongside the rule. Declaring it separately would be a second place to forget.
	if args.fixable {
		let lexed = monostyle_lexer::lex(SAMPLE_FOR_FIXABILITY, monostyle_core::Language::Rust);
		let config = monostyle_rules::RulesConfig::default();
		let context = monostyle_rules::RuleContext::new(&lexed, &config);

		rules.retain(|rule| {
			rule.run
				.invoke(&context)
				.iter()
				.any(|finding| finding.fix.is_some())
		});
	}

	if let Some(name) = &args.rule {
		let Some(rule) = rules.iter().find(|rule| rule.name == name) else {
			eprintln!("monostyle: unknown rule `{name}`");

			return Ok(ExitCode::from(EXIT_FAILURE));
		};

		match args.format {
			OutputFormat::Json => {
				println!(
					"{}",
					serde_json::json!({ "name": rule.name, "description": rule.description })
				);
			}
			_ => {
				println!("{}\n\n{}", rule.name, rule.description);
			}
		}

		return Ok(ExitCode::SUCCESS);
	}

	if args.format == OutputFormat::Json {
		let listed: Vec<serde_json::Value> = rules
			.iter()
			.map(|rule| serde_json::json!({ "name": rule.name, "description": rule.description }))
			.collect();

		println!("{}", serde_json::to_string_pretty(&listed)?);
	} else {
		println!("{} rules\n", rules.len());

		for rule in &rules {
			println!("  {}\n      {}", rule.name, rule.description);
		}
	}

	Ok(ExitCode::SUCCESS)
}

/// Prints the effective configuration.
fn print_config(options: &AnalysisOptions, format: OutputFormat) {
	if format == OutputFormat::Json {
		println!("{}", render_config_json(options));
	} else {
		println!("{}", render_config_toml(options));
	}
}

/// Renders the effective configuration as JSON.
fn render_config_json(options: &AnalysisOptions) -> String {
	// The gate and the floor are different keys with different meanings, so both are printed
	// under the names the configuration file uses for them.
	let payload = serde_json::json!({
		"scoring": {
			"half-life": options.scoring.half_life,
			"min-normalization-lines": options.scoring.min_normalization_lines,
		},
		"rules": serde_json::to_value(&options.rules).unwrap_or(serde_json::Value::Null),
		"project": {
			"fail-under": serde_json::to_value(options.project_fail_under)
				.unwrap_or(serde_json::Value::Null),
		},
		"fail-under": serde_json::to_value(options.fail_under).unwrap_or(serde_json::Value::Null),
	});

	serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
}

/// Renders the effective configuration as TOML that can be pasted into a config file.
fn render_config_toml(options: &AnalysisOptions) -> String {
	let mut text = format!(
		"[scoring]\nhalf-life = {}\nmin-normalization-lines = {}\n\n[rules]\n{}",
		options.scoring.half_life,
		options.scoring.min_normalization_lines,
		render_rules(options)
	);

	// The gate is commented out when unset so the output stays pasteable: a `fail-under` with
	// no values is not expressible in TOML, and an empty table would gate nothing.
	if options.project_fail_under.is_set() {
		let _ = write!(
			text,
			"\n[project]\n# The gate for the whole run: `monostyle check` exits non-zero when a\n\
			# category scores below it. A top-level `fail-under` means something else — a\n\
			# per-file floor.\nfail-under = {}\n",
			render_floor(&options.project_fail_under)
		);
	} else {
		text.push_str("\n# [project]\n# fail-under = 80  # the gate for the whole run; a top-level fail-under is a per-file floor\n");
	}

	if options.fail_under.is_set() {
		let _ = write!(
			text,
			"\n[fail-under]\n# A per-file floor, not the project gate: every file must individually score\n\
			# at or above these values.\n{}\n",
			floor_table(&options.fail_under)
		);
	}

	text
}

/// Renders the `[rules]` table, with `rules.ignore` lifted under its full path.
///
/// TOML's serializer emits a nested table before its parent's scalar keys, so `ignore` would
/// otherwise appear as a top-level `[ignore]` header — output that cannot be pasted back into a
/// config file, where the same values belong under `[rules.ignore]`.
fn render_rules(options: &AnalysisOptions) -> String {
	toml::Value::try_from(&options.rules)
		.map(|mut value| {
			// Removing the table before serializing is what keeps it out of the top-level output.
			let nested = value
				.as_table_mut()
				.and_then(|table| table.remove("ignore"));
			let mut text = toml::to_string_pretty(&value).unwrap_or_default();

			if let Some(table) = nested {
				text.push_str("\n[rules.ignore]\n");

				if let Ok(rendered) = toml::to_string_pretty(&table) {
					text.push_str(&rendered);
				}
			}

			text
		})
		.unwrap_or_default()
}

/// Renders a floor as a TOML value: a bare number when both categories match, an inline table
/// when they do not.
fn render_floor(floor: &monostyle::section::ScoreFloor) -> String {
	match (floor.readability, floor.complexity) {
		// The categories collapse when they render as the same number, which is what the bare
		// spelling round-trips as; the comparison is on the rendered text rather than on the
		// floats, because the intent is "one setting" rather than "two near-equal ones".
		(Some(readability), Some(complexity))
			if format!("{readability}") == format!("{complexity}") =>
		{
			format!("{readability}")
		}
		(readability, complexity) => {
			let mut parts = Vec::new();

			if let Some(readability) = readability {
				parts.push(format!("readability = {readability}"));
			}

			if let Some(complexity) = complexity {
				parts.push(format!("complexity = {complexity}"));
			}

			format!("{{ {} }}", parts.join(", "))
		}
	}
}

/// Renders a floor as the body of a `[fail-under]` table.
fn floor_table(floor: &monostyle::section::ScoreFloor) -> String {
	let mut text = String::new();

	if let Some(readability) = floor.readability {
		let _ = writeln!(text, "readability = {readability}");
	}

	if let Some(complexity) = floor.complexity {
		let _ = writeln!(text, "complexity = {complexity}");
	}

	text
}

/// Returns the paths exactly as given, for callers that need them.
#[must_use]
pub fn as_paths(values: &[String]) -> Vec<PathBuf> {
	values.iter().map(PathBuf::from).collect()
}

/// Wraps `text` to `width` columns with `indent` on continuation lines.
///
/// Duplicated from the report renderer rather than shared, because the two live in different
/// crates: this one is the binary and the renderer is the library, and a one-function dependency
/// between them would be more coupling than the duplication costs.
fn wrap_text(text: &str, width: usize, indent: &str) -> String {
	let mut lines: Vec<String> = Vec::new();
	let mut current = String::new();

	for word in text.split_whitespace() {
		if !current.is_empty() && current.len() + word.len() + 1 > width {
			lines.push(std::mem::take(&mut current));
		}

		if !current.is_empty() {
			current.push(' ');
		}

		current.push_str(word);
	}

	if !current.is_empty() {
		lines.push(current);
	}

	lines.join(&format!("\n{indent}"))
}
