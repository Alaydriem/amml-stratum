use super::{
    BuildConfig, CacheConfig, DebugConfig, EasyPlaceConfig, GhostConfig, HudConfig, ImportSettings, LibraryConfig,
    MarkerConfig, PreviewConfig,
};

#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct StratumConfig {
    pub library: LibraryConfig,
    pub markers: MarkerConfig,
    pub import: ImportSettings,
    pub cache: CacheConfig,
    pub ghost: GhostConfig,
    pub hud: HudConfig,
    pub easy_place: EasyPlaceConfig,
    pub build: BuildConfig,
    pub preview: PreviewConfig,
    pub debug: DebugConfig,
}
