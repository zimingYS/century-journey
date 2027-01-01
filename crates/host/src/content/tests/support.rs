use std::path::PathBuf;

pub(super) fn base_materials_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("content")
        .join("base")
        .join("materials")
}
