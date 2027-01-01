mod catalog;
mod definition;
mod key;
mod loader;

#[cfg(test)]
mod tests;

pub use self::catalog::{MaterialCatalog, MaterialCatalogError};
pub use self::definition::{MaterialDefinition, MaterialDefinitionError};
pub use self::key::{MaterialKey, MaterialKeyError};
pub use self::loader::{
    MaterialLoadError, discover_material_files, load_material_directory, load_material_file,
    load_material_packs,
};
