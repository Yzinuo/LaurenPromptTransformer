use crate::types::{AppSettings, PrincipleCard, RewriteResult};
use serde::Serialize;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const MAX_HISTORY_ITEMS: usize = 20;

const SETTINGS_FILE: &str = "settings.json";
const HISTORY_FILE: &str = "history.json";
const CUSTOM_PRINCIPLES_FILE: &str = "custom-principles.json";

pub fn default_storage_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("LaurenPromptTransformer")
}

#[derive(Debug, Clone)]
pub struct LocalStorage {
    root: PathBuf,
}

impl LocalStorage {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn load_settings(&self) -> AppSettings {
        let path = self.root.join(SETTINGS_FILE);
        let Ok(raw) = fs::read_to_string(path) else {
            return AppSettings::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        atomic_write_json(&self.root.join(SETTINGS_FILE), settings)
    }

    pub fn load_custom_principles(&self) -> Vec<PrincipleCard> {
        let path = self.root.join(CUSTOM_PRINCIPLES_FILE);
        let Ok(raw) = fs::read_to_string(path) else {
            return Vec::new();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_custom_principles(&self, cards: &[PrincipleCard]) -> Result<(), String> {
        atomic_write_json(&self.root.join(CUSTOM_PRINCIPLES_FILE), cards)
    }

    pub fn load_history(&self) -> Vec<RewriteResult> {
        let path = self.root.join(HISTORY_FILE);
        let Ok(raw) = fs::read_to_string(path) else {
            return Vec::new();
        };
        let mut items: Vec<RewriteResult> = serde_json::from_str(&raw).unwrap_or_default();
        items.truncate(MAX_HISTORY_ITEMS);
        items
    }

    pub fn save_history(&self, items: &[RewriteResult]) -> Result<(), String> {
        let slice = if items.len() > MAX_HISTORY_ITEMS {
            &items[..MAX_HISTORY_ITEMS]
        } else {
            items
        };
        atomic_write_json(&self.root.join(HISTORY_FILE), slice)
    }
}

fn atomic_write_json<T: Serialize + ?Sized>(target: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("创建存储目录失败 ({}): {err}", parent.display()))?;
    }

    let payload = serde_json::to_vec_pretty(value)
        .map_err(|err| format!("序列化本地存储数据失败: {err}"))?;

    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("data.json");
    let tmp_path = target.with_file_name(format!("{file_name}.{}.tmp", Uuid::new_v4()));

    {
        let mut file = File::create(&tmp_path)
            .map_err(|err| format!("创建临时写入文件失败 ({}): {err}", tmp_path.display()))?;
        file.write_all(&payload)
            .map_err(|err| format!("写入临时文件失败: {err}"))?;
        file.sync_all()
            .map_err(|err| format!("刷新临时文件到磁盘失败: {err}"))?;
    }

    if let Err(err) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "原子替换目标文件失败 ({}): {err}",
            target.display()
        ));
    }

    Ok(())
}
