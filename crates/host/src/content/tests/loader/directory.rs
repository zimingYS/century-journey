use crate::content::tests::support::base_materials_dir;
use crate::content::{
    MaterialCatalogError, MaterialDefinitionError, MaterialKey, MaterialLoadError,
    load_material_directory,
};
use std::fs;
use tempfile::tempdir;

// 加载真实原版材料目录
#[test]
fn load_base_material_directory() {
    let dir = base_materials_dir();

    let catalog =
        load_material_directory(&dir).expect("应能加载原版材料目录 content/base/materials");

    // 存在 base:stone_lining，且双向查询一致
    let key: MaterialKey = "base:stone_lining".parse().unwrap();
    let id = catalog.id_of(&key).expect("注册表应包含 base:stone_lining");

    let def = catalog.get(id).expect("按编号应能查到定义");
    assert_eq!(def.key(), &key, "反向查询应拿到同一份定义");
    assert_eq!(def.display_name(), "石砌渠壁");

    // 注意：不断言 len() == 1，原版材料后续会持续增加
}

// 空目录加载成功，注册表为空
#[test]
fn load_empty_material_directory() {
    let dir = tempdir().unwrap();

    let catalog = load_material_directory(dir.path()).expect("空目录应加载成功");

    assert!(catalog.is_empty(), "is_empty() 应为 true");
    assert_eq!(catalog.len(), 0);
}

// 打乱创建顺序，编号仍按文件名字典序分配
#[test]
fn load_multiple_materials_in_sorted_order() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // 故意按 wood → copper → stone 的顺序创建
    fs::write(
        root.join("wood.json"),
        r#"{"id":"base:wood","display_name":"Wood"}"#,
    )
    .unwrap();
    fs::write(
        root.join("copper.json"),
        r#"{"id":"base:copper","display_name":"Copper"}"#,
    )
    .unwrap();
    fs::write(
        root.join("stone.json"),
        r#"{"id":"base:stone","display_name":"Stone"}"#,
    )
    .unwrap();

    let catalog = load_material_directory(root).expect("应能加载");

    assert_eq!(catalog.len(), 3, "应有 3 份材料");

    // 文件名排序：copper.json < stone.json < wood.json
    let cases: &[(&str, u32)] = &[("base:copper", 0), ("base:stone", 1), ("base:wood", 2)];

    for &(id_str, expected_id) in cases {
        let key: MaterialKey = id_str.parse().unwrap();
        let id = catalog
            .id_of(&key)
            .unwrap_or_else(|| panic!("{id_str} 应已注册"));

        assert_eq!(id.get(), expected_id, "{id_str} 编号应为 {expected_id}");

        // 反向：按编号拿到的定义 key 必须等于原始 key
        let def = catalog
            .get(id)
            .unwrap_or_else(|| panic!("编号 {expected_id} 应能查到定义"));
        assert_eq!(def.key(), &key, "反向查询 key 不匹配");
    }
}

// 目录内出现重复材料标识 → RegisterMaterial -> DuplicateKey(base:stone)
#[test]
fn reject_duplicate_materials_in_directory() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    fs::write(
        root.join("01_stone.json"),
        r#"{"id":"base:stone","display_name":"石头"}"#,
    )
    .unwrap();
    // 第二份同 key 文件，字典序在 01_stone.json 之后
    let dup_path = root.join("02_stone_copy.json");
    fs::write(
        &dup_path,
        r#"{"id":"base:stone","display_name":"另一种石头"}"#,
    )
    .unwrap();

    let err = load_material_directory(root).unwrap_err();

    // 逐层解包错误链
    let MaterialLoadError::RegisterMaterial { path, source } = err else {
        panic!("应触发 RegisterMaterial，实际为 {err:?}");
    };

    // 错误路径指向后一个文件（第一个成功注册后才会重复）
    assert_eq!(path, dup_path, "错误路径应指向 02_stone_copy.json");

    // 底层必须是 DuplicateKey(base:stone)
    match source {
        MaterialCatalogError::DuplicateKey(key) => {
            let expected: MaterialKey = "base:stone".parse().unwrap();
            assert_eq!(key, expected, "冲突 key 应为 base:stone");
        }
        other => panic!("底层应为 DuplicateKey，实际为 {other:?}"),
    }
}

// 目录内任一文件非法 → 整目录加载失败，且错误路径精确
#[test]
fn reject_directory_with_invalid_material() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    fs::write(
        root.join("01_stone.json"),
        r#"{"id":"base:stone","display_name":"Stone"}"#,
    )
    .unwrap();
    // 语法错误的 JSON（尾随逗号）
    let bad_path = root.join("02_invalid.json");
    fs::write(
        &bad_path,
        r#"{
                "id": "base:granite",
                "display_name": "花岗岩",
            }"#,
    )
    .unwrap();
    fs::write(
        root.join("03_copper.json"),
        r#"{"id":"base:copper","display_name":"Copper"}"#,
    )
    .unwrap();

    let err = load_material_directory(root).unwrap_err();

    // 错误必须指向出错的那份文件，且属于定义非法
    match err {
        MaterialLoadError::InvalidDefinition { path, source } => {
            assert_eq!(path, bad_path, "错误路径应指向 02_invalid.json");
            assert!(
                matches!(source, MaterialDefinitionError::Json(_)),
                "底层应为 Json 语法错误，实际为 {source:?}"
            );
        }
        other => panic!("应触发 InvalidDefinition（不应静默跳过），实际为 {other:?}"),
    }
}

// 失败后修复并重新加载：本次失败不得污染下一次加载
#[test]
fn reload_after_failed_directory_load() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // 第一轮：02_copper.json 非法
    fs::write(
        root.join("01_stone.json"),
        r#"{"id":"base:stone","display_name":"Stone"}"#,
    )
    .unwrap();
    fs::write(root.join("02_copper.json"), "not json").unwrap();
    fs::write(
        root.join("03_wood.json"),
        r#"{"id":"base:wood","display_name":"Wood"}"#,
    )
    .unwrap();

    let err = load_material_directory(root).unwrap_err();
    match err {
        MaterialLoadError::InvalidDefinition { path, .. } => {
            assert_eq!(
                path,
                root.join("02_copper.json"),
                "第一次加载应在 02_copper.json 处失败"
            );
        }
        other => panic!("第一次加载应返回 InvalidDefinition，实际为 {other:?}"),
    }

    // 第二轮：修复 02_copper.json 后重新加载
    fs::write(
        root.join("02_copper.json"),
        r#"{"id":"base:copper","display_name":"Copper"}"#,
    )
    .unwrap();

    let catalog = load_material_directory(root).expect("修复后应能成功加载");

    assert_eq!(catalog.len(), 3, "修复后应加载 3 份材料");

    // 字典序：01_stone < 02_copper < 03_wood
    let cases: &[(&str, u32)] = &[("base:stone", 0), ("base:copper", 1), ("base:wood", 2)];

    for &(id_str, expected_id) in cases {
        let key: MaterialKey = id_str.parse().unwrap();
        let id = catalog
            .id_of(&key)
            .unwrap_or_else(|| panic!("{id_str} 应已注册"));
        assert_eq!(
            id.get(),
            expected_id,
            "修复后 {id_str} 编号应为 {expected_id}（编号从 0 重新分配）"
        );

        // 反向验证
        let def = catalog.get(id).unwrap();
        assert_eq!(def.key(), &key);
    }
}
