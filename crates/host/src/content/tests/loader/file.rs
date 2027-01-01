use crate::content::tests::support::base_materials_dir;
use crate::content::{
    MaterialDefinitionError, MaterialKeyError, MaterialLoadError, load_material_file,
};
use std::fs;
use tempfile::tempdir;

// 加载真实原版材料文件
#[test]
fn load_base_material_file() {
    // 从 Host 包所在目录出发定位到 content/base/materials
    let path = base_materials_dir().join("stone_lining.json");

    let def = load_material_file(&path).expect("应能成功加载 stone_lining.json");

    assert_eq!(def.key().namespace(), "base");
    assert_eq!(def.key().name(), "stone_lining");
    assert_eq!(def.display_name(), "石砌渠壁");
}

// 加载外部新增的自定义材料文件
#[test]
fn load_custom_material_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("marble.json");

    fs::write(
        &path,
        r#"{
                "id": "example:marble",
                "display_name": "大理石"
            }"#,
    )
    .unwrap();

    let def = load_material_file(&path).expect("应能成功加载自定义材料");

    assert_eq!(def.key().namespace(), "example");
    assert_eq!(def.key().name(), "marble");
    assert_eq!(def.display_name(), "大理石");
}

// 文件不存在 → ReadFile，路径与 io::ErrorKind::NotFound 均正确
#[test]
fn reject_missing_material_file() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("absent.json");

    let err = load_material_file(&missing).unwrap_err();

    match err {
        MaterialLoadError::ReadFile { path, source } => {
            assert_eq!(path, missing, "错误路径应与输入路径相等");
            assert_eq!(
                source.kind(),
                std::io::ErrorKind::NotFound,
                "底层应为 NotFound"
            );
        }
        other => panic!("应返回 ReadFile，实际为 {other:?}"),
    }
}

// 非法 UTF-8 字节 → ReadFile，且 kind 为 InvalidData
#[test]
fn reject_invalid_utf8_material_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("binary.json");

    // 写入非法 UTF-8 字节序列
    fs::write(&path, [0xFFu8, 0xFE, 0xFD]).unwrap();

    let err = load_material_file(&path).unwrap_err();

    match err {
        MaterialLoadError::ReadFile { path: p, source } => {
            assert_eq!(p, path, "错误路径应保留");
            assert_eq!(
                source.kind(),
                std::io::ErrorKind::InvalidData,
                "非法 UTF-8 应表现为 InvalidData，而不是被有损替换后继续加载"
            );
        }
        other => panic!("非法 UTF-8 应返回 ReadFile，实际为 {other:?}"),
    }
}

// JSON 语法错误（尾随逗号） → InvalidDefinition -> Json
#[test]
fn reject_invalid_json_material_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("trailing_comma.json");

    // 标准 JSON 不允许尾随逗号
    fs::write(
        &path,
        r#"{
                "id": "base:stone",
                "display_name": "石头",
            }"#,
    )
    .unwrap();

    let err = load_material_file(&path).unwrap_err();

    match err {
        MaterialLoadError::InvalidDefinition { path: p, source } => {
            assert_eq!(p, path, "错误路径应保留");
            assert!(
                matches!(source, MaterialDefinitionError::Json(_)),
                "应为 Json 语法错误，实际为 {source:?}"
            );
        }
        other => panic!("应返回 InvalidDefinition，实际为 {other:?}"),
    }
}

// JSON 语法合法但材料定义非法（命名空间大写） → InvalidDefinition
//    -> InvalidKey -> InvalidNamespace
#[test]
fn reject_invalid_material_definition_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("bad_namespace.json");

    // JSON 语法完全正确，但命名空间 "Base" 违反小写规则
    fs::write(
        &path,
        r#"{
                "id": "Base:stone",
                "display_name": "石头"
            }"#,
    )
    .unwrap();

    let err = load_material_file(&path).unwrap_err();

    // 逐层解包，验证完整的错误链
    let MaterialLoadError::InvalidDefinition { path: p, source } = err else {
        panic!("应返回 InvalidDefinition，实际为 {err:?}");
    };
    assert_eq!(p, path, "错误路径应保留");

    let MaterialDefinitionError::InvalidKey(key_err) = source else {
        panic!("底层应为 InvalidKey，实际为 {source:?}");
    };
    assert_eq!(
        key_err,
        MaterialKeyError::InvalidNamespace,
        "应为命名空间非法"
    );
}
