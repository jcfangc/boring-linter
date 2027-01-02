# boring-linter 规则与工程参考

[命令速查](README.md) · [检查范围](#检查范围) · [安装和发布](#安装和发布) · [回归小项目](#回归小项目) · [本地、Hook 和 CI 验证](#本地hook-和-ci-验证)

boring-linter 是可在本地和 CI 运行的 Rust CLI，用于执行项目已确定的代码与工程规范。现行规则以本仓库经过维护者确认的规则声明、说明和回归用例为准，诊断以可观察的事实为依据。[AGENTS.md](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md) 的原始条款是项目的历史参考。规则开发计划见 [ROADMAP.md](ROADMAP.md)。

## 文件操作安全

保护已有资产优先于代码组织、文件长度和类型风格。一次运行失败时，损失应限制在本次运行创建的工件。知道一个路径、能读取它、发现它为空，都不足以证明有权替换或删除它。程序应把未初始化、持有和已释放区分开，并让写入失败传递到调用者。

以下规则默认参与 Rust 和 Python 的 `boring check`，也可单独复核。

```sh
boring check --rule 98,99,100,101,102,104,105 --format json
```

| 序号 | 触发证据 | 如何消除 |
| --- | --- | --- |
| 98 | Python 的空 `Path()`、空字符串回退和 `or Path.cwd()`。Rust 已知空路径、默认构造或缺省值流入文件操作 | 缺失状态使用 `None` 或 `Option`，取得有效路径之前停止操作 |
| 99 | `shutil.rmtree` 或 `std::fs::remove_dir_all`，包括显式导入别名 | 保留意外内容，交给独立环境回收隔离资源 |
| 100 | 递归删除的 `ignore_errors=True`，可识别的静默异常处理，或 Rust 直接丢弃删除结果 | 让调用者收到失败并停止后续操作 |
| 101 | Rust 的 `File::create`、`fs::write`、链式 `.create(true)` 缺少有效的 `.create_new(true)`，Python 的 `w`、`a` 模式、`Path.write_text/write_bytes` 或 `O_CREAT` 缺少 `O_EXCL` | 新建使用排他创建。追加已有文件用 Rust 的 `.append(true)` 或 Python 的 `os.open(path, os.O_WRONLY \| os.O_APPEND)`，不附带创建标志 |
| 102 | 截断式打开、整文件写入、可能覆盖目标的复制或重命名，如 `Path.write_text`、`os.replace`、`File::create`、`fs::write`、`fs::rename` | 新工件使用排他创建。目标已存在时保留原件，包括零字节文件。需要新版本时分配新名称 |
| 104 | Python 在 `except …: pass` 或 `contextlib.suppress` 中执行已识别的写入、刷新、同步，Rust 用裸语句、`let _ =`、`drop`、`.ok()` 等直接丢弃相关结果 | 显式处理或传播错误，失败后不能宣布发布成功 |
| 105 | 在路径存在性、类型等判断的分支内，或提前退出的守卫之后，对同名路径执行非排他的危险操作 | 使用受信任的持续持有的句柄，或由一次文件系统操作完成前提验证和变更。确有外部约束时说明依据 |

98、99、100、101、102、104 是硬错误，行内理由和锁文件都不能放行。105 是待复核项，默认阻断，可使用紧邻操作的 `boring:reason[105]` 或带理由的范围豁免。对 105 的说明无法消除同一次调用上的其他错误。

完整工作树检查还会提示规则 106。请将禁止直接或间接递归删除的约束写入适用的 AGENTS.md，覆盖手动遍历、子进程和第三方库。保留并报告意外内容，交由独立的隔离环境所有者回收临时资源。核对后运行 `boring exempt 106 --repository --reason "AGENTS.md 已明确禁止直接和间接递归删除，并规定隔离环境的清理责任"`。这只记录仓库级确认，不能豁免 99。

新建文件可以使用 Python 的 [`open(path, "xb")`](https://docs.python.org/3/library/functions.html#open) 或 Rust 的 [`File::create_new(path)?`](https://doc.rust-lang.org/std/fs/struct.File.html#method.create_new)。排他创建只约束此次创建的目标，父目录的可信性和后续访问仍需单独保证。

### 检查边界

两个语言分别通过 RustPython 和 syn 遍历语法树。检查直接调用、显式导入、部分局部绑定和可见的控制流。105 比较语法上的名称和字段投影，不判断 inode 是否相同。动态分派、完整类型、宏展开、跨函数数据流、子进程和运行时授权不在这组检查的证明范围内。同名方法可能误报，间接调用可能漏报。规则通过不代表所有写入均已持久化，或程序已获得操作系统隔离。

[独立回归项目](tests/projects/check_file_operations/) 只作为源码交给检查器，不执行其中的危险调用。测试分别核对各规则的行号、错误等级、导入别名、提前返回、排他创建和跨规则豁免隔离。

### 持续扩充对抗测试

```sh
cargo test --locked --test check_adversarial --test check_file_operations --test check_replacement
```

在 [对抗样例库](tests/projects/check_adversarial/) 新建一个按攻击目的命名的子目录，放入 Rust 或 Python 源码和 `expected.txt`。驱动自动发现目录，逐个复制到独立临时 Git 仓库，只运行上述七条规则。每行按顺序填写相对路径、行号、规则号和级别。同一位置触发多个规则时逐行列出。重复、漏报、误报、级别或退出码变化都会失败。安全对照目录以 `-controls` 结尾，预期文件留空。以下两行来自 [检查后替换](tests/projects/check_adversarial/guarded-replacement/expected.txt) 的 Python 部分。

```text
attack.py 5 102 error
attack.py 5 105 review
```

[替换测试](tests/check_replacement.rs) 另行验证 Linux 临时仓库的写入助手。调用方显式给出修改意图、一次性许可和预期版本。编译反例通过离线 Cargo 检查缺参、类型错位和许可复用。文件测试在临时目录中验证目标身份、内容和链接变化，并复查受保护文件。助手使用 [openat2](https://man7.org/linux/man-pages/man2/openat2.2.html) 限制路径解析，移动使用 [RENAME_NOREPLACE](https://man7.org/linux/man-pages/man2/rename.2.html)。运行这些测试需要支持相应调用的 Linux 环境。

测试调用者使用 `Fixture::create` 新建文件，遇到同名目标立即失败。使用 `Fixture::revise` 修改已有文件，目标缺失时立即失败。两个接口不会相互回退。检查器不追踪任意封装内部的回退逻辑。

这套许可只用于可丢弃的测试数据。它不能授权通用生产写入，也不能阻止不遵守文件锁的进程并发修改内容。原地写入中途失败可能留下部分数据。

## BLOCK 回归与复审

完整工作树检查默认提醒一次规则 107。将[本仓的 BLOCK 回归约定](AGENTS.md#block-回归与复审)写入项目适用的 AGENTS.md。每项缺陷都应有可复现的用例或已有测试引用，修复前确认失败，修复后确认通过。无法自动化时说明原因和人工验证过程。Reviewer 复审原始缺陷及同类变体。

```sh
boring check --rule 107
boring exempt 107 --repository --reason "AGENTS.md 已要求逐项保留 BLOCK 回归或引用已有测试，并核对修复前后证据及人工验证例外"
```

Boring 只记录仓库级确认，无法读取审查会话或判定用例是否真实复现缺陷。仅写入文件不会自动消除提醒。参见[独立回归项目](tests/projects/check_rule_107/)。

## 检查范围

### 跳过目录

`boring check` 自动读取 Git 仓库根目录的 `boring-linter.json`。本仓库使用以下配置。

```json
{"skip_directories":["tests/projects"]}
```

主仓在读取源码前跳过列出的目录及其子目录，仍检查 `tests/*.rs`、`tests/cli/` 和名字相近的 `tests/projects-old/`。显式指定文件也遵守这个边界。回归驱动将 [样例项目](tests/projects/) 放入独立的临时 Git 仓库，逐个运行检查并验证预期结果。跳过目录不会写入 `boring.lock`。

独立的源码检查命令也读取仓库根目录的这份配置。例如，`check-nesting` 和 `check-sqlx-queries` 会在解析前排除这些目录。`check-python-types` 只向 Ruff 传递保留的 Python 文件，若没有合适的文件就不会启动 Ruff。

数据库测试配对也遵守这个边界。单独检查操作文件时，跳过目录里的测试不能满足规则 61。跳过整个迁移目录后，主仓不会因该目录存在而要求迁移套件。

目录始终相对于 Git 仓库根目录，按字面匹配。请使用 `tests/projects` 这样的路径，避免绝对路径、尾斜杠、空路径段、`.` 和 `..`。`--staged` 从暂存区读取配置，工作区尚未暂存的修改不会影响这次检查。

### 选择部分文件

`--config` 指定的配置替代自动读取的配置。只有显式传入 `--config` 时才能使用 `files`。文件路径相对于配置所在目录，命令行路径相对于当前目录。两者可合用，指定时只从 Git 发现的源码中筛选这些文件，按路径排序和去重。未指定时，检查当前 Git 工作树中已跟踪及未跟踪但未被 Git 忽略的普通 .rs、.py 和 .sql 文件。被忽略的未跟踪文件、符号链接、.git 元数据和其他后缀不扫描。只有纳入检查的文件才要求 UTF-8，UTF-8 BOM 不计入内容。不合法的源码编码或诊断路径返回退出码 2，stdout 不输出诊断。

```json
{"files":["src/main.rs","src/lib.rs"]}
```

默认 `check` 并发检查 Rust、Python 和 PostgreSQL 源码。Rust、Python 解析错误和源码编码错误会中止检查，SQL 解析覆盖缺口由规则 60 提醒。

退出码为 0 时没有待复核诊断，1 表示有待复核诊断，2 表示参数、配置或 I/O 失败。JSON 模式将诊断数组写到 stdout，执行错误写到 stderr。人读诊断转义路径中的控制字符，保证每条诊断只占一行。人读结果末尾附仓库和反馈链接，支持颜色的终端用浅灰色，重定向或设置 `NO_COLOR` 时使用纯文本。JSON 不带页脚。

开发及构建使用 `cargo test --locked` 和 `cargo build --release --locked`。将 `target/release/boring-linter` 分发到匹配的平台即可运行，源码扫描需要 Git，不需要 Rust 或 Python 工具链。

V0 编码和扫描范围按 [issue #2 的决定](https://github.com/jcfangc/boring-linter/issues/2#issuecomment-7620974341) 执行。跨语言规则归入 general，特定语言规则分别归入 rust、python 或 database。当前只校验字节是否为有效 UTF-8，不推断其原始编码。例如，无 BOM 的其他编码也可能恰好形成有效 UTF-8 字节。

### 规则与豁免

`boring rules` 列出所有规则的编号、要求和范围政策。查看文件的实际诊断用 `boring check src/main.rs`。
`boring exempt list` 列出锁文件中的有效豁免。指定 `--repository`、`--directory` 或 `--file` 可以查看该范围生效的记录，包括继承的理由。
`boring exempt explain 6 --file src/adapter.rs` 说明能否在指定范围豁免、当前生效的理由和该范围的指纹。规则 61–63 需要具体文件的测试证据。上述查询都支持 `--format json`。

```sh
boring-linter check-review-workflow --rule 4
boring-linter exempt 4 --repository --reason '项目的 commit-msg 钩子检查四个前缀'
boring-linter exempt 6 --directory src/generated --reason '保留生成代码的嵌套结构'
boring-linter exempt 6 --file src/adapter.rs --reason '保留外部接口适配结构'
```

规则 1、3、4 是仓库级提醒。规则 1 提醒明确 reviewer 流程，规则 3 提醒 AI 在提交前发起独立审查，规则 4 提醒 AI 适配项目的 `commit-msg` 钩子。直接运行 `check-review-workflow` 默认检查规则 1。

标记为 `source_scoped` 的规则支持仓库、目录和文件范围，作用于该范围内该规则的全部诊断。路径相对于仓库根目录，目录按路径组件匹配。多个范围都命中时，使用文件、最近父目录、仓库这个顺序。命中后仍显示 `EXEMPT` 和理由。`check --staged` 从 Git 索引同时读取源码与 `boring.lock`，因此需要把接受的豁免一起暂存。`git add -N boring.lock` 尚未暂存锁内容，真正暂存的空锁会报解析错误。

### 过期豁免与重新确认

`boring check` 检查所用快照的整份 `boring.lock`。即使选择其他规则、源文件已删除、旧问题已修好或上层范围已有有效豁免，过期记录仍单独报告 `STALE`。未知编号和不再允许的范围也会阻断。检查只读。退出码 0 表示通过，1 表示存在未处理诊断，2 表示执行失败。

确认时先看当前要求、原有理由和影响范围，再逐条处理。以下示例中，`PIN` 由审查者从相同范围的 `exempt explain` 输出或过期诊断中选取。

```sh
boring exempt explain 6 --file src/adapter.rs
boring exempt 6 --file src/adapter.rs --fingerprint "${PIN:?请先确认当前指纹}" --reason '此适配器逐层保留上游协议的分派条件'
boring check
```

首次豁免可以省略指纹。更新过期记录必须同时传入新指纹、原范围和可见理由。已无必要、规则已删除或范围不再支持时，删除该条记录。没有批量续签命令。锁文件是可编辑的审查记录，工具无法证明理由真实或人已阅读。

### 指纹与影响范围

豁免绑定当前构建随附的本地规则文本、实现依赖和选定范围。外部规范、远端文档和审查会话发生变化时，维护者需要先把已采纳的变更同步到受影响的规则声明或实现，再发布新版本。仅修改外部原文不会自动改变已安装程序的指纹。提交信息可以通过 Git 的 `commit-msg` 钩子验证，具体实现由项目选择。


每条规则在 [src/rules](src/rules) 声明文字、策略、检查入口、实现文件和依赖组。构建时递归展开[依赖组](build_support/funcs_for_rule_fingerprints.rs)，按路径去重、排序，每个文件只读取并哈希一次。未知组、循环引用、缺失文件会让构建失败。检查逻辑变更时请维护并测试实际依赖，保留所有影响判断的文件。

- 规则定义和文件内容参与指纹。范围类型与规范化路径在运行时绑定。编号、别名、理由、组名、终端渲染、注册表和安装动作不单独参与计算。
- 规则 97 的只读检查及模板影响 97。脚本检查、仓库提醒和项目选择分别由对应的规则使用。范围解释和豁免匹配逻辑影响所有规则。
- 文件内的注释修改也会使使用者失效。Cargo.toml 与 Cargo.lock 的解析结果仍是保守的共同输入，忽略本工具自身的版本号。外部工具行为由已有探针验证。

本次格式升级会使先前版本的豁免失效一次。新记录保存逐项输入摘要。出现过期时，先验证历史摘要与原指纹是否一致，再报告变化的文件、当前使用该文件的规则数量，以及实际过期的记录数和规则数。共享文件变化时先考虑拆分专属逻辑，保留真实依赖。确实需要改变公共语义时，逐项复核。缺少可核对的历史摘要时，诊断只提示无法归因。JSON 诊断提供 `evidence`、`impact`、`suggestion`，过期项可从 `evidence.current` 读取可续签的当前指纹。

## 安装和发布

Linux x86-64（glibc）和 Apple Silicon macOS 用户可以用 curl 直接安装最新版，无需登录 GitHub。

```bash
installer=$(curl -fsSL https://raw.githubusercontent.com/jcfangc/boring-linter/main/scripts/install.sh) && bash -c "$installer"
```

脚本校验发布包并安装到 `~/.local/bin/boring-linter`。可通过
`BORING_LINTER_VERSION=v0.1.1` 指定版本，通过 `BORING_LINTER_INSTALL_DIR`
指定安装目录。安装脚本也会提供 `boring` 短命令，已有同名命令时保留它。进入 Git 工作树后运行 `boring check`。
手动安装时，从 [GitHub Releases](https://github.com/jcfangc/boring-linter/releases)
下载压缩包和 SHA256SUMS，再运行 `sha256sum --check SHA256SUMS`。

GitHub Actions 的 `needs` 要求 `validate` 成功后才能固定版本，再由发布任务使用固定的版本。PR 只执行验证，不发布。合入 main 后，流水线从 Cargo.toml 读取版本，
用 Git tag 将该版本固定到首次发布的提交。GitHub Release 已发布则不覆盖资产。
若发布中途失败，后续流水线仍用版本 tag 已固定的源提交续传。需要发布新内容时提升 Cargo 版本。

发布前从草稿下载资产，核对 SHA-256 和版本，再用下载的二进制运行集成测试及原生 Python 工具回归。正式发布后，
再从 Release 下载并重跑集成测试，然后用固定版本安装并运行原生工具回归。已发布版本的重跑只做交付验收。

### 检查暂存源码

`boring-linter check --staged [FILES]...` 检查本次提交涉及的普通 Rust、Python 和 SQL 文件，
从 Git 索引读取新增、修改和类型变更后的 blob。默认的 `check` 仍读取工作树。
文件选择和 `--config` 可以进一步缩小暂存范围；删除、符号链接和仅标记为意图添加的文件不参与检查。
选中的源码仍有合并冲突时，检查以退出码 2 停止并显示路径。Git 本地替换引用不会改变读取的暂存源码、配置或豁免记录。
重命名按删除旧路径、添加新路径处理。检查使用当前的 Git 索引，包括 `GIT_INDEX_FILE` 指定的替代索引，
不会改写它。

### Rust 单领域布局

`check-rust-single-domain [Cargo.toml]` 用于显式选定单领域 Cargo 包。检查通过
Cargo 元数据定位实际使用的 `src/lib.rs` 和 `src/main.rs`，对直接声明的
`domain_*` 模块给出复核提示。是否构成有意义的领域边界由审查确定。自定义入口不在这条布局检查的范围内。

### Rust workspace 前缀与共享声明

- 规则 45 通过 Cargo metadata 检查 `crates/<分组>/<crate>/` 下的 workspace 成员。
  包名必须以目录分组名加连字符开头，例如 `crates/aaa/checkout/` 的包名可以是
  `aaa-checkout`。分组名直接来自目录。
- 规则 46 和 47 用 rust-analyzer 找到符号引用，按实际使用的逻辑模块去重。至少两个
  模块共用的常量和错误类型分别放到与 crate 入口同级的 `consts.rs` 和 `errors.rs`。
  单纯的导入和重导出不计使用。
- 规则 48 检查共享错误上的 `thiserror::Error` 派生。Cargo metadata 提供依赖和重命名，
  检查识别直接路径、显式导入及可解析的派生引用。

这几条检查当前工作树。单领域 crate 的现有专项检查仍以用户选定的包为准。

### PostgreSQL 表声明与查询

`boring check` 按 PostgreSQL 语法树检查所选 `.sql` 文件和 Rust 中显式 SQLx 调用里可提取的 SQL。
包括查询函数、`*_with`、`raw_sql` 的字符串字面量和纯字符串 `concat!`，以及查询宏（含 `*_unchecked!`）中的单个或用 `+` 连接的字符串字面量。
`query_file!`、`include_str!` 引用的文件随 Git 文件选择参与检查。文件路径和 QueryBuilder 初始片段不作为 SQL 解析。
动态拼装、导入别名、存储过程字符串内部和数据库运行状态由项目验证。

每张表在第一条 SQL 语句前写一条 `-- boring:table` JSON 注释。五个键都要写，空数组也保留。
`name` 使用建表语句的表名（包含显式 schema 和 SQL 引号），列名使用标识符本身。
未加引号的 ASCII 标识符按小写匹配。列的顺序可以改变。

```sql
-- boring:table {"name":"orders","purpose":"记录每笔订单","facts":["id"],"derived":[],"references":[]}
-- boring:table {"name":"payments","purpose":"记录每笔实际收款","facts":["id","order_id","amount"],"derived":[],"references":["order_id"]}

CREATE TABLE orders (
    id BIGINT PRIMARY KEY
);

CREATE TABLE payments (
    id BIGINT PRIMARY KEY,
    order_id BIGINT NOT NULL REFERENCES orders(id),
    amount BIGINT NOT NULL
);
```

| 编号 | 检查依据与处理方式 |
| --- | --- |
| 53 | `purpose` 说明表的用途。`facts` 和 `derived` 不重复地覆盖所有显式列，`references` 是列的子集。按表名配对，报告漏列、过期列、重复分类、无对应表的声明和无效 JSON。存储生成列归入 `derived`。 |
| 54 | 建表时缺少非空保证的列以及 `ALTER TABLE ADD COLUMN` 提醒复核是否应独立建表。主键、标识列和 PostgreSQL 的 [serial 系列](https://www.postgresql.org/docs/current/datatype-numeric.html#DATATYPE-SERIAL) 视为非空。 |
| 55 | `CREATE TABLE` 中缺少显式主键。 |
| 56 | `references` 中的每个列名应出现在同一建表语句的列级或表级外键中。按复合外键的本地成员核对。 |
| 57 | 本次所选文件中重复出现的 `CASE`、`EXISTS`、SELECT 的 `JOIN ON` 表达式，从第二处开始提示并给出首处位置。比较语法树格式化结果，保留字面量差异。 |
| 58 | 显式 SQL 事务开始、行锁查询，或同一 SQL 输入中相邻的查询和同名关系的 UPDATE/DELETE。带 `WITH` 的语句按主操作区分查询与写入。读取包含 `TABLE` 及集合操作中的表，不把当前作用域可见的 CTE 别名算作真实表名。复核是否可以使用原子条件写入，保留事务或锁时说明需要共同维护的不变量和不能再缩小的范围。同名只是一条语法线索。 |
| 59 | 声明为派生的列、`STORED` 生成列和物化视图需要解释。用文件头声明终态条件，或说明必要性、维护、失效和重建。 |
| 60 | SQL 解析器未覆盖某条语句。用目标数据库验证，修正 SQL 或说明例外。后续能独立分词的语句继续检查。输入存在解析缺口时，无法确定未匹配的表或物化声明已过期，仍检查成功解析的定义。 |

同一对象重复声明时，检查器报告重复行，并保留第一条成功解析的声明用于后续检查。

表声明与本文件的 `CREATE TABLE` 一一对应，检查不回放跨文件迁移。表名、列名的业务含义由项目声明。
例如把上例中的 `amount` 改成 `paid_amount` 后，53 同时指出声明中多出的旧列和缺少的新列。

物化声明按 `表名.列名` 或视图名匹配，每个对象选一种说明。

```sql
-- boring:materialization {"name":"closed_sales","final":"关账后账期冻结，后续冲正计入新账期"}
-- boring:materialization {"name":"daily_sales","why":"看板反复读取汇总","maintain":"夜间刷新","invalidate":"补录后标记失效","rebuild":"从收款记录全量重算"}

CREATE MATERIALIZED VIEW closed_sales AS SELECT sum(amount) FROM closed_payments;
CREATE MATERIALIZED VIEW daily_sales AS SELECT sum(amount) FROM payments;
```

53 通过修改文件头或范围豁免处理。54–60 也接受诊断行正上方的同缩进独立注释，
例如 `-- boring:reason[58] 转出与转入必须一起提交`，Rust 内联查询使用 `//`。
声明和理由的真实性由审查员判断。历史迁移可以用 `boring exempt 53 --file migrations/001.sql --reason '已部署的迁移由历史版本冻结'` 记录例外。
[常规项目](tests/projects/check_database) · [常规断言](tests/check_database.rs) · [对抗项目](tests/projects/check_database_adversarial) · [对抗断言](tests/check_database_adversarial.rs)

### PostgreSQL 冲突更新

规则 82 默认逐处提醒 `INSERT … ON CONFLICT … DO UPDATE`，因为它可能改写已有记录。需要保留历史时可以追加记录，冲突时应保留原值则指定冲突目标并用 `DO NOTHING`。确实需要覆盖时，在对应 `INSERT` 行正上方用同缩进的独立注释说明理由，也可按文件或目录豁免。

```sql
-- boring:reason[82] 每次盘点都已追加到历史表，这张表只保存最近一次盘点结果。
INSERT INTO latest_counts (item_id, quantity) VALUES ($1, $2)
ON CONFLICT (item_id) DO UPDATE SET quantity = excluded.quantity;
```

同一条语句的多个写入 CTE 和主语句分别检查，带 `WHERE` 的冲突更新也会提醒。`EXPLAIN` 仅在明确开启 `ANALYZE` 时检查其内部写入。规则只看已解析的 SQL 结构，不根据表名推断业务含义或判断运行时是否发生冲突。

Rust 内联 SQLx 定位到 SQL 实参的起始行，理由用 `// boring:reason[82]`。同一实参里的多处更新分别报告，诊断会标出 SQL 中的行和列。执行 `boring check --rule 82` 可单独检查，加 `--staged` 可检查暂存区。[回归项目](tests/projects/check_rule_82) · [断言](tests/check_rule_82.rs)

### PostgreSQL 忽略冲突的范围

规则 93 默认逐处提醒省略冲突目标的 `INSERT … ON CONFLICT DO NOTHING`。假设购买记录的请求号和发票号各自唯一。重试时可以忽略重复请求号，但新请求误用已有发票号时，调用方需要知道这次写入失败。省略目标会让这两种冲突都跳过插入。以后新增的唯一索引也可能改变哪些写入被跳过。

```sql
INSERT INTO purchases (request_id, invoice_no) VALUES ($1, $2)
ON CONFLICT (request_id) DO NOTHING;
```

单列、多列、带索引谓词的列目标和 `ON CONFLICT ON CONSTRAINT purchases_request_key DO NOTHING` 都显式指定了范围。检查直接读取 PostgreSQL AST 的冲突动作和目标，无法判断目标是否符合业务幂等要求。解析缺口由 60 提醒。

确实允许任一适用冲突跳过写入时，在 `INSERT` 正上方写同缩进的 `-- boring:reason[93] 任一唯一键都能独立标识同一个事件，重放时保留首次记录。`。Rust 内联 SQLx 在实参正上方使用 `// boring:reason[93]` 加理由。也可按文件或目录豁免。82 和 93 的理由与豁免互相独立。

运行 `boring check --rule 60,82,93` 可一并检查解析缺口和两种冲突动作，加 `--staged` 检查暂存区。[事件导入项目](tests/projects/check_rule_93/event-import) · [断言](tests/check_rule_93.rs)

### UPDATE 与 DELETE 的行筛选

规则 83 随 `boring check` 默认检查 PostgreSQL 文件和 Rust 中可提取的 SQLx 静态 SQL。每条 `UPDATE`、`DELETE` 缺少自己的 `WHERE` 或直接写了 `WHERE TRUE` 时，分别提醒复核。大小写、注释和包裹 `TRUE` 的多层括号不影响判断。

```sql
WITH removed AS (
    DELETE FROM cache RETURNING id
)
UPDATE jobs SET ready = true WHERE id IN (SELECT id FROM removed);
```

上例中规则 83 只提醒 `DELETE`，规则 85 会分别提醒两处写入。`UPDATE` 赋值子查询或 `DELETE USING` 子查询里的 `WHERE` 只约束子查询本身。`INSERT ... ON CONFLICT DO UPDATE` 和 `MERGE` 的分支不参与规则 83。普通 `EXPLAIN` 跳过，明确执行的 `EXPLAIN ANALYZE` 会检查其中的写操作。

SQL 文件定位到操作关键字，Rust 内联 SQL 定位到 SQL 实参起始行。确需全量写入时，在该行正上方用同缩进的独立注释说明理由，例如 `-- boring:reason[83] 每日从事件日志重建全部缓存`，Rust 中使用 `//`。也可使用文件或目录范围豁免。

规则只检查这两种语法，不化简 `WHERE 1 = 1` 等表达式。条件能否充分限制写入范围、并发下的原子性和隔离性由项目验证。可用 `boring check --rule 83` 单独检查，也支持指定文件及 `--staged`。[回归项目](tests/projects/check_rule_83)

### 业务操作中 UPDATE 与 DELETE 的返回值

规则 84 随 `boring check` 默认执行，检查 `databases/{query,mutation}/<relations>/<operation>` 下的 SQL 文件和 Rust 中可提取的 SQLx 静态 SQL。支持 crate 根、`src` 和工作区成员路径。跳过迁移、`tests/databases/` 测试镜像、`mod.*` 和其他非操作文件。文件引用按所选 SQL 文件自身检查。

每条可解析的 PostgreSQL `UPDATE`、`DELETE` 缺少自己的 `RETURNING` 时，规则 84 提醒复核调用者需要什么结果。写入型 CTE 和主操作分别检查，`INSERT … ON CONFLICT DO UPDATE` 和 `MERGE` 的分支不参与。只有明确开启 `ANALYZE` 时才检查 `EXPLAIN` 内的写入。规则 83 仍独立检查行筛选。

调用者需要修改后的数据时，用 `RETURNING` 返回所需字段。例如，扣减库存后，调用者要展示这次扣减后的剩余数量。

```sql
-- boring:reason[85] 库存余额是扣减入口，只改指定商品的可用数量。
UPDATE stock SET quantity = quantity - 1
WHERE product_id = $1 AND quantity > 0
RETURNING quantity;
```

预期恰好修改一行时，可用主键或唯一约束配合等值条件保证至多命中一行，再用 SQLx [`fetch_one()`](https://docs.rs/sqlx/0.8.6/sqlx/query/struct.Query.html#method.fetch_one) 读取结果。零行时它返回 `sqlx::Error::RowNotFound`，多行时只取首行，不会因结果超过一行而报错。规则 84 只核对 SQL 是否提供返回值，不判断调用者如何处理结果、实际行数或并发行为。

只需受影响的行数或确认语句执行成功时，无需额外返回行。可在写入关键字正上方用同缩进的独立注释说明理由。批量操作可按业务要求检查或记录 `rows_affected()`。Rust 内联 SQL 在 SQL 实参起始行正上方用 `// boring:reason[84]`，也可按文件或目录豁免。

```sql
-- boring:reason[84] 批量清理允许删除零行，只统计删除总数。
-- boring:reason[85] 释放已过期的缓存空间，仍在有效期内的行需要保留。
DELETE FROM cache WHERE expired_at < $1;
```

可用 `boring check --rule 84` 单独检查，也支持指定文件和 `--staged`。[回归项目](tests/projects/check_rule_84) · [断言](tests/check_rule_84.rs)

### 从 Rust 到 PostgreSQL 的审查依据

默认保留原始事实，用查询或视图产生新的结果。确实需要改写、保存结果或让数据库自动执行动作时，在操作旁写明理由。运行 `boring check --rule 85,86,87` 可单独检查这三项，也支持指定路径和 `--staged`。

| Rust 中的习惯 | SQL 中可直接检查的证据 | 需要项目验证的部分 |
| --- | --- | --- |
| 限制 `mut` 的范围 | 82 冲突覆盖，83 行筛选，84 写入结果，[85 改写已有行](tests/projects/check_rule_85) | 哪些值可以覆盖，修改是否足够小 |
| 消费输入，按需计算 | 57 重复表达式，59 派生列和物化视图，[86 显式保存查询结果](tests/projects/check_rule_86) | 数据是否冗余，实际执行计划及成本 |
| 显式控制流与原子操作 | 58 事务、行锁和相邻读写，[87 触发器和重写规则](tests/projects/check_rule_87) | 并发交错、重试与故障恢复 |
| 类型、所有权和编译期检查 | 53–56 列声明和约束，70–71 操作目录和关系，65–66、73、75–76 SQLx 检查 | 实际权限、业务含义和动态 SQL |
| 用性质测试锁定不变量 | 49 提醒使用 proptest，61–63 核对操作和迁移测试的接入 | 例如生成不同库存和扣减量，断言成功时余额守恒、拒绝时余额不变 |

**85 · 说明为什么要改动已有行。** 每条 `UPDATE`、`DELETE`、`TRUNCATE` 和 `MERGE` 中每个更新或删除动作都提醒。已有 `WHERE` 或 `RETURNING` 仍需解释改动的必要性与最小范围。追加、`DO NOTHING` 和只插入的 `MERGE` 分支跳过，冲突覆盖仍归 82。理由紧贴操作关键字所在行，包含 `MERGE` 分支里的 `UPDATE` 或 `DELETE`。[断言](tests/check_rule_85.rs)

**86 · 说明为什么需要保存查询结果。** 检查明确要求的 `AS MATERIALIZED`、带数据的 `CREATE TABLE … AS` 和 `SELECT … INTO`。理由分别放在 CTE 名称、`CREATE`、`SELECT` 所在行的正上方。普通 CTE、`NOT MATERIALIZED` 和只复制结构的 [`WITH NO DATA`](https://www.postgresql.org/docs/current/sql-createtableas.html) 跳过。物化视图本身仍使用 59 的维护声明。[断言](tests/check_rule_86.rs)

```sql
WITH
    -- boring:reason[86] 两份统计需要复用同一批随机抽样的订单。
    sample AS MATERIALIZED (SELECT id FROM orders ORDER BY random() LIMIT 100)
SELECT count(*) FROM sample
UNION ALL
SELECT count(*) FROM payments WHERE order_id IN (SELECT id FROM sample);
```

**87 · 说明为什么交给数据库自动处理。** 在 `CREATE TRIGGER` 或 `CREATE RULE` 上方解释自动执行或重写的必要性及适用范围。替换声明和 `DO INSTEAD NOTHING` 也检查。删除、重命名和函数体字符串跳过。动作列表内能解析出的写操作仍各自受检。[断言](tests/check_rule_87.rs)

```sql
-- boring:reason[87] 各写入端都要留下收货地址变更记录，只在地址实际变化时触发。
CREATE TRIGGER record_address_change AFTER UPDATE OF address ON orders
FOR EACH ROW WHEN (OLD.address IS DISTINCT FROM NEW.address)
EXECUTE FUNCTION audit.record_address();
```

82–93 共用同一个 SQL 语句访问器。普通 `EXPLAIN` 和 `CREATE TABLE AS … WITH NO DATA` 内部的操作跳过，后续语句继续检查。嵌套语句缺少 `CREATE` 或 `TRUNCATE` 的位置时使用对象名所在行。解析失败由 60 提醒。

每条理由使用同缩进的独立注释。多个编号可以连续写，相互独立。Rust 内联 SQLx 用实参起始行上方的 `// boring:reason[编号]`。同一行或同一实参里的多处命中分别报告，共用该位置对应编号的理由。文件和目录也可单独豁免。对已冻结的迁移，可用 `boring exempt 85 --file migrations/0001_import.sql --reason '已部署的历史导入只清空临时表，保留原文件校验值'`。

### PostgreSQL 并发写入与锁范围

默认的 `boring check` 包含 88–92。可在仓库根目录运行 `boring check --rule 60,88,89,90,91,92` 同时看解析缺口和并发相关证据。检查使用 `sqlparser` 的 PostgreSQL AST 和 Rust 的静态 SQLx 实参，不连接数据库。

**88 和 89 按每条 UPDATE 分析。** W 是 `SET` 写入的列，R 是每个赋值右侧读取的目标列，G 是这条语句自己的 `WHERE` 提供的必要比较。比如下面 W 和 R 都有 `quantity`，G 包括对 `quantity` 的下界检查。规则 85 仍独立复核为什么需要改写。

```sql
-- boring:reason[85] 只扣减指定商品的可用数量，库存不足时保持原值。
UPDATE stock SET quantity = quantity - $2
WHERE id = $1 AND $2 > 0 AND quantity >= $2
RETURNING quantity;
```

| 规则 | 提醒的依据 | 可以提供的证据 |
| --- | --- | --- |
| [88 参数覆盖](tests/projects/check_rule_88) | `SET quantity = $2 WHERE id = $1` 只定位商品，未核对旧值 | 对被覆盖列或同步修改的列做等值检查。例如 `SET quantity = $2, stamp = stamp + 1 WHERE id = $1 AND stamp = $3` |
| [89 原地计算](tests/projects/check_rule_89) | `SET quantity = quantity - $2` 读取并替换同一列，缺少对该列的比较 | 直接比较、范围或值列表约束。无须限制的累计计数器可以写 `boring:reason[89]` |
| [90 锁定读取](tests/projects/check_rule_90) | 锁定的 SELECT 缺少自身行筛选，或多来源查询的锁子句未写 `OF` | 在 WHERE 中引用本层行，联表时明确锁定目标，如 `FOR UPDATE OF s` |
| [91 共享列](tests/projects/check_rule_91) | 不同业务操作显式修改同一关系的同一列 | 集中写入、拆分独立记录，或在写入点说明协调方式。诊断给出另一处操作路径 |
| [92 并发测试入口](tests/projects/check_rule_92) | 涉及共享列的 Cargo 操作缺少独立、已接入的并发测试 | 在同包的测试镜像中声明可被 Cargo 发现的测试，或解释例外 |

88 识别直接参数、括号和显式转换。等值检查接受 `=` 和 `IS NOT DISTINCT FROM`。把定位键按原值写回不能保护其他列。89 逐列核对原地计算的比较条件。对同一列的检查在 `AND` 中取并集，在 `OR` 中取交集，所以 `quantity >= $2 OR TRUE` 不能提供必要条件。外表同名列、子查询内部的条件和字符串内容不能替代外层比较。88、89 只检查独立 UPDATE 节点，包括 CTE 内的 UPDATE。静态检查无法判断比较方向、阈值或被用作版本的列是否真的满足业务要求。
比较负数时建议写成 `qty >= -2`。当前解析器会把 `qty>=-2` 中的 `>=-` 识别为自定义运算符，规则 89 无法据此确认存在范围约束。

90 检查当前解析库支持的 `FOR UPDATE` 和 `FOR SHARE`。单独使用 `LIMIT`、连接条件或参数无法说明哪些行可被锁定。目标写在 `OF` 中，理由写在对应 `SELECT` 上方。当前 `sqlparser 0.64` 对 `FOR NO KEY UPDATE`、`FOR KEY SHARE` 和逗号分隔的多目标 `OF` 会给出解析缺口，默认由 60 提醒。规则 58 仍独立复核事务和锁的必要性。

**共享写入按操作归属。** 在同一个包的常规目录下，91 比较 `databases/{query,mutation}/<relations>/<operation>` 中的 UPDATE、冲突更新和 MERGE 更新分支。相同路径去掉扩展名后，Rust 文件与 SQL 文件合计为一个操作。限定名保留显式 schema 和引号语义，`stock`、`public.stock` 和 `"Stock"` 不合并。只追加、删除、测试镜像和迁移不产生 SET 证据。共享列说明操作有潜在交集，实际行可能不同。

**并发测试独立于普通操作测试。** 例如 `reserve` 与 `release` 都修改 `stock.quantity`，92 在同包中分别查找以下文件。

```text
tests/databases/mutation/stock/
├── concurrency_tests_for_reserve.rs
└── concurrency_tests_for_release.rs
```

92 复用 61 的 Cargo 测试目标和模块链检查。空文件、未接入、忽略或条件不确定的测试会提醒。每个操作只在首个共享写入点报告一次。91 的说明不会消除另一方的提醒，也不会免除 92。操作测试应在真实测试库里验证成功扣减总量与最终库存相符、拒绝写入不改变余额等不变量。锁等待、重试和吞吐量需要实际测量。

88–92 均支持同缩进的 `-- boring:reason[编号] 理由`、SQLx 实参正上方的 Rust 理由以及文件或目录豁免。指定文件或使用 `--staged` 时，91 只比较同一 `databases/` 根目录中本次可见的操作。92 需要完整 Cargo 工作树，部分扫描默认跳过，显式请求会提示改用完整扫描。普通 SQL 项目可独立使用 88–91。

[五种库存写法的对照项目](tests/projects/check_database_adversarial/compare-five-stock-writes) · [跨规则断言](tests/check_database_adversarial.rs)

### 数据库操作分类

规则 70 检查 `databases/query/<relations>/<operation>` 和 `databases/mutation/<relations>/<operation>` 下的 Rust 与 SQL 文件，支持 crate 根、src 和工作区成员路径，跳过模块声明文件以及 `tests/databases/` 测试镜像。同样形状的其他 kind 目录中，只要发现明确的 SQL 读取或写入，就提醒使用 query 或 mutation。
对于缺少显式写入的 mutation，`boring:reason[70]` 只说明对应的读取语句。还有其他读取未说明时，在第一处未说明的读取上报告。

- 在 `query` 操作中发现明确的 SQL 写入语句时提醒。通过 PostgreSQL AST 识别 INSERT、UPDATE、DELETE、MERGE、TRUNCATE、COPY FROM、SELECT INTO 以及明确的表、视图、索引结构变更。WITH 中的数据修改也参与检查，COPY TO 的查询部分仍可能包含写入。普通 EXPLAIN 只解释计划，明确开启 ANALYZE 时复核其执行的语句。[COPY](https://www.postgresql.org/docs/current/sql-copy.html) · [EXPLAIN](https://www.postgresql.org/docs/current/sql-explain.html) · [布尔值](https://www.postgresql.org/docs/current/datatype-boolean.html)
- 全量工作树检查将同目录、同文件名的 Rust 和 SQL 按操作合并。mutation 中只有已识别的读语句、没有显式写入与未分类语句时提醒复核分类。事务控制本身不作为写入证据。无法解析或分类的 SQL 不用于证明一个操作只有读取。
- 显式文件选择和 `--staged` 使用当前选定的源码或索引，依据明确的读写证据复核 query 和其他 kind 目录。部分扫描可能遗漏同一操作的写入文件，因此不会据此判断 mutation 缺少写入。
- SQL 字符串来自现有 SQLx AST 提取。被调用函数、动态 SQL、数据库触发器和真实运行效果仍由项目验证。显式写入建议移动到 mutation；仅有读证据的 mutation 可核对后移动至 query，或用 `boring:reason[70]`、范围豁免说明设计意图。

```sql
-- boring:reason[70] 兼容旧版本 API，必须在返回查询结果时原子确认读取。
UPDATE apples SET seen = true WHERE id = $1 RETURNING id;
```

`boring check --rule 70` 可单独检查。[回归项目](tests/projects/check_rule_70)

### 数据库关系目录

规则 71 核对 `databases/<kind>/<relations>/<operation>` 下可见的 SQL 关系集合。

| 类别 | AST 检查对象 |
| --- | --- |
| query | 直接读取的关系名，含连接、子查询、CTE 定义、TABLE 以及 COPY TO 的查询 |
| mutation | 显式写入的关系目标，含 INSERT、UPDATE、DELETE、MERGE、TRUNCATE、COPY FROM、SELECT INTO、写入型 CTE 及明确的表/视图结构变更 |

忽略 SQL 表别名、按词法作用域解析的 CTE 别名。mutation 的 FROM、USING、INSERT SELECT 等读取项不计入写集合，CASCADE 引发的隐式修改也不计入。
保留显式 schema 限定（`inventory.apples`），按 SQL 标识符值比较，未加引号的 ASCII 字母折叠为小写，引号内大小写保留。
将集合去重，按字典序排序后用 `__` 连接。例如在同一操作中显式更新 `apples`、写入 `purchases`，对应 `databases/mutation/apples__purchases/`。
标识符自身含 `__`、点号或路径分隔符而无法无歧义地用该结构表达时，提示显式说明或调整命名。

完整工作树检查合并同目录、同文件名的 Rust 内联 SQL 和 SQL 文件。已知的动态 SQL、无法确认文件引用指向同名 SQL 的外部查询、无法分类的 AST 或解析失败会使关系集合不完整，此时核对已观察到的关系是否被目录覆盖。
显式文件选择和 `--staged` 同样只核对已观察到的关系及可以确定的目录排序、去重，避免遗漏同一操作的其他文件时误报多余关系。如果分隔符与名称边缘的下划线相邻，则全量检查与完整生成的目录名比较，部分扫描只报告明确缺失的名称。
`boring:reason[71]` 只说明对应语句。后续语句即使再次引用同一张未列出的表，也需要单独说明。
关系实际解析至哪个默认 schema、函数调用内部的访问、触发器和级联行为由数据库或项目验证。

可用 `boring:reason[71]` 或范围豁免说明有意例外。`boring check --rule 71` 可单独检查。[回归项目](tests/projects/check_rule_71)

### 数据库操作与迁移测试

`boring check` 在工作树中按 crate 检查以下三种对应关系。每项单独报告。

| 规则 | 被测对象 | 预期的集成测试文件 |
|---|---|---|
| 61 | `src/databases/query/apples/find_by_id.sql` 或同名 `.rs` | `tests/databases/query/apples/tests_for_find_by_id.rs` |
| 61 | `src/databases/mutation/apples__purchases/buy_apple.rs` | `tests/databases/mutation/apples__purchases/tests_for_buy_apple.rs` |
| 62 | `migrations/0002_add_price.sql` | `tests/migrations/tests_for_0002_add_price.rs` |
| 63 | `migrations/` 目录 | `tests/migrations/tests_for_all_migrations.rs` |

- 61 镜像 `query` 或 `mutation`、关系目录和操作名。也支持 crate 根下的 `databases/`。单独的 `.sql`（含 `.SQL`）或 `.rs` 都要求测试，跳过主名为 `mod` 的文件。同目录、同主名的 SQL 和 Rust 文件共用一份测试，诊断优先指向 Rust 文件。删掉其中一个后，剩下的文件仍需要测试。不同操作根目录不能共用同一份测试。[配对示例](tests/projects/check_database_tests/sql-and-rust-operations)
- 62 逐个核对 `migrations/` 直属的 SQL 文件，包括简单的加列迁移。保留版本号和前导零，去掉最后的扩展名，剩余的点替换为下划线。SQLx 的 `0002_add_price.up.sql` 与 `0002_add_price.down.sql` 分别对应 `tests_for_0002_add_price_up.rs` 和 `tests_for_0002_add_price_down.rs`。多个源文件映射到同一测试会收到警告。
- 63 逐个检查工作区成员。只要 crate 下有 `migrations/` 目录，即使尚无 SQL 文件，也要求全量测试覆盖空库重建、历史版本升级和重复执行。全量测试和逐文件测试不能互相替代。操作或迁移被移动、改名、删除后，没有对应源文件的 `tests_for_*.rs` 也会收到提示。

检查从 `cargo metadata --no-deps` 列出的集成测试入口出发，沿普通 `mod` 声明查找测试文件。
另从 crate 的 `Cargo.toml` 读取 `[[test]]`。[设置 `harness = false` 的入口](tests/projects/check_database_tests/custom-harness-skips-default-tests)自行运行测试，不能证明默认测试框架会执行文件中的 `#[test]`。
例如在 `tests/migrations/main.rs` 声明 `mod tests_for_0002_add_price;` 和 `mod tests_for_all_migrations;`。
测试文件自身应有带 `#[test]`、`#[sqlx::test]`、`#[tokio::test]` 或 `#[async_std::test]` 的函数。
允许内联模块和 `#[cfg(test)]`。外部模块按 `query.rs` 和 `query/` 查找，不跟踪 `query/mod.rs`、`#[path]` 重定向或宏展开。该检查依赖工作树和 Cargo 目标信息，不参与 `--staged`。

- 缺少测试文件、测试没有唯一对应的源文件、找不到 Cargo 模块链、缺少测试声明或测试被明确禁用时，必须修复。注释、字符串和 `#[ignore]` 不计为测试。
- 文件、模块链和测试声明都存在，但接入取决于 feature 或目标平台时，可在确认 Cargo 能发现测试后按文件说明理由。规则 61、62 使用诊断中的操作或迁移路径，规则 63 使用全量测试文件路径。
- 规则 61–63 拒绝目录和仓库豁免。每次检查都会重新核对文件和声明。删除测试、移除模块接入或加上 `#[ignore]` 后，已有豁免不再生效。

目标的 `required-features` 和源码里的 `cfg`、`cfg_attr` 都可能让测试[有条件地生效](tests/projects/check_database_tests/cargo-target-and-attribute-conditions)。`#[cfg_attr(not(test), ignore)]` 在测试构建中不会忽略该测试，`#[cfg_attr(test, ignore)]` 会。
例如[条件编译回归项目](tests/projects/check_database_tests/conditional-tests-need-file-evidence)的初始迁移测试使用 `#[cfg(feature = "upgrades")]`。

```sh
boring check --rule 61,62,63
cargo test --test migrations --features upgrades -- --list
boring exempt 62 --file migrations/0001_init.sql --reason '已用 upgrades 特性确认 Cargo 能发现 tests_for_0001_init 中的主键测试'
boring check --rule 62 migrations/0001_init.sql
```

静态检查只能确认路径、模块声明和测试标记。项目负责用隔离数据库验证实际行为、清理资源并在发布前运行回归。
参见[可由 Cargo 发现的完整项目](tests/projects/check_database_tests/wired-query-mutation-and-migrations)和[回归断言](tests/check_database_tests.rs)。

### 数据库测试由开发与 CI 负责

规则 67 提醒项目明确测试与部署的分工。开发或 CI 独立创建测试库、执行测试，并在成功和失败时清理资源。测试数据和凭证与开发库、生产库分开。Deploy 可以根据测试结果决定是否放行，不能承担测试执行或测试库管理。

工作树中发现 `.sql` 文件、Rust 中显式的 `sqlx::` 路径或导入，或规则 61–63 识别到的操作、迁移或测试文件时，`boring check` 对选中范围最多提醒一次。也可显式运行 `boring check --rule 67`。该提醒不参与 `--staged`，不要求特定脚本名或容器工具。

确认项目的实际分工后，通过仓库级豁免记录理由。例如在使用独立临时数据库的项目中可以写成

```sh
boring exempt 67 --repository --reason '开发与 CI 创建临时库，使用独立凭证和合成数据，运行完成后清理。Deploy 仅读取测试结果。'
```

boring 只记录项目的判断，无法验证真实环境是否隔离。文件、目录和 `boring:reason` 注释不能豁免这条提醒。规则 67 的豁免不会消除 SQL 或测试配对诊断。[回归项目](tests/projects/check_database_isolation)

### 数据库结构变更位于迁移文件

扫描 `migrations/` 和 `databases/` 时，规则 77、91、92 使用对应快照中的同级常规 `Cargo.toml` 识别与布局同名的目录。成员 `crates/tests` 的直属业务文件与其内部 `tests/databases/` 测试镜像分别处理。暂存检查只认索引中的清单。规则 92 仍要求完整工作树，规则 91 的部分结果只表示选定文件之间的重叠。

规则 80 从冻结提交读取工作区根清单和包清单。在含 `tests` 路径组件的目录下，包需要在该次提交的 workspace.members 中被列出，并且没有被 workspace.exclude 排除。这里支持显式路径和单个目录组件的 `*`。无法确认归属时保留测试夹具排除。之后修改或移除成员清单不会解冻基准中的迁移。

规则 77 使用 PostgreSQL AST 复核明确的表、索引、视图、Schema、类型、函数、触发器、扩展等结构对象变更，包括 `SELECT INTO` 建表。将结构变更放在 `migrations/` 直属的 SQL 文件中。普通数据写入、TRUNCATE、物化视图刷新及数据库、角色初始化不属于该规则；SQL 解析覆盖缺口由 60 复核。数据库操作目录及其测试镜像中即使关系目录名为 migrations，也仍按操作实现检查；tests/migrations 中的测试 SQL 同样适用。

运行时确需临时表或其他结构变更时，在对应语句上方写 `boring:reason[77]`，或使用范围豁免。规则支持完整、指定文件及暂存源码检查。[回归项目](tests/projects/check_rule_77)

### SQLx 原生迁移验证与历史冻结

规则 79 从 Cargo metadata 识别使用 SQLx 且包含迁移目录的 workspace。它提醒项目在自己的 Cargo 测试中使用当前依赖版本的 SQLx API 解析迁移。可以使用下面的原生 API。

```rust
use sqlx::migrate::Migrator;
use std::path::Path;

let current = Migrator::new(Path::new("migrations")).await?;
// Inspect migration versions and types through current.iter().
```

测试应确认预期的迁移文件全部被原生 API 识别、版本及可逆迁移的身份合法，并使用同一 Git 冻结基准的迁移目录解析结果，核对新增版本大于已冻结的最大版本。SQLx 旧版可能忽略无法识别的文件名，项目需要显式验证文件覆盖。原有序号文件继续保留，新迁移推荐执行 `cargo sqlx migrate add --timestamp <name>`。在适用的 AGENTS.md 中记录原生测试，确认后使用 `boring exempt 79 --repository --reason <reason>`。

规则 80 将合入主分支的迁移文件冻结为原始路径及字节内容，按 Git 基准核对仓库根和有 Cargo.toml 的 crate 中 `migrations/` 直属的 SQL 文件，并排除 Rust 测试项目目录。修改、改名、删除、成为非普通文件或取消跟踪都会产生诊断。新文件可以追加，版本顺序由规则 79 的 SQLx 原生测试验证。

基准默认取本地 `refs/remotes/origin/main`，其次取本地 `refs/heads/main`。本地也可显式选择其他冻结提交。仓库已有提交历史却缺少可解析基准时，当前快照或 HEAD 存在迁移证据，或显式选择规则 80，都会触发仓库级提醒。CI 应传入 PR 的确切 base SHA，即使分支已经删除全部迁移文件也能核对。

```sh
boring check --rule 80
boring check --staged --rule 80
boring check --migration-base <main-or-pr-base-sha>
```

规则 80 对完整工作树使用 Git 的无过滤哈希核对实际字节，对暂存检查使用整个 Git 索引的 blob ID，包含删除及已提交的分支变更。这项检查使用本地 Git 数据，指定文件时默认跳过；显式选择 80 需要完整快照。例外通过范围豁免记录。[原生验证回归](tests/projects/check_rule_79) · [历史冻结回归](tests/projects/check_rule_80)

### 共享代码职责与归属

规则 74 在完整工作树检查时提醒一次，适用于所有项目。共享代码应根据实际职责命名，并放在使用者最近的公共祖先下。将该原则加入适用的 AGENTS.md，确认项目约定后记录仓库级理由。

```sh
boring exempt 74 --repository --reason 'AGENTS.md 已明确共享模块的职责命名、使用者最近公共祖先及归属原则。'
```

也可以单独运行 `boring check --rule 74`。该提醒记录人工确认，目录名称和职责归属由项目判断。[回归项目](tests/projects/check_rule_74)

### 静态 SQL 与 Rust 源文件配对

规则 73 检查显式 SQLx 调用中可提取的静态 SQL。将其放在执行代码同目录、同文件名的 `.sql` 文件中，使用 `query_file!`、`query_file_as!` 或 `query_file_scalar!` 引用。完整工作树检查核对字面量文件引用的实际路径及 Git 发现的同名文件，同时检查数据库操作目录中缺少同名 Rust 实现的 SQL 文件。暂存或指定文件检查仍复核内联 SQL。动态 SQL 的理由由规则 66 检查。

特殊情况可以使用 `boring:reason[73]` 或范围豁免说明。缺少 Rust 实现的 SQL 文件可以按文件豁免。[回归项目](tests/projects/check_rule_73)

### SQLx 离线元数据

规则 75 在完整根 Cargo workspace 检查中，从显式 SQLx 查询宏提取静态 SQL，包括字面量拼接、文件引用以及 unchecked 宏。以 SQLx 使用的精确 SQL 字节（含空白）计算 SHA-256，要求仓库根 `.sqlx/query-<hash>.json` 被 Git 跟踪，JSON 中的 query、hash 和基本字段匹配。文件宏复用本次源码扫描读取的 SQL 字节，重复查询共用元数据核对结果，每个调用点分别处理局部理由。Git 只查询根目录的 `.sqlx`，子项目里的同名目录不能满足主仓检查。迁移 SQL、运行期查询和 QueryBuilder 无需生成该元数据。

`boring check --rule 75` 单独核对完整工作树，不启动数据库、不编译项目。指定文件和暂存检查不执行这项跨文件校验；显式选择 75 时要求完整工作树。可通过局部理由或范围豁免记录例外。静态证据不足的宏别名和条件生成代码以及描述字段与实际数据库的一致性，由 SQLx 原生编译和项目验证覆盖。

规则 76 使用与规则 72 相同的 Cargo 依赖识别，独立提醒项目建立元数据生成和验证流程。使用由当前迁移建立的临时数据库，覆盖所有受支持的 Feature 配置，在适用的 AGENTS.md 记录流程，再通过 `boring exempt 76 --repository --reason <reason>` 确认。

```sh
cargo sqlx prepare --workspace -- --all-targets
cargo sqlx prepare --check --workspace -- --all-targets
SQLX_OFFLINE=true cargo check --workspace --all-targets
```

生成及验证元数据时允许 SQLx 连接临时数据库，离线编译时强制离线。[完整性回归](tests/projects/check_rule_75) · [流程回归](tests/projects/check_rule_76)

### 初始化标准测试环境

`boring check` 只检查初始化状态，不安装脚本或修改 Cargo 配置。`boring init` 按规则目录调用项目适用的初始化程序。目前只有规则 97 提供初始化，`boring init --rule 97` 可单独调用。在采用 SQLx 和 PostgreSQL 的 Unix 工作区根目录执行

```sh
boring check --rule 97
boring init
boring check --rule 97
cargo test --workspace
```

规则 97 与 72 使用相同的 SQLx 依赖证据。初始化创建 [scripts/cargo_runner.py](templates/cargo_runner.py) 和 [.cargo/config.toml](templates/cargo_config.toml)。请将两者连同脚本可执行位一起提交。没有 SQLx 依赖或已有有效的 97 仓库豁免时跳过。选择没有初始化程序的规则返回 2。

- 已经符合要求的文件保留，重复执行不会重写。脚本按内容和可执行位校验，配置按 TOML 结构检查。允许保留其他无关设置。如果已有配置文件缺少 runner，先手动加入下方配置，再执行 `boring init` 生成脚本。
- 自定义文件、符号链接、旧版 `.cargo/config`、其他目标的 runner 或模板漂移都会引发提示。遇到这些冲突时 `init` 保留原文件，返回 1，不创建另一份文件。更新标准模板前，先备份自己的修改，再移走需重新生成的文件。
- 使用不同数据库、其他平台或自有实现时，可用 `boring exempt 97 --repository --reason '项目通过自有 runner 为每个任务准备和清理隔离实例'` 明确记录选择。97 不检查 Git 暂存快照，不替代 72 的运行验收或 96 的逐测试检查。

标准配置让 Cargo 相对于工作区解析可执行文件，适用于工作区成员在各自目录执行测试的情形。

```toml
[target.'cfg(unix)']
runner = "scripts/cargo_runner.py"
```

标准 runner 使用 Python 3.10+。它读取 Cargo 测试二进制旁的 rustc `.d` 依赖信息，识别 `tests/databases/`、`tests/migrations/` 和同名单文件入口。普通目标直接转交原命令。该识别依赖 Cargo 默认构建布局，不能证明自定义目标、其他层级的 Cargo 配置或环境变量实际使用了这个 runner。

每个匹配的测试二进制各自启动一个临时 PostgreSQL 17.12 Podman 容器，绑定随机回环端口，数据保存在 tmpfs。SQLx 再为每个带参数的测试创建独立数据库。运行器保留参数、退出码和原始测试错误，在正常退出、测试失败或初始化报错时清理自己创建的实例。进程被强制杀死或主机故障时仍需外层作业清理。运行器在编译后启动，SQLx 查询宏应预先准备离线元数据。

CI 已有隔离的 PostgreSQL 测试服务时，显式提供 `BORING_TEST_DATABASE_URL`，指向允许 SQLx 管理测试数据库的专用连接。此时不会启动或删除容器，服务提供方负责最终清理。运行器不会把环境中已有的 `DATABASE_URL` 当作数据库测试的管理连接。切勿在测试专用变量中放入生产连接。

[工作区样例](tests/projects/check_rule_97/store) · [命令与生命周期回归](tests/check_rule_97.rs) · [真实 PostgreSQL 示例](tests/projects/check_rule_96/isolated)

### SQLx 项目的 Cargo 测试入口

规则 72 从仓库根 `Cargo.toml` 对应的 `cargo metadata --no-deps` 核对 workspace 成员实际声明的 `sqlx` 依赖，包括重命名、可选依赖和从 workspace 继承的依赖。完整工作树检查或显式选择规则 72 时，匹配的仓库提醒一次。仅有 SQL 文件或未被成员继承的 workspace 依赖声明不会触发该规则。

直接执行 `cargo test --workspace` 应自动完成数据库测试所需的环境准备、测试执行和资源清理。可用规则 97 提供的标准实现。Runner 需要识别数据库测试目标，让普通测试、`cargo run` 和 `cargo bench` 直接执行，在 CI 已提供隔离服务时复用，保留测试退出码，并清理自己创建的资源。SQLx 的受检宏编译可以使用离线元数据。

项目验证实际行为后，可以独立记录完整生命周期的理由。

```sh
boring exempt 72 --repository --reason 'Cargo runner 仅为数据库测试目标启动临时 Podman 数据库，等待就绪、执行测试并清理自有资源，CI 复用独立测试服务。'
```

即使已有 runner 配置，仍需要确认其行为。规则 72 不执行项目脚本或 Podman，也不参与暂存区检查。[回归项目](tests/projects/check_rule_72)

### 每个 SQLx 集成测试独占数据库

规则 96 随 `boring check` 默认执行。一次测试任务可以共用一个隔离的 PostgreSQL 实例，每个测试通过 SQLx 请求自己的数据库。规则 72 负责提醒项目准备实例与兜底清理，96 逐个检查 Rust 测试声明，两者分别豁免。

```rust
#[sqlx::test]
async fn reserve(pool: sqlx::PgPool) -> sqlx::Result<()> {
    let current: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await?;
    assert!(!current.is_empty());
    Ok(())
}
```

- 在 `tests/databases/`、`tests/migrations/` 及同名 `.rs` 集成入口中，识别 `#[test]`、`#[tokio::test]`、`#[async_std::test]`、`#[sqlx::test]`，包括工作区成员、内联模块和并发测试。按源码检查声明，包含被忽略和条件编译的声明。普通辅助函数和其他测试目录不触发。
- 零参数 `#[sqlx::test]` 只提供异步运行环境。96 要求显式的 `#[sqlx::test]`、`async fn` 和非空的类型化参数列表。参数可以使用项目别名，具体类型和数量由 SQLx 与编译器校验。测试可接收连接池、池连接或一对连接配置参数。迁移测试可以用 `#[sqlx::test(migrations = false)]` 自己执行迁移。
- 这条检查不连接数据库，不展开别名宏，也无法证明测试代码实际使用了传入的数据库。测试应使用独立测试实例的管理连接。SQLx 成功后回收测试库，失败后可能保留数据库，外层运行器负责清理自己创建的实例与卷。参见 [SQLx 测试宏](https://docs.rs/sqlx/0.8.6/sqlx/attr.test.html)。
- 其他隔离方式可在测试属性正上方写同缩进的 `// boring:reason[96] 测试运行器为每个测试分别创建和销毁独立数据库。`，也可按文件或目录豁免。使用 `boring check --rule 96` 单独检查，支持文件选择和 `--staged`。

[可运行的 PostgreSQL 示例](tests/projects/check_rule_96/isolated) 在两个独立测试里创建同名表并插入相同主键。在已配置临时测试实例的 `DATABASE_URL` 后，进入示例目录运行 `cargo test -- --nocapture --test-threads=2`，比较打印的两个数据库名。[诊断样例](tests/projects/check_rule_96/review) · [回归断言](tests/check_rule_96.rs)

### SQLx 源码查询

优先使用 SQLx 受检宏 `query!`、`query_as!`、`query_scalar!` 和对应的
`query_file!`、`query_file_as!`、`query_file_scalar!`。这些调用仍参与 SQL 结构检查。
`boring check`、`boring check --staged` 和 `check-sqlx-queries` 都会复核以下写法。

| 编号 | 提醒条件 |
|---|---|
| 16 | 运行期 `sqlx::query`、`query_as`、`query_scalar` 及对应的 `*_with` 函数接收字符串字面量、纯字符串 `concat!` 或字面量路径的 `include_str!`。 |
| 65 | 上面六种宏的 `*_unchecked!` 变体。它们仍检查 SQL，但会跳过部分类型检查。 |
| 66 | 查询函数的其他输入（包括变量和常量名）、`sqlx::raw_sql`、`sqlx::QueryBuilder::new` 或 `with_arguments`。提示复核运行期接口的必要性。 |

在调用正上方写同缩进的独立理由。规则 16 也接受写在多行调用的 SQL 实参正上方。每条理由只解释对应编号，规则 53–60、82–93 仍独立检查。

```rust
let total = sqlx::query_scalar!("SELECT count(*) FROM apples");
// boring:reason[66] 导出列由用户在运行时从允许列表中选择，固定的查询宏无法表达全部组合。
let mut query = sqlx::QueryBuilder::<sqlx::Postgres>::new("SELECT ");
```

仅识别显式 `sqlx::` 路径，不解析导入别名、包装函数或宏展开。boring 不连接数据库，不验证参数或结果类型。
由项目构建执行 [SQLx 的编译期检查](https://docs.rs/sqlx/latest/sqlx/macro.query.html)。更多样例见[回归项目](tests/projects/check_sqlx_queries)。

### Rust 转发函数与单字段结构体

规则 68 复核仅将参数转交一次函数调用或方法调用并直接返回结果的函数。
识别普通函数、impl 方法和 trait 默认方法，包括显式 `return`、括号和异步调用的 `.await`。
每个具名参数须恰好一次作为直接实参或方法接收者使用，允许实参重新排序。
方法接收者可以是路径或字段访问，例如 `self.pool`。
参数转换、额外语句、解构参数、计算接收者以及丢弃返回值的语句不满足这组识别条件。
规则 69 复核源码中恰好声明一个字段的结构体，包括具名字段和元组结构体。
类型别名、枚举和多字段结构体不属于此规则。

在声明正上方写同缩进的独立理由，带属性的声明也可以在第一条属性前写理由。

```rust
// boring:reason[69] 为外部类型提供项目所需的外部 trait 实现，满足 Rust 的孤儿规则。
struct LocalValue(ExternalValue);

// boring:reason[68] 保留旧版本公开函数名，调用者可以逐步迁移。
fn legacy_find(id: UserId) -> User {
    find(id)
}
```

两个规则都默认检查 Rust 源码，支持 `boring check --rule 68,69`、`--staged` 和范围豁免。
AST 只提供结构证据。包装的类型安全、接口适配、孤儿规则桥接、所有权约束等实际职责由项目说明。
[回归项目](tests/projects/check_thin_wrappers)

### Rust 字段封装

规则 78 默认复核直接访问链中的第二个字段，例如 `self.order.customer` 和 `self.orders[0].customer`。字段所属对象管理其内部数据与行为，调用 `self.order.calculate()` 符合这一边界。具名字段和元组字段均适用，读取、借用、赋值以及作为方法接收者的访问采用相同判断。

括号、借用、解引用、索引、问号及只包含一个尾表达式的代码块保持字段访问深度。方法调用、函数调用等计算表达式划定新的访问链。AST 检查定位每条直接访问链的首次跨越；局部变量之间的别名关系和宏展开需要项目判断。

确需访问嵌套的数据结构时，可在访问表达式开始处或首次跨越的字段上一行写同缩进的 `boring:reason[78]`，也可使用文件、目录或仓库范围豁免。

```rust
// The order owns the customer-related behavior.
self.order.calculate_tax();

// boring:reason[78] 保持外部数据传输格式的嵌套结构。
let city = dto.customer.address.city;
```

支持 `boring check --rule 78` 和 `boring check --staged --rule 78`。[回归项目](tests/projects/check_rule_78)

### Rust 类型归属文件

`check-rust-layout [FILES]...` 检查采用 `type_*.rs` 命名约定的 Rust 源码。文件中应有顶层
PascalCase 类型定义，转成 snake_case 后与文件名后缀一致。例如，`HTTPClient` 对应
`type_http_client.rs`。顶层宏调用可能生成归属类型，这类文件缺少可见定义时保留为未知。
规则 12 的类型归属与规则 14 的实现模块检查只对上述类型文件生效。

规则 13 检查所有 Rust 源文件，包括普通函数文件和嵌套模块。带简单 `#[cfg(test)]` 的模块若命名为 `tests_for_*` 或直接声明了 `#[test]` 函数，必须独立成文件。例如 `src/funcs_for_ruff.rs` 中只写 `#[cfg(test)] mod tests_for_run_ruff_input;`，测试放在 `src/funcs_for_ruff/tests_for_run_ruff_input.rs`。实现模块须采用 `impls_for_*` 名称且无条件编译属性。外部模块的路径和可解析性由 Rust 工具链处理。

### Python 显式 Any

`check-python-types [FILES]...` 复用 Ruff 的 `ANN401` 检查显式 `Any` 类型标注。可用 `--ruff` 指定程序路径。类型别名与运行时验证需要项目证据。

### 声明层重复调用

`boring check --rule 108` 按每个 Git Hook 和每个 GitHub Actions job 分别计数。完整工作树检查默认启用。一个 job 的多个 `run` 步骤合并计数，同一个脚本调用两次也会报告。不同 job、不同 Hook 可以复用同一入口。平台的 `uses` 步骤不计数。规则 32 和 33 仍负责比较两侧的脚本路径集合。

例如，同一个 job 先运行 `python3 scripts/main.py lint` 再运行 `python3 scripts/main.py test` 会触发 108。可以改成一次 `python3 scripts/main.py ci`，在 Python 工作流中组合两项检查。参见[正反例](tests/projects/check_rule_108)。

只统计可静态解析到 Git 跟踪文件的 Python、sh、bash 和直接路径调用，支持同一行用分号、管道或 && 串联，也统计分支中静态可见的调用点（包括互斥分支）。动态路径、含 cd 等目录切换的命令块及显式指定的其他 shell 不在保证范围内。零次可解析调用不会触发 108。本仓另有[结构回归](tests/check_rule_108.rs)核对每个入口。

### 类型忽略注释与有效代码行

`boring check` 默认包含规则 109、110。用 `boring check --rule 109,110` 单独运行。可指定文件，也可用 `--staged` 只读取暂存版本。两项都支持按文件、目录记录理由。

**109 · Python 类型忽略。** 对 Python 注释中的 `# type: ignore`、`# pyright: ignore` 以及带方括号错误码的形式逐行提醒。只识别真实注释，跳过字符串、文档字符串和讨论指令的普通文字。保留例外时，在正上方用同缩进写 `# boring:reason[109] 第三方存根缺少运行时已验证的协议方法。`。每个理由只覆盖紧接着的一行。

**110 · Rust 和 Python 文件长度。** 每个含代码的物理行计一次，排除空行、纯注释行、Rust 文档注释、嵌套块注释和 Python 模块、类、同步及异步函数开头的 docstring。行尾注释不增加计数。普通多行字符串中的非空行照计，包括嵌入的 SQL。BOM 和文件末尾的换行符不会额外增加行数。

| 有效代码行 | 每份文件的提示 |
| --- | --- |
| ≤ 400 | 通过 |
| 401–500 | 复核文件是否只负责一件事 |
| ≥ 501 | 建议优先考虑按职责拆分 |

每个文件最多提示一次，同时给出有效行数和物理行数。提示定位到第一行代码。保留完整文件时，在第一行代码之前用独立行说明原因，例如 `// boring:reason[110] 协议表按传输顺序生成，拆开会使字段顺序难以复核。`。Python 用 `#`。机器只核对行数和理由位置，拆分决定由审查者作出。[验收项目](tests/projects/check_source_lines) · [边界回归](tests/check_source_lines.rs)

Rust 模块在内部文档里声明 `theme:` 时，规则 27 检查排列顺序。文件首行写唯一的 `//! theme: <主题>`，下一行用 `//!` 写职责说明，可以继续写多行模块文档。内联模块从左花括号的下一行开始，同样按此顺序写文档。没有主题声明的模块跳过这项顺序检查，原有代码归属检查继续生效。

文件级 `boring:reason[110]` 可选。带主题的文件若写了这条理由，模块文档与它之间恰好空一行，理由独占一行并写在代码之前。规则 27 报告排版问题，规则 110 独立复核有效行数。没有理由时可直接接代码。字符串、外部文档注释和普通注释中的示例不会触发主题检查。

```rust
//! theme: protocol
//! 按协议顺序集中声明操作码，方便逐项核对。

// boring:reason[110] 拆分会打断操作码与协议字段的顺序对应。
use std::io;
```

### Python 工程脚本

`check-python-scripts FILE.py [FILES.py]...` 复用 Ruff 检查明确选定的工程脚本。在 Git 仓库内运行时，显式传入的路径也遵守仓库的 `skip_directories`。如果所有路径都被排除，就不会启动 Ruff。检查缺少的函数标注、`subprocess.run` 的失败处理（规则 20），以及部分未使用上下文管理器的文件打开调用。可用 `--ruff` 指定 Ruff。格式和类型分别由项目直接运行 `ruff format --check` 和 Pyright。真实失败传播和清理仍需运行证据。

规则 20 只接受两种形式。调用写明 `check=True`，或者写明 `check=False` 并赋给单个变量，下一条独立语句直接调用同一变量的 `check_returncode()`。允许类型标注、空行和注释。省略参数、传入变量、只判断返回码、延后检查和链式调用都会报告。RustPython 在检查副本中隐藏不符合约定的关键字，Ruff PLW1510 负责解析导入别名和同名遮蔽。源码保持原样。

### 逻辑嵌套

`check-nesting [FILES]...` 对 Rust 和 Python 的分支及循环给出 `NESTING_DEPTH` 复核提示。
`--max-depth` 默认为 2。检查在超过门槛的控制结构处报告。Rust 的 `else if` 和 Python 的
`elif` 都与前一条件处于同一层。新函数重新计数。Python 的 `try` 和 `with` 保持当前深度，
Python 表达式和 Rust 宏展开由当前语法检查范围留给人工审查。

### 全仓检查

`boring check` 并发执行适用的内置源码规则，按规则号汇总结果。退出 0 表示通过，1 表示仍有诊断，2 表示执行错误。`--format json` 保留诊断数组。需要复现单条规则时用 `--rule 22`，需要只读 Git 索引时用 `--staged`。

项目判断类规则及需要特定输入的检查，例如 SQLx 工作区、工程脚本或 reviewer 决策，仍由项目显式选择适用范围。嵌套深度交给 Clippy 和 Ruff。原有子命令及 `check --rule 6` 可用于兼容旧用法。

本仓库启用 Clippy 的 `excessive_nesting`、`needless_collect` 及 Ruff 的 `PLR1702`、`C419`。CI 在临时项目中用正常样例和反例验收配置。只接受指定行上匹配的诊断，编译和启动失败会报错。规则 24、25 继续检查源码中显式的物化与循环分支，行内理由可以记录为何需要保留该做法。

### 循环、物化与匿名元组

- `boring-linter check-loop-usage [FILES]...` 提示可识别的容器构造及物化 API（规则 24），以及循环体里的分支（规则 25）。Rust 检查标准库容器和物化 API 的源码写法，以及 Python 内建调用。显式第三方容器路径和第三方专属容器名由 reviewer 审查。未限定的同名方法、容器仍是需要复核的候选；别名和隐藏在函数内部的分配需要独立证据。
- `boring-linter check-tuples [FILES]...` 提示匿名元组的构造、类型和解构（规则 26）。Rust 的单元 `()` 可以保留。

默认使用惰性迭代器。需要物化时，逐处说明完整集合或缓冲区的必要性、用途和空间上界。排序、去重、需要反复读取的计算缓冲区都是需要结合实际算法解释的情形。

在诊断行正上方用同缩进的独立注释写 `// boring:reason[24] 需要全量排序。输入最多 500 条。`，Python 用 `#`。可连续写多条对应不同规则，整组理由与目标行的缩进必须一致。空行、普通注释、缩进变化或无效编号都会中断这组理由。编号用不带前导零的正整数，例如 `24`。同一位置的注释理由与 `boring.lock` 豁免二者满足其一即可。linter 核对编号和可见理由，理由能否解释需求与上界由 reviewer 判断。

### Rust 和 Python 具名结果

`check-rust-results [FILES]...` 对 Rust 函数、固有方法和源码中声明的 trait 方法直接写出的多元素元组返回值给出复核提示。
检查也识别源码里写成 `Result<元组, E>` 的成功值，支持 `std::result::Result` 和
`core::result::Result`。复核聚焦成功载荷，trait 签名在声明处报告。实现中另行声明的函数和 trait 仍参与检查。
裸写的 `Result` 按语法识别，类型别名和宏不展开。返回项是否构成应具名的业务结果由审查判断。

`check-python-results [FILES]...` 复核 Python 模块顶层函数及类体直接声明的同步和异步方法写出的
`tuple[T1, T2]` 和 `typing.Tuple[T1, T2]` 返回标注。变长或解包的元组不触发检查。
检查按显式类型写法取证。字符串标注、别名、推断类型和方法体里的局部函数留给审查。

### Rust 和 Python 魔法字面量

`boring-linter check-literals [FILES]...` 遍历选定 Rust 和 Python 源码的 AST，提示直接写在逻辑里的字符串和数值，包括赋值、调用参数、条件及模式。Rust 字符也参与复核。提示表示该值值得确认是否有可命名的含义。用枚举或常量表达领域含义，协议约定等有意保留的值可按规则 22（Rust）或 23（Python）记录豁免。

Rust 的具名 `const`、`static`、关联常量和枚举判别值无提示。宏展开和属性元数据不在源码遍历范围内。Python 从明确的模块或类常量命名、可识别的枚举成员、类型注解和文档字符串区分定义与使用。格式化字符串的动态表达式参与检查。

### Rust 和 Python 字符串分派

`check-rust-strings [FILES]...` 和 `check-python-strings [FILES]...` 分别复核
两种语言的 `match` 中无守卫的字符串字面量分支。
同一 `match` 中按解码后的值去重，默认至少 3 个不同值时提示，可用 `--min-values`
调整。外部协议边界和业务枚举可能采用相同写法，是否需要具名类型由审查判断。

### Rust 模块归属

规则 64 检查 Rust 模块上的 `#[path = "..."]`，包括嵌套在 `cfg_attr` 中的重定向。
在 `tests/databases/main.rs` 中写 `mod query;`，在同级的 `query.rs` 中写 `mod apples;`，
再把子模块放在 `query/apples.rs`。生产代码和测试使用同一套约定。
该规则检查源码中写出的模块属性，不展开宏，不检查 Cargo 依赖路径。默认启用，支持
`boring check --rule 64` 和 `--staged`，不可豁免。[回归项目](tests/projects/check_module_paths)

`boring check` 对仓库根目录有 `Cargo.toml` 的项目运行规则 27，也可显式运行
`boring check --rule 27`。需要 Rust 工具链的 `rust-analyzer` 组件。检查用 Cargo
提供的 target 入口遍历实际模块，通过 rust-analyzer 解析外部模块声明和 `impl` 的
`Self` 类型。归属按 `mod` 声明计算。分析的是当前工作树，
因此该规则不适用于 `--staged`。
规则 27、46、47、48 在单次检查中共用一个 rust-analyzer 会话。相同文档、位置和查询方法的唯一解析结果最多缓存 256 条，检查结束即释放。单次请求等待上限为 30 秒，会话总等待预算为 90 秒。超时会报告分析未完成。

- `type_<名称>` 声明对应的类型。可解析到本 crate 的 `impl` 应放在类型所在模块或子模块。
- `impls_for_<目标>` 可用类型名，也可按主题命名。例如 `impls_for_validation` 用
  `//! theme: validation` 加一行解释为何这些实现放在一起。每个可解析的 `impl` 仍须位于
  它的 `Self` 类型所在模块或其子模块。
- `funcs_for_<目标>` 声明代码归属。函数模块放在目标模块下；
  `funcs_for_` 模块用 `//!` 文档解释函数为何放在一起。按主题命名时，
  如 `funcs_for_normalization`，加一行 `//! theme: normalization`，再另起一行写理由。
  模块归属从 `mod` 声明读取。
- `tests_for_<目标>` 和 `test_support_for_<目标>` 各声明一个目标，放在目标模块下。
  有同名候选且无法唯一定位时给出警告。检查验证模块位置。

规则 44 提醒 Rust 项目明确测试的放置约定。对外 API 验收和端到端测试放在 crate 根的
`tests/`，依赖实现细节的单测放在实现附近的 `tests_for_`。把约定写进适用的
`AGENTS.md` 后，可以用 `boring exempt 44 --repository --reason '说明约定所在位置'`
记录理由。

### 强类型与数据边界

`boring check` 在有对应项目配置的工作树中运行规则 10 和 11 的临时正反例。
Rust 使用 Cargo 清单里的 Clippy lint 级别和项目的 `clippy.toml`，检查是否限制标准库 `Any`。
Rust 按选中源码最近的 Cargo 清单验证，只有显式声明 `[lints] workspace = true` 的成员才继承工作区策略。探针只编译临时包，不能证明真实构建里所有目标的属性和命令行覆盖。
Python 让 Ruff 以每个选中源文件的路径读取嵌套配置和文件级忽略，验证 `ANN401`。探针通过隔离模式启动，向 Ruff 传入固定的正反例。仓库内同名模块和 `PYTHONPATH` 不参与嵌入脚本的模块搜索。
探针需要 Python 3.11 或更新版本以及对应的原生工具。
用 `--rule 10` 或 `--rule 11` 可显式运行探针，`--staged` 仅运行可从索引验证的检查。
项目源码里的发现由 Clippy、Ruff 的正常运行报告。

### Shell 与 Python 脚本占比

规则 30 比较 Git 已跟踪的 Shell 和 Python 文件，计算 `Shell 行数 / (Shell 行数 + Python 行数)`。
统计当前工作树里仍存在的普通文件，忽略空行和整行 `#` 注释。支持常见 Shell 后缀、`.py`
以及带有可识别 shebang 的无后缀脚本。默认上限 50%，超出时提示两种语言的行数。

`boring check --rule 30 --max-shell-percent 30` 可单独运行。也可在传给 `--config`
的 JSON 中写 `{"max_shell_percent":30}`。命令行覆盖配置。规则以仓库为范围，读取工作树，
包括已跟踪文件尚未暂存的修改。

### 工程脚本的注解、Ruff 配置和入口复用

`boring check` 默认检查 `scripts/` 下的 Python 文件和可解析的工程入口所调用的 Python
脚本。可以用 `boring check --rule 31 FILE.py` 指定其他工程脚本。

- 规则 31 提示普通变量的首次赋值缺少显式注解。类型正确性由项目的 Pyright 或 mypy 检查。
- 规则 32 和 33 分别报告 GitHub Actions 与 pre-commit 中只有一侧能解析到的脚本调用。
  仓库目录按工作流的 `working-directory` 和 Git 的 hooks 路径解析。动态路径和复杂 Shell
  控制流由审查处理。可用 `boring exempt 32 --file scripts/publish.py --reason '发布任务由 CI 执行'`。
- 规则 34–43 逐条验证 Ruff 的九项 `ANN` 诊断和 `SIM115`。探针按脚本路径使用项目设置，
  因此也会检查该文件的忽略项。每条可分别按文件或目录豁免。
- `boring ruff-config` 打印固定 Ruff 版本的严格配置模板。模板明确选择与 Ruff 格式化器
  兼容的规则组合，供项目审查后采用。

### Rust 参数借用

规则 50 提醒优先使用引用，除非参数类型实现 `Copy`。明确的引用、常见标量、裸指针
和函数指针直接通过。其他按值参数按源码语法提示复核，由 AI 或 reviewer 判断类型是否
实现 `Copy` 以及是否需要取得所有权。保留按值传递时，在参数所在行正上方以相同缩进写
`// boring:reason[50] 理由`，也可以记录锁文件豁免。trait 方法在声明处检查。

规则 51 检查含有 `let mut` 局部绑定（包括解构模式）的最近代码块。
在该块的闭合花括号所在行写 `// boring:reason[51] 理由`，或者在闭合花括号
正上方单独写这条注释，解释哪些操作需要当前作用域，以及什么条件改变后可以缩小。
同一块内多个可变绑定共用说明。

```rust
let result = {
    let mut buffer = String::new();
    append_header(&mut buffer);
    append_body(&mut buffer);
    buffer
    // boring:reason[51] 两个阶段依次写入同一缓冲区，必须保留到第二次写入结束。
};
```

规则 52 提醒 Rust 项目在适用的 `AGENTS.md` 记录内存复用、生命周期及惰性迭代约定。
优先选择 O(1) 额外空间的流水线，物化时明确说明必要性和内存增长上界。
评估后用 `boring exempt 52 --repository --reason '说明约定所在位置和评估结果'` 记录理由。
该提醒由 AI 和 reviewer 审查 AST 无法直接识别的内存操作。

### Rust 性质测试

规则 49 提醒 Rust 项目在适用的 `AGENTS.md` 明确何时用 `proptest`，并优先
覆盖端点值、奇异值和生成样本。评估后可用
`boring exempt 49 --repository --reason '说明约定所在位置和评估结果'` 把理由写入
`boring.lock`。用 `cargo test` 执行项目测试。

### Rust 函数的单元测试与性质测试

在 Cargo 工作区根目录运行 `boring check`，或用 `boring check --rule 94,95` 单独检查。规则 94 要求每个生产函数有独立单元测试，95 要求独立性质测试。两者共用一个 `tests_for_<函数名>` 子模块，各自核对声明。已有的 49 仓库约定不能替代函数测试。

```rust
// src/lib.rs
fn whole_minutes(seconds: u32) -> u32 {
    seconds / 60
}

#[cfg(test)]
mod tests_for_whole_minutes;
```

```rust
// src/tests_for_whole_minutes.rs
#[test]
fn rounds_down() {
    assert_eq!(super::whole_minutes(119), 1);
}

proptest::proptest! {
    #[test]
    fn remainder_is_less_than_one_minute(seconds in 0u32..86_400) {
        let minutes = super::whole_minutes(seconds);
        assert!(seconds - minutes * 60 < 60);
    }
}
```

- 规则 94、95 识别内联和外部测试模块。默认同时启用规则 13，测试体应放入上面的独立子文件，并在父模块声明。未接入父模块、放在无关模块下、标记为 `#[ignore]` 或禁用测试框架的用例不计入覆盖。条件编译无法静态确认时保留提醒。
- 94 识别直接声明的 `#[test]`、`#[tokio::test]`、`#[async_std::test]` 和 `#[sqlx::test]`。95 识别 `proptest!` 或 `proptest::proptest!` 内带测试属性和参数的具名性质。宏生成的性质不重复计作普通单测。示例项目将 `proptest = "1"` 放在 `[dev-dependencies]` 下。
- 从 Cargo 库和二进制目标沿普通模块声明查找公开、私有及局部函数、方法、关联函数和 trait 默认实现。没有函数体的签名、测试专用模块、测试辅助模块和集成测试不会递归产生义务。同一模块中多个类型都有 `new` 时，分别使用 `tests_for_order_new`、`tests_for_invoice_new`。仍然重名时不能用一个模块同时通过。
- 在生产函数或其属性正上方写 `// boring:reason[95] 此函数只返回固定常量，没有可生成的输入。` 可单独解释缺少性质测试。94 同理。两个理由可连续写，也可分别按生产文件或目录豁免。数据库操作文件中的 Rust 函数仍需独立考虑 94、95，规则 61 核对的是另一份集成测试。
- 这两条需要完整 Cargo 工作树。指定文件或 `--staged` 时默认跳过，显式请求会提示使用完整扫描。检查不展开任意宏，不跟随 `#[path]`，也不执行测试。模块中的声明不能证明断言正确、调用了目标函数或覆盖了所有分支。

[单测项目](tests/projects/check_rule_94/quotas) · [单测回归](tests/check_rule_94.rs) · [性质测试项目](tests/projects/check_rule_95/timekeeping) · [性质测试回归](tests/check_rule_95.rs)

### Python 测试

有 `pyproject.toml` 和 Python 源码时，规则 28 提醒项目评估哪些不变量需要用
Hypothesis 验证。确认后用 `boring exempt 28 --repository --reason '说明判断'` 保存理由。
也可以用 `boring check --rule 28` 显式查看提醒。

需要实际执行测试时，用 `boring check --rule 29`。它在仓库根目录调用当前环境的
`python3 -m pytest`。收集或执行失败时保留 pytest 输出。规则 28 的理由不会豁免执行失败。

### 意图注释

`check-intent-comments` 为 Git 工作树中的 Rust 和 Python 文件提示值得复核的意图注释。它从语法树定位候选语句和声明，诊断给出行号。只有占位词的注释或文档字符串（如 `TODO`）无法满足提示。注释是否解释了意图，由人判断。

- `--boundary blank-line,brace,indentation,keyword` 是默认信号列表，可以只选其中几项。空行需在两条实际语句之间。花括号只适用于 Rust，`--brace-depth` 默认 2，普通函数或方法的主体记为第 1 层。
- `--indent-depth` 默认 2，`--indent-width` 默认 4 个空格，一个 tab 计为一级。Rust 检查相邻语句的等级变化，Python 检查进入更深语句组时的首句。所有深度和宽度参数均为正整数。
- `--rust-comment-keyword` 默认 `struct,enum,trait`，`--python-comment-keyword` 默认 `class`。可独立覆盖，例如 `--boundary keyword --rust-comment-keyword enum --python-comment-keyword class`。Rust 声明上的文档注释，以及 Python 类和函数的 docstring，可以满足对应候选点。Rust 编译器另行检查公开项的文档。

### 循环与分支的意图注释

规则 81 随 `boring check` 默认执行，也可用 `boring check --rule 81` 单独检查。每个循环和分支都要说明目的，单行守卫也要写。解释约束、终止条件或判断错误的后果，避免把代码翻译成自然语言。

- Rust 检查 `for`、`while`、`loop`、`if`、`else if`、`else`、`match` 和每个匹配臂，包括 `if let` 和 `while let`。`let … else` 和匹配守卫也分别检查。检查范围为 syn 能直接解析的源码，宏展开生成的控制流需要人工复核。
- Python 检查 `for`、`async for`、`while`、`if`、`elif`、语句的 `else`、`match` 和各个 `case`。推导式中的循环和过滤条件独立计数。条件表达式按一次判断计数。
- 在紧邻上方、同缩进的独立行写 `//` 或 `#` 注释。多个判断共用一行时，可在上方连续写多条说明，每个位置消耗一条。Rust 的 `else if`、`else`、`let … else` 及 Python 的 `else` 也接受块内首行缩进更深的注释。空注释、仅含 TODO 或 FIXME 的占位、行尾注释均无效。范围豁免沿用 `boring.lock`。
- 循环内分支仍受规则 25 约束。一条有正文的 `boring:reason[25]` 可以同时满足两条规则。规则 17、18 独立检查布局边界。注释质量由审查者判断。

```rust
// 输入按时间排序，找到首个有效样本后即可停止。
for sample in samples {
    // boring:reason[25] 每个样本的校验状态独立，损坏的样本会污染统计结果。
    if sample.is_corrupt() {
        continue;
    }
    return Some(sample);
}
```

[回归项目](tests/projects/check_rule_81)

### 回归小项目

[tests/projects/](tests/projects/) 按测试模块和测试目的组织输入文件。比如打开
[复合外键项目](tests/projects/check_database_adversarial/recognize-members-of-a-composite-foreign-key/ledger.sql)，
可以看到外键覆盖了两列，另一个引用列 `channel_id` 缺少约束。
[对应测试](tests/check_database_adversarial.rs) 核对规则号和行号。单独运行这个场景用

```sh
cargo test --locked --test check_database_adversarial composite_keys_cover_exactly_the_declared_local_columns -- --exact
```

测试把样例复制到独立的临时 Git 仓库，结束时清理。仓库根目录的 `boring check` 按 `skip_directories` 跳过样例源码，继续检查测试驱动和辅助代码。
要复现某个项目的结果，请运行对应的测试，直接在样例目录执行检查会沿用顶层 Git 仓库。

### 本地、Hook 和 CI 验证

从仓库根目录运行下列命令。CI 使用相同的 Python 入口，并将 Rust 工具链固定为 1.92。

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r scripts/check-requirements.txt
.venv/bin/python scripts/main.py check
```

本仓库的提交、推送和 CI 通过 [scripts/gate.py](scripts/gate.py) 运行相同的全量 `cargo run --locked --quiet -- check`，任何非零退出码都会阻断。提交检查完整索引树，推送检查每个不同的待推送目标树（忽略删除），CI 检查检出的 HEAD。门禁使用独立临时工作区，按目标树构建，未暂存的本地修改不能替代待提交内容。两个 Hook 分别调用 `scripts/main.py pre-commit` 和 `scripts/main.py pre-push`。提交继续运行 Ruff 和 Clippy，推送再跑完整仓库回归。CI 用 `scripts/main.py ci --prepare` 安装工具、执行同一套回归并追加 rust-analyzer 用例。本地复用已有环境时省略 `--prepare`。合并前的强制拦截还取决于远端分支保护是否要求 CI 通过。请把 Ruff 放在 PATH 中，或设置 BORING_LINTER_CHECK_RUFF。启用两个钩子可运行以下命令。

```sh
git config --local core.hooksPath .githooks
BORING_LINTER_CHECK_PYTHON="$PWD/.venv/bin/python" git push
```

发布任务分别调用 `scripts/main.py pin` 固定版本来源和 `scripts/main.py release --prepare` 发布并验收两个命令。旧入口 `scripts/check.py --installed-linter PATH` 仍可单独复验安装结果。

### 增量接入

运行 `boring check --patch-only` 比较 HEAD 和工作树，或用 `boring check --staged --patch-only` 比较 HEAD 与暂存区。新增文件先用 git add 登记。只解析 Git 差异中的源文件，按修改后行号保留每段改动及前后各一行。纯删除保留断点两侧各一行。邻行已有问题也会报告。依赖全仓的规则请单独执行完整检查。

Windows x64 用户可在 PowerShell 7.3 以上运行仓库中的 `pwsh -File scripts/install.ps1`。脚本直接下载公开 Release，无需登录。默认安装到 `$HOME/.local/bin`，已有命令时请选择新的 `BORING_LINTER_INSTALL_DIR`。两个命令使用相同的可执行文件。Windows 和 macOS 从 v0.5.22 起提供独立的压缩包与同名 .sha256 文件。
