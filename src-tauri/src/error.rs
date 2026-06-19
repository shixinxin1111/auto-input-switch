use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("文件系统错误：{0}")]
    Io(#[from] std::io::Error),
    #[error("配置格式错误：{0}")]
    Serde(#[from] serde_json::Error),
    #[error("Tauri 错误：{0}")]
    Tauri(#[from] tauri::Error),
    #[error("macOS API 调用失败：{0}")]
    MacOs(String),
    #[error("输入法不存在：{0}")]
    InputSourceNotFound(String),
    #[error("{0}")]
    Message(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
