//! 空间分区常量及编译期断言。

/// 区块边长
pub(super) const CHUNK_SIZE: usize = 32;

/// 材料页边长
pub(super) const PAGE_SIZE: usize = 16;

/// 每个轴上的材料页数量
pub(super) const PAGES_PER_AXIS: usize = CHUNK_SIZE / PAGE_SIZE;

/// 每个区块的材料页总数
pub(super) const PAGES_PER_CHUNK: usize = PAGES_PER_AXIS.pow(3);

/// 每个材料页的主格总数
pub(super) const CELLS_PER_PAGE: usize = PAGE_SIZE.pow(3);

// 编译期断言：空间分区配置不变量
const _: () = assert!(CHUNK_SIZE > 0, "CHUNK_SIZE 必须大于 0");
const _: () = assert!(PAGE_SIZE > 0, "PAGE_SIZE 必须大于 0");
const _: () = assert!(
    CHUNK_SIZE.is_multiple_of(PAGE_SIZE),
    "CHUNK_SIZE 必须能被 PAGE_SIZE 整除"
);

const _: () = assert!(
    CHUNK_SIZE <= 256,
    "CHUNK_SIZE 必须 ≤ 256，否则 rem_euclid 结果无法装入 u8"
);

const _: () = assert!(
    CHUNK_SIZE <= i32::MAX as usize,
    "CHUNK_SIZE 必须 ≤ i32::MAX"
);

const _: () = assert!(
    PAGES_PER_CHUNK * CELLS_PER_PAGE == CHUNK_SIZE.pow(3),
    "材料页必须完整覆盖区块空间"
);
