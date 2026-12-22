//! Standalone build: runs the leveler on a live audio device for testing outside a host.
//!
//!     cargo run --release -- --input-device "MacBook Pro Microphone" --output-device "MacBook Pro Speakers"
//!
//! See `--help` for the backend, sample-rate and period-size options.

use nih_plug::prelude::*;

use voicelevel::VoiceLevel;

fn main() {
    #[cfg(target_os = "macos")]
    check_microphone();

    nih_export_standalone::<VoiceLevel>();
}

/// Asks for the microphone when the app was opened (`open VoiceLevel.app --args …`) with an input
/// device to listen to: nih-plug connects none otherwise. Run from a terminal, the permission is
/// the terminal's, and macOS asks on its behalf.
#[cfg(target_os = "macos")]
fn check_microphone() {
    use permissions::{check_at_launch, Permission, Request};

    // launchd is the parent of an app that was opened, and never of one a shell started.
    let opened = std::os::unix::process::parent_id() == 1;
    let wants_input = std::env::args().any(|a| a.split('=').next() == Some("--input-device"));
    if opened && wants_input {
        check_at_launch(&[Request::new(
            Permission::Microphone,
            "Without it, VoiceLevel hears only silence from the input device you chose.",
        )]);
    }
}
