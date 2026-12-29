//! 世界坐标的实现
//! 世界尺寸、世界坐标、合法性与环绕
//! Used to define the world coordinate system

/// 世界尺寸
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldSize {
    /// 东西方向周长
    width: i32,

    /// 南北跨度
    depth: i32,

    /// 最低高度，包含该值
    min_y: i32,

    /// 高度上界，不包含该值
    max_y: i32,
}

/// 世界尺寸错误
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldSizeError {
    /// 东西方向周长无效
    InvalidWidth,
    /// 南北跨度无效
    InvalidDepth,
    /// 世界高度无效
    InvalidHeightRange,
}

impl WorldSize {
    pub fn new(width: i32, depth: i32, min_y: i32, max_y: i32) -> Result<Self, WorldSizeError> {
        if width <= 0 {
            return Err(WorldSizeError::InvalidWidth);
        }

        if depth <= 0 {
            return Err(WorldSizeError::InvalidDepth);
        }

        if min_y >= max_y {
            return Err(WorldSizeError::InvalidHeightRange);
        }

        Ok(Self {
            width,
            depth,
            min_y,
            max_y,
        })
    }

    /// 获取东西方向周长
    pub fn width(&self) -> i32 {
        self.width
    }

    /// 获取南北跨度
    pub fn depth(&self) -> i32 {
        self.depth
    }

    /// 获取最低高度
    pub fn min_y(&self) -> i32 {
        self.min_y
    }

    /// 获取最高高度,不包含该值
    pub fn max_y(&self) -> i32 {
        self.max_y
    }

    /// 将 X 坐标环绕到合法范围 [0, width)
    pub fn normalize_x(&self, x: i32) -> i32 {
        x.rem_euclid(self.width)
    }

    /// 判断原始坐标是否处于合法范围
    pub fn contains(&self, pos: WorldPos) -> bool {
        pos.x >= 0
            && pos.x < self.width
            && pos.y >= self.min_y
            && pos.y < self.max_y
            && pos.z >= 0
            && pos.z < self.depth
    }

    /// 规范化完整三维坐标
    pub fn normalize(&self, pos: WorldPos) -> Option<WorldPos> {
        if pos.y < self.min_y || pos.y >= self.max_y {
            return None;
        }

        if pos.z < 0 || pos.z >= self.depth {
            return None;
        }

        Some(WorldPos {
            x: self.normalize_x(pos.x),
            y: pos.y,
            z: pos.z,
        })
    }
}

/// 世界格坐标
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorldPos {
    /// 左 -X 正西, 右 +X 正东
    pub x: i32,

    /// 上 +Y 正上, 下 -Y 正下
    pub y: i32,

    /// 前 -Z 正北, 后 +Z 正南
    pub z: i32,
}

impl WorldPos {
    pub fn new(x: i32, y: i32, z: i32) -> WorldPos {
        WorldPos { x, y, z }
    }
}

#[cfg(test)]
mod tests {
    use crate::coords::{WorldPos, WorldSize, WorldSizeError};

    /// 创建一个标准测试世界
    fn test_world() -> WorldSize {
        WorldSize::new(1024, 512, -256, 512).unwrap()
    }

    // 正常创建世界尺寸
    #[test]
    fn world_size_creation() {
        let world = WorldSize::new(1024, 512, -256, 512);

        assert!(world.is_ok());

        let world = world.unwrap();

        assert_eq!(world.width(), 1024);
        assert_eq!(world.depth(), 512);
        assert_eq!(world.min_y(), -256);
        assert_eq!(world.max_y(), 512);
    }

    // 拒绝零值和负数周长
    #[test]
    fn reject_invalid_width() {
        assert_eq!(
            WorldSize::new(0, 512, -256, 512),
            Err(WorldSizeError::InvalidWidth)
        );

        assert_eq!(
            WorldSize::new(-1, 512, -256, 512),
            Err(WorldSizeError::InvalidWidth)
        );
    }

    // 拒绝零值和负数跨度
    #[test]
    fn reject_invalid_depth() {
        assert_eq!(
            WorldSize::new(1024, 0, -256, 512),
            Err(WorldSizeError::InvalidDepth)
        );

        assert_eq!(
            WorldSize::new(1024, -1, -256, 512),
            Err(WorldSizeError::InvalidDepth)
        );
    }

    // 拒绝相等或颠倒的高度范围
    #[test]
    fn reject_invalid_height_range() {
        assert_eq!(
            WorldSize::new(1024, 512, 100, 100),
            Err(WorldSizeError::InvalidHeightRange)
        );

        assert_eq!(
            WorldSize::new(1024, 512, 200, 100),
            Err(WorldSizeError::InvalidHeightRange)
        );
    }

    // 正方向 X 环绕
    #[test]
    fn normalize_positive_x() {
        let world = test_world();

        assert_eq!(world.normalize_x(0), 0);
        assert_eq!(world.normalize_x(1023), 1023);
        assert_eq!(world.normalize_x(1024), 0);
        assert_eq!(world.normalize_x(1025), 1);
        assert_eq!(world.normalize_x(2048), 0);
        assert_eq!(world.normalize_x(2049), 1);
    }

    // 负方向 X 环绕
    #[test]
    fn normalize_negative_x() {
        let world = test_world();

        assert_eq!(world.normalize_x(-1), 1023);
        assert_eq!(world.normalize_x(-2), 1022);
        assert_eq!(world.normalize_x(-1024), 0);
        assert_eq!(world.normalize_x(-1025), 1023);
        assert_eq!(world.normalize_x(-2048), 0);
    }

    // 原始坐标合法性
    #[test]
    fn contains_world_position() {
        let world = test_world();

        // 合法坐标
        assert!(world.contains(WorldPos { x: 0, y: 0, z: 0 }));

        assert!(world.contains(WorldPos {
            x: 1023,
            y: -256,
            z: 511,
        }));

        // 非法 X
        assert!(!world.contains(WorldPos { x: -1, y: 0, z: 0 }));

        assert!(!world.contains(WorldPos {
            x: 1024,
            y: 0,
            z: 0,
        }));

        // 非法 Y
        assert!(!world.contains(WorldPos {
            x: 0,
            y: -257,
            z: 0,
        }));

        assert!(!world.contains(WorldPos { x: 0, y: 512, z: 0 }));

        // 非法 Z
        assert!(!world.contains(WorldPos { x: 0, y: 0, z: -1 }));

        assert!(!world.contains(WorldPos { x: 0, y: 0, z: 512 }));
    }

    // 完整三维坐标规范化
    #[test]
    fn normalize_world_position() {
        let world = test_world();

        let cases = [
            (WorldPos { x: 0, y: 0, z: 0 }, WorldPos { x: 0, y: 0, z: 0 }),
            (
                WorldPos {
                    x: 1024,
                    y: 0,
                    z: 8,
                },
                WorldPos { x: 0, y: 0, z: 8 },
            ),
            (
                WorldPos {
                    x: 1025,
                    y: 0,
                    z: 8,
                },
                WorldPos { x: 1, y: 0, z: 8 },
            ),
            (
                WorldPos { x: -1, y: 0, z: 8 },
                WorldPos {
                    x: 1023,
                    y: 0,
                    z: 8,
                },
            ),
            (
                WorldPos {
                    x: -1025,
                    y: 0,
                    z: 8,
                },
                WorldPos {
                    x: 1023,
                    y: 0,
                    z: 8,
                },
            ),
            (
                WorldPos {
                    x: 0,
                    y: -256,
                    z: 0,
                },
                WorldPos {
                    x: 0,
                    y: -256,
                    z: 0,
                },
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(
                world.normalize(input),
                Some(expected),
                "规范化失败，输入坐标：{:?}",
                input
            );
        }
    }

    // 拒绝 Y、Z 越界
    #[test]
    fn reject_out_of_bounds_position() {
        let world = test_world();

        // Y 超出下界
        assert_eq!(
            world.normalize(WorldPos {
                x: 0,
                y: -257,
                z: 0,
            }),
            None
        );

        // Y 超出上界
        assert_eq!(world.normalize(WorldPos { x: 0, y: 512, z: 0 }), None);

        // Z 超出下界
        assert_eq!(world.normalize(WorldPos { x: 0, y: 0, z: -1 }), None);

        // Z 超出上界
        assert_eq!(world.normalize(WorldPos { x: 0, y: 0, z: 512 }), None);
    }

    // 极端整数
    #[test]
    fn normalize_extreme_x() {
        let world = test_world();

        assert_eq!(world.normalize_x(i32::MIN), 0);
        assert_eq!(world.normalize_x(i32::MAX), 1023);
    }

    // 自定义世界尺寸
    #[test]
    fn custom_world_size() {
        let world = WorldSize::new(1000, 300, -64, 192).unwrap();

        // X 环绕
        assert_eq!(world.normalize_x(1000), 0);
        assert_eq!(world.normalize_x(-1), 999);

        // 合法边界
        let valid_pos = WorldPos {
            x: 0,
            y: -64,
            z: 299,
        };

        assert!(world.contains(valid_pos));
        assert_eq!(world.normalize(valid_pos), Some(valid_pos));

        // Y 上边界非法
        let invalid_y = WorldPos { x: 0, y: 192, z: 0 };

        assert!(!world.contains(invalid_y));
        assert_eq!(world.normalize(invalid_y), None);

        // Z 上边界非法
        let invalid_z = WorldPos { x: 0, y: 0, z: 300 };

        assert!(!world.contains(invalid_z));
        assert_eq!(world.normalize(invalid_z), None);
    }

    // Y 轴合法上边界
    #[test]
    fn valid_upper_y_boundary() {
        let world = test_world();

        let pos = WorldPos { x: 0, y: 511, z: 0 };

        assert!(world.contains(pos));
        assert_eq!(world.normalize(pos), Some(pos));
    }
}
