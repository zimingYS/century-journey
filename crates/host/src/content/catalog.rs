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

#[cfg(test)]
mod tests {
    use super::*;

    // 新建为空
    #[test]
    fn catalog_is_initially_empty() {
        let catalog = MaterialCatalog::new();
        assert!(catalog.is_empty());
        assert_eq!(catalog.len(), 0);
    }

    // 注册单份真实文件，验证编号0与双向查询
    #[test]
    fn register_single_material() {
        let json = include_str!("../../../../content/base/materials/stone_lining.json");
        let def = MaterialDefinition::from_json(json).unwrap();
        let key = def.key().clone();

        let mut catalog = MaterialCatalog::new();
        let id = catalog.register(def).unwrap();

        assert_eq!(id.get(), 0);
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog.id_of(&key), Some(id));

        let stored = catalog.get(id).expect("按编号应能查到定义");
        assert_eq!(stored.display_name(), "石砌渠壁");
        assert_eq!(stored.key(), &key);
    }

    // 连续注册三份材料，验证自动递增编号与双向查询
    #[test]
    fn register_multiple_materials() {
        let inputs: &[(&str, &str, &str, u32)] = &[
            (
                r#"{"id":"base:stone","display_name":"Stone"}"#,
                "base",
                "stone",
                0,
            ),
            (
                r#"{"id":"base:granite","display_name":"Granite"}"#,
                "base",
                "granite",
                1,
            ),
            (
                r#"{"id":"base:copper","display_name":"Copper"}"#,
                "base",
                "copper",
                2,
            ),
        ];

        let mut catalog = MaterialCatalog::new();
        let mut ids = Vec::new();

        for &(json, ns, name, expected) in inputs {
            let def = MaterialDefinition::from_json(json).unwrap();
            let key = def.key().clone();
            let id = catalog.register(def).unwrap();

            assert_eq!(id.get(), expected, "材料 {ns}:{name} 编号应为 {expected}");
            assert_eq!(key.namespace(), ns);
            assert_eq!(key.name(), name);

            // 反向查询：按编号拿到的定义必须携带同一份 key，
            // 而非仅"存在某个定义"——防止 Vec 错位或 HashMap 写错编号时漏检。
            let stored = catalog
                .get(id)
                .unwrap_or_else(|| panic!("按编号 {expected} 应能查到定义"));
            assert_eq!(stored.key(), &key, "编号 {expected} 对应的定义 key 不匹配");

            // 正向查询：key 映射回同一编号
            assert_eq!(catalog.id_of(&key), Some(id));

            ids.push(id);
        }

        assert_eq!(catalog.len(), 3);
        // 三个编号互不相同
        assert_ne!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
        assert_ne!(ids[0], ids[2]);
    }

    // 重复注册被拒：保留原数据，不消耗编号
    #[test]
    fn reject_duplicate_material_key() {
        let mut catalog = MaterialCatalog::new();

        // 首次注册 base:stone 显示名为「石头」
        let def1 =
            MaterialDefinition::from_json(r#"{"id":"base:stone","display_name":"石头"}"#).unwrap();
        let id0 = catalog.register(def1).unwrap();
        assert_eq!(id0.get(), 0);

        // 重复注册同名 key，但显示名不同
        let def2 =
            MaterialDefinition::from_json(r#"{"id":"base:stone","display_name":"另一种石头"}"#)
                .unwrap();
        let dup_key = def2.key().clone();

        let err = catalog.register(def2).unwrap_err();
        assert_eq!(err, MaterialCatalogError::DuplicateKey(dup_key));

        // 长度未变，原始数据未被覆盖
        assert_eq!(catalog.len(), 1);
        let stored = catalog.get(id0).unwrap();
        assert_eq!(stored.display_name(), "石头", "重复注册不得覆盖原定义");

        // 失败的注册不消耗编号：下一份材料应拿到编号 1
        let def3 =
            MaterialDefinition::from_json(r#"{"id":"base:copper","display_name":"铜"}"#).unwrap();
        let id1 = catalog.register(def3).unwrap();
        assert_eq!(id1.get(), 1, "失败的注册不应消耗编号");
    }

    // 不同命名空间可以同名
    #[test]
    fn allow_same_name_in_different_namespaces() {
        let mut catalog = MaterialCatalog::new();

        let d1 =
            MaterialDefinition::from_json(r#"{"id":"base:stone","display_name":"Stone"}"#).unwrap();
        let d2 = MaterialDefinition::from_json(r#"{"id":"example:stone","display_name":"Stone"}"#)
            .unwrap();

        let id1 = catalog.register(d1).unwrap();
        let id2 = catalog.register(d2).unwrap();

        assert_eq!(id1.get(), 0);
        assert_eq!(id2.get(), 1);
        assert_ne!(id1, id2);
        assert_eq!(catalog.len(), 2);
    }

    // 查询未知材料：key 与编号两个方向都返回 None
    #[test]
    fn query_unknown_material() {
        let catalog = MaterialCatalog::new();

        // 未知 key
        let unknown_key: MaterialKey = "base:does_not_exist".parse().unwrap();
        assert_eq!(catalog.id_of(&unknown_key), None);

        // 数值合法但未注册的编号
        let id_0 = MaterialId::from_index(0).unwrap();
        let id_42 = MaterialId::from_index(42).unwrap();
        assert!(catalog.get(id_0).is_none());
        assert!(catalog.get(id_42).is_none());
    }
}
