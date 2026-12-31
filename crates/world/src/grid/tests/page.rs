use crate::grid::{PageLocalPos, PagePos};

/// 页坐标创建后可正确读取各轴
#[test]
fn page_pos_creation() {
    let pos = PagePos::new(1, 0, 1).unwrap();

    assert_eq!(pos.x(), 1);
    assert_eq!(pos.y(), 0);
    assert_eq!(pos.z(), 1);
}

#[test]
fn page_pos_lower_boundary() {
    let pos = PagePos::new(0, 0, 0);

    assert!(pos.is_some());
}

#[test]
fn page_pos_upper_boundary() {
    let pos = PagePos::new(1, 1, 1);

    assert!(pos.is_some());
}

#[test]
fn page_pos_extremum_input() {
    let pos = PagePos::new(255, 255, 255);

    assert!(pos.is_none());
}

#[test]
fn reject_invalid_page_x() {
    assert!(PagePos::new(2, 0, 0).is_none());
}

#[test]
fn reject_invalid_page_y() {
    assert!(PagePos::new(0, 2, 0).is_none());
}

#[test]
fn reject_invalid_page_z() {
    assert!(PagePos::new(0, 0, 2).is_none());
}

#[test]
fn page_pos_equality() {
    let a = PagePos::new(1, 0, 1).unwrap();
    let b = PagePos::new(1, 0, 1).unwrap();

    assert_eq!(a, b);
}

#[test]
fn page_local_pos_creation() {
    let pos = PageLocalPos::new(4, 2, 15).unwrap();

    assert_eq!(pos.x(), 4);
    assert_eq!(pos.y(), 2);
    assert_eq!(pos.z(), 15);
}

#[test]
fn page_local_pos_lower_boundary() {
    let pos = PageLocalPos::new(0, 0, 0);

    assert!(pos.is_some());
}

#[test]
fn page_local_pos_upper_boundary() {
    let pos = PageLocalPos::new(15, 15, 15);

    assert!(pos.is_some());
}

#[test]
fn page_local_pos_extremum_input() {
    let pos = PageLocalPos::new(255, 255, 255);

    assert!(pos.is_none());
}

#[test]
fn reject_invalid_page_local_x() {
    assert!(PageLocalPos::new(16, 0, 0).is_none());
}

#[test]
fn reject_invalid_page_local_y() {
    assert!(PageLocalPos::new(0, 16, 0).is_none());
}

#[test]
fn reject_invalid_page_local_z() {
    assert!(PageLocalPos::new(0, 0, 16).is_none());
}

#[test]
fn page_local_pos_equality() {
    let a = PageLocalPos::new(4, 2, 15).unwrap();
    let b = PageLocalPos::new(4, 2, 15).unwrap();

    assert_eq!(a, b);
}
