//! Navigation IDs are preserved from StreamForgeApp.kt. These IDs are deep-linked and
//! passed between existing feature screens, so the Rust port must not renumber them.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Route {
    Studio = 0,
    SceneStudio = 2,
    Recordings = 3,
    Settings = 4,
    PlayoviaAi = 5,
    LiveChat = 6,
    Destinations = 7,
    MoreTools = 8,
    Party = 9,
    ChatIntegration = 10,
    VideoEditor = 11,
    Notifications = 12,
    AccountProfile = 13,
    Chat = 14,
    PhotoEditor = 15,
    Home = 16,
    Subscription = 17,
    Creator = 18,
    Help = 19,
    Activity = 20,
    CreatorSearch = 21,
    PublicCreatorProfile = 22,
    ProfileEdit = 23,
    Discovery = 24,
}

impl Route {
    pub fn from_id(id: i32) -> Option<Self> {
        Some(match id {
            0 => Self::Studio, 2 => Self::SceneStudio, 3 => Self::Recordings,
            4 => Self::Settings, 5 => Self::PlayoviaAi, 6 => Self::LiveChat,
            7 => Self::Destinations, 8 => Self::MoreTools, 9 => Self::Party,
            10 => Self::ChatIntegration, 11 => Self::VideoEditor, 12 => Self::Notifications,
            13 => Self::AccountProfile, 14 => Self::Chat, 15 => Self::PhotoEditor,
            16 => Self::Home, 17 => Self::Subscription, 18 => Self::Creator,
            19 => Self::Help, 20 => Self::Activity, 21 => Self::CreatorSearch,
            22 => Self::PublicCreatorProfile, 23 => Self::ProfileEdit, 24 => Self::Discovery,
            _ => return None,
        })
    }
    pub const fn id(self) -> i32 { self as i32 }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Studio => "Studio", Self::SceneStudio => "Scene", Self::Recordings => "Recordings",
            Self::Settings => "Settings", Self::PlayoviaAi => "Playovia AI", Self::LiveChat => "Live Chat",
            Self::Destinations => "Destinations", Self::MoreTools => "More tools", Self::Party => "Party",
            Self::ChatIntegration => "Chat integration", Self::VideoEditor => "Video editor",
            Self::Notifications => "Notifications", Self::AccountProfile => "Account",
            Self::Chat => "Chat", Self::PhotoEditor => "Photo editor", Self::Home => "Home",
            Self::Subscription => "Subscription", Self::Creator => "Creator", Self::Help => "Help",
            Self::Activity => "Activity", Self::CreatorSearch => "Find creators",
            Self::PublicCreatorProfile => "Creator profile", Self::ProfileEdit => "Edit profile",
            Self::Discovery => "Discovery",
        }
    }
    pub const fn bottom_navigation() -> [Self; 4] {
        [Self::Studio, Self::Home, Self::Party, Self::Creator]
    }
    pub const fn has_standard_header(self) -> bool {
        !matches!(self, Self::Chat | Self::PlayoviaAi | Self::Discovery)
    }
    pub const fn is_full_bleed(self) -> bool {
        matches!(self, Self::PlayoviaAi | Self::Chat | Self::Discovery)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_deep_link_ids_are_stable() {
        assert_eq!(Route::from_id(14), Some(Route::Chat));
        assert_eq!(Route::from_id(16), Some(Route::Home));
        assert_eq!(Route::from_id(18), Some(Route::Creator));
        assert_eq!(Route::from_id(24), Some(Route::Discovery));
        assert_eq!(Route::from_id(1), None);
    }
    #[test]
    fn bottom_navigation_matches_existing_app() {
        assert_eq!(Route::bottom_navigation(), [Route::Studio, Route::Home, Route::Party, Route::Creator]);
    }
}
