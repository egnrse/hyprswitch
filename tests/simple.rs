//! test subcommand `simple`
//! options that need a running hyprland compositor have the flag 'ignore'

mod common;
use crate::common::{assert_failure, assert_success};

#[test]
#[ignore = "requires a running hyprland instance"]
fn dry_run() {
	// dry run is already added by assert_success
	assert_success(&["simple", "--offset", "1"]);
}
#[test]
fn invalid_offset_zero() {
	assert_failure(&["simple", "--offset", "0"]);
}
#[test]
fn invalid_offset_non_numeric() {
	assert_failure(&["simple", "--offset", "abc"]);
}
#[test]
#[ignore = "requires a running hyprland instance"]
fn reverse() {
	assert_success(&["simple", "--reverse"]);
	assert_success(&["simple", "-r"]);
}
#[test]
#[ignore = "requires a running hyprland instance"]
fn sort_recent() {
	assert_success(&["simple", "--sort-recent"]);
}
#[test]
#[ignore = "requires a running hyprland instance"]
fn boolean_options() {
	for option in [
		"--include-special-workspaces",
		"--ignore-workspaces",
		"--ignore-monitors",
		"--filter-same-class",
		"--filter-current-workspace",
		"--filter-current-monitor",
		"--sort-recent",
	] {
		assert_success(&["simple", option]);
	}
}
#[test]
#[ignore = "requires a running hyprland instance"]
fn switch_types() {
	for switch_type in ["client", "workspace", "monitor"] {
		assert_success(&["simple", "--switch-type", switch_type]);
	}
}
#[test]
fn invalid_switch_type() {
	assert_failure(&["simple", "--switch-type", "invalid"]);
}
