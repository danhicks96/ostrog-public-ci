//! A client-side release notice. The worker has no access to the world or saves.

use godot::classes::{IRefCounted, RefCounted};
use godot::prelude::*;
use hf_update::{NoticeConfig, NoticeResult, NoticeWorker, NOTICE_ENV};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(GodotClass)]
#[class(base=RefCounted)]
pub struct ReleaseCheck {
    base: Base<RefCounted>,
    config: Option<NoticeConfig>,
    worker: NoticeWorker,
}

#[godot_api]
impl IRefCounted for ReleaseCheck {
    fn init(base: Base<RefCounted>) -> Self {
        Self {
            base,
            config: std::env::var(NOTICE_ENV)
                .ok()
                .and_then(|value| NoticeConfig::from_launcher_value(&value)),
            worker: NoticeWorker::default(),
        }
    }
}

#[godot_api]
impl ReleaseCheck {
    #[func]
    fn configured(&self) -> bool {
        self.config.is_some()
    }

    #[func]
    fn start(&mut self) -> bool {
        let Some(config) = self.config.clone() else {
            return false;
        };
        self.worker.start(move || {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |time| time.as_secs());
            config.check(now)
        })
    }

    #[func]
    fn poll_result(&mut self) -> VarDictionary {
        let mut result = VarDictionary::new();
        let Some(outcome) = self.worker.poll() else {
            return result;
        };
        let state = match outcome {
            NoticeResult::Deferred => "deferred",
            NoticeResult::Unavailable => "unavailable",
            NoticeResult::Rejected => "rejected",
            NoticeResult::Current => "current",
            NoticeResult::Available(version) => {
                result.set("version", version.as_str());
                "available"
            }
        };
        result.set("state", state);
        result
    }
}
