# NodeFlow Process Plugin | NodeFlow 进程插件

Independent reference package for the existing process nodes. / 现有进程节点的独立参考包。
Requires NodeFlow 2.1.5 with its host-provided **process** capability. This package does not replace that capability. / 需要 NodeFlow 2.1.5 和宿主提供的 **process** 能力，本包不替换能力库。

## Build and package / 构建与打包

Requires Rust and Python 3.9+. The SDK dependencies are pinned to NodeFlow commit `e938f012ade6c6806680b35268a53a316ecb5310`. The SDK source repository is private; an account with read access is required. Cargo uses the available Git credentials if `CARGO_NET_GIT_FETCH_WITH_CLI=true` is set. No sibling NodeFlow checkout is required. / SDK 依赖锁定在指定提交，需要对主仓库有只读权限；不依赖同级源码目录。

```sh
cargo test --workspace --locked
cargo build --locked --profile plugin -p nodes-process-plugin
python3 scripts/package.py
```

On Windows, use `python scripts/package.py` if `python3` is not available. Do not store credentials in Cargo configuration, this repository, or the package.

## Install in an isolated directory / 在隔离目录中安装

1. Copy a compatible NodeFlow plugin directory to a scratch directory. Remove **only from the copy** the original `nodes_process_plugin` library and `plugin-help/builtin.process` directory. Keep the `process_capability` and `nodes_values_plugin` libraries.
2. Extract the package built for the host OS and architecture into the copied plugins directory. Keep the library and `plugin-help/` at its root. Do not load two libraries that export `builtin.process`.
3. Launch NodeFlow with `NODEFLOW_PLUGIN_DIR` set to the absolute path of this copy. In the CLI you can also specify `--plugins <directory>` and allow the `process` capability. The original app and plugin directory remain unchanged.
4. In **Help → Documentation / Examples**, look for the process guide and **Read a demo environment variable**. The workflow uses only the base values plugin and reads a non-secret variable, with an offline fallback. It does not execute a program. The CLI smoke test can run against the copied host files; native Help should be checked separately.

复制宿主插件目录，在副本中用本包替换原进程节点库及其帮助目录，保留宿主的进程能力库和基础数据插件。启动前设置 `NODEFLOW_PLUGIN_DIR` 为副本的绝对路径，不改原安装。进入 **帮助 → 文档／示例** 查看中英文内容。

## CI verification / 双平台验收

The manual **Standalone plugin smoke test** workflow checks the package with a real CLI host on Windows and macOS. It publishes nothing. To enable it, configure `NODEFLOW_SDK_READ_TOKEN` with read-only Contents access to the private NodeFlow source repository. Do not use a token with write permission. CI checks plugin presence, capability denial, and both localized workflow variants; native desktop Help remains a separate UI check.

该手动工作流不会发布。配置只能读取主仓库 Contents 的 `NODEFLOW_SDK_READ_TOKEN` 后，可分别在 Windows 和 macOS 验证加载、拒绝权限和两个语言版本的示例。桌面帮助界面单独验收。

Internal builds serve the organization with authorized SDK access. Confirm redistribution and SDK access before making the repository or binary package public.
