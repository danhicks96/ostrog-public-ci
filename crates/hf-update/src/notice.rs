//! A read-only release check for a running client. The launcher passes public
//! trust settings to its child. This path does not download archives or install anything.

use crate::{
    fetch_manifest, validate_version, version_is_newer, Architecture, Channel, CheckConfig,
    FetchError, Platform, ReleaseManifest,
};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{self, Receiver, TryRecvError};

pub const NOTICE_ENV: &str = "OSTROG_RELEASE_NOTICE";

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeConfig {
    pub manifest_url: String,
    pub public_key: [u8; 32],
    pub current_version: String,
    pub channel: String,
    pub timeout_seconds: u32,
    pub deferred_until: Option<u64>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum NoticeResult {
    Deferred,
    Unavailable,
    Rejected,
    Current,
    Available(String),
}

impl NoticeConfig {
    pub fn from_launcher_value(encoded: &str) -> Option<Self> {
        serde_json::from_str(encoded).ok()
    }

    pub fn to_launcher_value(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }

    /// Called only from the live client. The target comes from this executable,
    /// never from a manifest or the launcher environment.
    pub fn check(&self, now: u64) -> NoticeResult {
        let target = (
            std::env::consts::OS.parse::<Platform>(),
            std::env::consts::ARCH.parse::<Architecture>(),
        );
        let (Ok(platform), Ok(arch)) = target else {
            return NoticeResult::Unavailable;
        };
        self.check_for(now, platform, arch, fetch_manifest)
    }

    fn check_for(
        &self,
        now: u64,
        platform: Platform,
        arch: Architecture,
        fetch: impl FnOnce(&str, CheckConfig) -> Result<ReleaseManifest, FetchError>,
    ) -> NoticeResult {
        if self.deferred_until.is_some_and(|until| now < until) {
            return NoticeResult::Deferred;
        }
        let policy = CheckConfig {
            enabled: true,
            timeout_seconds: self.timeout_seconds,
            deferred_until: self.deferred_until,
        };
        let Ok(channel) = self.channel.parse::<Channel>() else {
            return NoticeResult::Rejected;
        };
        if policy.validate().is_err()
            || validate_version(&self.current_version).is_err()
            || self.current_version == "0.0.0"
        {
            return NoticeResult::Rejected;
        }
        let manifest = match fetch(&self.manifest_url, policy) {
            Ok(manifest) => manifest,
            Err(FetchError::Transport(_) | FetchError::HttpStatus(_)) => {
                return NoticeResult::Unavailable;
            }
            Err(_) => return NoticeResult::Rejected,
        };
        if manifest
            .verify_target(&self.public_key, channel, platform, arch)
            .is_err()
        {
            return NoticeResult::Rejected;
        }
        if version_is_newer(&manifest.version, &self.current_version) {
            NoticeResult::Available(manifest.version)
        } else {
            NoticeResult::Current
        }
    }
}

/// One outstanding read-only check. UI callers poll without joining the thread.
#[derive(Default)]
pub struct NoticeWorker {
    pending: Option<Receiver<NoticeResult>>,
}

impl NoticeWorker {
    pub fn start(&mut self, check: impl FnOnce() -> NoticeResult + Send + 'static) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let (sender, receiver) = mpsc::sync_channel(1);
        let spawn = std::thread::Builder::new()
            .name("release-notice".into())
            .spawn(move || {
                let _ = sender.send(check());
            });
        if spawn.is_err() {
            return false;
        }
        self.pending = Some(receiver);
        true
    }

    pub fn poll(&mut self) -> Option<NoticeResult> {
        let result = match self.pending.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => NoticeResult::Unavailable,
        };
        self.pending = None;
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest_signing_payload;
    use ed25519_dalek::{Signer, SigningKey};
    use serde_json::json;

    const URL: &str = "https://updates.example/ostrog.json";

    fn config() -> NoticeConfig {
        NoticeConfig {
            manifest_url: URL.into(),
            public_key: SigningKey::from_bytes(&[10; 32]).verifying_key().to_bytes(),
            current_version: "0.1.1".into(),
            channel: "stable".into(),
            timeout_seconds: 10,
            deferred_until: None,
        }
    }

    fn manifest(
        version: &str,
        channel: Channel,
        platform: Platform,
        architecture: Architecture,
        key: u8,
    ) -> ReleaseManifest {
        let archive_url = "https://releases.example/app.tar.gz";
        let hash = "1".repeat(64);
        let payload =
            manifest_signing_payload(version, channel, platform, architecture, archive_url, &hash);
        let key = SigningKey::from_bytes(&[key; 32]);
        let raw = json!({
            "schema": 1,
            "version": version,
            "channel": channel.as_str(),
            "platform": platform.as_str(),
            "architecture": architecture.as_str(),
            "archive_url": archive_url,
            "archive_sha256": hash,
            "signature": hex::encode(key.sign(&payload).to_bytes()),
        });
        ReleaseManifest::parse(&raw.to_string()).unwrap()
    }

    fn linux(config: &NoticeConfig, m: ReleaseManifest) -> NoticeResult {
        config.check_for(100, Platform::Linux, Architecture::X86_64, |url, check| {
            assert_eq!(url, URL);
            assert_eq!(check.timeout_seconds, 10);
            Ok(m)
        })
    }

    #[test]
    fn only_a_newer_signed_build_for_this_target_is_offered() {
        let c = config();
        let correct = |v| {
            manifest(
                v,
                Channel::Stable,
                Platform::Linux,
                Architecture::X86_64,
                10,
            )
        };
        assert_eq!(
            linux(&c, correct("0.1.2")),
            NoticeResult::Available("0.1.2".into())
        );
        assert_eq!(linux(&c, correct("0.1.1")), NoticeResult::Current);
        assert_eq!(linux(&c, correct("0.1.0")), NoticeResult::Current);
        for (channel, os, arch, signer) in [
            (Channel::Beta, Platform::Linux, Architecture::X86_64, 10),
            (Channel::Stable, Platform::Windows, Architecture::X86_64, 10),
            (Channel::Stable, Platform::Linux, Architecture::Aarch64, 10),
            (Channel::Stable, Platform::Linux, Architecture::X86_64, 11),
        ] {
            assert_eq!(
                linux(&c, manifest("0.1.2", channel, os, arch, signer)),
                NoticeResult::Rejected
            );
        }
    }

    #[test]
    fn a_deferred_check_and_an_unknown_installed_version_make_no_request() {
        let mut c = config();
        c.deferred_until = Some(101);
        assert_eq!(
            c.check_for(100, Platform::Linux, Architecture::X86_64, |_, _| {
                panic!("a deferred check must not fetch")
            }),
            NoticeResult::Deferred
        );
        c.current_version = "0.0.0".into();
        assert_eq!(
            c.check_for(101, Platform::Linux, Architecture::X86_64, |_, _| {
                panic!("a bootstrap placeholder must not fetch")
            }),
            NoticeResult::Rejected
        );
    }

    #[test]
    fn unavailable_feed_is_not_an_update_offer() {
        let c = config();
        assert_eq!(
            c.check_for(100, Platform::Linux, Architecture::X86_64, |_, _| {
                Err(FetchError::HttpStatus(503))
            }),
            NoticeResult::Unavailable
        );
    }

    #[test]
    fn a_slow_notice_never_blocks_polling_or_starts_twice() {
        let mut worker = NoticeWorker::default();
        let (finish, held) = mpsc::channel();
        assert!(worker.start(move || {
            held.recv().unwrap();
            NoticeResult::Current
        }));
        assert_eq!(worker.poll(), None);
        assert!(!worker.start(|| panic!("must not start another worker")));
        finish.send(()).unwrap();
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while std::time::Instant::now() < limit {
            if let Some(result) = worker.poll() {
                assert_eq!(result, NoticeResult::Current);
                assert!(worker.start(|| NoticeResult::Unavailable));
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("no terminal notice");
    }
}
