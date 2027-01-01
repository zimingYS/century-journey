use crate::content::{MaterialKey, MaterialKeyError};
use serde::Deserialize;
use serde::de::Error;

/// 接收外部JSON数据,允许暂时存在尚未校验的内容
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMaterialDefinition {
    id: String,
    display_name: String,
}

/// 供游戏使用的经校验的定义内容
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct MaterialDefinition {
    key: MaterialKey,
    display_name: String,
}

/// 定义内容错误
#[derive(Debug, thiserror::Error)]
pub enum MaterialDefinitionError {
    #[error("JSON 语法或字段结构错误：{0}")]
    Json(#[from] serde_json::Error),

    #[error("材料标识非法：{0}")]
    InvalidKey(#[from] MaterialKeyError),

    #[error("显示名称为空或全为空白字符")]
    EmptyDisplayName,
}

impl MaterialDefinition {
    pub fn key(&self) -> &MaterialKey {
        &self.key
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// 实现Json解析
    pub fn from_json(input: &str) -> Result<Self, MaterialDefinitionError> {
        // 明确要求顶层必须是 JSON 对象，避免依赖具体结构导致的解析错误信息
        if !input.trim_start().starts_with('{') {
            return Err(MaterialDefinitionError::Json(serde_json::Error::custom(
                "材料定义顶层必须是 JSON 对象",
            )));
        }

        let raw: RawMaterialDefinition = serde_json::from_str(input)?;

        // 解析id
        let key: MaterialKey = raw.id.parse()?;

        if raw.display_name.trim().is_empty() {
            return Err(MaterialDefinitionError::EmptyDisplayName);
        }

        Ok(MaterialDefinition {
            key,
            display_name: raw.display_name,
        })
    }
}
