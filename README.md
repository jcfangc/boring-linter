# boring-linter

将 [AGENTS.md](https://github.com/jcfangc/agents-md/blob/main/AGENTS.md) 中可判定的条款变成可在本地和 CI 运行的 Rust CLI 检查。V0 对应上游 blob `40b9136c9ee7d967c87096faecf4301265e5280f`。规则覆盖和仍需人工判断的内容见 [ROADMAP.md](ROADMAP.md)。

```sh
boring-linter --version
boring-linter check --format json
boring-linter check src/main.rs src/lib.rs
boring-linter check --config boring-linter.json --format json
boring-linter check src/generated.rs --exempt LENGTH --reason '拆分会破坏生成表的可读性'
boring-linter check-commit /path/to/message.txt --format json
boring-linter check-rust-analyzer .vscode/settings.json --format json
```

JSON 配置示例。文件路径相对于配置所在目录，命令行路径相对于当前目录。两者可合用，指定时只从 Git 发现的源码中筛选这些文件，按路径排序和去重。未指定时，检查当前 Git 工作树中已跟踪及未跟踪但未被 Git 忽略的普通 .rs 和 .py 文件。被忽略的未跟踪文件、符号链接、.git 元数据和其他后缀不扫描。只有纳入检查的文件才要求 UTF-8，UTF-8 BOM 不计入内容。不合法的源码编码或诊断路径返回退出码 2，stdout 不输出诊断。

```json
{"files":["src/main.rs","src/lib.rs"]}
```

`LENGTH` 在 401–500 行提示复核单一职责，501 行起默认建议按职责拆分。LF、CRLF 和 CR 都算作换行，CRLF 只算一次。末行没有换行时仍计入。例外理由至少包含一个可见的 Unicode 字母或数字。一次调用的例外适用于该次检查的所有文件，诊断仍显示触发原因、建议和例外理由。若只想豁免一个文件，请单独检查该文件。

退出码为 0 时没有待复核诊断（可能有已豁免诊断），1 表示有待复核诊断，2 表示参数、配置或 I/O 失败。JSON 模式将诊断数组写到 stdout，执行错误写到 stderr。人读诊断转义路径中的控制字符，保证每条诊断只占一行。人读结果末尾附仓库和反馈链接，支持颜色的终端用浅灰色，重定向或设置 `NO_COLOR` 时使用纯文本。JSON 不带页脚。

开发及构建使用 `cargo test --locked` 和 `cargo build --release --locked`。将 `target/release/boring-linter` 分发到匹配的平台即可运行，源码扫描需要 Git，不需要 Rust 或 Python 工具链。

V0 编码和扫描范围按 [issue #2 的决定](https://github.com/jcfangc/boring-linter/issues/2#issuecomment-7620974341) 执行。跨语言规则归入 general，特定语言规则分别归入 rust 或 python。当前只校验字节是否为有效 UTF-8，不推断其原始编码。例如，无 BOM 的其他编码也可能恰好形成有效 UTF-8 字节。

`check-commit` 用 `COMMIT_BODY` 检查显式传入的 UTF-8 提交消息（已清理，不含编辑器模板注释）。第一行是标题，正文按顺序包含 `Abstraction`、`Algorithm`、`Organization` 和 `Invariant`。每节可以写成 `Algorithm: Unchanged` 或从 `## Algorithm` 开始在后续行写内容。围栏代码中的标签不算章节，末尾独立的常见 Git trailer 块不算正文。检查验证顺序、正文非空和标记的独占使用。冒号后仅有 `Unchanged` 或在行首独占一行时，整个维度只能使用该标记。引用示例请显式写 `>`，代码示例可用缩进或围栏。证据真实性由审查员判断。

`review-snapshot` 以只读方式输出当前暂存差异的 JSON 记录。记录含基准提交和 Git 原始差异的对象哈希，覆盖 Git 路径、文件模式和对象 ID，包括非源码文件。把记录保存在暂存区之外。审查员在查看 `git diff --cached` 前后可复核同一记录，提交后再核对真正写入的提交。

```sh
record=$(mktemp)
boring-linter review-snapshot > "$record"
boring-linter review-snapshot --verify "$record"
# 提交后
boring-linter review-snapshot --verify "$record" --commit HEAD
```

匹配返回 0，内容不符返回 1，读取失败或无效记录返回 2。命令尊重 `GIT_INDEX_FILE`，支持初始提交与普通单父提交。合并提交另行审查。把审查结论、审查员身份和范围记录在审查单元里。

`check-review-record RECORD.json [--commit REF]` 对照最后一次审查的快照，并检查四个字段：

- `intent_and_scope` 与 `completion` 为非空文字，分别记录预期范围和实际结果。
- `evidence` 为非空文字数组，记录可核对的命令、diff 或产物。
- `review` 按时间记录审查轮次。每轮填 `reviewer`、`model`、`reasoning_effort`、`snapshot`（直接嵌入 `review-snapshot` 输出的对象）及 `verdict`（`PASS` 或 `BLOCK`）。
- 每个 `BLOCK` 轮次在 `findings` 里列出带 `id` 和 `detail` 的发现，`id` 在整个记录中唯一。下一轮在 `resolutions` 为每个发现记录同一 `id`、`fix`、`rationale` 和 `regression`。自动回归填写 `{"kind":"automated","before":"…","after":"…"}`，无法自动化时填写 `{"kind":"manual","reason":"…"}`。

提交前可核对当前索引，提交后用 `--commit HEAD` 核对真实提交。最后一轮 `PASS` 且快照匹配时返回 0，`BLOCK` 或快照不符返回 1，记录格式无效或 Git 读取失败返回 2。审查员身份、会话配置和证据真实性需要外部依据。

`check-db db.json --format json` 只检查清单显式声明的 Rust 数据库操作。清单中的路径相对于 Git 工作树根，`source_root` 和 `test_root` 可省略，默认为 `src` 和 `tests`。

```json
{
  "operations": [
    {
      "path": "src/databases/mutation/accounts__audit__entries/save.rs",
      "kind": "mutation",
      "relations": ["audit__entries", "accounts"],
      "static_sql": "src/databases/mutation/accounts__audit__entries/save.sql"
    }
  ]
}
```

`DB_PATH` 根据声明的种类和关系名检查路径。关系名去重、按字典序排序后再用双下划线连接，关系名本身可以包含双下划线。路径合规时，`DB_TEST` 检查 `tests/databases/mutation/accounts__audit__entries/save.rs` 这样的镜像文件是否在 Git 源码范围内。此命令只看路径，不读取源码，不从 SQL 推断读写集合，也不证明 Cargo 运行了镜像测试。

只有明确声明了外部静态 SQL，`DB_SQL` 才检查它是否是工作树内与实现同目录、同文件名的普通 `.sql` 文件。这是存在性检查，实际存在但被 Git 忽略的文件也可以满足它。不检查 SQL 内容，也不把 `.sql` 纳入默认源码扫描。

`check-rust-analyzer` 只核对显式传入的 VS Code 设置文件。它接受 JSONC 注释和尾逗号，拒绝重复键，并对照上游规定的值及类型检查 Rust Analyzer、`[rust]` 和监听排除项。无关设置可以保留。它不会读取用户级或更高优先级的设置，也不判断 VS Code 实际生效的配置。

## 安装和发布

Linux x86-64（glibc）用户登录有仓库访问权限的 GitHub CLI 后，可用一行命令安装最新版。

```bash
installer=$(printf 'Authorization: Bearer %s\n' "$(gh auth token)" | curl -fsSL -H @- -H 'Accept: application/vnd.github.raw+json' 'https://api.github.com/repos/jcfangc/boring-linter/contents/scripts/install.sh?ref=main') && bash -c "$installer"
```

脚本校验发布包并安装到 `~/.local/bin/boring-linter`。可通过
`BORING_LINTER_VERSION=v0.1.1` 指定版本，通过 `BORING_LINTER_INSTALL_DIR`
指定安装目录。进入要检查的 Git 工作树后运行 `~/.local/bin/boring-linter check`。
手动安装时，从 [GitHub Releases](https://github.com/jcfangc/boring-linter/releases)
下载压缩包和 SHA256SUMS，再运行 `sha256sum --check SHA256SUMS`。

PR 只执行验证，不发布。合入 main 后，流水线从 Cargo.toml 读取版本，
用 Git tag 将该版本固定到首次发布的提交。GitHub Release 已发布则不覆盖资产。
若发布中途失败，后续流水线仍用版本 tag 已固定的源提交续传。需要发布新内容时提升 Cargo 版本。

发布前从草稿下载资产，核对 SHA-256 和版本，再用下载的二进制运行集成测试及原生 Python 工具回归。正式发布后，
再从 Release 下载并重跑集成测试，然后用固定版本安装并运行原生工具回归。已发布版本的重跑只做交付验收。

### GitHub Actions 发布依赖

`check-github-release-needs WORKFLOW --release-job JOB --requires JOB` 检查指定发布 job
的直接或传递 `needs` 依赖。每个必要验证 job 都可用一次 `--requires` 指定。也可以用可重复的
`--requires-step JOB:STEP` 要求对应 job 中有唯一的 step ID，并要求发布 job 依赖该 job。job 和 step ID 均按 GitHub 的规则不区分大小写，大小写变体造成的重复会报告。显式 `if: false` 会报错，依赖上下文的条件会提示审查。无显式条件、`true` 和 `success()` 使用正常的成功路径。
检查缺失路径，也会拒绝循环或引用不存在 job 的依赖图。必要 job 或其步骤允许失败，
或者发布 job 及其必要验证路径上的中间 job 条件包含 `always()`、`failure()` 或 `cancelled()` 调用时，
会给出 `GITHUB_RELEASE_FAILURE_POLICY` 复核提示。检查跳过引号中的文字，不对表达式求值。
表达式是否另有成功验证、实际验证结果和分支保护仍需独立证据。


### 核对 GitHub Actions 的运行结果

先取一次明确的运行尝试的全部 jobs 页，再给出预期运行 ID、提交和必要检查。例如：

```sh
gh api --paginate --slurp "repos/$repo/actions/runs/$run/attempts/$attempt/jobs?per_page=100" > jobs.json
boring-linter check-github-run jobs.json --run-id "$run" --head-sha "$sha" \
  --requires "validate" --requires-step "validate" "Run repository checks"
```

`--requires` 和 `--requires-step JOB STEP` 可重复。两者使用 GitHub API 返回的完整显示名称。必要 job 和步骤必须各有唯一匹配，状态为 `completed` 且结论为 `success`。缺失、重复或跳过会报 `GITHUB_RUN_RESULT` 并退出 1；分页不全、混入其他运行或提交、格式无效时退出 2。若响应含 `run_attempt`，各 job 必须来自同一次尝试。用 `--run-attempt N` 时，每个 job 都必须显式报告该编号。采集方负责从指定 attempt 获取可信响应。用 `check-github-release-needs` 另核对工作流声明中的失败容忍。

### 检查暂存源码

`boring-linter check --staged [FILES]...` 检查本次提交涉及的普通 Rust/Python 文件，
从 Git 索引读取新增、修改和类型变更后的 blob。默认的 `check` 仍读取工作树。
文件选择和 `--config` 可以进一步缩小暂存范围；删除、符号链接和仅标记为意图添加的文件不参与检查。
重命名按删除旧路径、添加新路径处理。检查使用当前的 Git 索引，包括 `GIT_INDEX_FILE` 指定的替代索引，
不会改写它。

### 已应用迁移的历史

`check-migrations --baseline <tag-or-commit> --directory migrations` 核对指定目录的直接 `.sql` 文件。
基线应指向所选环境已应用的迁移。检查 Git 暂存区，并逐字节比较工作树文件和基线 blob。换行变化也视为改写，Git 的索引忽略标记无法跳过该比较。已应用文件被改写、删除或改名时报告
`MIGRATION_IMMUTABLE`。可加 `--sqlx-order`，检查纳入 Git 范围的新文件的数字版本是否晚于基线最大版本。对同一版本，若暂存的常规文件或工作树中 SQLx 会读取的文件包含多个同方向迁移，会报告 `SQLX_MIGRATION_VERSION_COLLISION`。一个版本可以包含一个应用文件和一个回退文件。
迁移能否重建数据库、能否从历史版本升级，需由真实迁移测试验证。

### Rust 单领域布局

`check-rust-single-domain [Cargo.toml]` 用于显式选定单领域 Cargo 包。检查通过
Cargo 元数据定位实际使用的 `src/lib.rs` 和 `src/main.rs`，对直接声明的
`domain_*` 模块给出复核提示。是否构成有意义的领域边界由审查确定。自定义入口不在这条布局检查的范围内。

### Rust 工作区职责

`check-rust-workspace-roles [Cargo.toml] --common PACKAGE --backend PACKAGE --cli PACKAGE`
用 Cargo 元数据按包名标注通用代码、语言后端和 CLI。每个角色可重复指定。
如果通用包直接依赖后端或 CLI，或后端直接依赖 CLI，会给出复核提示。
检查只看所选工作区成员之间声明的普通路径依赖，包括重命名依赖。

### Rust 性质测试依赖

`check-rust-property-tests [Cargo.toml]` 用于显式选定有性质测试的 Cargo 包。
检查通过 `cargo metadata --no-deps` 核对普通依赖或开发依赖的包名是否为
`proptest`，支持重命名和工作区继承。虚拟工作区应传入具体成员的 manifest。
通过只证明依赖已声明。特定 feature 或目标下的实际可用性、用例调用和覆盖仍需测试验证。

`check-rust-single-domain` 和 `check-rust-property-tests` 都用 Cargo 定位所选包。以符号链接提供成员目录或 manifest 时，按 Cargo 确定的工作区位置读取配置和入口。

### SQLx 离线元数据

在使用 SQLx 编译期查询的项目里运行 `check-sqlx-metadata [Cargo.toml]`。它用 Cargo 定位 workspace 根，
并核对根目录下 `.sqlx/query-*.json` 是否为普通文件、是否已进入 Git 索引。通过显式调用声明适用范围。
需要验证元数据和当前查询是否一致时，由项目先用当前迁移构造临时数据库，再设置
`BORING_LINTER_SQLX_TEST_DATABASE_URL` 并加 `--prepare-check`。检查委托给
`cargo sqlx prepare --check --workspace --no-dotenv -- --all-targets`，需要兼容项目版本的 SQLx CLI。
`--features`、`--all-features` 和 `--no-default-features` 可传入不同受支持的配置。
有结构问题时先返回规则诊断，原生命令失败时返回 2。

SQLite 项目可以运行 `check-sqlx-metadata --prepare-sqlite-from migrations`。迁移目录相对于调用目录。
命令用支持 SQLite 的 SQLx CLI 创建全新的临时库、应用迁移，再用同一份库运行 `prepare --check`。
此模式使用自己的数据库 URL，并覆盖 Cargo 中会替换测试连接的 `[env]` 设置。Cargo 无法合并的字段类型冲突会报错。临时库和独立构建目录在退出时清理。Unix 上若临时路径含 `%`，构建目录使用 `/tmp`，避免链接器误解路径。它验证空库重建与元数据一致性。历史升级、业务不变量和其他数据库的行为仍需要运行相应项目测试。

`--offline-check` 可单独验证 Cargo workspace 的 SQLx 离线编译。它启用 `SQLX_OFFLINE=true`，
清除继承的 `DATABASE_URL`，在独立临时构建目录运行 `cargo check --locked --workspace --all-targets`，
并在检查结束后清理目录。它接受同样的 feature 选择。Cargo 仍可能需要下载未缓存的依赖。

`check-sqlx-queries [FILES]...` 对 Rust 源码中直接写出的 `sqlx::query`、
`sqlx::query_as` 和 `sqlx::query_scalar` 调用进行复核。如果 SQL 参数为字符串
字面量，就提示确认能否改用编译期查询宏。检查不解析导入别名，也不判断动态 SQL
的参数绑定、安全约束或业务理由。

### Rust 类型归属文件

`check-rust-layout [FILES]...` 检查采用 `type_*.rs` 命名约定的 Rust 源码。文件中应有顶层
PascalCase 类型定义，转成 snake_case 后与文件名后缀一致。例如，`HTTPClient` 对应
`type_http_client.rs`。顶层宏调用可能生成归属类型，这类文件缺少可见定义时保留为未知。
此检查的输入角色由文件名前缀声明，普通模块不参与判断。

同一检查还核对归属文件中的直接 `#[cfg(test)] mod tests_for_…` 声明。比如
`type_cart.rs` 中声明的 `tests_for_save` 应放在 `type_cart/tests_for_save.rs`。直接标有 `#[cfg(test)]` 的内联模块如果定义了原生
`#[test]` 函数，也会提示移入独立的 `tests_for_<behavior>.rs` 文件。
同样，归属文件中无条件声明的 `impls_for_totals` 应放在
`type_cart/impls_for_totals.rs`。无条件声明的外部附属类型模块 `types_for_cart`
可放在 `type_cart/types_for_cart.rs` 或 `type_cart/types_for_cart/mod.rs`。
使用 `#[path]`、`cfg_attr` 或更复杂条件的声明留给 Cargo。

### Python 类型忽略指令

默认 `check` 在同一 Git 工作树范围中检查 Python 类型忽略指令；`check-python-types [FILES]...` 可单独运行该规则。检查根据 Python 词法识别
`# type: ignore` 和 `# pyright: ignore`，包括带诊断代码列表的指令。字符串中的示例和
`# type: int` 等类型注释可以保留。发现指令时报告 `PYTHON_TYPE_IGNORE` 并退出 1，
遇到读取、编码或词法错误时退出 2。传入 `--ruff <可执行文件>` 会复用 Ruff
的 `ANN401` 检查，对函数参数和返回标注中的显式 `Any` 输出 `PYTHON_ANY_TYPE`
复核提示。类型别名、运行期数据验证和收窄仍需额外证据。

### Python 测试发现

`check-python-tests --project <目录> [测试路径或节点 ID]...` 在选定项目执行
`python3 -m pytest --collect-only`。用 `--python` 指定测试环境的解释器。
pytest 完成收集但没有测试时报告 `PYTEST_COLLECTION` 并退出 1。没有取得收集完成的证据时退出 2，即使 pytest 自身退出为 0。收集会加载项目配置、插件及测试模块。
加 `--require-hypothesis` 时，显式指定的范围应只包含性质测试。检查用 Hypothesis 的
`is_hypothesis_test()` 识别收集到的测试对象，支持 `@given` 和 stateful TestCase。
这条检查验证测试发现和框架使用，测试通过及覆盖范围需要执行证据。

### Python 工程脚本

`check-python-scripts FILE.py [FILES.py]...` 调用 Ruff 核对指定工程脚本的格式、参数和返回值标注。格式使用项目的 Ruff 配置和 `format --check`，不会写回文件。CI 使用支持 JSON 格式诊断的 Ruff 0.17.7。
可用 `--ruff` 指定工具路径。缺少 `check` 参数的 `subprocess.run` 调用会报告 `PYTHON_SCRIPT_SUBPROCESS_CHECK`。Ruff 核对的是参数是否存在，显式参数能否传播命令失败仍需审查。Ruff 识别到脱离上下文管理器打开的文件时会报告 `PYTHON_SCRIPT_RESOURCE_CONTEXT`。这些质量检查使用固定规则，不读取项目级忽略配置或
`noqa`。语法错误会中止检查。传入 `--pyright <可执行文件>` 可同时运行 Pyright，按当前项目的配置报告类型错误。该配置的严格程度、导入环境和抑制设置由项目管理。

### 逻辑嵌套

`check-nesting [FILES]...` 对 Rust 和 Python 的分支及循环给出 `NESTING_DEPTH` 复核提示。
`--max-depth` 默认为 2。检查在超过门槛的控制结构处报告。Rust 的 `else if` 和 Python 的
`elif` 都与前一条件处于同一层。新函数重新计数。Python 的 `try` 和 `with` 保持当前深度，
Python 表达式和 Rust 宏展开由当前语法检查范围留给人工审查。

### Rust 和 Python 具名结果

`check-rust-results [FILES]...` 对 Rust 函数、固有方法和源码中声明的 trait 方法直接写出的多元素元组返回值给出复核提示。
检查也识别源码里写成 `Result<元组, E>` 的成功值，支持 `std::result::Result` 和
`core::result::Result`。复核聚焦成功载荷，trait 签名在声明处报告。实现中另行声明的函数和 trait 仍参与检查。
裸写的 `Result` 按语法识别，类型别名和宏不展开。返回项是否构成应具名的业务结果由审查判断。

`check-python-results [FILES]...` 复核 Python 模块顶层函数及类体直接声明的同步和异步方法写出的
`tuple[T1, T2]` 和 `typing.Tuple[T1, T2]` 返回标注。变长或解包的元组不触发检查。
检查按显式类型写法取证。字符串标注、别名、推断类型和方法体里的局部函数留给审查。

### Rust 和 Python 字符串分派

`check-rust-strings [FILES]...` 和 `check-python-strings [FILES]...` 分别复核
两种语言的 `match` 中无守卫的字符串字面量分支。
同一 `match` 中按解码后的值去重，默认至少 3 个不同值时提示，可用 `--min-values`
调整。外部协议边界和业务枚举可能采用相同写法，是否需要具名类型由审查判断。

### Rust 类型擦除复核

`check-rust-types [FILES]...` 对类型表达式或 trait bound 中显式写出的 `std::any::Any`
和 `core::any::Any` 给出 `RUST_ANY_TYPE` 复核提示。检查不解析重导出、类型别名
或宏展开。是否处于类型擦除边界、值是否在使用前得到验证和收窄，由审查判断。


### Rust 文档 lint

`boring-linter check-rust-docs [Cargo.toml]` 要求在 Cargo manifest 里显式启用 Rust 原生的 `missing_docs`。在 `[lints.rust]` 中设为 `warn`、`deny` 或 `forbid`，或通过 `[lints] workspace = true` 继承工作区中同样的设置。工作区根 manifest 检查全部成员，成员 manifest 检查该成员。配置缺失、设为 `allow` 或使用 Cargo 已弃用的 `missing-docs` 拼写时，报告 `RUST_MISSING_DOCS` 并退出 1。`warnings = "allow"` 会压掉 `missing_docs = "warn"`，这种组合也会报错。用 `cargo check` 查看编译器报告的缺失文档；源文件中的 lint 属性仍由编译器处理。

### 意图注释

`check-intent-comments` 为 Git 工作树中的 Rust 和 Python 文件提示值得复核的意图注释。它从语法树定位候选语句和声明，诊断给出行号。是否构成独立逻辑块、注释是否说明意图，由人判断。

- `--boundary blank-line,brace,indentation,keyword` 是默认信号列表，可以只选其中几项。空行需在两条实际语句之间。花括号只适用于 Rust，`--brace-depth` 默认 2，普通函数或方法的主体记为第 1 层。
- `--indent-depth` 默认 2，`--indent-width` 默认 4 个空格，一个 tab 计为一级。Rust 检查相邻语句的等级变化，Python 检查进入更深语句组时的首句。所有深度和宽度参数均为正整数。
- `--rust-comment-keyword` 默认 `struct,enum,trait`，`--python-comment-keyword` 默认 `class`。可独立覆盖，例如 `--boundary keyword --rust-comment-keyword enum --python-comment-keyword class`。Rust 声明上的文档注释，以及 Python 类和函数的 docstring，可以满足对应候选点。Rust 编译器另行检查公开项的文档。


### 本地、Hook 和 CI 验证

从仓库根目录运行下列命令。CI 使用相同的 Python 入口，并将 Rust 工具链固定为 1.92。

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r scripts/check-requirements.txt
.venv/bin/python scripts/check.py
```

如需在推送前检查当前工作树，可在本仓库启用自带 Hook。已有自定义 Hook 时，可在自己的 Hook 中调用同一个 Python 入口。

```sh
git config --local core.hooksPath .githooks
BORING_LINTER_CHECK_PYTHON="$PWD/.venv/bin/python" git push
```

发布验收沿用同一入口，用 `--installed-linter` 指定重新安装的二进制来跑原生 Python 工具回归。
