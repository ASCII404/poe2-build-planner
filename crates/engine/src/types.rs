use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Sent by the bridge once PoB has finished starting.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadyInfo {
    pub pob_version: String,
    pub bridge_version: u32,
    /// The newest passive tree version PoB knows ("1_0" = PoE2 1.0).
    #[serde(default)]
    pub game_version: Option<String>,
}

/// Who the build is: class, level and main skill.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BuildSummary {
    pub name: Option<String>,
    pub class: Option<String>,
    pub ascendancy: Option<String>,
    pub level: Option<u32>,
    pub tree_version: Option<String>,
    pub main_skill: Option<String>,
}

/// One line of PoB's stat sidebar, already formatted by PoB.
/// A line with `separator: true` is a gap between groups.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SidebarLine {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub separator: bool,
}

/// Result of `load_build` and `calculate`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalcResult {
    pub build: BuildSummary,
    /// Raw numbers from PoB's main output, keyed by PoB's own names
    /// (`Life`, `TotalDPS`, `FireResist`, ...).
    pub stats: BTreeMap<String, f64>,
    /// The sidebar as PoB shows it.
    pub sidebar: Vec<SidebarLine>,
}

impl CalcResult {
    pub fn stat(&self, key: &str) -> Option<f64> {
        self.stats.get(key).copied()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub pob_code: String,
    pub pob_xml: String,
}
