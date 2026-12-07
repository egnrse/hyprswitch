//! daemon process manager

use std::process::Command;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use super::shared::{assert_success_env, get_bin_path, run_cli_env, socket_env};
use super::shared::{DEFAULT_SOCKET, ENV_KEY_SOCKET};

/// arguments that are used when creating a daemon
const DEFAULT_OPTIONS: [&str; 3] = ["init", "--dry-run", "-vv"];
/// how long to wait after a daemon got created to give it time initialize (in ms)
const INIT_WAIT: u64 = 10;
/// counter making sure tests dont use the same socket
static SOCKET_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// manage a hyprswitch daemon process with this struct
pub struct Daemon {
	pub child: Option<Child>,
	pub socket: String,
}
impl Daemon {
	/// create new daemon with a specific socket and additional args
	pub fn new_specific(args: &[&str], socket: &str) -> Self {
		let env = [socket_env(socket)];
		let c = start(args, &env);
		Self {
			child: Some(c),
			socket: socket.to_owned(),
		}
	}
	/// create new daemon
	/// (each daemon has a unique socket)
	pub fn new() -> Self {
		let args: &[&str] = &[];
		Daemon::new_specific(args, &unique_socket())
	}
	/// stop daemon, return daemon's output
	pub fn stop(self) -> std::process::Output {
		stop(self)
	}
}
impl Drop for Daemon {
	/// in case a test panics, kill child
	/// (takes child)
	fn drop(&mut self) {
		if let Some(mut c) = self.child.take() {
			let _ = c.kill();
			let _ = c.wait();
		}
	}
}

/// init daemon
fn start(args: &[&str], env: &[(&str, &str)]) -> Child {
	let child = Command::new(get_bin_path())
		.args(DEFAULT_OPTIONS)
		.args(args)
		.envs(env.iter().copied())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.expect("failed to start daemon");

	thread::sleep(Duration::from_millis(INIT_WAIT));
	// return
	child
}
/// stop daemon, return daemon's output
/// (takes child)
fn stop(mut daemon: Daemon) -> std::process::Output {
	let mut child = daemon.child.take().expect("daemon child already taken");
	child.kill().expect("failed to kill daemon");
	child.wait_with_output().expect("failed to wait for daemon")
}

/// return a unique socket name
pub fn unique_socket() -> String {
	let n = SOCKET_COUNTER.fetch_add(1, Ordering::Relaxed);
	format!("hyprswitch.test-{}-{}.sock", std::process::id(), n)
}

/* HELPER ABSTRACTIONS */

/// run the cli while a daemon is running, return the process output of both processes
pub fn run_cli_d(args: &[&str]) -> [std::process::Output; 2] {
	let d = Daemon::new();
	let socket = &d.socket;
	let out_cmd = run_cli_env(args, &[socket_env(socket)]);
	let out_daemon = d.stop();
	[out_cmd, out_daemon]
}
