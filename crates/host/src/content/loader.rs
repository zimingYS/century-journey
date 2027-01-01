//! 内容包与批量文件加载

use crate::content::{
    MaterialCatalog, MaterialCatalogError, MaterialDefinition, MaterialDefinitionError,
};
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

    #[error("材料注册失败 {path}：{source}")]
    RegisterMaterial {
        path: PathBuf,
        #[source]
        source: MaterialCatalogError,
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

/// 根据目录批量加载材料定义文件
pub fn load_material_directory(directory: &Path) -> Result<MaterialCatalog, MaterialLoadError> {
    let mut catalog = MaterialCatalog::new();

    register_material_directory(directory, &mut catalog)?;

    Ok(catalog)
}

/// 在已有注册表内注册
fn register_material_directory(
    directory: &Path,
    catalog: &mut MaterialCatalog,
) -> Result<(), MaterialLoadError> {
    let files = discover_material_files(directory)?;

    for path in files {
        let definition = load_material_file(&path)?;
        catalog
            .register(definition)
            .map_err(|source| MaterialLoadError::RegisterMaterial { path, source })?;
    }

    Ok(())
}

/// 多个内容包联合加载
/// `base_pack` 为原版基础内容，
/// `additional_packs` 为拓展包内容或模组内容,传入的是目录数组
pub fn load_material_packs(
    base_pack: &Path,
    additional_packs: &[PathBuf],
) -> Result<MaterialCatalog, MaterialLoadError> {
    let mut catalog = MaterialCatalog::new();

    let base_materials = base_pack.join("materials");
    register_material_directory(&base_materials, &mut catalog)?;

    for pack in additional_packs {
        let materials_dir = pack.join("materials");
        register_material_directory(&materials_dir, &mut catalog)?;
    }

    Ok(catalog)
}
