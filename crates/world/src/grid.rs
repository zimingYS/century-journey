//! 空间分区、区块坐标、局部坐标及转换

use crate::coords::{WorldPos, WorldSize};

/// 区块边长
const CHUNK_SIZE: usize = 32;
/// 材料页边长
const PAGE_SIZE: usize = 16;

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

#[cfg(test)]
mod tests {
    use super::*;

    fn test_world() -> WorldSize {
        WorldSize::new(1024, 512, -256, 512).unwrap()
    }

    #[test]
    fn chunk_pos_negative_coordinates() {
        let pos = ChunkPos::new(-10, -20, -30);

        assert_eq!(pos.x, -10);
        assert_eq!(pos.y, -20);
        assert_eq!(pos.z, -30);
    }

    #[test]
    fn local_pos_creation() {
        let pos = LocalPos::new(10, 20, 30).unwrap();

        assert_eq!(pos.x(), 10);
        assert_eq!(pos.y(), 20);
        assert_eq!(pos.z(), 30);
    }

    #[test]
    fn local_pos_lower_boundary() {
        let pos = LocalPos::new(0, 0, 0);

        assert!(pos.is_some());
    }

    #[test]
    fn local_pos_upper_boundary() {
        let pos = LocalPos::new(31, 31, 31);

        assert!(pos.is_some());
    }

    #[test]
    fn local_pos_extremum_input() {
        let pos = LocalPos::new(255, 255, 255);

        assert!(pos.is_none());
    }

    #[test]
    fn reject_invalid_local_x() {
        assert!(LocalPos::new(32, 0, 0).is_none());
    }

    #[test]
    fn reject_invalid_local_y() {
        assert!(LocalPos::new(0, 32, 0).is_none());
    }

    #[test]
    fn reject_invalid_local_z() {
        assert!(LocalPos::new(0, 0, 32).is_none());
    }

    #[test]
    fn local_pos_equality() {
        let a = LocalPos::new(1, 2, 3).unwrap();
        let b = LocalPos::new(1, 2, 3).unwrap();

        assert_eq!(a, b);
    }

    fn assert_split(
        world: (i32, i32, i32),
        expect_chunk: (i32, i32, i32),
        expect_local: (u8, u8, u8),
    ) {
        let wp = WorldPos::new(world.0, world.1, world.2);
        let (cp, lp) = split_world_pos(wp);

        assert_eq!(
            (cp.x(), cp.y(), cp.z()),
            expect_chunk,
            "chunk for world {world:?}"
        );
        assert_eq!(
            (lp.x(), lp.y(), lp.z()),
            expect_local,
            "local for world {world:?}"
        );
    }

    #[test]
    fn split_acceptance_table() {
        assert_split((0, 0, 0), (0, 0, 0), (0, 0, 0));
        assert_split((31, 31, 31), (0, 0, 0), (31, 31, 31));
        assert_split((32, 32, 32), (1, 1, 1), (0, 0, 0));
        assert_split((33, 65, 97), (1, 2, 3), (1, 1, 1));
        assert_split((-1, -1, -1), (-1, -1, -1), (31, 31, 31));
        assert_split((-32, -32, -32), (-1, -1, -1), (0, 0, 0));
        assert_split((-33, -33, -33), (-2, -2, -2), (31, 31, 31));
        assert_split((100, -20, 65), (3, -1, 2), (4, 12, 1));
    }

    #[test]
    fn split_then_join_roundtrip_boundary_samples() {
        // 覆盖 i32 边界和关键分界点
        let samples: &[i32] = &[
            i32::MIN,
            i32::MIN + 1,
            -1024,
            -33,
            -32,
            -31,
            -1,
            0,
            1,
            31,
            32,
            33,
            1024,
            i32::MAX - 1,
            i32::MAX,
        ];

        for &x in samples {
            for &y in samples {
                for &z in samples {
                    let wp = WorldPos::new(x, y, z);
                    let (cp, lp) = split_world_pos(wp);
                    let recombined =
                        join_world_pos(cp, lp).expect("split 的输出一定能无溢出地组合回原坐标");
                    assert_eq!(
                        (recombined.x, recombined.y, recombined.z),
                        (x, y, z),
                        "roundtrip mismatch for ({x}, {y}, {z})"
                    );
                }
            }
        }
    }

    #[test]
    fn join_overflow_returns_none() {
        // 极端 chunk 坐标乘 CHUNK_SIZE 直接溢出
        let over = ChunkPos::new(i32::MAX, 0, 0);
        let under = ChunkPos::new(0, i32::MIN, 0);
        let zero_local = LocalPos::new(0, 0, 0).unwrap();

        assert!(join_world_pos(over, zero_local).is_none());
        assert!(join_world_pos(under, zero_local).is_none());

        let near_max = ChunkPos::new(i32::MAX / 32, 0, 0);

        let local31 = LocalPos::new(31, 0, 0).unwrap();
        assert!(join_world_pos(near_max, local31).is_some());
    }

    struct LocateTestCase {
        input: WorldPos,
        expected: Option<(ChunkPos, LocalPos)>,
    }

    #[test]
    fn locate_acceptance_table() {
        let world = test_world();

        let cases = [
            // 合法场景
            LocateTestCase {
                input: WorldPos::new(0, 0, 0),
                expected: Some((ChunkPos::new(0, 0, 0), LocalPos::new(0, 0, 0).unwrap())),
            },
            LocateTestCase {
                input: WorldPos::new(1023, 0, 8),
                expected: Some((ChunkPos::new(31, 0, 0), LocalPos::new(31, 0, 8).unwrap())),
            },
            LocateTestCase {
                input: WorldPos::new(1024, 0, 8),
                expected: Some((ChunkPos::new(0, 0, 0), LocalPos::new(0, 0, 8).unwrap())),
            },
            LocateTestCase {
                input: WorldPos::new(-1, 0, 8),
                expected: Some((ChunkPos::new(31, 0, 0), LocalPos::new(31, 0, 8).unwrap())),
            },
            LocateTestCase {
                input: WorldPos::new(100, -20, 65),
                expected: Some((ChunkPos::new(3, -1, 2), LocalPos::new(4, 12, 1).unwrap())),
            },
            // 非法场景
            LocateTestCase {
                input: WorldPos::new(0, -257, 0),
                expected: None,
            },
            LocateTestCase {
                input: WorldPos::new(0, 512, 0),
                expected: None,
            },
            LocateTestCase {
                input: WorldPos::new(0, 0, -1),
                expected: None,
            },
            LocateTestCase {
                input: WorldPos::new(0, 0, 512),
                expected: None,
            },
        ];

        for case in cases {
            assert_eq!(
                world.locate(case.input),
                case.expected,
                "locate 结果不匹配，输入坐标：{:?}",
                case.input
            );
        }
    }

    #[test]
    fn locate_then_join_matches_normalized() {
        let world = test_world();

        let samples: &[(i32, i32, i32)] = &[
            // 合法：内点、X 环绕（正向/负向/多圈）、Y/Z 边界
            (0, 0, 0),
            (1023, 0, 8),
            (1024, 0, 8),
            (-1, 0, 8),
            (100, -20, 65),
            (2048, 0, 8),
            (-1025, 0, 8),
            (0, -256, 0),
            (0, 511, 511),
            (1023, 511, 511),
            // 非法：Y、Z 越界
            (0, -257, 0),
            (0, 512, 0),
            (0, 0, -1),
            (0, 0, 512),
        ];

        for &(x, y, z) in samples {
            let wp = WorldPos::new(x, y, z);
            let located = world.locate(wp);
            let normalized = world.normalize(wp);

            match (located, normalized) {
                (Some((cp, lp)), Some(norm)) => {
                    let joined = join_world_pos(cp, lp)
                        .expect("locate 的输出一定能无溢出地组合回规范化后的世界坐标");
                    assert_eq!(
                        (joined.x, joined.y, joined.z),
                        (norm.x, norm.y, norm.z),
                        "locate→join 不等于 normalize 结果 for ({x}, {y}, {z})"
                    );
                }
                (None, None) => {
                    // 二者一致拒绝，无需断言
                }
                (l, n) => panic!(
                    "locate 与 normalize 对 ({x}, {y}, {z}) 判定不一致: \
                     locate={l:?}, normalize={n:?}"
                ),
            }
        }
    }
}
