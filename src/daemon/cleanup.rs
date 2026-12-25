//! daemon cleanup

use crate::{daemon, get_socket_path_buff};
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};
use signal_hook::iterator::Signals;
use std::fs::remove_file;
use std::{process, thread};
use tracing::{debug, info, span, Level};

/// cleanup things setup by the daemon, should be called after the daemon exits
pub fn cleanup() {
	let _span = span!(Level::TRACE, "cleanup").entered();
	daemon::deactivate_submap();

	// remove the socket file
	let path = get_socket_path_buff();
	if path.exists() {
		remove_file(path).expect("Unable to remove socket file");
	}

	debug!("Finished daemon cleanup");
}

/// run [`cleanup`] on normal return, early `?` return, or unwinding
pub(crate) struct CleanupGuard;
impl Drop for CleanupGuard {
	fn drop(&mut self) {
		cleanup();
	}
}

/// install exit handlers
pub fn install_handlers() -> std::io::Result<()> {
	// Ctrl+C, kill, systemctl stop, terminal closing
	let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP, SIGQUIT])?;
	thread::spawn(move || {
		// if we are already trying to exit
		let mut shutting_down = false;

		for signal in signals.forever() {
			if !shutting_down {
				// First signal: clean up in the background
				shutting_down = true;
				info!("Exiting... press Ctrl+C again to force quit");

				thread::spawn(move || {
					cleanup();
					process::exit(128 + signal);
				});
			} else if signal == SIGINT || signal == SIGQUIT {
				// Second Ctrl+C or Ctrl+\: stop waiting
				eprintln!("Forced exit");
				process::exit(128 + signal);
			}
		}
	});

	Ok(())
}
