//! 空间分区、区块坐标、局部坐标及转换

mod chunk;
mod constants;
mod conversion;
mod page;

pub use self::chunk::{ChunkPos, LocalPos};
pub use self::conversion::{join_local_pos, join_world_pos, split_local_pos, split_world_pos};
pub use self::page::{PageLocalPos, PagePos};

#[cfg(test)]
mod tests;
