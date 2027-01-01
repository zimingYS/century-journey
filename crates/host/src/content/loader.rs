//! 内容包与批量文件加载

use crate::content::{MaterialDefinition, MaterialDefinitionError};
use std::fs;
use std::path::{Path, PathBuf};

/// 加载错误
#[derive(Debug, thiserror::Error)]
pub enum MaterialLoadError {
    #[error("读取目录失败 {path}：{source}")]
    ReadDirectory {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("读取目录项失败 {path}：{source}")]
    ReadEntry {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("获取文件类型失败 {path}：{source}")]
    ReadFileType {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("文件读取或 UTF-8 解码失败 {path}：{source}")]
    ReadFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("材料定义解析或校验失败 {path}：{source}")]
    InvalidDefinition {
        path: PathBuf,
        #[source]
        source: MaterialDefinitionError,
    },
}

/// 目录文件加载
pub fn discover_material_files(directory: &Path) -> Result<Vec<PathBuf>, MaterialLoadError> {
    let entries = fs::read_dir(directory).map_err(|source| MaterialLoadError::ReadDirectory {
        path: directory.to_path_buf(),
        source,
    })?;

    let mut files = Vec::new();

    for entry in entries {
        // 读取单个目录失败
        let entry = entry.map_err(|source| MaterialLoadError::ReadEntry {
            path: directory.to_path_buf(),
            source,
        })?;

        let path = entry.path();

        // 获取文件类型失败
        let file_type = entry
            .file_type()
            .map_err(|source| MaterialLoadError::ReadFileType {
                path: path.clone(),
                source,
            })?;

        // 非普通文件
        if !file_type.is_file() {
            continue;
        }

        // 扩展名必须为 "json"
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }

        files.push(path);
    }

    files.sort();
    Ok(files)
}

/// 读取并解析单个材料定义文件
pub fn load_material_file(path: &Path) -> Result<MaterialDefinition, MaterialLoadError> {
    let contents = fs::read_to_string(path).map_err(|source| MaterialLoadError::ReadFile {
        path: path.to_path_buf(),
        source,
    })?;

    MaterialDefinition::from_json(&contents).map_err(|source| {
        MaterialLoadError::InvalidDefinition {
            path: path.to_path_buf(),
            source,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::MaterialKeyError;
    use std::fs;
    use tempfile::tempdir;

    // 扫描真实原版材料目录
    #[test]
    fn discover_base_material_files() {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("content")
            .join("base")
            .join("materials");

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

    // 加载真实原版材料文件
    #[test]
    fn load_base_material_file() {
        // 从 Host 包所在目录出发定位到 content/base/materials
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("content")
            .join("base")
            .join("materials")
            .join("stone_lining.json");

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
}
