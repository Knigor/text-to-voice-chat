use serde::{Deserialize, Serialize};

#[derive(Debug, Default, PartialEq, Eq, Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VoiceId {
    #[default]
    Denis,
    Dmitri,
    Irina,
    Ruslan,
}

impl VoiceId {
    pub const ALL: [Self; 4] = [Self::Denis, Self::Dmitri, Self::Irina, Self::Ruslan];

    pub fn key(self) -> &'static str {
        match self {
            Self::Denis => "denis",
            Self::Dmitri => "dmitri",
            Self::Irina => "irina",
            Self::Ruslan => "ruslan",
        }
    }
}
