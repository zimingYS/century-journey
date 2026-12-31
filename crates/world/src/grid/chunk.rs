use super::constants::CHUNK_SIZE;

/// 区块在世界中的位置
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    x: i32,
    y: i32,
    z: i32,
}

impl ChunkPos {
    pub fn new(x: i32, y: i32, z: i32) -> ChunkPos {
        ChunkPos { x, y, z }
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn z(&self) -> i32 {
        self.z
    }
}

/// 主格在区块内部的位置
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalPos {
    x: u8,
    y: u8,
    z: u8,
}

impl LocalPos {
    pub fn new(x: u8, y: u8, z: u8) -> Option<LocalPos> {
        if x as usize >= CHUNK_SIZE || y as usize >= CHUNK_SIZE || z as usize >= CHUNK_SIZE {
            return None;
        }

        Some(Self { x, y, z })
    }

    /// 获取 X 坐标
    pub fn x(&self) -> u8 {
        self.x
    }

    /// 获取 Y 坐标
    pub fn y(&self) -> u8 {
        self.y
    }

    /// 获取 Z 坐标
    pub fn z(&self) -> u8 {
        self.z
    }
}
