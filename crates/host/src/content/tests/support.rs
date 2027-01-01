use std::path::{Path, PathBuf};

/// 获取项目内容根目录
pub(super) fn content_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("content")
}

/// 获取原版内容包根目录（content/base）
pub(super) fn base_pack_dir() -> PathBuf {
    content_root().join("base")
}

/// 获取附加内容包根目录（content/riverworks）
pub(super) fn riverworks_pack_dir() -> PathBuf {
    content_root().join("riverworks")
}

/// 获取原版材料目录（content/base/materials）
/// 复用 base_pack_dir，避免重复拼路径
pub(super) fn base_materials_dir() -> PathBuf {
    base_pack_dir().join("materials")
}

/// 在临时目录下建立内容包结构（含 materials 子目录），返回内容包根目录
pub(super) fn create_material_pack(root: &Path, pack_name: &str) -> PathBuf {
    let pack_dir = root.join(pack_name);
    std::fs::create_dir_all(pack_dir.join("materials")).unwrap();
    pack_dir
}

/// 在指定内容包的 materials 目录中写入测试材料文件，返回文件路径
pub(super) fn write_material_file(pack_dir: &Path, file_name: &str, content: &str) -> PathBuf {
    let path = pack_dir.join("materials").join(file_name);
    std::fs::write(&path, content).unwrap();
    path
}
