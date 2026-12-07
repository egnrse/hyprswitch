//! test general cli features
//! options that need a running hyprland compositor have the flag 'ignore'

mod common;
use crate::common::run_cli;

#[test]
fn help_flag() {
	let args = ["--help"];
	let output = run_cli(&args);

	assert!(output.status.success());
	let _stdout = String::from_utf8_lossy(&output.stdout);
	let stderr = String::from_utf8_lossy(&output.stderr);
	// maybe change it to stdout at some point
	assert!(stderr.contains("hyprswitch"));
	assert!(stderr.contains("Usage:"));
}

#[test]
fn subcommand_help_flag() {
	// Testing simple mode with dry-run
	let args = ["simple", "--help"];
	let output = run_cli(&args);

	assert!(output.status.success());
	let _stdout = String::from_utf8_lossy(&output.stdout);
	let stderr = String::from_utf8_lossy(&output.stderr);
	// maybe change it to stdout at some point
	assert!(stderr.contains("hyprswitch simple"));
	assert!(stderr.contains("Usage:"));
}
