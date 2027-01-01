//! 材料注册表
//! 用于将唯一标示符与运行时编号进行绑定

use crate::content::{MaterialDefinition, MaterialKey};
use journey_sim::MaterialId;
use std::collections::HashMap;

/// 材料注册表
#[derive(Debug, Default)]
pub struct MaterialCatalog {
    by_key: HashMap<MaterialKey, MaterialId>,
    definitions: Vec<MaterialDefinition>,
}

/// 材料注册表错误
#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum MaterialCatalogError {
    #[error("材料标识已经注册: {0}")]
    DuplicateKey(MaterialKey),
    #[error("运行时材料编号容量耗尽")]
    IdOverflow,
}

impl MaterialCatalog {
    /// 新建空注册表
    pub fn new() -> Self {
        Self::default()
    }

    /// 已注册材料数量
    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    /// 是否尚未注册任何材料
    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }

    /// 注册材料定义，返回分配的运行时编号
    pub fn register(
        &mut self,
        definition: MaterialDefinition,
    ) -> Result<MaterialId, MaterialCatalogError> {
        let key = definition.key().clone();

        // 检查是否已经注册
        if self.by_key.contains_key(&key) {
            return Err(MaterialCatalogError::DuplicateKey(key));
        }

        // 溢出判断
        let index = self.definitions.len();
        let id = MaterialId::from_index(index).ok_or(MaterialCatalogError::IdOverflow)?;

        // 插入
        self.by_key.insert(key, id);
        self.definitions.push(definition);

        Ok(id)
    }

    /// 通过hashmap查询编号
    pub fn id_of(&self, key: &MaterialKey) -> Option<MaterialId> {
        self.by_key.get(key).copied()
    }

    /// 通过数组获取材料定义
    pub fn get(&self, id: MaterialId) -> Option<&MaterialDefinition> {
        self.definitions.get(id.to_index())
    }
}
