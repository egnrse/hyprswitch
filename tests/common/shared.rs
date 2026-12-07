//! shared procedures for tests

use std::process::Command;

/// environment variable that overwrites the socket name
pub const ENV_KEY_SOCKET: &str = "SOCKET_NAME";
/// default environment socket name for tests
pub const DEFAULT_SOCKET: &str = "hyprswitch.test.sock";

/// return an environment tuple for a specific socket name
pub fn socket_env(socket: &str) -> (&str, &str) {
	(ENV_KEY_SOCKET, socket)
}

/// get the location of the compiled binary
pub fn get_bin_path() -> std::path::PathBuf {
	// Cargo sets CARGO_BIN_EXE_<name> during integration testing
	if let Ok(bin) = std::env::var("CARGO_BIN_EXE_hyprswitch") {
		std::path::PathBuf::from(bin)
	} else {
		// Fallback to cargo target directory
		let mut path = std::env::current_exe().unwrap();
		path.pop();
		if path.ends_with("deps") {
			path.pop();
		}
		path.push("hyprswitch");
		path
	}
}

/// run the cli, return the process output
pub fn run_cli(args: &[&str]) -> std::process::Output {
	run_cli_env(args, &[socket_env(DEFAULT_SOCKET)])
}
/// run the cli (with custom environment variables), return the process output
pub fn run_cli_env(args: &[&str], env: &[(&str, &str)]) -> std::process::Output {
	let default_options = ["-vv"];
	Command::new(get_bin_path())
		.args(default_options)
		.args(args)
		.envs(env.iter().copied())
		.output()
		.expect("failed to execute hyprswitch process")
}

/// test if the command exited with success
/// (appends `--dry-run` to args)
pub fn assert_success(args: &[&str]) {
	assert_success_env(args, &[socket_env(DEFAULT_SOCKET)])
}
/// test if the command exited with success
/// (appends `--dry-run` to args)
pub fn assert_success_env(args: &[&str], env: &[(&str, &str)]) {
	let mut args = args.to_vec();
	args.push("--dry-run");
	let output = run_cli_env(&args, env);

	assert!(
		output.status.success(),
		"`hyprswitch {}` ({}) failed:\n{}",
		args.join(" "),
		env.iter()
			.map(|(k, v)| format!("{k}={v}"))
			.collect::<Vec<_>>()
			.join(", "),
		String::from_utf8_lossy(&output.stderr)
	);
}
/// test if the command exited with a failure
pub fn assert_failure(args: &[&str]) {
	let output = run_cli(args);

	assert!(
		!output.status.success(),
		"`hyprswitch {}` unexpectedly succeeded:\n{}",
		args.join(" "),
		String::from_utf8_lossy(&output.stderr)
	);
}
