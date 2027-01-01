use crate::content::tests::support::base_materials_dir;
use crate::content::{MaterialLoadError, discover_material_files};
use std::fs;
use tempfile::tempdir;

// 扫描真实原版材料目录
#[test]
fn discover_base_material_files() {
    let base = base_materials_dir();

    let files = discover_material_files(&base).expect("扫描原版材料目录失败");
    let names: Vec<&str> = files
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap())
        .collect();

    assert!(
        names.contains(&"stone_lining.json"),
        "应能找到 stone_lining.json，实际为 {names:?}"
    );
}

// 空目录返回空集合
#[test]
fn discover_empty_directory() {
    let dir = tempdir().unwrap();

    let files = discover_material_files(dir.path()).unwrap();
    assert!(files.is_empty(), "空目录应返回空集合，实际为 {files:?}");
}

// 只收集普通 .json 文件：跳过非 json、非文件、子目录
#[test]
fn discover_only_json_files() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // 应被收录
    fs::write(root.join("stone.json"), "{}").unwrap();
    fs::write(root.join("copper.json"), "{}").unwrap();
    // 应被过滤
    fs::write(root.join("wood.JSON"), "{}").unwrap(); // 扩展名大小写不符
    fs::write(root.join("stone.json.bak"), "{}").unwrap(); // 扩展名是 bak
    fs::write(root.join("README.md"), "").unwrap(); // 非 json
    // 子目录不被递归
    let nested = root.join("nested");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("granite.json"), "{}").unwrap();

    let files = discover_material_files(root).unwrap();
    let names: Vec<&str> = files
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap())
        .collect();

    assert_eq!(names, vec!["copper.json", "stone.json"]);
}

// 创建顺序被打乱，结果仍按文件名排序
#[test]
fn discover_files_in_sorted_order() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // 故意打乱创建顺序
    for name in ["wood.json", "stone.json", "copper.json", "granite.json"] {
        fs::write(root.join(name), "{}").unwrap();
    }

    let files = discover_material_files(root).unwrap();
    let names: Vec<&str> = files
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap())
        .collect();

    assert_eq!(
        names,
        vec!["copper.json", "granite.json", "stone.json", "wood.json"]
    );
}

// 不存在的目录返回 ReadDirectory，且携带正确路径
#[test]
fn reject_missing_directory() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("does_not_exist");

    let err = discover_material_files(&missing).unwrap_err();

    match err {
        MaterialLoadError::ReadDirectory { path, .. } => {
            assert_eq!(path, missing, "错误中保存的路径应与传入路径一致");
        }
        other => panic!("应返回 ReadDirectory，实际为 {other:?}"),
    }
}
