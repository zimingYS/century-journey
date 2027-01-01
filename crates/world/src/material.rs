//! 运行时材料编号
//! 用于将唯一标示符映射为整数编号

/// 运行时材料编号
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MaterialId(u32);

impl MaterialId {
    /// 从注册表下标创建编号
    pub fn from_index(index: usize) -> Option<Self> {
        u32::try_from(index).ok().map(Self)
    }

    /// 转换为注册表下标
    pub fn to_index(self) -> usize {
        self.0 as usize
    }

    /// 获取原始编号
    pub fn get(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 常规下标
    #[test]
    fn material_id_creation() {
        let cases: &[(usize, u32)] = &[(0, 0), (1, 1), (255, 255), (65535, 65535), (65536, 65536)];

        for &(index, expected) in cases {
            let id = MaterialId::from_index(index)
                .unwrap_or_else(|| panic!("下标 {index} 应可成功构造"));
            assert_eq!(id.get(), expected, "下标 {index} 的编号不匹配");
        }
    }

    // 上边界
    #[test]
    fn material_id_upper_boundary() {
        let index = u32::MAX as usize;
        let id = MaterialId::from_index(index).expect("u32::MAX 应可成功构造");
        assert_eq!(id.get(), u32::MAX);
        assert_eq!(id.to_index(), index);
    }

    // 溢出
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn material_id_reject_overflow() {
        let cases: &[usize] = &[u32::MAX as usize + 1, usize::MAX];

        for &index in cases {
            assert!(
                MaterialId::from_index(index).is_none(),
                "下标 {index} 应超出 u32 范围而被拒绝"
            );
        }
    }

    // 往返
    #[test]
    fn material_id_roundtrip() {
        let cases: &[usize] = &[0, 1, 42, 255, 65535, 65536, u32::MAX as usize];

        for &index in cases {
            let id = MaterialId::from_index(index).unwrap();
            assert_eq!(id.to_index(), index, "下标 {index} 往返不一致");
        }
    }

    // 相等与排序
    #[test]
    fn material_id_equality_and_ordering() {
        let a = MaterialId::from_index(1).unwrap();
        let b = MaterialId::from_index(1).unwrap();
        let c = MaterialId::from_index(2).unwrap();

        assert_eq!(a, b);
        assert_ne!(a, c);
        assert!(a < c);
    }
}
