use crate::content::loader::load_material_packs;
use crate::content::tests::support;
use crate::content::{MaterialCatalogError, MaterialKey, MaterialLoadError};
use std::fs;
use tempfile::tempdir;

// 仅加载 base 包，附加列表为空
#[test]
fn load_base_pack_only() {
    let catalog =
        load_material_packs(&support::base_pack_dir(), &[]).expect("应能加载 base 内容包");

    let stone_key: MaterialKey = "base:stone_lining".parse().unwrap();
    assert!(
        catalog.id_of(&stone_key).is_some(),
        "应存在 base:stone_lining"
    );

    let clay_key: MaterialKey = "riverworks:clay_lining".parse().unwrap();
    assert!(
        catalog.id_of(&clay_key).is_none(),
        "不应存在 riverworks:clay_lining（riverworks 包未加载）"
    );
}

// 同时加载 base + riverworks 两个真实内容包
#[test]
fn load_base_and_riverworks_packs() {
    let catalog = load_material_packs(&support::base_pack_dir(), &[support::riverworks_pack_dir()])
        .expect("应能加载 base + riverworks 内容包");

    let stone_key: MaterialKey = "base:stone_lining".parse().unwrap();
    let clay_key: MaterialKey = "riverworks:clay_lining".parse().unwrap();

    let stone_id = catalog.id_of(&stone_key).expect("应存在 base:stone_lining");
    let clay_id = catalog
        .id_of(&clay_key)
        .expect("应存在 riverworks:clay_lining");

    assert_ne!(stone_id, clay_id, "两个材料编号应不同");

    // 双向查询
    let stone_def = catalog
        .get(stone_id)
        .expect("按编号应能查到 base:stone_lining");
    assert_eq!(stone_def.key(), &stone_key);
    assert_eq!(stone_def.display_name(), "石砌渠壁");

    let clay_def = catalog
        .get(clay_id)
        .expect("按编号应能查到 riverworks:clay_lining");
    assert_eq!(clay_def.key(), &clay_key);
    assert_eq!(clay_def.display_name(), "陶制渠壁");
}

// 按显式传入顺序分配编号（与目录名字典序无关）
#[test]
fn load_packs_in_explicit_order() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let base_pack = support::create_material_pack(root, "base");
    support::write_material_file(
        &base_pack,
        "b.json",
        r#"{"id":"base:b","display_name":"B"}"#,
    );

    // 字典序：alpha < zeta，但传入顺序是 zeta → alpha
    let zeta_pack = support::create_material_pack(root, "zeta");
    support::write_material_file(
        &zeta_pack,
        "z.json",
        r#"{"id":"example:z","display_name":"Z"}"#,
    );

    let alpha_pack = support::create_material_pack(root, "alpha");
    support::write_material_file(
        &alpha_pack,
        "a.json",
        r#"{"id":"example:a","display_name":"A"}"#,
    );

    let catalog = load_material_packs(&base_pack, &[zeta_pack, alpha_pack]).expect("应能加载");

    // 期望：base:b=0 → example:z=1 → example:a=2
    let key_b: MaterialKey = "base:b".parse().unwrap();
    let key_z: MaterialKey = "example:z".parse().unwrap();
    let key_a: MaterialKey = "example:a".parse().unwrap();

    assert_eq!(catalog.id_of(&key_b).unwrap().get(), 0);
    assert_eq!(catalog.id_of(&key_z).unwrap().get(), 1);
    assert_eq!(catalog.id_of(&key_a).unwrap().get(), 2);
}

// 内容包内部按文件名排序，不跨包全局排序
#[test]
fn sort_files_within_each_pack() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let base_pack = support::create_material_pack(root, "base");
    // 故意乱序写入
    support::write_material_file(
        &base_pack,
        "wood.json",
        r#"{"id":"base:wood","display_name":"Wood"}"#,
    );
    support::write_material_file(
        &base_pack,
        "copper.json",
        r#"{"id":"base:copper","display_name":"Copper"}"#,
    );

    let example_pack = support::create_material_pack(root, "example");
    support::write_material_file(
        &example_pack,
        "stone.json",
        r#"{"id":"example:stone","display_name":"Stone"}"#,
    );
    support::write_material_file(
        &example_pack,
        "apple.json",
        r#"{"id":"example:apple","display_name":"Apple"}"#,
    );

    let catalog = load_material_packs(&base_pack, &[example_pack]).expect("应能加载");

    // 期望：base 内 copper < wood；example 内 apple < stone
    // apple 虽然字母序更小，但属于后加载的内容包，编号仍在 base 之后
    let key_copper: MaterialKey = "base:copper".parse().unwrap();
    let key_wood: MaterialKey = "base:wood".parse().unwrap();
    let key_apple: MaterialKey = "example:apple".parse().unwrap();
    let key_stone: MaterialKey = "example:stone".parse().unwrap();

    assert_eq!(catalog.id_of(&key_copper).unwrap().get(), 0);
    assert_eq!(catalog.id_of(&key_wood).unwrap().get(), 1);
    assert_eq!(catalog.id_of(&key_apple).unwrap().get(), 2);
    assert_eq!(catalog.id_of(&key_stone).unwrap().get(), 3);
}

// 同名不同命名空间可跨包共存
#[test]
fn allow_same_name_across_packs() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let base_pack = support::create_material_pack(root, "base_pack");
    support::write_material_file(
        &base_pack,
        "stone.json",
        r#"{"id":"base:stone","display_name":"原版石"}"#,
    );

    let example_pack = support::create_material_pack(root, "example_pack");
    support::write_material_file(
        &example_pack,
        "stone.json",
        r#"{"id":"example:stone","display_name":"示例石"}"#,
    );

    let catalog = load_material_packs(&base_pack, &[example_pack]).expect("应能加载");

    assert_eq!(catalog.len(), 2, "应加载 2 份材料");

    let key_base: MaterialKey = "base:stone".parse().unwrap();
    let key_example: MaterialKey = "example:stone".parse().unwrap();

    let base_id = catalog.id_of(&key_base).expect("应存在 base:stone");
    let example_id = catalog.id_of(&key_example).expect("应存在 example:stone");

    assert_ne!(base_id, example_id, "同名但不同命名空间，编号应不同");

    assert_eq!(catalog.get(base_id).unwrap().display_name(), "原版石");
    assert_eq!(catalog.get(example_id).unwrap().display_name(), "示例石");
}

// 跨包重复 key → RegisterMaterial → DuplicateKey，路径指向附加包
#[test]
fn reject_duplicate_key_across_packs() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let base_pack = support::create_material_pack(root, "base_pack");
    support::write_material_file(
        &base_pack,
        "stone.json",
        r#"{"id":"base:stone","display_name":"原版石"}"#,
    );

    let dup_pack = support::create_material_pack(root, "dup_pack");
    let dup_file = support::write_material_file(
        &dup_pack,
        "stone.json",
        r#"{"id":"base:stone","display_name":"重复石"}"#,
    );

    let err = load_material_packs(&base_pack, &[dup_pack]).unwrap_err();

    // 逐层解包错误链
    let MaterialLoadError::RegisterMaterial { path, source } = err else {
        panic!("应返回 RegisterMaterial，实际为 {err:?}");
    };
    assert_eq!(path, dup_file, "错误路径应指向附加内容包中的冲突文件");

    let MaterialCatalogError::DuplicateKey(key) = source else {
        panic!("底层应为 DuplicateKey，实际为 {source:?}");
    };
    let expected: MaterialKey = "base:stone".parse().unwrap();
    assert_eq!(key, expected);
}

// 缺失的附加内容包 → ReadDirectory，路径指向其 materials 子目录
#[test]
fn reject_missing_additional_pack() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let base_pack = support::create_material_pack(root, "base_pack");
    support::write_material_file(
        &base_pack,
        "stone.json",
        r#"{"id":"base:stone","display_name":"Stone"}"#,
    );

    let missing_pack = root.join("nonexistent_pack");

    let err = load_material_packs(&base_pack, std::slice::from_ref(&missing_pack)).unwrap_err();

    match err {
        MaterialLoadError::ReadDirectory { path, .. } => {
            assert_eq!(
                path,
                missing_pack.join("materials"),
                "错误路径应指向缺失的 materials 目录"
            );
        }
        other => panic!("应返回 ReadDirectory，实际为 {other:?}"),
    }
}

// 修复后重新加载：本次失败不污染下一次，编号从 0 连续分配
#[test]
fn reload_after_failed_pack_load() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let base_pack = support::create_material_pack(root, "base");
    support::write_material_file(
        &base_pack,
        "stone.json",
        r#"{"id":"base:stone","display_name":"Stone"}"#,
    );

    let riverworks_pack = support::create_material_pack(root, "riverworks");
    support::write_material_file(
        &riverworks_pack,
        "clay.json",
        r#"{"id":"riverworks:clay","display_name":"Clay"}"#,
    );

    let example_pack = support::create_material_pack(root, "example");
    // 首次写入非法内容
    let bad_file = example_pack.join("materials").join("bad.json");
    fs::write(&bad_file, "not json").unwrap();

    let additional_packs = [riverworks_pack, example_pack];

    // 第一次加载失败
    let err = load_material_packs(&base_pack, &additional_packs).unwrap_err();
    match err {
        MaterialLoadError::InvalidDefinition { path, .. } => {
            assert_eq!(path, bad_file, "首次失败应指向 example/bad.json");
        }
        other => panic!("应返回 InvalidDefinition，实际为 {other:?}"),
    }

    // 修复 example
    support::write_material_file(
        &additional_packs[1],
        "bad.json",
        r#"{"id":"example:valid","display_name":"Valid"}"#,
    );

    // 第二次加载成功
    let catalog = load_material_packs(&base_pack, &additional_packs).expect("修复后应能成功加载");

    assert_eq!(catalog.len(), 3, "应加载 3 份材料");

    // 编号从 0 开始连续分配：base:stone=0, riverworks:clay=1, example:valid=2
    let key_stone: MaterialKey = "base:stone".parse().unwrap();
    let key_clay: MaterialKey = "riverworks:clay".parse().unwrap();
    let key_valid: MaterialKey = "example:valid".parse().unwrap();

    assert_eq!(catalog.id_of(&key_stone).unwrap().get(), 0);
    assert_eq!(catalog.id_of(&key_clay).unwrap().get(), 1);
    assert_eq!(catalog.id_of(&key_valid).unwrap().get(), 2);
}
