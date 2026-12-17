use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputRoute {
    pub local: bool,
    pub device: Option<String>,
}

impl Default for OutputRoute {
    fn default() -> Self {
        Self {
            local: true,
            device: None,
        }
    }
}

#[derive(Serialize)]
pub struct OutputDto {
    pub devices: Vec<String>,
    pub output: OutputRoute,
}
