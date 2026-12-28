<h1 align="center">世纪之旅 · Century Journey</h1>

<p align="center">
  <strong>一款以百年变迁为尺度的写实体素生存沙盒游戏</strong>
</p>

<p align="center">
  <a href="#河湾水磨">河湾水磨</a>　·　<a href="#世界如何变化">世界设定</a>　·　<a href="#开发路线">开发路线</a>　·　<a href="#开始开发">开始开发</a>　·　<a href="#工作区结构">工程结构</a>　·　<a href="#参与开发">参与开发</a>
</p>

> [!NOTE]
> **当前进度　M0 · 立体墙**　目标版本 `0.1.0`。仓库已有五个 Rust 包，客户端和服务端均为占位程序，尚无可玩版本。首个内部试玩目标是 M2「河湾水磨」。
>
> [游戏设计文档](docs/design/README.md) · [M0 验收清单](docs/m0.md) · [Rust CI](https://github.com/zimingYS/century-journey/actions/workflows/ci.yml)

## 河湾水磨

你挖了一条水渠，让水轮带动磨盘。第一袋面粉刚装好，下游的麦田却开始缺水。水轮用过的水都回到了河里，可回水口在麦田的**下游**。

假设上游来水 10 份，麦田取水口至少要有 4 份水流过，灌溉只消耗其中 1 份。全开闸门引走 8 份，田前只剩 2 份。把引水量减到 6 份，麦田就能得到灌溉。

```mermaid
flowchart LR
    gate["分水闸 · 来水 10 份"] -->|4 份| field["麦田取走 1 份"]
    gate -->|6 份| mill["水轮支渠"]
    field -->|3 份| river["下游汇流 · 9 份"]
    mill -->|尾水 6 份| river
    classDef water fill:#e1effb,stroke:#5182aa,color:#153e61
    classDef land fill:#e6f2dd,stroke:#70975a,color:#284721
    classDef wood fill:#fbedd7,stroke:#bd8741,color:#674414
    class gate,river water
    class field land
    class mill wood
```

水轮分到的水少了，满载的磨盘却可能停下来。你可以换一组低速齿轮、减少每次进料，或趁冬天改道，让尾水在麦田上游汇回河里。

多年后重回河湾，河床已经淤高，旧水尺还刻着当年的水位。**这一次，你会怎样重修磨坊？**

## 世界如何变化

《世纪之旅》设定在一个没有魔法的世界。玩家从石器、木作和农耕起步，逐步掌握冶炼、水力、风力与机械传动。角色不会自然老死，你可以带着一张旧地图远航，回来时对照海岸线，看看哪里已经变了。

| 设计主题       | 眼前的选择                           | 留给未来的变化                               |
|----------------|--------------------------------------|----------------------------------------------|
| **四季与生存** | 看地温播种，入冬前给房屋保温         | 收成、燃料和食物储备决定能否越冬             |
| **生态与水文** | 采伐坡地，保留草皮或开渠补种         | 湿润河谷可能自行复林，干坡则可能持续流失表土 |
| **体素与建造** | 批量铺路、砌墙，在渠壁上开孔         | 孔洞改变通行、碰撞与用料，也会改变水的去向   |
| **工程与远行** | 按水头、流量和负载选择齿组与工坊位置 | 枯水、季节性道路和车船运力改变生产与运输安排 |

**时间**　一个游戏昼夜对应现实 24 分钟，一日一节气，24 个节气为一年。单人存档关闭后暂停，服务器按实际开服时间推进。

**空间**　世界东西相接、南北有限。初期在 **1,024 米 × 512 米** 的固定河湾里反复验证，规划中的标准世界为 **1,024 千米 × 512 千米**，建档时可调整。

## 开发路线

版本号表示开发顺序。每个阶段以可复现的验收结果为准，发布日期尚未确定。

| 阶段                                                                       | 目标版本        | 阶段验收                                                     |
|----------------------------------------------------------------------------|-----------------|--------------------------------------------------------------|
| **[M0 · 立体墙](https://github.com/zimingYS/century-journey/milestone/1)** | **0.1.0–0.1.2** | 跨区建墙，核对材料结算，重开 SQLite 存档后恢复同一面墙       |
| [M1 · 可操作河岸](https://github.com/zimingYS/century-journey/milestone/2) | 0.2.x           | 在 Bevy 场景中移动、选面、批量施工，观察局部网格更新         |
| [M2 · 河湾水磨](https://github.com/zimingYS/century-journey/milestone/3)   | 0.3.x           | 首次内部试玩，完成引水、磨粮、灌溉与枯水调试                 |
| M3 · 技术预览                                                              | 0.4.x           | 在另一台机器上复现场景，加载资源包、数据包和模组示例         |
| M4 · 合作测试                                                              | 0.5.x           | 自托管服务器，验证多人同步、断线恢复与行为模组               |
| M5 · 四季生存                                                              | 0.6.0–0.8.0     | 从自由开局到越冬，经历战斗、遗物回收、车船运输与机械生产     |
| 正式版                                                                     | 0.9.0–1.0.0     | 整合原始时代至中世纪内容，验证长期世界、存档迁移和模组兼容性 |

正式版之后计划逐步引入动态聚落、蒸汽机、工厂与铁路。电气控制、数模电路、飞行和潜航将按玩法价值与性能预算分别评估。

## 开始开发

安装 [Git](https://git-scm.com/) 和 [rustup](https://rustup.rs/)。进入仓库后，rustup 会按 [rust-toolchain.toml](rust-toolchain.toml) 选择工具链。

```sh
git clone https://github.com/zimingYS/century-journey.git
cd century-journey
cargo check --workspace --locked
cargo test --workspace --locked
```

**运行入口**　以下两条命令可分别执行。当前程序打印 `Hello, world!` 后退出，尚未打开图形窗口或监听网络端口。

```sh
cargo run -p journey-client
cargo run -p journey-server
```

**提交前检查**　使用 PowerShell 7 运行与 [GitHub Actions](.github/workflows/ci.yml) 相同的[检查脚本](tools/check.ps1)。

```sh
pwsh -NoProfile -File ./tools/check.ps1
```

<details>
<summary><strong>第一项任务 · 在世界接缝上建一面墙</strong></summary>

计划在 `crates/world/src/coords.rs` 和 `grid.rs` 中实现坐标规则与地址转换。在试验图中固定 `Y = 0`、`Z = 8`，从 `X = 1022` 向东放置一面长 5 米、高 1 米、厚 0.25 米的墙。

| 检查项   | 预期结果                                                             |
|----------|----------------------------------------------------------------------|
| 坐标环绕 | 连续位置 `1022, 1023, 1024, 1025, 1026` 保存为 `1022, 1023, 0, 1, 2` |
| 构件身份 | 从 `X = 1023` 和 `X = 0` 选墙，得到同一构件编号                      |
| 材料体积 | 完整墙体占用 1.25 立方米，跨页引用不增加用料                         |
| 拆除     | 两侧索引同时清除，任一侧都无法再选中旧墙                             |

待创建 `crates/world/tests/seam.rs` 后，可用 `cargo test -p journey-world --test seam` 单独运行接缝测试。当前尚无该测试目标，输出 `0 tests` 表示没有执行验收用例。更多边界条件和恢复场景见 [M0 实施清单](docs/m0.md)。

</details>

## 工作区结构

项目采用单仓库和虚拟 [Cargo 工作区](Cargo.toml)。两个程序入口计划共用一套世界规则，下图为目标依赖关系。

```mermaid
flowchart LR
    client["客户端"] --> host["Host · 世界会话"]
    server["独立服务器"] --> host
    host --> sim["Sim · 游戏规则"] --> world["World · 空间与几何"]
    classDef entry fill:#e1effb,stroke:#5182aa,color:#153e61
    classDef session fill:#fbedd7,stroke:#bd8741,color:#674414
    classDef core fill:#e6f2dd,stroke:#70975a,color:#284721
    class client,server entry
    class host session
    class sim,world core
```

**同一个世界只有一个写入者。** 凿开渠壁时，客户端提交请求，Sim 检查权限和用料，World 计算几何变化，Host 统一保存结果。重发同一次请求不能再次扣料。详见[架构决策 0001](docs/decisions/0001-world-ownership.md)。

<details>
<summary><strong>查看五个 Rust 包的职责与目录</strong></summary>

| 包               | 路径                          | 规划职责                                               |
|------------------|-------------------------------|--------------------------------------------------------|
| `journey-client` | [apps/client](apps/client/)   | 输入、选取、预览、渲染和界面，M1 计划接入 Bevy         |
| `journey-server` | [apps/server](apps/server/)   | 无窗口启动、连接、身份和服务器管理                     |
| `journey-host`   | [crates/host](crates/host/)   | 会话、内容装载、世界推进与存档恢复                     |
| `journey-sim`    | [crates/sim](crates/sim/)     | 施工权限与材料结算，后续承载水文、生态、机械和生存规则 |
| `journey-world`  | [crates/world](crates/world/) | 坐标、区块、材料页、构件与几何查询                     |

另计划用 `content/base/` 保存原版内容定义，用 `scenarios/` 保存可复现场景的初始条件和操作顺序。

</details>

## 参与开发

项目目前由个人主导。反馈问题时，请写明版本、世界尺寸、初始条件、操作顺序、预期结果与实际结果。涉及存档时，请提供可公开的最小复现场景，私人存档和日志保留在本地。

[贡献指南](CONTRIBUTING.md)　·　[提交问题](https://github.com/zimingYS/century-journey/issues/new/choose)　·　[私密报告安全问题](SECURITY.md)

代码、文档与美术资源的许可证尚未确定。
