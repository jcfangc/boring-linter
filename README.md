# boring-linter

在 Git 仓库里运行 `boring check`，检查 Rust、Python 和 PostgreSQL 源码。已有项目可以先检查本次改动，提交前再核对暂存区。

## 安装

Linux x86-64（glibc）和 Apple Silicon macOS 可以用下面的命令安装或更新。脚本会校验下载包，默认安装到 `~/.local/bin`。

```bash
installer=$(curl -fsSL https://raw.githubusercontent.com/jcfangc/boring-linter/main/scripts/install.sh) && bash -c "$installer"
```

Windows x64 使用 PowerShell 7.3+，在本仓根目录运行 `pwsh -File scripts/install.ps1`。也可以直接下载 [GitHub Release](https://github.com/jcfangc/boring-linter/releases/latest)。

确认安装目录已加入 `PATH`，运行 `boring --version` 验证安装。若已有同名命令，请使用完整命令 `boring-linter`。

## 日常检查

在要检查的 Git 仓库中运行。下表里的路径可以换成自己的文件。

| 场景 | 命令 |
| --- | --- |
| 检查整个工作树 | `boring check` |
| 只看本次改动 | `boring check --patch-only` |
| 提交前检查暂存区 | `boring check --staged` |
| 只看已暂存的改动行 | `boring check --staged --patch-only` |
| 指定文件 | `boring check src/main.rs scripts/build.py` |
| 只查 Python 类型忽略和文件长度 | `boring check --rule 109,110` |
| 在 CI 中输出 JSON | `boring check --format json` |

`--patch-only` 与 `HEAD` 比较，每段改动上下各多看一行。新文件先用 `git add` 登记。全仓规则需要另跑 `boring check`。

退出码 **0** 表示通过，**1** 表示有待处理的诊断，**2** 表示检查执行失败。JSON 诊断写到标准输出，执行错误写到标准错误。

## 查看规则和豁免

```sh
boring rules
boring exempt list --file src/main.rs
boring exempt explain 110 --file src/main.rs
boring check --rule 110 src/main.rs
```

规则 110 按有效代码行计数。空行、纯注释和 Python docstring 跳过。超过 400 行提示复核，超过 500 行建议拆分。保留长文件时，在第一行代码前写理由。

```rust
//! theme: protocol
//! 按协议顺序集中声明操作码，方便逐项核对。

// boring:reason[110] 拆分会打断操作码与协议字段的顺序对应。
use std::io;
```

只接受一处 Python 类型忽略时，在对应代码正上方写同缩进的 `# boring:reason[109] 具体理由`。如果理由适用于整个文件，可以记录文件级豁免。

```sh
boring exempt 109 --file scripts/build.py --reason '此适配器依赖的外部类型存根缺少运行时已验证的方法'
git add boring.lock
boring check --staged --rule 109
```

范围豁免写入 `boring.lock`，可选 `--file`、`--directory` 或 `--repository`，以规则支持的范围为准。出现 `STALE` 时先[复核变更和指纹](REFERENCE.md#过期豁免与重新确认)。

## 其他入口

- **项目配置**　用仓库根目录的 [`boring-linter.json`](REFERENCE.md#跳过目录) 跳过样例目录。用 `boring check --config config.json` 临时指定配置。
- **SQLx 项目**　用 `boring check --rule 97` 查看测试环境要求。需要补齐标准文件时运行 [`boring init`](REFERENCE.md#初始化标准测试环境)。
- **专项检查**　`boring --help` 列出所有命令，`boring check --help` 列出检查选项。
- **本仓开发**　配置好开发环境后，运行 `python3 scripts/main.py check`。提交和推送共用这个脚本的 `pre-commit` 和 `pre-push` 入口。[本地回归、Git Hooks 和 CI](REFERENCE.md#本地hook-和-ci-验证) · [样例项目](tests/projects/) · [规则参考](REFERENCE.md) · [覆盖台账](AGENTS-COVERAGE.md)
