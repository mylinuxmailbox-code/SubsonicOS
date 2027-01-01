/// Supported ARM64 kernel tracks for SubsonicOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelTrack {
    /// Default production kernel (2026 LTS).
    Lts73,
    /// Optional experimental mainline kernel.
    Exp74,
}

impl KernelTrack {
    pub const fn as_str(self) -> &'static str {
        match self {
            KernelTrack::Lts73 => "7.3-lts",
            KernelTrack::Exp74 => "7.4-exp",
        }
    }

    pub const fn version_prefix(self) -> &'static str {
        match self {
            KernelTrack::Lts73 => "7.3",
            KernelTrack::Exp74 => "7.4",
        }
    }

    pub const fn config_fragment(self) -> &'static str {
        match self {
            KernelTrack::Lts73 => "os/kernel/7.3-lts.config",
            KernelTrack::Exp74 => "os/kernel/7.4-exp.config",
        }
    }

    pub const fn is_experimental(self) -> bool {
        matches!(self, KernelTrack::Exp74)
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "7.3-lts" | "7.3" | "lts" => Some(KernelTrack::Lts73),
            "7.4-exp" | "7.4" | "exp" => Some(KernelTrack::Exp74),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_tracks_parse_and_flag_stability() {
        assert_eq!(KernelTrack::parse("7.3-lts"), Some(KernelTrack::Lts73));
        assert!(!KernelTrack::Lts73.is_experimental());
        assert_eq!(KernelTrack::parse("7.4-exp"), Some(KernelTrack::Exp74));
        assert!(KernelTrack::Exp74.is_experimental());
        assert_eq!(KernelTrack::parse("x86_64"), None);
    }
}
