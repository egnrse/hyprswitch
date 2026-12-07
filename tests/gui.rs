//! test subcommand `gui`
//! options that need a running hyprland compositor have the flag 'ignore'

mod common;
use crate::common::Daemon;
use crate::common::{assert_failure, assert_success_env, run_cli, socket_env};

#[test]
fn invalid_modifier() {
	assert_failure(&["gui", "--mod-key", "invalid", "--key", "tab"]);
}
#[test]
fn missing_required() {
	assert_failure(&["gui", "--mod-key", "SUPER"]);
	assert_failure(&["gui", "--key", "tab"]);
}
#[test]
fn without_daemon() {
	let args = ["gui", "--mod-key", "SUPER", "--key", "tab"];
	let output = run_cli(&args);
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		!output.status.success(),
		"`hyprswitch {}` did not fail without the daemon running\n{}",
		args.join(" "),
		stderr
	);
	// maybe change it to stdout at some point
	assert!(stderr.contains("Daemon not running"));
}

#[test]
fn valid_modifiers() {
	let d = Daemon::new();
	let socket = &d.socket;
	for modifier in ["ALT", "SHIFT"] {
		assert_success_env(
			&["gui", "--mod-key", modifier, "--key", "tab"],
			&[socket_env(socket)],
		);
	}
	let _ = d.stop();
}
