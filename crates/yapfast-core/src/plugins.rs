//! Switches for the tweaks ported from Equicord's plugins, which Settings →
//! Plugins turns on and off. The UI keeps the choices in `layout.json` and
//! sets them here at start and on each change; the code each one changes
//! reads its switch where it runs, so a change shows from the next message,
//! picture or call drawn.

use std::sync::atomic::{AtomicBool, Ordering};

/// A ported plugin that changes how Yapfast behaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plugin {
    /// Deleted Discord messages stay, greyed and marked, and an edited
    /// one keeps what it said before, while Yapfast runs.
    MessageLogger,
    /// People's and streams' volumes go to 400% rather than 200%.
    VolumeBooster,
    /// The image viewer opens a picture's original file, not Discord's
    /// scaled copy.
    FixImagesQuality,
    /// Pictures and videos in age-restricted channels show covered, as
    /// spoilers do, until clicked.
    BlurNsfw,
}

impl Plugin {
    pub const ALL: [Plugin; 4] = [
        Plugin::MessageLogger,
        Plugin::VolumeBooster,
        Plugin::FixImagesQuality,
        Plugin::BlurNsfw,
    ];

    fn flag(self) -> &'static AtomicBool {
        &FLAGS[self as usize]
    }
}

static FLAGS: [AtomicBool; Plugin::ALL.len()] =
    [const { AtomicBool::new(false) }; Plugin::ALL.len()];

/// Turns `plugin` on or off.
pub fn set(plugin: Plugin, on: bool) {
    plugin.flag().store(on, Ordering::Relaxed);
}

/// Whether `plugin` is on.
pub fn enabled(plugin: Plugin) -> bool {
    plugin.flag().load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_switch_is_its_own() {
        set(Plugin::BlurNsfw, true);
        assert!(enabled(Plugin::BlurNsfw));
        assert!(!enabled(Plugin::FixImagesQuality));
        set(Plugin::BlurNsfw, false);
        assert!(!enabled(Plugin::BlurNsfw));
    }
}
