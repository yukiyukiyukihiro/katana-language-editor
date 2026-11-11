use serde::{Deserialize, Serialize, Serializer};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub(crate) enum DeclaredEffectKind {
    KucRetainedUi,
    InProcessHost,
    NativeExternalHost,
}

impl DeclaredEffectKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::KucRetainedUi => "kuc_retained_ui_effect",
            Self::InProcessHost => "in_process_host_effect",
            Self::NativeExternalHost => "native_external_host_effect",
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        [
            Self::KucRetainedUi,
            Self::InProcessHost,
            Self::NativeExternalHost,
        ]
        .into_iter()
        .find(|effect| effect.as_str() == value)
    }
}

impl Serialize for DeclaredEffectKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl TryFrom<String> for DeclaredEffectKind {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value).ok_or_else(|| format!("unsupported declared effect kind: {value}"))
    }
}
