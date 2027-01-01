//! 材料标识定义、校验

/// 材料标识定义
/// 使用 `namespace:name` 的格式定义材料唯一标识
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MaterialKey {
    namespace: String,
    name: String,
}

/// 材料标识错误类型
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum MaterialKeyError {
    #[error("材料标识缺少分隔符")]
    MissingSeparator,
    #[error("材料标识包含多个分隔符")]
    MultipleSeparators,
    #[error("命名空间不能为空")]
    EmptyNamespace,
    #[error("材料名称不能为空")]
    EmptyName,
    #[error("命名空间包含非法字符")]
    InvalidNamespace,
    #[error("材料名称包含非法字符")]
    InvalidName,
}

impl MaterialKey {
    pub fn new(namespace: &str, name: &str) -> Result<Self, MaterialKeyError> {
        if namespace.is_empty() {
            return Err(MaterialKeyError::EmptyNamespace);
        }

        if name.is_empty() {
            return Err(MaterialKeyError::EmptyName);
        }

        if !is_valid_part(namespace) {
            return Err(MaterialKeyError::InvalidNamespace);
        }

        if !is_valid_part(name) {
            return Err(MaterialKeyError::InvalidName);
        }

        Ok(MaterialKey {
            namespace: String::from(namespace),
            name: String::from(name),
        })
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl std::str::FromStr for MaterialKey {
    type Err = MaterialKeyError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((namespace, name)) = s.split_once(':') else {
            return Err(MaterialKeyError::MissingSeparator);
        };

        if name.contains(':') {
            return Err(MaterialKeyError::MultipleSeparators);
        }

        Self::new(namespace, name)
    }
}

impl std::fmt::Display for MaterialKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.namespace, self.name)
    }
}

/// 检验字符段是否合法
fn is_valid_part(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-'))
}
