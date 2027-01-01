use crate::content::{MaterialKey, MaterialKeyError};

// 合法构造
#[test]
fn material_key_creation() {
    let cases = [
        ("base", "granite"),
        ("base", "stone_lining"),
        ("riverworks", "clay_lining"),
        ("mod-01", "copper_2"),
    ];

    for (ns, name) in cases {
        let key = MaterialKey::new(ns, name)
            .unwrap_or_else(|e| panic!("`{ns}:{name}` 应构造成功，却得到 {e:?}"));

        // 验证两个 Getter
        assert_eq!(key.namespace(), ns, "namespace getter 不匹配");
        assert_eq!(key.name(), name, "name getter 不匹配");
    }
}

// 非法输入

#[test]
fn material_key_invalid_inputs() {
    let cases: &[(&str, &str, MaterialKeyError)] = &[
        ("", "stone", MaterialKeyError::EmptyNamespace),
        ("base", "", MaterialKeyError::EmptyName),
        ("Base", "stone", MaterialKeyError::InvalidNamespace),
        ("base", "Stone", MaterialKeyError::InvalidName),
        ("base", "stone wall", MaterialKeyError::InvalidName),
        ("base", "石头", MaterialKeyError::InvalidName),
        ("base", "../stone", MaterialKeyError::InvalidName),
        ("base:mod", "stone", MaterialKeyError::InvalidNamespace),
    ];

    for (ns, name, expected) in cases {
        let got = MaterialKey::new(ns, name).unwrap_err(); // 应失败，否则 panic
        assert_eq!(got, *expected, "输入 `{ns}:{name}` 错误变体不匹配");
    }
}

// 判断是否相等
#[test]
fn material_key_equality() {
    let a = MaterialKey::new("base", "stone").unwrap();
    let b = MaterialKey::new("base", "stone").unwrap();
    let c = MaterialKey::new("base", "granite").unwrap();
    let d = MaterialKey::new("example", "stone").unwrap();

    // base:stone == base:stone
    assert_eq!(a, b);

    // base:stone != base:granite
    assert_ne!(a, c);

    // base:stone != example:stone —— 不同模组可有同名材料
    assert_ne!(a, d);
}

// 合法FromStr解析
#[test]
fn material_key_parse_valid() {
    let cases = [
        ("base:stone", "base", "stone"),
        ("base:stone_lining", "base", "stone_lining"),
        ("riverworks:clay_lining", "riverworks", "clay_lining"),
        ("mod-01:copper_2", "mod-01", "copper_2"),
    ];

    for (input, expected_ns, expected_name) in cases {
        let key: MaterialKey = input
            .parse()
            .unwrap_or_else(|e| panic!("`{input}` 应解析成功，却得到 {e:?}"));

        assert_eq!(key.namespace(), expected_ns, "namespace getter 不匹配");
        assert_eq!(key.name(), expected_name, "name getter 不匹配");
    }
}

// 非法FromStr解析
#[test]
fn material_key_parse_invalid() {
    use MaterialKeyError::*;

    let cases: &[(&str, MaterialKeyError)] = &[
        // 缺少分隔符
        ("", MissingSeparator),
        ("stone", MissingSeparator),
        // 多个分隔符
        ("base:stone:wall", MultipleSeparators),
        ("base::stone", MultipleSeparators),
        ("::", MultipleSeparators),
        // 空段（单冒号，右侧不再含冒号，交给 new 判断）
        (":stone", EmptyNamespace),
        ("base:", EmptyName),
        (":", EmptyNamespace),
        // 非法字符
        ("Base:stone", InvalidNamespace),
        ("base:Stone", InvalidName),
        ("base:石头", InvalidName),
        // 空格边界
        (" base:stone", InvalidNamespace), // 整体前导空格 → namespace
        ("base:stone ", InvalidName),      // 整体尾随空格 → name
        ("base :stone", InvalidNamespace), // namespace 尾随空格
        ("base: stone", InvalidName),      // name 前导空格
    ];

    for (input, expected) in cases {
        let got = input.parse::<MaterialKey>().unwrap_err();
        assert_eq!(got, *expected, "输入 `{input}` 错误变体不匹配");
    }
}

// 格式化输出
#[test]
fn material_key_display() {
    let cases = [
        ("base", "stone", "base:stone"),
        ("base", "stone_lining", "base:stone_lining"),
        ("riverworks", "clay_lining", "riverworks:clay_lining"),
        ("mod-01", "copper_2", "mod-01:copper_2"),
    ];

    for (ns, name, expected) in cases {
        let key = MaterialKey::new(ns, name).unwrap();
        assert_eq!(key.to_string(), expected, "Display 输出不匹配");
    }
}

// 完整返回
#[test]
fn material_key_roundtrip() {
    let cases = [
        "base:stone",
        "base:stone_lining",
        "riverworks:clay_lining",
        "mod-01:copper_2",
    ];

    for original in cases {
        // 第一次解析
        let key1: MaterialKey = original
            .parse()
            .unwrap_or_else(|e| panic!("`{original}` 首次解析失败：{e:?}"));

        // 渲染回字符串
        let rendered = key1.to_string();

        // 条件一：输出字符串与原串相等
        assert_eq!(rendered, original, "Display 输出与原始串不匹配");

        // 条件二：再次解析得到的 MaterialKey 与第一次相等
        let key2: MaterialKey = rendered
            .parse()
            .unwrap_or_else(|e| panic!("`{rendered}` 二次解析失败：{e:?}"));
        assert_eq!(key1, key2, "两次解析的 MaterialKey 不相等");
    }
}
