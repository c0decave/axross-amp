//! axross's fake pactl (AMP_FAKE_PACTL: its copy is `fake_pactl.py` beside
//! this file, see `VENDORED`) for the tests that need a sound server, and
//! whether this run must have the fakes: with AMP_REQUIRE_FAKES or
//! AMP_REQUIRE_BLUEZ set (the CI), a fake that is not named fails the test
//! instead of skipping it (review 0.17.3, L3).
#![allow(dead_code)]

use std::path::PathBuf;

/// Whether the fakes must be there (AMP_REQUIRE_FAKES or AMP_REQUIRE_BLUEZ).
pub fn required() -> bool {
    std::env::var_os("AMP_REQUIRE_FAKES").is_some()
        || std::env::var_os("AMP_REQUIRE_BLUEZ").is_some()
}

/// The fake pactl's script (AMP_FAKE_PACTL); None (the test skipped) only
/// when the fakes are not [`required`].
pub fn pactl() -> Option<PathBuf> {
    let script = std::env::var_os("AMP_FAKE_PACTL").map(PathBuf::from);
    assert!(
        script.is_some() || !required(),
        "AMP_REQUIRE_FAKES / AMP_REQUIRE_BLUEZ is set, but AMP_FAKE_PACTL is not"
    );
    script
}
