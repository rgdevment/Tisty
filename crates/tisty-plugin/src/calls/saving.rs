use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The kinds of file a plugin may save: none that a system runs.")
)]
#[serde(rename_all = "lowercase")]
pub enum SaveKind {
    Png,
    Jpg,
    Svg,
    Csv,
    Txt,
    Md,
}

impl SaveKind {
    pub fn ending(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Svg => "svg",
            Self::Csv => "csv",
            Self::Txt => "txt",
            Self::Md => "md",
        }
    }
}
