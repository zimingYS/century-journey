use crate::grid::constants::{CELLS_PER_PAGE, CHUNK_SIZE, PAGES_PER_CHUNK};
use crate::grid::{LocalPos, PageLocalPos, PagePos, join_local_pos, split_local_pos};

#[test]
fn page_pos_index_acceptance_table() {
    let cases = [
        ((0, 0, 0), 0),
        ((1, 0, 0), 1),
        ((0, 0, 1), 2),
        ((1, 0, 1), 3),
        ((0, 1, 0), 4),
        ((1, 1, 0), 5),
        ((0, 1, 1), 6),
        ((1, 1, 1), 7),
    ];

    for ((x, y, z), expected_index) in cases {
        let pos = PagePos::new(x, y, z).unwrap();

        // 正向转换：坐标 -> 索引
        assert_eq!(
            pos.to_index(),
            expected_index,
            "PagePos 正向转换错误，输入：({x}, {y}, {z})"
        );

        // 反向转换：索引 -> 坐标
        let restored = PagePos::from_index(expected_index).expect("合法索引必须能够转换为 PagePos");

        assert_eq!(
            restored, pos,
            "PagePos 反向转换错误，索引：{expected_index}"
        );
    }
}

#[test]
fn page_local_pos_index_acceptance_table() {
    let cases = [
        ((0, 0, 0), 0),
        ((1, 0, 0), 1),
        ((15, 0, 0), 15),
        ((0, 0, 1), 16),
        ((0, 1, 0), 256),
        ((1, 2, 3), 561),
        ((4, 2, 15), 756),
        ((15, 15, 15), 4095),
    ];

    for ((x, y, z), expected_index) in cases {
        let pos = PageLocalPos::new(x, y, z).unwrap();

        // 正向转换：坐标 -> 索引
        assert_eq!(
            pos.to_index(),
            expected_index,
            "PageLocalPos 正向转换错误，输入：({x}, {y}, {z})"
        );

        // 反向转换：索引 -> 坐标
        let restored =
            PageLocalPos::from_index(expected_index).expect("合法索引必须能够转换为 PageLocalPos");

        assert_eq!(
            restored, pos,
            "PageLocalPos 反向转换错误，索引：{expected_index}"
        );
    }
}

#[test]
fn reject_invalid_page_index() {
    let invalid_indices = [8, 9, usize::MAX];

    for index in invalid_indices {
        assert!(
            PagePos::from_index(index).is_none(),
            "非法 PagePos 索引不应该被接受：{index}"
        );
    }
}

#[test]
fn reject_invalid_page_local_index() {
    let invalid_indices = [4096, 4097, usize::MAX];

    for index in invalid_indices {
        assert!(
            PageLocalPos::from_index(index).is_none(),
            "非法 PageLocalPos 索引不应该被接受：{index}"
        );
    }
}

/// 整个区块内所有合法坐标均可通过材料页索引和页内索引往返还原
#[test]
fn all_local_positions_index_roundtrip() {
    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let original = LocalPos::new(x as u8, y as u8, z as u8)
                    .expect("区块内合法坐标必须能够创建 LocalPos");

                // 拆分为材料页坐标与页内坐标
                let (page_pos, page_local_pos) = split_local_pos(original);

                // 正向转换为索引
                let page_index = page_pos.to_index();
                let cell_index = page_local_pos.to_index();

                // 验证索引范围
                assert!(
                    page_index < PAGES_PER_CHUNK,
                    "材料页索引越界：{original:?}, page_index={page_index}, cell_index={cell_index}"
                );

                assert!(
                    cell_index < CELLS_PER_PAGE,
                    "页内索引越界：{original:?}, page_index={page_index}, cell_index={cell_index}"
                );

                // 反向转换为坐标
                let restored_page = PagePos::from_index(page_index).unwrap_or_else(|| {
                    panic!(
                        "材料页索引还原失败：{original:?}, page_index={page_index}, cell_index={cell_index}"
                    )
                });

                let restored_page_local =
                    PageLocalPos::from_index(cell_index).unwrap_or_else(|| {
                        panic!(
                            "页内索引还原失败：{original:?}, page_index={page_index}, cell_index={cell_index}"
                        )
                    });

                // 验证材料页坐标与页内坐标
                assert_eq!(
                    restored_page, page_pos,
                    "PagePos 往返转换失败：{original:?}, page_index={page_index}, cell_index={cell_index}"
                );

                assert_eq!(
                    restored_page_local, page_local_pos,
                    "PageLocalPos 往返转换失败：{original:?}, page_index={page_index}, cell_index={cell_index}"
                );

                // 重新组合为区块内局部坐标
                let restored = join_local_pos(restored_page, restored_page_local);

                assert_eq!(
                    restored, original,
                    "LocalPos 往返转换失败：{original:?}, page_index={page_index}, cell_index={cell_index}"
                );
            }
        }
    }
}

/// 整个区块内所有合法坐标均映射到唯一的存储地址，并完整覆盖地址空间
#[test]
fn all_local_positions_map_to_unique_addresses() {
    let mut visited = vec![false; CHUNK_SIZE.pow(3)];

    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let local_pos = LocalPos::new(x as u8, y as u8, z as u8)
                    .expect("区块内合法坐标必须能够创建 LocalPos");

                let (page_pos, page_local_pos) = split_local_pos(local_pos);

                let page_index = page_pos.to_index();
                let cell_index = page_local_pos.to_index();

                // 验证索引范围
                assert!(
                    page_index < PAGES_PER_CHUNK,
                    "材料页索引越界：{local_pos:?}, page_index={page_index}, cell_index={cell_index}"
                );

                assert!(
                    cell_index < CELLS_PER_PAGE,
                    "页内索引越界：{local_pos:?}, page_index={page_index}, cell_index={cell_index}"
                );

                // 仅用于测试的线性地址
                let address = page_index * CELLS_PER_PAGE + cell_index;

                // 检查地址唯一性，先检查，再标记
                assert!(
                    !visited[address],
                    "存储地址冲突：{local_pos:?}, page_index={page_index}, \
                     cell_index={cell_index}, address={address}"
                );

                visited[address] = true;
            }
        }
    }

    // 验证地址空间完整性
    assert!(
        visited.iter().all(|&visited| visited),
        "存在未覆盖的存储地址，首个遗漏地址：{:?}",
        visited.iter().position(|&visited| !visited)
    );
}
