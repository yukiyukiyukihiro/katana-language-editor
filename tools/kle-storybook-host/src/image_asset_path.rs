use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageAssetSettings {
    pub image_save_directory: String,
    pub image_name_format: String,
    pub create_directory_if_not_exists: bool,
}

impl Default for ImageAssetSettings {
    fn default() -> Self {
        Self {
            image_save_directory: "./asset/img".to_owned(),
            image_name_format: "{uuid}".to_owned(),
            create_directory_if_not_exists: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageAssetPlan {
    destination: PathBuf,
    markdown_path: String,
    create_directory_if_not_exists: bool,
}

impl ImageAssetPlan {
    pub fn destination(&self) -> &Path {
        &self.destination
    }

    pub fn markdown_path(&self) -> &str {
        &self.markdown_path
    }

    pub fn create_directory_if_not_exists(&self) -> bool {
        self.create_directory_if_not_exists
    }
}

impl ImageAssetSettings {
    pub(crate) fn from_workspace(
        settings: &serde_json::Value,
    ) -> Result<Self, crate::image_asset_io::ImageAssetError> {
        use crate::image_asset_io::ImageAssetError;
        let invalid = |field| ImageAssetError::InvalidSettings { field };
        let root = settings.as_object().ok_or_else(|| invalid("settings"))?;
        let Some(ingest) = root.get("ingest") else {
            return Ok(Self::default());
        };
        let ingest = ingest.as_object().ok_or_else(|| invalid("ingest"))?;
        let mut resolved = Self::default();
        for (field, output) in [
            ("image_save_directory", &mut resolved.image_save_directory),
            ("image_name_format", &mut resolved.image_name_format),
        ] {
            if let Some(value) = ingest.get(field) {
                *output = value.as_str().ok_or_else(|| invalid(field))?.to_owned();
            }
        }
        if let Some(value) = ingest.get("create_directory_if_not_exists") {
            resolved.create_directory_if_not_exists = value
                .as_bool()
                .ok_or_else(|| invalid("create_directory_if_not_exists"))?;
        }
        Ok(resolved)
    }

    /// pathの計画だけを返し、書込み許可・保存済み文書・read-only・staleを検証しません。
    pub fn plan_payload(&self, document: &Path, extension: &str, asset_id: &str) -> ImageAssetPlan {
        self.plan_with_extension(document, extension, asset_id)
    }

    /// file拡張子からpathを計画します。書込み許可や文書状態の検証は呼出し側の責務です。
    pub fn plan_file(&self, document: &Path, source: &Path, asset_id: &str) -> ImageAssetPlan {
        let extension = source
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("png");
        self.plan_with_extension(document, extension, asset_id)
    }

    fn plan_with_extension(
        &self,
        document: &Path,
        extension: &str,
        asset_id: &str,
    ) -> ImageAssetPlan {
        let base_directory = document.parent().unwrap_or(document);
        let file_name = format!(
            "{}.{}",
            self.image_name_format.replace("{uuid}", asset_id),
            extension
        );
        let destination = base_directory
            .join(&self.image_save_directory)
            .join(&file_name);
        let markdown_path = Path::new(&self.image_save_directory)
            .join(&file_name)
            .to_string_lossy()
            .replace('\\', "/");

        ImageAssetPlan {
            destination,
            markdown_path,
            create_directory_if_not_exists: self.create_directory_if_not_exists,
        }
    }
}
