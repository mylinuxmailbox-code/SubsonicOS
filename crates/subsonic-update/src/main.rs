//! SubsonicOS signed update & kernel track CLI.

use subsonic_core::KernelTrack;
use subsonic_update::{apk_check_args, apk_upgrade_args, format_release_file};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("check") => println!("{}", apk_check_args().join(" ")),
        Some("upgrade") => println!("{}", apk_upgrade_args().join(" ")),
        Some("release") => {
            let track = args
                .get(2)
                .and_then(|t| KernelTrack::parse(t))
                .unwrap_or(KernelTrack::Lts73);
            print!("{}", format_release_file(track));
        }
        _ => {
            println!("subsonic-update: usage: subsonic-update <check|upgrade|release [7.3-lts|7.4-exp]>");
        }
    }
}
