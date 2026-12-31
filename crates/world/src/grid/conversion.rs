use super::constants::{CHUNK_SIZE, PAGE_SIZE};
use super::{ChunkPos, LocalPos, PageLocalPos, PagePos};
use crate::coords::{WorldPos, WorldSize};

impl WorldSize {
    /// 查询世界坐标所属的区块坐标与区块内局部坐标
    pub fn locate(&self, world_pos: WorldPos) -> Option<(ChunkPos, LocalPos)> {
        let normalized = self.normalize(world_pos)?;
        Some(split_world_pos(normalized))
    }
}

/// 将世界坐标纯粹地分解为区块坐标与区块内局部坐标
pub fn split_world_pos(world_pos: WorldPos) -> (ChunkPos, LocalPos) {
    let chunk_size = CHUNK_SIZE as i32;
    let (wx, wy, wz) = (world_pos.x, world_pos.y, world_pos.z);

    let chunk_pos = ChunkPos::new(
        wx.div_euclid(chunk_size),
        wy.div_euclid(chunk_size),
        wz.div_euclid(chunk_size),
    );

    let local_pos = LocalPos::new(
        wx.rem_euclid(chunk_size) as u8,
        wy.rem_euclid(chunk_size) as u8,
        wz.rem_euclid(chunk_size) as u8,
    )
    .expect("rem_euclid 输出必在 [0, CHUNK_SIZE)，满足 LocalPos 不变式");

    (chunk_pos, local_pos)
}

/// 将区块坐标与局部坐标重新组合为世界坐标
pub fn join_world_pos(chunk_pos: ChunkPos, local_pos: LocalPos) -> Option<WorldPos> {
    let chunk_size = CHUNK_SIZE as i32;

    let x = chunk_pos
        .x()
        .checked_mul(chunk_size)?
        .checked_add(local_pos.x() as i32)?;
    let y = chunk_pos
        .y()
        .checked_mul(chunk_size)?
        .checked_add(local_pos.y() as i32)?;
    let z = chunk_pos
        .z()
        .checked_mul(chunk_size)?
        .checked_add(local_pos.z() as i32)?;

    Some(WorldPos::new(x, y, z))
}

/// 将区块内坐标拆分为材料页坐标和材料页内坐标
pub fn split_local_pos(local_pos: LocalPos) -> (PagePos, PageLocalPos) {
    let page_pos = PagePos::new(
        (local_pos.x() as usize / PAGE_SIZE) as u8,
        (local_pos.y() as usize / PAGE_SIZE) as u8,
        (local_pos.z() as usize / PAGE_SIZE) as u8,
    )
    .expect("整除结果必需小于 PAGES_PER_AXIS");

    let page_local_pos = PageLocalPos::new(
        (local_pos.x() as usize % PAGE_SIZE) as u8,
        (local_pos.y() as usize % PAGE_SIZE) as u8,
        (local_pos.z() as usize % PAGE_SIZE) as u8,
    )
    .expect("取余结果必需小于 PAGE_SIZE");

    (page_pos, page_local_pos)
}

/// 将材料页坐标与材料页内坐标重新组合为区块内坐标
pub fn join_local_pos(page_pos: PagePos, page_local_pos: PageLocalPos) -> LocalPos {
    LocalPos::new(
        (page_pos.x() as usize * PAGE_SIZE + page_local_pos.x() as usize) as u8,
        (page_pos.y() as usize * PAGE_SIZE + page_local_pos.y() as usize) as u8,
        (page_pos.z() as usize * PAGE_SIZE + page_local_pos.z() as usize) as u8,
    )
    .expect("合法材料页坐标与页内坐标组合后必需小于 CHUNK_SIZE")
}
