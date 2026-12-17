# NodeFlow Process Plugin | NodeFlow 进程插件

Independent reference package for the existing process nodes. / 现有进程节点的独立参考包。
Requires NodeFlow 2.1.5 with its host-provided **process** capability. This package does not replace that capability. / 需要 NodeFlow 2.1.5 和宿主提供的 **process** 能力，本包不替换能力库。

## Build and package / 构建与打包

Requires Rust and Python 3.9+. The build uses the standalone private SDK at commit `c3f56a5f1f071cd8004afd6a361a4ff50dcec8cc`. Only read access to [nodeflow-plugin-sdk](https://github.com/SuZhouGoldenKey/nodeflow-plugin-sdk) is needed; Cargo has no dependency on the NodeFlow application repository. Set `CARGO_NET_GIT_FETCH_WITH_CLI=true` to use your own Git credentials. / 编译只需要独立 SDK 仓库的只读权限，不需要 NodeFlow 主仓库权限或同级源码目录。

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

The manual **Standalone plugin build and package** workflow compiles, tests and packages on Windows and macOS; it publishes nothing. Configure `NODEFLOW_SDK_READ_TOKEN` with read-only Contents access to **nodeflow-plugin-sdk**, not the NodeFlow application repository. This CI does not build or download the host.

Local integration is a separate check using a compatible CLI and the host's prebuilt libraries:

```sh
python3 -B scripts/verify.py --cli <path-to-node-flow-cli> --host-plugins <path-to-host-plugins> --zip <path-to-plugin-zip>
```

手动 CI 在 Windows 和 macOS 构建、测试和打包，不发布，也不下载主仓库。它只需要读取独立 SDK。用本机已安装或已构建的兼容 CLI 和宿主插件运行上述冒烟脚本，可检查加载、能力拒绝和中英文示例；原生桌面帮助仍需单独验收。

Internal builds serve the organization with authorized SDK access. Confirm redistribution and SDK access before making the repository or binary package public.
