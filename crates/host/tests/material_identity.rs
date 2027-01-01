//! 材料身份恢复验证
//!
//! 本测试只使用 crate 的公开 API，验证以下场景：
//! 相同装载顺序产生相同编号
//! 改变装载顺序后恢复材料身份
//! 缺少附加内容包时不能错误映射
//! 重新安装内容包后恢复材料

use journey_host::content::{MaterialKey, load_material_packs};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

/// 项目内容根目录（crates/host 上两级）
fn content_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("content")
}

/// 原版内容包根目录（content/base）
fn base_pack_dir() -> PathBuf {
    content_root().join("base")
}

/// 附加内容包根目录（content/riverworks）
fn riverworks_pack_dir() -> PathBuf {
    content_root().join("riverworks")
}

/// 在临时目录下建立内容包结构（含 materials 子目录），返回内容包根目录
fn create_material_pack(root: &Path, pack_name: &str) -> PathBuf {
    let pack_dir = root.join(pack_name);
    fs::create_dir_all(pack_dir.join("materials")).unwrap();
    pack_dir
}

/// 在指定内容包的 materials 目录中写入测试材料文件，返回文件路径
fn write_material_file(pack_dir: &Path, file_name: &str, content: &str) -> PathBuf {
    let path = pack_dir.join("materials").join(file_name);
    fs::write(&path, content).unwrap();
    path
}

/// 构造一个临时的 example 内容包（含 marble.json），返回内容包根目录
fn create_example_pack(root: &Path) -> PathBuf {
    let pack = create_material_pack(root, "example");
    write_material_file(
        &pack,
        "marble.json",
        r#"{"id":"example:marble","display_name":"大理石"}"#,
    );
    pack
}

// 测试一 相同装载顺序产生相同编号
#[test]
fn same_pack_order_produces_same_ids() {
    let dir = tempdir().unwrap();
    let example = create_example_pack(dir.path());

    // 注册表A
    let catalog_a =
        load_material_packs(&base_pack_dir(), &[riverworks_pack_dir(), example.clone()])
            .expect("注册表 A 加载失败");
    // 注册表B
    let catalog_b = load_material_packs(&base_pack_dir(), &[riverworks_pack_dir(), example])
        .expect("注册表 B 加载失败");

    assert_eq!(catalog_a.len(), catalog_b.len(), "两份注册表材料数量应相同");

    // 创建三个稳定标识
    let key_stone: MaterialKey = "base:stone_lining".parse().unwrap();
    let key_clay: MaterialKey = "riverworks:clay_lining".parse().unwrap();
    let key_marble: MaterialKey = "example:marble".parse().unwrap();
    let keys = [&key_stone, &key_clay, &key_marble];

    for key in keys {
        assert!(catalog_a.id_of(key).is_some(), "注册表 A 应包含 {key}");
        assert!(catalog_b.id_of(key).is_some(), "注册表 B 应包含 {key}");
    }

    // 相同材料在两份注册表中的编号相同
    for key in keys {
        let id_a = catalog_a.id_of(key).unwrap();
        let id_b = catalog_b.id_of(key).unwrap();
        assert_eq!(id_a.get(), id_b.get(), "{key} 在两份注册表中的编号应一致");
    }

    // 反向查询得到的材料定义相等
    for key in keys {
        let id_a = catalog_a.id_of(key).unwrap();
        let id_b = catalog_b.id_of(key).unwrap();
        let def_a = catalog_a.get(id_a).unwrap();
        let def_b = catalog_b.get(id_b).unwrap();
        assert_eq!(def_a, def_b, "{key} 的材料定义应相等");
    }
}

// 测试二 改变装载顺序后恢复材料身份
#[test]
fn material_identity_survives_pack_reordering() {
    let dir = tempdir().unwrap();
    let example = create_example_pack(dir.path());

    // 用独立作用域提前 drop catalog_a，确保后续恢复只依赖已保存的数据
    let (saved_key_string, old_id_num, old_display_name) = {
        let catalog_a =
            load_material_packs(&base_pack_dir(), &[riverworks_pack_dir(), example.clone()])
                .expect("注册表 A 加载失败");

        let clay_key: MaterialKey = "riverworks:clay_lining".parse().unwrap();
        let old_id = catalog_a
            .id_of(&clay_key)
            .expect("注册表 A 应包含 riverworks:clay_lining");

        // 通过编号反向查询材料定义
        let def = catalog_a.get(old_id).expect("按编号应能查到材料定义");
        assert_eq!(def.key(), &clay_key, "反向查询的 key 应与查询 key 一致");
        let actual_key = def.key();
        let display_name = def.display_name().to_string();

        // 模拟存档保存
        let key_string = actual_key.to_string();

        (key_string, old_id.get(), display_name)
    };

    let catalog_b = load_material_packs(&base_pack_dir(), &[example, riverworks_pack_dir()])
        .expect("注册表 B 加载失败");

    // 将保存的字符串重新解析
    let restored_key: MaterialKey = saved_key_string.parse().expect("应能重新解析 MaterialKey");

    // 通过注册表B查询新的运行时编号
    let new_id = catalog_b
        .id_of(&restored_key)
        .expect("注册表 B 应包含恢复的 key");

    let restored_def = catalog_b.get(new_id).expect("按新编号应能查到材料定义");

    assert_ne!(
        old_id_num,
        new_id.get(),
        "装载顺序改变后，旧编号与新编号不应相等"
    );

    assert_eq!(
        restored_def.key(),
        &restored_key,
        "旧材料标识与新材料标识应相等"
    );

    assert_eq!(
        restored_def.display_name(),
        old_display_name.as_str(),
        "恢复后的显示名称应与原定义一致"
    );

    assert_eq!(
        restored_def.display_name(),
        "陶制渠壁",
        "恢复后的显示名称应为陶制渠壁"
    );
}

// 测试三 缺少附加内容包时不能错误映射
#[test]
fn missing_pack_does_not_remap_material() {
    let dir = tempdir().unwrap();
    let example = create_example_pack(dir.path());

    // 第一次加载
    let saved_key_string = {
        let catalog_first =
            load_material_packs(&base_pack_dir(), &[riverworks_pack_dir()]).expect("首次加载失败");

        let clay_key: MaterialKey = "riverworks:clay_lining".parse().unwrap();
        let clay_id = catalog_first
            .id_of(&clay_key)
            .expect("首次加载应包含 riverworks:clay_lining");

        let def = catalog_first.get(clay_id).expect("按编号应能查到定义");
        def.key().to_string()
    };

    // 第二次加载
    let catalog_second = load_material_packs(&base_pack_dir(), &[example]).expect("二次加载失败");

    // 稳定标识查询失败
    let clay_key: MaterialKey = "riverworks:clay_lining".parse().unwrap();
    assert!(
        catalog_second.id_of(&clay_key).is_none(),
        "缺少 riverworks 时不应能查到 riverworks:clay_lining"
    );

    // example:marble 可正常查询
    let marble_key: MaterialKey = "example:marble".parse().unwrap();
    assert!(
        catalog_second.id_of(&marble_key).is_some(),
        "example:marble 应可正常查询"
    );

    // 通过保存的稳定标识也无法恢复（说明不能凭空产生缺失材料）
    let restored_key: MaterialKey = saved_key_string.parse().expect("保存的 key 字符串应能解析");
    assert!(
        catalog_second.id_of(&restored_key).is_none(),
        "缺失内容包对应的稳定标识，不应在新注册表中被错误映射"
    );
}

// 测试四：重新安装内容包后恢复材料
#[test]
fn material_identity_recovers_after_pack_restore() {
    let dir = tempdir().unwrap();
    let example = create_example_pack(dir.path());
    let clay_key: MaterialKey = "riverworks:clay_lining".parse().unwrap();

    // 第一次启动
    let saved_key_string = {
        let catalog_1 = load_material_packs(&base_pack_dir(), &[riverworks_pack_dir()])
            .expect("第一次启动加载失败");

        let id = catalog_1
            .id_of(&clay_key)
            .expect("第一次启动应包含 riverworks:clay_lining");
        catalog_1
            .get(id)
            .expect("按编号应能查到定义")
            .key()
            .to_string()
    };

    // 第二次启动
    let catalog_2 = load_material_packs(&base_pack_dir(), &[]).expect("第二次启动加载失败");

    assert!(
        catalog_2.id_of(&clay_key).is_none(),
        "第二次启动不应包含 riverworks:clay_lining"
    );

    let restored_key: MaterialKey = saved_key_string.parse().expect("保存的 key 字符串应能解析");
    assert!(
        catalog_2.id_of(&restored_key).is_none(),
        "第二次启动应确认保存的稳定标识无法解析"
    );

    // 第三次启动
    let catalog_3 = load_material_packs(&base_pack_dir(), &[example, riverworks_pack_dir()])
        .expect("第三次启动加载失败");

    let restored_id = catalog_3
        .id_of(&restored_key)
        .expect("第三次启动应能恢复 riverworks:clay_lining");

    let restored_def = catalog_3
        .get(restored_id)
        .expect("按新编号应能查到材料定义");

    assert_eq!(
        restored_def.key(),
        &clay_key,
        "恢复后的 key 应与原 key 一致"
    );
    assert_eq!(
        restored_def.display_name(),
        "陶制渠壁",
        "恢复后的材料应仍为陶制渠壁"
    );
}
