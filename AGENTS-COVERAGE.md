# 历史条款、完成情况与决策

本清单追溯 [历史 AGENTS.md](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md) 的 Git blob `40b9136c9ee7d967c87096faecf4301265e5280f`，按原文顺序保留 32 个二级小节及后续讨论决定。每条链接跳转到固定快照里的原文。现行规范以 boring-linter 维护者已确认的 [规则声明](src/rules)、README 和回归用例为准，包括在原始条款基础上独立制定的规则。

本文记录 [v0.3.2](https://github.com/jcfangc/boring-linter/releases/tag/v0.3.2) 的覆盖范围和已讨论的边界。源码诊断以可观察的语法事实为依据。[发布验收](https://github.com/jcfangc/boring-linter/actions/runs/49282993384)

### v0.5.22 复核范围

规则 24、25、26 的独立命令读取选中的工作树文件。统一入口 `boring check --rule 24,25,26` 也支持 `--staged`。见 [源码理由回归](tests/check_source_reasons.rs)。只有实际运行且适用于所选语言的规则能给出检查证据。未选择的检查没有通过结论。行内理由说明作者留下了解释，是否足以支撑内存开销、分支必要性和外部契约由审查员复核。

脚本占比、局部变量标注、包名前缀、借用边界、作用域、数据库组织和模块路径约束都是项目选定的政策。现行强度和可确认范围分别见 [规则声明](src/rules) 和 `boring rules --format json`。历史条目与当前行为存在差异时按现行声明及对应回归复核。

## 全局动作审查规则

第 01、02 条共用一个仓库级提醒。`check-review-workflow` 提示项目明确 reviewer 要求。用 `exempt 1 --repository --reason` 记录处理方式，`boring.lock` 持久化理由。[回归小项目](tests/check_review_workflow.rs)

boring-linter 只检查能从源码 AST 直接得到、且足以支撑诊断的事实。审查过程、会话设置、Git 审查记录和提交正文属于工程流程。这里保留原文索引。

| 上游条款 | 决策 |
| --- | --- |
| 01 [审查单元与节奏](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L3) | 仓库级提醒，由 AI 或 reviewer 执行审查与复审。 |
| 02 [Reviewer 配置与会话复用](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L26) | 共用提醒，由 AI 和会话系统落实配置、会话复用与只读权限。 |
| 03 [Commit 审查与粒度](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L32) | 规则 3 提醒 AI 审查暂存 diff 和提交粒度，可单独记录豁免。 |
| 04 [Commit 正文](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L39) | 规则 4 提醒 AI 适配项目的 `commit-msg`，落实四前缀格式校验，可单独记录豁免。 |

仓库级提醒只接受仓库豁免。`source_scoped` 规则可按文件、目录或仓库范围豁免。[范围与指纹回归](tests/check_scoped_exemptions.rs)

## 通用工程规范

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 05 [字符串与枚举](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L54) | 复核直接写在逻辑里的数值和字符串 | `check-literals` 遍历 Rust/Python AST，规则 22、23 给出候选复核提示。[回归项目](tests/check_literals.rs) | 有具名语义时使用枚举或常量。外部约定和合法例外由项目确认。 |
| 06 [逻辑嵌套与文件长度](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L58) | 委托嵌套检查 | 项目使用 Clippy 和 Ruff；[正反例验收](scripts/check_native_policy.py)检查启用后的诊断位置。 | 接受原生块计数方式。规则 6 仍可显式调用。 规则 110 默认按 Rust 和 Python 有效代码行计数，401 行复核，501 行建议拆分。注释、空行和 Python docstring 除外。 |
| 07 [循环与内存性能](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L70) | 复核循环内分支和显式物化 | `boring check` 并发运行源码检查。项目另外启用 Clippy `needless_collect` 和 Ruff `C419`。规则 24 提示标准库容器构造与物化 API 的源码候选，规则 25 提示循环体内的分支。[回归项目](tests/check_source_reasons.rs) | Rust 和 Python 按源码形状识别。自定义容器、封装后的缓冲及真实资源上界需要独立证据。可用行内理由或锁文件豁免。 |
| 08 [具名结果与 DTO](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L76) | 复核匿名元组 | **已发布** `check-tuples`，规则 26 提示 Rust/Python 源码中可见的匿名元组构造、类型和解构。原有返回值专项命令仍可用。[回归项目](tests/check_source_reasons.rs) | 优先使用具名类型。外部接口要求使用元组时可写行内理由或记录锁文件豁免。 |
| 09 [强类型与数据边界](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L80) | 验证原生工具限制显式类型逃逸 | `boring check` 通过临时正反例验证 Clippy `disallowed_types` 和 Ruff `ANN401`。 | 数据边界的运行时验证由项目取证。 规则 109 默认核对 Python 注释中的类型忽略指令。 |
| 10 [通用目录职责](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L90) | 核对声明的 Rust 模块归属 | 规则 27 通过 Cargo target 和 rust-analyzer 定位模块及 `impl` 的类型，检查函数、测试及测试辅助模块位置。项目另加规则 64，禁止 Rust 模块使用 `#[path]` 重定向。[回归项目](tests/projects/check_module_paths) | 业务职责和集成测试不变量由项目审查。 |
| 11 [测试](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L94) | 核对性质测试的选择和 pytest 执行 | 规则 28 提醒项目评估是否需要 Hypothesis，可记录仓库级豁免。规则 29 显式运行 pytest。 | 性质测试需求由项目判断。 |
| 12 [工程自动化脚本](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L98) | 核对工程入口、脚本类型、命令失败传播、资源清理及入口复用 | 规则 30 检查已跟踪 Shell 与 Python 的行数占比，可配置阈值。规则 31 检查变量显式注解，32–33 比较两侧静态脚本调用，34–43 逐项探测 Ruff ANN 和 SIM115。**已发布** `check-python-scripts` 复用 Ruff 核对标注、子进程显式失败传播（规则 20）及部分文件上下文。本地候选将格式和类型检查移交给 Ruff 与 Pyright 原生命令。发布脚本在 CI 中自检。[PR #24](https://github.com/jcfangc/boring-linter/pull/24) 本地、可选 Hook 与 CI 共用 `scripts/check.py`。[PR #37](https://github.com/jcfangc/boring-linter/pull/37) | 继续只覆盖明确选定的工程脚本。显式 `check=False` 要求下一条语句对同一结果调用 `check_returncode()`，见 [issue #34](https://github.com/jcfangc/boring-linter/issues/34)。临时目录与外部资源清理仍需验证。Hook 可选启用，检查当前工作树。 |

## Rust 代码组织

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 13 [总原则](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L109) | 总则 | 第 10 条的规则 27 已核对可观察的 Rust 模块归属。 | 职责边界与调用组织由项目审查。 |
| 14 [文件与模块命名](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L115) | 源码检查 | `check-rust-layout` 比较可见 owner 类型名并识别内联测试和实现模块。 | 规则 27 支持带主题说明的 `impls_for_`，通过 rust-analyzer 核对 `Self` 类型归属。测试辅助沿用 `test_support_for_`。规则 44 提醒项目明确对外验收、端到端测试和专属单测的放置约定。 |
| 15 [crate 顶层](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L131) | 源码检查 | `check-rust-single-domain` 读取入口中的直接 `domain_*` 模块声明。 | 规则 45 核对 `crates/<分组>/` 与 crate 名前缀的对应关系，46–47 核对两个及以上模块使用的常量及错误类型位置，48 检查共享错误的 thiserror 派生。 |
| 16 [Rust 个人偏好](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L139) | 由原生工具与项目验收 | 规则 49 提醒项目在 AGENTS.md 记录 proptest 约定，可按仓库豁免。规则 50 提醒 Rust 函数优先借用参数。规则 51 检查可变局部绑定所在代码块的作用域说明。规则 52 提醒项目明确惰性迭代优先、内存复用和显式物化理由约定。 | 用 Cargo 运行性质测试和文档 lint。性能以基准取证。 |

## Rust 数据库后端规范

当前项目另有[从 Rust 到 PostgreSQL 的审查依据](REFERENCE.md#从-rust-到-postgresql-的审查依据)。规则 85–87 将可变范围、显式物化和自动执行的理由落实到 SQL 语法树。检查结果不证明业务不变量、实际权限或并发正确性。

本分支补充了项目自己的 [PostgreSQL 规则 53–60](REFERENCE.md#postgresql-表声明与查询)。声明位于 SQL 文件头。表、列、引用和物化依据由项目显式给出，语法树提供交叉核对的证据。下表保留上游条款的原始验收边界。[数据库回归](tests/check_database.rs) · [对抗回归](tests/check_database_adversarial.rs)

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 17 [基本原则](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L149) | 测试环境独立于部署、复核简单包装 | 规则 67 提醒开发或 CI 负责测试库的创建、测试执行和清理，按仓库记录理由。规则 68、69 通过 Rust AST 复核直接转发函数及单字段结构体，要求局部理由或范围豁免。[回归项目](tests/projects/check_database_isolation) · [包装回归](tests/projects/check_thin_wrappers) | 编译期校验及迁移测试由相关规则和工具链覆盖。包装的必要性由项目说明。数据恢复策略、业务语义及实际环境隔离由项目验证，数据恢复不单设 linter 规则。 |
| 18 [操作语义与目录](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L156) | 操作类别、操作测试镜像 | 规则 70 根据 SQL AST 复核 query 中显式写入和完整操作中缺少写入证据的 mutation；71 核对显式读写集合的关系目录；规则 61 核对操作与测试文件的相对路径和接入。[分类回归](tests/projects/check_rule_70) · [关系目录回归](tests/projects/check_rule_71) | 规则 73 复核静态 SQL 外置、实际同名文件引用及操作 SQL 的 Rust 对应文件。[配对回归](tests/projects/check_rule_73) 规则 74 提醒在适用的 AGENTS.md 中明确共享代码职责命名与最近公共祖先归属，并记录仓库级豁免。[回归项目](tests/projects/check_rule_74)动态 SQL 与业务语义由项目复核。 |
| 19 [SQL 与类型校验](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L180) | 验证静态 SQL 的编译期检查、动态 SQL 绑定及数据库约束 | 规则 16 复核运行期接口中的静态 SQL，65 复核未完整检查类型的宏，66 复核其他查询输入、原始 SQL 和查询构造器。[回归项目](tests/projects/check_sqlx_queries) | 复用 SQLx 编译器。动态 SQL、安全绑定、业务不变量及约束由项目提供语义和数据库测试证据 |
| 20 [SQLx 离线元数据](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L187) | 查询元数据齐全性、离线验证 | 规则 75 核对显式 SQLx 查询宏的精确 SQL 哈希和 Git 跟踪的根 .sqlx 元数据。规则 76 提醒项目使用临时数据库生成及验证元数据，确认离线编译。[完整性回归](tests/projects/check_rule_75) · [流程回归](tests/projects/check_rule_76) | SQLx 原生工具验收实际描述字段和所有受支持的 Feature 配置。 |
| 21 [结构与迁移](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L201) | 迁移测试声明 | 规则 62、63 分别核对逐文件测试和全量迁移测试。规则 77 通过 PostgreSQL AST 复核结构变更应位于迁移 SQL 文件。[回归项目](tests/projects/check_rule_77) 规则 79 提醒复用项目自身 SQLx API 校验迁移文件及新版本顺序。规则 80 核对冻结基准的历史迁移路径与字节。[原生验证](tests/projects/check_rule_79) · [历史冻结](tests/projects/check_rule_80) | 实际重建、升级和幂等性由项目使用目标数据库验证。 |
| 22 [操作语义与并发](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L209) | 复核冲突更新、行筛选和写入返回值 | 规则 82 通过 PostgreSQL AST 逐处提醒 `INSERT … ON CONFLICT … DO UPDATE`。可改为追加记录、指定冲突目标并使用 `DO NOTHING`，或用局部理由、文件或目录豁免说明覆盖的必要性。[回归项目](tests/projects/check_rule_82) 规则 83 逐处检查 PostgreSQL 和 Rust 内联 SQLx 中缺少自身 `WHERE` 或使用 `WHERE TRUE` 的 `UPDATE`、`DELETE`，包括 `WITH` 中的独立写操作。[回归项目](tests/projects/check_rule_83) 规则 84 在业务 query 和 mutation 的 `UPDATE`、`DELETE` 缺少自己的 `RETURNING` 时提醒复核。只需行数或确认执行成功时，可写局部理由或按范围豁免。[回归项目](tests/projects/check_rule_84) | 不从表名推断业务语义，不化简筛选条件。实际行数和调用方的结果处理由项目验证。原子性和隔离仍由数据库约束与并发回归验收。 |
| 23 [测试与资源生命周期](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L218) | 函数测试和集成测试声明 | 规则 94、95 分别核对 Rust 生产函数的单元测试和性质测试入口。规则 61 从独立 SQL 或 Rust 操作文件发现测试义务，同目录同名文件合并。规则 61–63 核对 Cargo 集成测试目标、模块接入和测试声明。只有已有测试的条件接入可按文件说明理由。规则 96 逐个检查数据库集成测试是否显式使用带参数的 `#[sqlx::test]`。规则 97 检查标准 Cargo runner 和配置，显式执行 `boring init` 可生成缺失文件。规则 72 通过 Cargo 依赖识别 SQLx 项目，提醒原生 `cargo test` 自动准备和清理数据库测试环境。[测试配对回归](tests/projects/check_database_tests) · [测试入口回归](tests/projects/check_rule_72) | 数据库项目负责运行分层测试并验收隔离与清理，推荐 Cargo runner 与临时 Podman 数据库。 |
| 24 [持续集成与发布门槛](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L228) | 范围外 | 本地候选移除了工作流和运行记录检查。 | GitHub Actions 执行发布依赖，以真实运行结果验收。 |
| 25 [环境与验证目标](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L232) | 范围外 | 验证目的取决于环境和数据来源。 | 由环境和运行记录验收。 |
| 26 [部署演练](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L236) | 范围外 | 部署演练需要真实迁移、候选产物和运行结果。 | 由部署平台记录和演练报告验收。 |
| 27 [生产快照、抽样与脱敏](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L241) | 范围外 | 生产数据抽样、引用闭包与脱敏属于演练过程。 | 由受控环境和脱敏验收报告取证。 |
| 28 [生产发布与迁移预检](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L247) | 范围外 | 发布预检与实际迁移依赖数据库和发布环境。 | 由发布平台核对产物和预检记录。 |
| 29 [数据库权限与凭证](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L252) | 范围外 | 权限和凭证去向取决于实际部署。 | 由凭证管理平台和权限审计取证。 |
| 30 [备份与恢复](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L257) | 范围外 | 恢复目标依赖真实故障域和恢复时间。 | 由恢复演练与结果验收。 |
| 31 [生产观测与优化](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L263) | 范围外 | 生产观测与优化依赖负载和运行指标。 | 由运行指标、业务验收和基准取证。 |

## Rust 开发工具

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 32 [Rust Analyzer 工作区配置](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L269) | 范围外 | 本地候选已移除相关入口。 | 由编辑器和 Rust Analyzer 验收实际配置。 |

## 回归入口

每个 `Fixture::new` 的名字描述小项目的测试目的。使用 `cargo test --locked --test check_staged` 可运行暂存源码回归。原生 Ruff 用例由同一流水线入口单独运行。

| 条款 | 回归用例 | 可以复核的边界 |
| --- | --- | --- |
| 05 · 字符串与枚举 | [`check_rust_strings.rs`](tests/check_rust_strings.rs), [`check_python_strings.rs`](tests/check_python_strings.rs) | 字面值去重、守卫、阈值 |
| 06 · 嵌套与长度 | [`check.rs`](tests/check.rs), [`check_nesting.rs`](tests/check_nesting.rs) | 分语言嵌套深度与文件选取；[源码行与指令回归](tests/check_source_lines.rs) |
| 07、08 · 循环与元组 | [`check_source_reasons.rs`](tests/check_source_reasons.rs) | 物化、循环分支、匿名元组，以及行内理由与锁文件豁免的优先顺序 |
| 08 · 具名结果 | [`check_rust_results.rs`](tests/check_rust_results.rs), [`check_python_results.rs`](tests/check_python_results.rs) | 位置载荷、错误通道、变长元组、Rust trait 声明和 Python 类方法 |
| 09 · 强类型 | [原生探针](scripts/check_native_policy.py)、[Rust 回归](tests/check_rust_types.rs)、[Python 回归](tests/check_python_types.rs) | 导入别名、泛型约束、字符串注解、同名类型、规则未生效；[源码行与指令回归](tests/check_source_lines.rs) |
| 12 · 工程脚本 | [`check_python_scripts.rs`](tests/check_python_scripts.rs) | 标注、子进程、文件管理及 Ruff 跨批路径去重 |
| 14 · Rust owner 布局 | [`check_rust_layout.rs`](tests/check_rust_layout.rs) | 可见 owner 类型、内联实现与测试模块 |
| 15 · crate 顶层 | [`check_rust_single_domain.rs`](tests/check_rust_single_domain.rs) | 常规入口、自定义入口与符号链接成员路径 |
| 19 · SQLx | [`check_sqlx_queries.rs`](tests/check_sqlx_queries.rs) | Rust 源码里的字面量查询调用 |
| 22 · 操作语义与并发 | [`check_rule_83.rs`](tests/check_rule_83.rs) | 写操作自身的筛选条件、嵌套写入、执行计划、SQLx 参数行和豁免范围 |
| 22 · 业务操作返回值 | [`check_rule_84.rs`](tests/check_rule_84.rs) | 操作路径、逐处 RETURNING、批量删除的理由、规则独立性与暂存区豁免 |
| 项目扩展 · 可变范围 | [`check_rule_85.rs`](tests/check_rule_85.rs) | UPDATE、DELETE、MERGE 中的改写和 TRUNCATE |
| 项目扩展 · 显式物化 | [`check_rule_86.rs`](tests/check_rule_86.rs) | MATERIALIZED CTE、带数据的建表查询和 SELECT INTO |
| 项目扩展 · 隐式动作 | [`check_rule_87.rs`](tests/check_rule_87.rs) | 触发器、重写规则、动作列表和 SQLx 定位 |
| 项目扩展 · 写入与保护条件 | [88 参数覆盖](tests/check_rule_88.rs) · [89 原地计算](tests/check_rule_89.rs) | SET 的写入列、各自读取的列和 WHERE 各分支必经的比较 |
| 项目扩展 · 缩小共享范围 | [90 锁定读取](tests/check_rule_90.rs) · [91 共享列](tests/check_rule_91.rs) | 锁定读取的筛选条件与 OF、不同操作对相同列的赋值 |
| 项目扩展 · 并发测试 | [92 测试入口](tests/check_rule_92.rs) · [库存对照项目](tests/projects/check_database_adversarial/compare-five-stock-writes) | 按操作核对独立测试镜像与 Cargo 接入。业务不变量、并发交错与性能仍由真实项目验证 |
| 项目扩展 · 显式冲突目标 | [93 事件导入](tests/projects/check_rule_93/event-import) · [回归断言](tests/check_rule_93.rs) | PostgreSQL 和静态 SQLx 中的 `ON CONFLICT DO NOTHING` 缺少冲突目标时提醒。列或约束目标通过，业务幂等性由项目验证。 |
| 23 · Rust 函数测试 | [94 单元测试](tests/check_rule_94.rs) · [95 性质测试](tests/check_rule_95.rs) · [61 操作配对](tests/check_database_tests.rs) | 生产函数分别核对单测和性质声明。SQL 与 Rust 操作的集成测试按路径去重，测试执行与断言质量由项目验证。 |
| 23 · 独立测试库 | [96 回归断言](tests/check_rule_96.rs) · [并行示例](tests/projects/check_rule_96/isolated) | 检查 SQLx 自动建库请求的声明形态。实例的实际来源、隔离与清理由运行器和测试验证。 |
| 23 · 实例生命周期 | [97 回归断言](tests/check_rule_97.rs) · [标准脚本](templates/cargo_runner.py) | 校验脚本和 Cargo 目标配置。覆盖子包运行、普通目标透传、实例复用、异常清理、退出码保留和配置冲突。 |

## 其他已发布检查与待决配置

- **字段封装**。规则 78 来自维护者独立确认的设计选择，复核 Rust 直接访问链中的第二个字段，支持局部理由和范围豁免。[回归项目](tests/projects/check_rule_78)。
- **意图注释**。**已发布** [PR #33](https://github.com/jcfangc/boring-linter/pull/33) 从已关闭的草稿 #12 拆出显式可选的 `check-intent-comments`。开关选择布局信号，Rust/Python 各有独立关键字默认值。语法树定位候选点，意图质量由 reviewer 判断。单语句守卫分支的默认降噪待定。候选版会继续提示只含 TODO、FIXME、XXX 或 TBD 的注释。规则来源为本地上游草案 blob `4395cf021e79abe69db7a0ac131cbce92e020a84`。[项目用例](tests/check_intent_comments.rs)。
- **用户目录选择**。当前 `check --config` 的用户配置只支持 `files`。每个回归场景独立创建临时 Git 小项目。建议先确认用户是否需要目录配置，以及默认 Git 扫描是否已满足日常需求。`directories` 当前仍是提议。
