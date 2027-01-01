//! First-boot onboarding state machine for SubsonicOS.
//! Preserves user selections across Back/Forward steps, requires explicit confirmation
//! before proposing any signed `apk add` command, and writes completion marker atomically.

use std::path::Path;
use subsonic_core::{atomic_write, AppearanceMode, ConfigError, DockPosition, SubsonicConfig};
use subsonic_hwdetect::PackageProposal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnboardingStep {
    Welcome,
    HardwareReview,
    Appearance,
    Finish,
}

impl OnboardingStep {
    pub fn next(self) -> Self {
        match self {
            OnboardingStep::Welcome => OnboardingStep::HardwareReview,
            OnboardingStep::HardwareReview => OnboardingStep::Appearance,
            OnboardingStep::Appearance => OnboardingStep::Finish,
            OnboardingStep::Finish => OnboardingStep::Finish,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            OnboardingStep::Welcome => OnboardingStep::Welcome,
            OnboardingStep::HardwareReview => OnboardingStep::Welcome,
            OnboardingStep::Appearance => OnboardingStep::HardwareReview,
            OnboardingStep::Finish => OnboardingStep::Appearance,
        }
    }
}

#[derive(Debug, Clone)]
pub struct OnboardingState {
    pub step: OnboardingStep,
    pub config: SubsonicConfig,
    pub proposals: Vec<PackageProposal>,
    pub confirmed_packages: Vec<String>,
}

impl OnboardingState {
    pub fn new(proposals: Vec<PackageProposal>) -> Self {
        Self {
            step: OnboardingStep::Welcome,
            config: SubsonicConfig::default(),
            proposals,
            confirmed_packages: Vec::new(),
        }
    }

    pub fn set_appearance(&mut self, mode: AppearanceMode) {
        self.config.appearance = mode;
    }

    pub fn set_dock_position(&mut self, pos: DockPosition) {
        self.config.dock_position = pos;
    }

    /// Build a safe, signature-verifying `apk add` argv list ONLY for explicitly confirmed packages.
    /// Never passes `--allow-untrusted`.
    pub fn build_signed_apk_args(&self) -> Option<Vec<String>> {
        if self.confirmed_packages.is_empty() {
            return None;
        }
        let mut args = vec!["apk".to_string(), "add".to_string()];
        for pkg in &self.confirmed_packages {
            if pkg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            {
                args.push(pkg.clone());
            }
        }
        if args.len() > 2 {
            Some(args)
        } else {
            None
        }
    }

    /// Persist config and write firstboot completion marker atomically.
    pub fn complete(&self, config_path: &Path, marker_path: &Path) -> Result<(), ConfigError> {
        self.config.save_to(config_path)?;
        atomic_write(marker_path, b"completed=true\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_selections_across_steps_and_requires_confirmation() {
        let mut st = OnboardingState::new(vec![PackageProposal {
            device_name: "hci0".to_string(),
            package: "bluez".to_string(),
            repository: "alpine/edge/main".to_string(),
            reason: "Bluetooth".to_string(),
        }]);
        assert!(st.build_signed_apk_args().is_none());

        st.step = st.step.next();
        st.confirmed_packages.push("bluez".to_string());
        st.step = st.step.next();
        st.set_appearance(AppearanceMode::Dark);
        st.set_dock_position(DockPosition::Left);
        st.step = st.step.prev();
        assert_eq!(st.config.appearance, AppearanceMode::Dark);
        assert_eq!(st.config.dock_position, DockPosition::Left);

        let args = st.build_signed_apk_args().expect("apk args");
        assert_eq!(args, vec!["apk", "add", "bluez"]);
        assert!(!args.iter().any(|a| a.contains("untrusted")));

        let dir = std::env::temp_dir().join(format!("subsonic-onb-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        st.complete(&dir.join("config.kv"), &dir.join("firstboot.done"))
            .unwrap();
        assert!(dir.join("firstboot.done").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
