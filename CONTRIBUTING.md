# 参与《世纪之旅》开发

## 提交一个改动

1. 没有写入权限时，先 Fork 仓库，在自己的副本中同步上游 `main`。从最新的 `main` 建立短期分支，例如 `git switch -c fix/seam-selection`。一个分支解决一个能验证的问题。
2. 需要跟踪的工作用 [开发任务或缺陷表单](https://github.com/zimingYS/century-journey/issues/new/choose) 记录。用 `area: world` 等标签标出模块，并根据 [开发路线](README.md#开发路线) 选择里程碑。
3. 在仓库根目录运行下面的检查。依赖清单有变化时，先运行 `cargo check --workspace`，检查并一起提交 `Cargo.lock` 的必要改动。
4. 推送分支并向 `main` 提交 PR。标题如 `fix(world): 修复跨接缝选取`，合并后标题会成为提交摘要。描述里给出复现步骤、实际结果和未验证范围。
5. 外部贡献者提交的工作流需由维护者批准运行。维护者先核对工作流、构建脚本与依赖变更。合并前将分支更新到最新的 `main`，解决所有审查讨论，等待 **Workspace checks (Linux)** 通过，再使用 **Squash and merge**。回退时用新的 PR 撤销原提交。

## 本地检查

安装 rustup 和 PowerShell 7。项目通过 [rust-toolchain.toml](rust-toolchain.toml) 指定编译器、rustfmt 与 Clippy。Windows、Linux 和 macOS 都从仓库根目录执行同一条命令。

```sh
pwsh -NoProfile -File ./tools/check.ps1
```

脚本检查格式、Clippy、整个工作区的测试、服务端图形依赖，并分别构建两端。格式失败时运行 `cargo fmt --all` 并检查差异。测试输出为 `0 tests` 时没有执行对应场景。当前的 [M0 清单](docs/m0.md) 列出尚待实现的验收用例。

## 本机防误推

GitHub 的 [Protect main 规则](https://github.com/zimingYS/century-journey/rules/30684731) 要求通过 PR 更新 `main`，禁止强制推送和删除分支。当前无需第二位维护者批准合并。可在本机选择启用仓库内的 [pre-push 钩子](tools/git-hooks/pre-push)，它会拒绝向远端 `main` 直接推送、强推和删除分支。启用前检查现有钩子，已有自定义钩子时请手动整合。

```sh
git config --get core.hooksPath
git config --local core.hooksPath tools/git-hooks
```

仅在当前克隆生效，无法拦截网页操作或其他克隆。若此前未配置自定义目录，可用 `git config --local --unset core.hooksPath` 恢复默认路径。

## 变更边界

- 涉及建造与存档时，对照 [世界写入权决策](docs/decisions/0001-world-ownership.md) 写出失败、重复提交、恢复后的预期状态。
- 工作流使用最小权限。外部 Action 固定到完整提交号并附版本注释。检查 Dependabot 的变更和 CI 结果后再合并。
- 日志、截图与复现场景先脱敏。密钥、私人存档和未经授权的资源留在本机。安全问题请按[安全报告指南](SECURITY.md)私下提交。
