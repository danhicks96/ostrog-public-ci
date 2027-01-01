//! What an agent is committed to right now. One activity at a time; the decision system
//! picks a new one when this completes or is interrupted.

use serde::{Deserialize, Serialize};

use crate::ids::{AgentId, ItemId, StructureId, TilePos};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum Activity {
    #[default]
    Idle,
    /// Walking toward a place, then doing `then`.
    Going {
        to: TilePos,
        then: Box<Activity>,
    },
    /// Eating a carried or ground item.
    Eating {
        item: ItemId,
        ticks_left: u32,
    },
    /// Picking food from a plant at its tile.
    Foraging {
        plant: TilePos,
        ticks_left: u32,
    },
    /// Sleeping; `bed` is None when on the ground.
    Sleeping {
        bed: Option<StructureId>,
        until: u64,
    },
    Talking {
        with: AgentId,
        ticks_left: u32,
    },
    /// Standing about for a while (rest, look around).
    Loitering {
        ticks_left: u32,
    },
    Wandering {
        to: TilePos,
    },
    /// Carrying out a work plan (see `work::Plan`).
    Working {
        plan: crate::work::Plan,
    },
    /// Appended (#433): drinking at water or a well beside them, or from the water store;
    /// then back to `back`, where they were when they went for it, if that was a walk off.
    Drinking {
        ticks_left: u32,
        #[serde(default)]
        back: Option<TilePos>,
        /// Older named-field saves lack a source and replan this drink instead of guessing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<crate::water::DrinkSource>,
    },
    /// Appended (OST-217): standing at the grave of someone they lost, for an hour.
    Mourning {
        at: TilePos,
        ticks_left: u32,
    },
    /// Appended (OST-226): in a tantrum over `over`, come to break something of theirs by `at`,
    /// their last bed or where they were.
    Smashing {
        at: TilePos,
        over: AgentId,
    },
    /// Appended (OST-379): taking food to `to` (decide.rs `Goal::GiveFood`). On arrival the
    /// food is taken up if it lies there, then handed over once `to` is beside them, else they
    /// walk on after them; `tries` counts those walks (systems/act.rs `give`).
    Giving {
        to: AgentId,
        item: ItemId,
        #[serde(default)]
        tries: u8,
    },
    /// A timed pause with a known reason (OST-1532). Old pauses remain Loitering.
    Staying {
        ticks_left: u32,
        why: Stay,
    },
    /// Appended (OST-387): come back for one's own treasure (decide.rs `Goal::Fetch`), taken up
    /// on arrival if it still lies there (`legend::fetch`, systems/act.rs).
    Fetching {
        item: ItemId,
    },
    /// Appended (OST-478, #198; OST-842 drives entry from pain shock): lying hurt where they
    /// fell until `until`, not deciding or walking off; kin and healers tend them where they lie.
    Down {
        until: u64,
    },
}

/// Why a person stays put. Saves use the order, so append new reasons.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stay {
    AtHearth,
    Warming,
    Searching,
    LookingAbout,
    Sheltering,
    Confronting,
    Parleying,
    StudyingThin,
    NoWayThrough,
    Dazed,
    Withdrawn,
    Sulking,
    CatchingBreath,
    AtObservance,
    Praying,
    AtMeeting,
    HigherGround,
    Waiting,
    KeepingWatch,
    TakingCover,
    CoolingOff,
    Trading,
}

impl Stay {
    /// A short name for the roster and the words for a closer look.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::AtHearth => ("at the hearth", "sitting at the hearth"),
            Self::Warming => ("warming", "warming by the fire"),
            Self::Searching => ("searching", "looking for someone"),
            Self::LookingAbout => ("looking about", "looking around"),
            Self::Sheltering => ("sheltering", "sheltering from the fire"),
            Self::Confronting => ("confronting", "confronting someone"),
            Self::Parleying => ("welcoming", "welcoming a visitor"),
            Self::StudyingThin => ("studying", "studying a thin place"),
            Self::NoWayThrough => ("blocked", "waiting for a way through"),
            Self::Dazed => ("dazed", "dazed"),
            Self::Withdrawn => ("withdrawn", "keeping to themselves"),
            Self::Sulking => ("sulking", "sulking"),
            Self::CatchingBreath => ("catching breath", "catching their breath"),
            Self::AtObservance => ("observing a rite", "at an observance"),
            Self::Praying => ("praying", "praying"),
            Self::AtMeeting => ("meeting", "at a meeting"),
            Self::HigherGround => ("on high ground", "waiting for the water to fall"),
            Self::Waiting => ("waiting", "waiting"),
            Self::KeepingWatch => ("on watch", "keeping watch"),
            Self::CoolingOff => ("cooling off", "resting out of the heat"),
            Self::TakingCover => ("under cover", "taking shelter under a roof"),
            Self::Trading => ("trading", "carrying goods for exchange"),
        }
    }

    fn is_free(self) -> bool {
        match self {
            Self::Trading
            | Self::Dazed
            | Self::Withdrawn
            | Self::AtObservance
            | Self::AtMeeting
            | Self::Praying => false,
            Self::AtHearth
            | Self::Warming
            | Self::Searching
            | Self::LookingAbout
            | Self::Sheltering
            | Self::Confronting
            | Self::Parleying
            | Self::StudyingThin
            | Self::NoWayThrough
            | Self::Sulking
            | Self::CatchingBreath
            | Self::HigherGround
            | Self::Waiting
            | Self::KeepingWatch
            | Self::TakingCover
            | Self::CoolingOff => true,
        }
    }
}

/// Categories for the rule 7 census. No extra state is stored on a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeisureClass {
    Wander,
    Rest,
    Talk,
    Idle,
    Pastime,
    Chore,
    Hearth,
}

impl Activity {
    /// Classify the present activity. As in the original census, the walk
    /// to a conversation is included. A walk to a hearth is still travel.
    pub fn leisure_class(&self) -> Option<LeisureClass> {
        use LeisureClass as L;
        match self {
            Self::Idle => Some(L::Idle),
            Self::Wandering { .. } => Some(L::Wander),
            Self::Loitering { .. } => Some(L::Rest),
            Self::Talking { .. } => Some(L::Talk),
            Self::Going { then, .. } => matches!(**then, Self::Talking { .. }).then_some(L::Talk),
            Self::Staying { why, .. } => match why {
                Stay::AtHearth => Some(L::Hearth),
                Stay::StudyingThin => Some(L::Pastime),
                Stay::Warming
                | Stay::KeepingWatch
                | Stay::TakingCover
                | Stay::CoolingOff
                | Stay::Searching
                | Stay::LookingAbout
                | Stay::Sheltering
                | Stay::Confronting
                | Stay::Parleying
                | Stay::NoWayThrough
                | Stay::Dazed
                | Stay::Withdrawn
                | Stay::Sulking
                | Stay::CatchingBreath
                | Stay::AtObservance
                | Stay::Praying
                | Stay::AtMeeting
                | Stay::HigherGround
                | Stay::Waiting
                | Stay::Trading => None,
            },
            Self::Eating { .. }
            | Self::Foraging { .. }
            | Self::Sleeping { .. }
            | Self::Working { .. }
            | Self::Drinking { .. }
            | Self::Mourning { .. }
            | Self::Smashing { .. }
            | Self::Giving { .. }
            | Self::Fetching { .. }
            | Self::Down { .. } => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Activity::Idle => "idle",
            Activity::Going { .. } => "going",
            Activity::Eating { .. } => "eating",
            Activity::Foraging { .. } => "foraging",
            Activity::Sleeping { .. } => "sleeping",
            Activity::Talking { .. } => "talking",
            Activity::Loitering { .. } => "loitering",
            Activity::Wandering { .. } => "wandering",
            Activity::Working { .. } => "working",
            Activity::Drinking { .. } => "drinking",
            Activity::Mourning { .. } => "mourning",
            // Reads as "heading off to smash" on the way there.
            Activity::Smashing { .. } => "smash",
            Activity::Giving { .. } => "giving",
            Activity::Staying { why, .. } => why.words().0,
            Activity::Fetching { .. } => "fetching",
            Activity::Down { .. } => "down",
        }
    }
    /// An observance or meeting may call someone away from a conversation.
    pub fn is_free(&self) -> bool {
        match self {
            Self::Staying { why, .. } => why.is_free(),
            Self::Idle | Self::Loitering { .. } | Self::Talking { .. } => true,
            Self::Going { .. }
            | Self::Eating { .. }
            | Self::Foraging { .. }
            | Self::Sleeping { .. }
            | Self::Wandering { .. }
            | Self::Working { .. }
            | Self::Drinking { .. }
            | Self::Mourning { .. }
            | Self::Smashing { .. }
            | Self::Giving { .. }
            | Self::Fetching { .. }
            | Self::Down { .. } => false,
        }
    }

    /// An urgent need can interrupt any pause, or the walk to it. A person
    /// who would decline an invitation can still leave to get water.
    /// Waking and breaking off a search depend on needs and knowledge.
    pub fn interruptible_rest(&self) -> bool {
        match self {
            Self::Going { then, .. } => matches!(
                **then,
                Self::Loitering { .. } | Self::Talking { .. } | Self::Staying { .. }
            ),
            Self::Staying { .. } | Self::Idle | Self::Loitering { .. } | Self::Talking { .. } => {
                true
            }
            Self::Eating { .. }
            | Self::Foraging { .. }
            | Self::Sleeping { .. }
            | Self::Wandering { .. }
            | Self::Working { .. }
            | Self::Drinking { .. }
            | Self::Mourning { .. }
            | Self::Smashing { .. }
            | Self::Giving { .. }
            | Self::Fetching { .. }
            | Self::Down { .. } => false,
        }
    }

    /// A journey or a new conversation can replace a stroll. Someone already
    /// talking stays with their partner.
    pub fn is_free_to_walk_off(&self) -> bool {
        match self {
            Self::Staying { why, .. } => why.is_free(),
            Self::Idle | Self::Loitering { .. } | Self::Wandering { .. } => true,
            Self::Going { .. }
            | Self::Eating { .. }
            | Self::Foraging { .. }
            | Self::Sleeping { .. }
            | Self::Talking { .. }
            | Self::Working { .. }
            | Self::Drinking { .. }
            | Self::Mourning { .. }
            | Self::Smashing { .. }
            | Self::Giving { .. }
            | Self::Fetching { .. }
            | Self::Down { .. } => false,
        }
    }

    /// A homecoming can interrupt the walk to a pause or stroll too (OST-275).
    pub fn can_greet(&self) -> bool {
        self.is_free_to_walk_off()
            || matches!(self, Self::Going { then, .. }
                if matches!(**then, Self::Loitering { .. } | Self::Wandering { .. })
                   || matches!(**then, Self::Staying { why, .. } if why.is_free()))
    }

    pub fn is_asleep(&self) -> bool {
        matches!(self, Activity::Sleeping { .. })
    }
    /// A short verb for the feed and inspect panel.
    pub fn describe(&self) -> String {
        match self {
            Activity::Idle => "standing about".into(),
            Activity::Going { then, .. } => format!("heading off to {}", then.name()),
            Activity::Eating { .. } => "eating".into(),
            Activity::Foraging { .. } => "gathering food".into(),
            Activity::Sleeping { bed: Some(_), .. } => "asleep in bed".into(),
            Activity::Sleeping { bed: None, .. } => "asleep on the ground".into(),
            Activity::Talking { .. } => "talking".into(),
            Activity::Loitering { .. } => "resting a moment".into(),
            Activity::Wandering { .. } => "wandering".into(),
            Activity::Working { plan } => plan.label.clone(),
            Activity::Drinking { .. } => "drinking".into(),
            Activity::Mourning { .. } => "mourning at a grave".into(),
            Activity::Smashing { .. } => "breaking things".into(),
            Activity::Giving { .. } => "taking food to someone".into(),
            Activity::Staying { why, .. } => why.words().1.into(),
            Activity::Fetching { .. } => "fetching back something of theirs".into(),
            Activity::Down { .. } => "lying down hurt".into(),
        }
    }
}
