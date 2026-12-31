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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::MaterialKeyError;

    // 正确解析实际石砌渠壁配置
    #[test]
    fn parse_valid_material() {
        // 实际石砌渠壁：stone_lining 属 base 命名空间
        let json = r#"{
            "id": "base:stone_lining",
            "display_name": "Stone Lining"
        }"#;

        let def = MaterialDefinition::from_json(json).unwrap();
        assert_eq!(def.key().namespace(), "base");
        assert_eq!(def.key().name(), "stone_lining");
        assert_eq!(def.display_name(), "Stone Lining");
    }

    // JSON 语法错误
    #[test]
    fn reject_invalid_json() {
        let cases = [
            "",                                                       // 空串
            "not json",                                               // 完全不是 JSON
            "{",                                                      // 未闭合
            r#"["base:stone","Stone"]"#,                              // 数组而非对象
            r#"{"id":"base:stone","display_name":123}"#,              // 字段类型错
            r#"{"id":"base:stone","display_name":"Stone"} trailing"#, // 尾部多余内容
        ];

        for input in cases {
            assert!(
                matches!(
                    MaterialDefinition::from_json(input),
                    Err(MaterialDefinitionError::Json(_))
                ),
                "输入 `{input}` 应触发 Json 错误"
            );
        }
    }

    // 缺少 id 或 display_name
    #[test]
    fn reject_missing_fields() {
        let cases = [
            r#"{"display_name":"Stone"}"#, // 缺 id
            r#"{"id":"base:stone"}"#,      // 缺 display_name
            r#"{}"#,                       // 两者皆缺
        ];

        for input in cases {
            assert!(
                matches!(
                    MaterialDefinition::from_json(input),
                    Err(MaterialDefinitionError::Json(_))
                ),
                "输入 `{input}` 应触发 Json 错误"
            );
        }
    }

    // 存在未知字段
    #[test]
    fn reject_unknown_fields() {
        let cases = [
            r#"{"id":"base:stone","display_name":"Stone","extra":1}"#,
            r#"{"id":"base:stone","display_name":"Stone","description":"unused"}"#,
            r#"{"id":"base:stone","display_name":"Stone","id":"base:granite"}"#, // 重复 id 也算多余
        ];

        for input in cases {
            assert!(
                matches!(
                    MaterialDefinition::from_json(input),
                    Err(MaterialDefinitionError::Json(_))
                ),
                "输入 `{input}` 应触发 Json 错误（未知/多余字段）"
            );
        }
    }

    // 材料标识非法
    #[test]
    fn reject_invalid_material_key() {
        use MaterialKeyError::*;

        let cases: &[(&str, MaterialKeyError)] = &[
            (r#"{"id":"stone","display_name":"Stone"}"#, MissingSeparator),
            (
                r#"{"id":"base:stone:wall","display_name":"Stone"}"#,
                MultipleSeparators,
            ),
            (r#"{"id":":stone","display_name":"Stone"}"#, EmptyNamespace),
            (r#"{"id":"base:","display_name":"Stone"}"#, EmptyName),
            (
                r#"{"id":"Base:stone","display_name":"Stone"}"#,
                InvalidNamespace,
            ),
            (r#"{"id":"base:Stone","display_name":"Stone"}"#, InvalidName),
        ];

        for (input, expected) in cases {
            match MaterialDefinition::from_json(input) {
                Err(MaterialDefinitionError::InvalidKey(e)) => {
                    assert_eq!(e, *expected, "输入 `{input}` 错误变体不匹配");
                }
                Err(other) => panic!("输入 `{input}` 应触发 InvalidKey，却得到 {other:?}"),
                Ok(def) => panic!("输入 `{input}` 不应成功，却得到 {def:?}"),
            }
        }
    }

    // display_name 为空、纯空白或仅制表符
    #[test]
    fn reject_empty_display_name() {
        let cases = [
            r#"{"id":"base:stone","display_name":""}"#,       // 空串
            r#"{"id":"base:stone","display_name":"   "}"#,    // 纯空格
            r#"{"id":"base:stone","display_name":"\t"}"#,     // 纯制表符
            r#"{"id":"base:stone","display_name":"\n"}"#,     // 纯换行
            r#"{"id":"base:stone","display_name":" \t\n "}"#, // 混合空白
        ];

        for input in cases {
            assert!(
                matches!(
                    MaterialDefinition::from_json(input),
                    Err(MaterialDefinitionError::EmptyDisplayName)
                ),
                "输入 `{input}` 应触发 EmptyDisplayName"
            );
        }
    }

    #[test]
    fn parse_real_stone_lining_file() {
        let json = include_str!("../../../../content/base/materials/stone_lining.json");

        let def = MaterialDefinition::from_json(json).unwrap();
        assert_eq!(def.key().namespace(), "base");
        assert_eq!(def.key().name(), "stone_lining");
        assert_eq!(def.display_name(), "石砌渠壁");
    }
}
