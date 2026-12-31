use super::constants::{CELLS_PER_PAGE, PAGE_SIZE, PAGES_PER_AXIS, PAGES_PER_CHUNK};

/// 材料页在区块内部的位置
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PagePos {
    x: u8,
    y: u8,
    z: u8,
}

impl PagePos {
    pub fn new(x: u8, y: u8, z: u8) -> Option<PagePos> {
        if x as usize >= PAGES_PER_AXIS
            || y as usize >= PAGES_PER_AXIS
            || z as usize >= PAGES_PER_AXIS
        {
            return None;
        }

        Some(PagePos { x, y, z })
    }

    pub fn x(&self) -> u8 {
        self.x
    }

    pub fn y(&self) -> u8 {
        self.y
    }

    pub fn z(&self) -> u8 {
        self.z
    }

    pub fn to_index(&self) -> usize {
        self.x() as usize
            + PAGES_PER_AXIS * (self.z() as usize + PAGES_PER_AXIS * self.y() as usize)
    }

    pub fn from_index(index: usize) -> Option<PagePos> {
        if index >= PAGES_PER_CHUNK {
            return None;
        }

        let x = index % PAGES_PER_AXIS;
        let z = index / PAGES_PER_AXIS % PAGES_PER_AXIS;
        let y = index / PAGES_PER_AXIS.pow(2);

        Some(PagePos {
            x: x as u8,
            y: y as u8,
            z: z as u8,
        })
    }
}

/// 主格在材料页内部的位置
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageLocalPos {
    x: u8,
    y: u8,
    z: u8,
}

impl PageLocalPos {
    pub fn new(x: u8, y: u8, z: u8) -> Option<PageLocalPos> {
        if x as usize >= PAGE_SIZE || y as usize >= PAGE_SIZE || z as usize >= PAGE_SIZE {
            return None;
        }

        Some(PageLocalPos { x, y, z })
    }

    pub fn x(&self) -> u8 {
        self.x
    }

    pub fn y(&self) -> u8 {
        self.y
    }

    pub fn z(&self) -> u8 {
        self.z
    }

    pub fn to_index(&self) -> usize {
        self.x() as usize + PAGE_SIZE * (self.z() as usize + PAGE_SIZE * self.y() as usize)
    }

    pub fn from_index(index: usize) -> Option<PageLocalPos> {
        if index >= CELLS_PER_PAGE {
            return None;
        }

        let x = index % PAGE_SIZE;
        let z = index / PAGE_SIZE % PAGE_SIZE;
        let y = index / PAGE_SIZE.pow(2);

        Some(PageLocalPos {
            x: x as u8,
            y: y as u8,
            z: z as u8,
        })
    }
}
