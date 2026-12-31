// SPDX-License-Identifier: MIT OR Apache-2.0
//! This test program as an app of its own that macOS closes in.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Everything is closed, also the network and the files of the person.
const RIGHTS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict><key>com.apple.security.app-sandbox</key><true/></dict></plist>
"#;

/// Put a copy of this program into an app at `home`, sign it with the App Sandbox, and say where the copy is. The
/// signature names nobody (`-`), and is good on this computer only.
pub fn closed_copy(home: &Path) -> PathBuf {
    let app = home.join("Try.app");
    let program = app.join("Contents/MacOS/try");
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
    let about = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>org.beonux.common.try</string>
<key>CFBundleExecutable</key><string>try</string>
<key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
"#;
    fs::write(app.join("Contents/Info.plist"), about).unwrap();
    let rights = home.join("rights.plist");
    fs::write(&rights, RIGHTS).unwrap();
    let signed = Command::new("/usr/bin/codesign")
        .args(["--force", "--sign", "-", "--entitlements"])
        .args([&rights, &app])
        .output()
        .unwrap();
    assert!(signed.status.success(), "{}", String::from_utf8_lossy(&signed.stderr));
    program
}
