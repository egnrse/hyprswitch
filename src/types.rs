//! (public) basic types
//!
//! This file has no imports from elsewhere within the project.

use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter, Result};

/* ENUMS */

/// exit codes
///
/// - the systemd service restarts silently, when hyprswitch exits with codes 100-110
/// - 128+signal is used by the damon when exiting on a signal, see [crate::daemon::install_handlers]
pub enum Exit {
	/// successful execution
	Ok = 0,
	/// general error
	Error = 1,
	/// invalid input arguments
	InvalidArgs = 2,

	/// version mismatch between a client and the daemon
	VersionMismatch = 100,
}
impl Exit {
	/// exit the program
	pub fn exit(self) -> ! {
		std::process::exit(self as i32)
	}
}

/// modifier keys
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ModKey {
	AltL,
	AltR,
	CtrlL,
	CtrlR,
	SuperL,
	SuperR,
	ShiftL,
	ShiftR,
}
impl Display for ModKey {
	fn fmt(&self, f: &mut Formatter) -> Result {
		match self {
			// need SCREAMING_SNAKE_CASE
			ModKey::SuperL => write!(f, "SUPER_L"),
			ModKey::SuperR => write!(f, "SUPER_R"),
			ModKey::AltL => write!(f, "ALT_L"),
			ModKey::AltR => write!(f, "ALT_R"),
			ModKey::CtrlL => write!(f, "CTRL_L"),
			ModKey::CtrlR => write!(f, "CTRL_R"),
			ModKey::ShiftL => write!(f, "SHIFT_L"),
			ModKey::ShiftR => write!(f, "SHIFT_R"),
		}
	}
}

/// between what to switch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SwitchType {
	Client,
	Workspace,
	Monitor,
}

/// when to close the gui
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CloseType {
	Default,
	/// on release of the modifier key
	ModKeyRelease,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReverseKey {
	Mod(ModKey),
	Key(String),
}
