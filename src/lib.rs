//! Switch between windows/workspaces/monitors on [hyprland](https://hypr.land/).

#![deny(clippy::print_stdout)]

use anyhow::Context;
use async_channel::{Receiver, Sender};
use hyprland::data::Version as HyprlandVersion;
use hyprland::prelude::HyprData; // needed to get the hyprland version
use semver::Version;
use serde::{Deserialize, Serialize};
use std::env::var;
use std::fmt::{Display, Formatter, Result};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tracing::{info, trace, warn};

pub mod client;
pub mod daemon;
pub mod envs;
pub mod handle;

mod configs;
mod data;
mod types;

pub use configs::*;
pub use data::*;
pub use types::*;

/// global variables
pub mod global {
	/// store if we are in dry mode
	pub static DRY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

	/// store if the gui is open
	pub static OPEN: std::sync::OnceLock<std::sync::Mutex<bool>> = std::sync::OnceLock::new();
}

/* CONST */

/// minimum hyprland version which is supported
///
/// reason: changed id field to address for eg. clients
const MIN_VERSION: Version = Version::new(0, 57, 0);

/// panic message for `.expect()` on the [hyprland::shared::Address] field of [`hyprland::data`] structures
pub(crate) const ADDR_EXPECT: &str = "address should be available on hyprland >=0.57";

/* TYPES */

pub type Payload = (GUISend, UpdateCause);

// shared ARC with Mutex and Notify for new_gui and update_gui
pub type Share = Arc<(
	Mutex<SharedData>,
	Sender<Payload>,
	Receiver<Option<Payload>>,
)>;

/* STRUCTS / ENUMS */

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransferType {
	/// switch to next/prev workspace/monitor/client
	Dispatch(DispatchConfig),
	/// init with config, gui_config and submap
	Init(SimpleConfig, GuiConfig, SubmapConfig),
	/// close command with kill
	Close(bool),
	/// check if versions match (always succeeds)
	VersionCheck,
	/// check if the daemon is active (gui is open)
	Open,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transfer {
	pub transfer: TransferType,
	pub version: String,
}

#[derive(Debug, Default)]
pub struct SharedData {
	pub simple_config: SimpleConfig,
	pub submap_config: SubmapConfig,
	pub gui_config: GuiConfig,
	pub active: Option<Active>,
	pub hypr_data: HyprlandData,
}

#[derive(Debug, Clone)]
pub enum GUISend {
	Refresh,
	New,
	Hide,
	Exit,
}

#[derive(Debug, Clone)]
pub enum UpdateCause {
	Client(u8),
	GuiClick,
	BackgroundThread(Option<u8>),
}
impl Display for UpdateCause {
	fn fmt(&self, f: &mut Formatter) -> Result {
		match self {
			UpdateCause::Client(id) => write!(f, "id:{}", id),
			UpdateCause::GuiClick => write!(f, "gc"),
			UpdateCause::BackgroundThread(op) => match op {
				Some(id) => write!(f, "bt:{}", id),
				None => write!(f, "bt"),
			},
		}
	}
}

/* TRAITS */

/// converts a failure into a logged warning and `None`
///
/// The original error is discarded after logging, so only use this where continuing without the value is acceptable.
pub trait Warn<A> {
	fn warn(self, msg: &str) -> Option<A>;
}
/// logs `msg` as a warning if the option is `None`
impl<A> Warn<A> for Option<A> {
	fn warn(self, msg: &str) -> Option<A> {
		match self {
			Some(o) => Some(o),
			None => {
				warn!("{}", msg);
				None
			}
		}
	}
}
/// logs `"{msg}: {error}"` as a warning if the result is `Err`
impl<A, E: Display> Warn<A> for anyhow::Result<A, E> {
	fn warn(self, msg: &str) -> Option<A> {
		match self {
			Ok(o) => Some(o),
			Err(e) => {
				warn!("{}: {}", msg, e);
				None
			}
		}
	}
}

/* FUNCTIONS */

/// get the path to the socket for communication between the daemon and a client
pub fn get_socket_path_buff() -> PathBuf {
	let mut buf = if let Ok(runtime_path) = var("XDG_RUNTIME_DIR") {
		PathBuf::from(runtime_path)
	} else if let Ok(uid) = var("UID") {
		PathBuf::from("/run/user/".to_owned() + &uid)
	} else {
		PathBuf::from("/tmp")
	};

	buf.push(envs::SOCKET_NAME.as_str());
	buf
}

/// send a notification
///
/// can be disabled with the env option `DISABLE_TOASTS`
pub fn toast(_body: &str) {
	if !*envs::DISABLE_TOASTS {
		// fix clippy
		#[cfg(debug_assertions)]
		use notify_rust as _;
		#[cfg(not(debug_assertions))]
		let _ = notify_rust::Notification::new()
			.summary(&format!(
				"{} ({}) Error",
				env!("CARGO_PKG_NAME"),
				env!("CARGO_PKG_VERSION")
			))
			.body(_body)
			.timeout(10000)
			.hint(notify_rust::Hint::Urgency(notify_rust::Urgency::Critical))
			.show();
	}
}

/// check running hyprland version
pub fn check_version() -> anyhow::Result<()> {
	let version = HyprlandVersion::get()
		.context("Failed to get version! (Hyprland is probably outdated or too new??)")?;

	trace!("Hyprland {version:?}");
	info!(
		"Starting Hyprswitch ({}) on Hyprland {}",
		option_env!("CARGO_PKG_VERSION").unwrap_or("?.?.?"),
		version.version.clone().unwrap_or(version.tag.clone()),
	);

	let parsed_version = Version::parse(
		&version
			.version
			.unwrap_or(version.tag.trim_start_matches('v').to_string()),
	)
	.context("Unable to parse Hyprland Version")?;

	if parsed_version.lt(&MIN_VERSION) {
		toast(&format!(
			"Hyprland version too old or unknown: {parsed_version:?} < {MIN_VERSION:?}"
		));
		warn!("Hyprland version too old or unknown: {parsed_version:?} < {MIN_VERSION:?}");
	}

	Ok(())
}
