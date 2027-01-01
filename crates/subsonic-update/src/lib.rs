//! Signed Alpine APK update and kernel track management for SubsonicOS.
//! Never passes `--allow-untrusted`; always verifies repository signatures.

use subsonic_core::KernelTrack;

/// Build argv for refreshing signed APK indexes and upgrading installed packages.
pub fn apk_upgrade_args() -> Vec<String> {
    vec![
        "apk".to_string(),
        "upgrade".to_string(),
        "--available".to_string(),
        "--update-cache".to_string(),
    ]
}

/// Build argv for checking available upgrades without modifying the system.
pub fn apk_check_args() -> Vec<String> {
    vec![
        "apk".to_string(),
        "version".to_string(),
        "-l".to_string(),
        "<".to_string(),
    ]
}

/// Format release metadata file content for `/etc/subsonic/release`.
pub fn format_release_file(track: KernelTrack) -> String {
    format!(
        "os=SubsonicOS\narch=aarch64\nkernel_track={}\nexperimental={}\n",
        track.as_str(),
        track.is_experimental()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_commands_never_bypass_signatures() {
        let up = apk_upgrade_args();
        let chk = apk_check_args();
        assert!(!up.iter().any(|a| a.contains("untrusted")));
        assert!(!chk.iter().any(|a| a.contains("untrusted")));
        assert_eq!(up[0], "apk");
        assert!(format_release_file(KernelTrack::Lts73).contains("kernel_track=7.3-lts"));
        assert!(format_release_file(KernelTrack::Exp74).contains("experimental=true"));
    }
}
