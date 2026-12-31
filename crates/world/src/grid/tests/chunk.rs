use crate::grid::{ChunkPos, LocalPos};

/// 负数区块坐标可正确保存
#[test]
fn chunk_pos_negative_coordinates() {
    let pos = ChunkPos::new(-10, -20, -30);

    assert_eq!(pos.x(), -10);
    assert_eq!(pos.y(), -20);
    assert_eq!(pos.z(), -30);
}

/// 局部坐标创建后可正确读取各轴
#[test]
fn local_pos_creation() {
    let pos = LocalPos::new(10, 20, 30).unwrap();

    assert_eq!(pos.x(), 10);
    assert_eq!(pos.y(), 20);
    assert_eq!(pos.z(), 30);
}

/// 局部坐标下边界可创建
#[test]
fn local_pos_lower_boundary() {
    let pos = LocalPos::new(0, 0, 0);

    assert!(pos.is_some());
}

/// 局部坐标上边界可创建
#[test]
fn local_pos_upper_boundary() {
    let pos = LocalPos::new(31, 31, 31);

    assert!(pos.is_some());
}

/// 极大局部坐标输入被拒绝
#[test]
fn local_pos_extremum_input() {
    let pos = LocalPos::new(255, 255, 255);

    assert!(pos.is_none());
}

/// 超出范围的局部 X 坐标被拒绝
#[test]
fn reject_invalid_local_x() {
    assert!(LocalPos::new(32, 0, 0).is_none());
}

/// 超出范围的局部 Y 坐标被拒绝
#[test]
fn reject_invalid_local_y() {
    assert!(LocalPos::new(0, 32, 0).is_none());
}

/// 超出范围的局部 Z 坐标被拒绝
#[test]
fn reject_invalid_local_z() {
    assert!(LocalPos::new(0, 0, 32).is_none());
}

/// 相同局部坐标相等
#[test]
fn local_pos_equality() {
    let a = LocalPos::new(1, 2, 3).unwrap();
    let b = LocalPos::new(1, 2, 3).unwrap();

    assert_eq!(a, b);
}
