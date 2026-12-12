# AGENTS.md 待办、完成情况与决策

以 [上游 AGENTS.md](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md) 的 Git blob `40b9136c9ee7d967c87096faecf4301265e5280f` 为准。下面按原文顺序核对全部 32 个二级小节。每条链接跳转到固定快照里的原文。

完成列只列已核实的结果。**已发布**表示该行列出的检查已随正式版本交付。即使一行有已发布检查，待办列仍可能有剩余要求。**待合并**表示 PR 已提出。**人工**和**运行证据**表示该部分分别由 reviewer 或真实环境提供证据。已核对的主线基线为 [v0.1.29](https://github.com/jcfangc/boring-linter/releases/tag/v0.1.29) 的提交 `2fe5c9141b97ad2f1146c84ef4d5efd8083760f8`，[下载、测试和安装验收](https://github.com/jcfangc/boring-linter/actions/runs/48943357221) 已通过。

## 全局动作审查规则

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 01 [审查单元与节奏](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L3) | 记录范围、完成情况、证据和审查结论；BLOCK 后记录修复前后回归、原因及复审，无法自动化时说明原因 | **已发布** `check-review-record` 核对四字段、BLOCK 逐项处理及最终 Git 快照。[回归项目](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_review_record.rs)。独立 PR 的交付有例；[PR #12](https://github.com/jcfangc/boring-linter/pull/12) 的评论提出了迁移漏检，后续用独立回归复现并修复。该评论本身没有证明所有单元都经过 PASS/BLOCK 流程 | 沿用上游的意图与范围、完成情况、证据和审查四字段。记录可校验字段、PASS/BLOCK 和回归记录形状。证据真实性、单元独立性及复审结论由 reviewer 判断 |
| 02 [Reviewer 配置与会话复用](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L26) | 核对 reviewer 身份、模型、推理强度、会话复用和只读权限 | — | 由会话系统提供元数据。项目文件里的模型声明不足以证明实际使用的会话 |
| 03 [Commit 审查与粒度](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L32) | 关联已审查的暂存 diff 与最终提交，确认内容属于同一单元 | **已发布** `check --staged` 能读取暂存快照，[PR #22](https://github.com/jcfangc/boring-linter/pull/22) 验证部分暂存和替代索引。`review-snapshot` 记录完整 Git raw diff 指纹与基准，可核对当前索引和实际提交。[PR #40](https://github.com/jcfangc/boring-linter/pull/40) | 指纹对照初始提交或普通单父提交的内容。身份、PASS/BLOCK、合并提交、交付粒度及是否混入用户改动由 reviewer 复核 |
| 04 [Commit 正文](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L39) | 核对标题、正文四个维度、变化说明和证据 | **已发布** `check-commit` 检查非空标题、维度顺序与非空正文。[PR #20](https://github.com/jcfangc/boring-linter/pull/20) 修复合法维度前缀标题的误报。独立 `Unchanged` 标记须单独使用。[PR #39](https://github.com/jcfangc/boring-linter/pull/39) | 按字面识别行首标记或冒号后的唯一内容，引用可显式加 `>`。证据真假、性能是否实测以及 `Unchanged` 是否准确由 reviewer 判断 |

## 通用工程规范

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 05 [字符串与枚举](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L54) | 识别重复字面量及适合具名类型的有限取值 | **已发布** Rust/Python 的 `check-*-strings` 复核一个 `match` 中不同的无守卫字符串值，阈值可配。[PR #29](https://github.com/jcfangc/boring-linter/pull/29) | 保持复核级别。协议字段和消息 ID 可合法使用字符串，仓库里重复出现某个字符串本身不足以要求枚举 |
| 06 [逻辑嵌套与文件长度](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L58) | 核对深度、文件长度与超限理由 | **已发布** `LENGTH` 在 401–500 行提示复核，501 行起建议按职责拆分；`check-nesting` 分语言复核分支和循环，默认深度 2。[PR #26](https://github.com/jcfangc/boring-linter/pull/26) | 保留可配置深度和长度例外理由。第三层是否紧密、拆分是否更清楚，由 reviewer 确定 |
| 07 [循环与内存性能](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L70) | 核对循环不变量、输入上界、批次大小和峰值内存 | **已发布** Ruff 路径参数按字节分批，遇系统参数上限二分重试；12,000 个 Python 文件验证完整诊断。[PR #35](https://github.com/jcfangc/boring-linter/pull/35) | 每批独立校验，全部成功后才输出；其余项目性能由基准、资源预算及真实输入规模取证 |
| 08 [具名结果与 DTO](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L76) | 识别依赖位置的多项业务结果 | **已发布** `check-rust-results` 复核函数、固有方法和本地 trait 声明直接写出的元组和 `Result` 成功载荷；`check-python-results` 复核模块函数与直接声明的类方法的定长元组标注。[PR #28](https://github.com/jcfangc/boring-linter/pull/28) | 保持复核级别。错误通道、别名、trait 契约与外部协议应结合实际类型和契约判断 |
| 09 [强类型与数据边界](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L80) | 核对类型逃逸、接口标注和运行时数据收窄 | **已发布** 默认 `check`／`check-python-types` 识别真实类型忽略注释，独立命令可接 Ruff 复核显式 Python `Any`。[PR #21](https://github.com/jcfangc/boring-linter/pull/21) `check-rust-types` 检查 Rust 显式标准 `Any` 路径。[PR #30](https://github.com/jcfangc/boring-linter/pull/30) | 先做明确的类型形状和真实指令。运行时收窄、外部数据验证与注解准确性需要类型工具、测试或审查 |
| 10 [通用目录职责](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L90) | 核对 CLI、通用层和各语言后端的职责与依赖方向 | **已发布** `check-rust-workspace-roles` 核对显式选择的 Cargo 包及其普通路径依赖。[PR #16](https://github.com/jcfangc/boring-linter/pull/16) | 以显式角色和 Cargo 解析结果为准。单包内部职责和非 Rust 布局暂不从目录名推断 |
| 11 [测试](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L94) | 核对 Python 测试使用 pytest，性质测试使用 Hypothesis | **已发布** `check-python-tests` 要求真实收集完成证据，支持 Hypothesis 函数和状态机，提前退出 0 会失败。[PR #23](https://github.com/jcfangc/boring-linter/pull/23)、[PR #27](https://github.com/jcfangc/boring-linter/pull/27) | 复用框架做测试发现；测试通过和覆盖情况由运行报告证明 |
| 12 [工程自动化脚本](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L98) | 核对工程入口、脚本类型、命令失败传播、资源清理及入口复用 | **已发布** `check-python-scripts` 复用 Ruff 和可选 Pyright，核对格式、标注、缺少 `check` 的子进程调用及部分文件上下文。发布脚本在 CI 中自检。[PR #24](https://github.com/jcfangc/boring-linter/pull/24) 本地、可选 Hook 与 CI 共用 `scripts/check.py`。[PR #37](https://github.com/jcfangc/boring-linter/pull/37) | 继续只覆盖明确选定的工程脚本。显式 `check=False` 的失败传播与例外见 [issue #34](https://github.com/jcfangc/boring-linter/issues/34)。临时目录与外部资源清理仍需验证。Hook 可选启用，检查当前工作树。 |

## Rust 代码组织

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 13 [总原则](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L109) | 核对命名、职责、逻辑归属与调用结构的一致性 | —。第 14、15 条有可验证的局部规则 | 通过具体角色和路径约定实现。职责是否合理由 reviewer 结合依赖及上下文判断 |
| 14 [文件与模块命名](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L115) | 核对 owner、实现、附属类型、专属 helper 和测试的归属 | **已发布** `check-rust-layout` 检查 `type_*.rs`、特定声明的实现、附属类型及测试模块。[PR #19](https://github.com/jcfangc/boring-linter/pull/19) | 可见声明和文件路径可以检查。专属 helper、共享测试设施、宏和复杂条件需要额外证据 |
| 15 [crate 顶层](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L131) | 核对单领域入口、领域包装，以及跨模块常量和错误类型归属 | **已发布** `check-rust-single-domain` 用 Cargo target 核对显式选定包的常规入口，复核 `domain_*`。[PR #16](https://github.com/jcfangc/boring-linter/pull/16) | 成员包路径由 Cargo 定位，保留符号链接所在的工作区上下文。领域数由项目声明。共享常量或错误类型应等到有引用解析证据再检查 |
| 16 [Rust 个人偏好](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L139) | 核对性质测试使用 proptest，文档和性能偏好需要审查 | **已发布** `check-rust-property-tests` 核对选定包的实际依赖声明，支持继承与重命名。[PR #16](https://github.com/jcfangc/boring-linter/pull/16) | 成员包选择可复用 Cargo 解析的符号链接与继承配置。依赖声明与用例运行分别取证。样本是否覆盖边界、热路径性能和文档价值继续人工复核 |

## Rust 数据库后端规范

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 17 [基本原则](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L149) | 验证迁移可重建、行为可复现、环境隔离及恢复能力 | **部分证据**。第 19–24 条有静态及部分原生验证 | 各项目提供具体数据库、迁移和恢复演练报告。目录存在不足以证明能力 |
| 18 [操作语义与目录](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L156) | 按操作类型与关系签名检查源码、镜像和配对 SQL | **已发布** `check-db` 验证显式清单的路径、镜像和配对 SQL。[回归用例](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_db.rs) | 继续用项目声明表达读写关系。真实关系集合由 SQL 解析证据或审查确认 |
| 19 [SQL 与类型校验](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L180) | 验证静态 SQL 的编译期检查、动态 SQL 绑定及数据库约束 | **已发布** `check-sqlx-queries` 复核运行期 SQLx 调用里的字面量，编译验证见第 20 条。[PR #18](https://github.com/jcfangc/boring-linter/pull/18) | 复用 SQLx 编译器。动态 SQL、安全绑定、业务不变量及约束由项目提供语义和数据库测试证据 |
| 20 [SQLx 离线元数据](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L187) | 验证元数据版本化、离线编译及从当前迁移验证元数据 | **已发布** `check-sqlx-metadata` 支持 Git、SQLx prepare 与独立目录的离线编译。SQLx 0.8.6 的真实 SQLite 小项目验证了有效缓存和过期缓存两条路径。[PR #18](https://github.com/jcfangc/boring-linter/pull/18) | 接受明确选择的 Cargo features。SQLite 可通过 `--prepare-sqlite-from` 从指定迁移创建临时库后验证元数据，[回归项目](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_sqlx_metadata.rs)。其他数据库的迁移来源及受支持查询配置需分别取证 |
| 21 [结构与迁移](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L201) | 核对已应用迁移不可变、追加顺序和实际升级能力 | **已发布** `check-migrations` 对照已应用基线核对暂存和工作树字节，支持 SQLx 顺序；回归覆盖 Git 索引忽略标记。[PR #13](https://github.com/jcfangc/boring-linter/pull/13) | 另核对新 SQLx 版本同一方向的文件冲突，暂存与工作树分别判断。SQLite 临时库模式可验证指定迁移从空库执行。[回归项目](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_migrations.rs)。由项目明确提供已应用基线。空库重建、历史版本升级、重跑与破坏性迁移兼容性需真实执行 |
| 22 [操作语义与并发](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L209) | 验证约束、原子性、幂等、并发与回退 | — | 优先观察真实数据库约束和并发测试。代码里出现事务或锁的名称不足以证明业务不变量 |
| 23 [测试与资源生命周期](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L218) | 验证 L1–L4 分层、镜像、目标数据库、隔离与清理 | **已发布** `DB_TEST` 核对镜像文件；`--requires-step JOB:STEP` 可核对指定步骤是否声明。[PR #14](https://github.com/jcfangc/boring-linter/pull/14) | 结构检查可运行于本地。临时实例、隔离、错误路径清理和正式持久化结果需要真实运行证据 |
| 24 [持续集成与发布门槛](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L228) | 核对适用的 CI 验证、发布依赖、失败传播和实际运行 | **已发布** `check-github-release-needs` 核对依赖链与指定 step ID，并复核已知失败容忍。项目发布 CI 已启用这项自检。[PR #14](https://github.com/jcfangc/boring-linter/pull/14) 选定步骤的显式禁用与重复 ID 会报错，上下文条件提示复核。[PR #36](https://github.com/jcfangc/boring-linter/pull/36) 本仓库 Hook 和发布 CI 共用同一验证入口。[PR #37](https://github.com/jcfangc/boring-linter/pull/37) job ID 大小写不敏感，重复 job 或依赖在建图前报告。[PR #38](https://github.com/jcfangc/boring-linter/pull/38) | YAML 声明与平台结果分别取证。安装验收在固定的发布源码上执行。v0.1.26 起的实际流水线验证草稿公开前完成原生 Python 工具回归，安装验收使用固定版本。[PR #45](https://github.com/jcfangc/boring-linter/pull/45)`check-github-run` 核对选定运行记录的分页完整性与成功结果。[回归项目](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_github_run.rs)。本仓库可补充平台保护证据；只读分支规则查询返回 403，状态仍待查。 |
| 25 [环境与验证目标](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L232) | 核对 CI、演练和生产的用途与数据来源 | — | 以目标环境和运行记录取证。名称包含 `test` 或 `prod` 不足以判定真实用途 |
| 26 [部署演练](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L236) | 核对快照基线、迁移、候选产物、验收与失败留证 | — | 优先复用部署平台的产物摘要和演练报告。没有运行证据前仅能核对显式记录的结构 |
| 27 [生产快照、抽样与脱敏](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L241) | 核对快照及抽样版本、引用闭包、脱敏和副作用隔离；确认生产快照及派生数据未提交到 Git | — | 由受控演练环境提供清单和脱敏验收结果。普通 linter 流程不接触生产数据 |
| 28 [生产发布与迁移预检](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L247) | 核对只读预检、执行边界、顺序、失败处理及产物身份 | —。第 24 条只检查工作流声明 | 使用受控发布记录核对预检与应用部署使用同一产物。原子性与有效窗口需数据库和发布证据 |
| 29 [数据库权限与凭证](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L252) | 核对环境与职责隔离、生产凭证的禁止去向及角色最小权限 | — | 根据受控权限审计及凭证管理平台取证。源码检查可补充静态验证，实际授权取决于部署环境 |
| 30 [备份与恢复](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L257) | 核对 RPO/RTO、故障域、恢复演练及污染处置证据 | — | 以恢复演练、时间点及恢复结果为准。备份成功日志只证明备份任务结果 |
| 31 [生产观测与优化](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L263) | 核对运行指标、业务不变量及优化前后证据 | — | 将负载、指标和基准作为验收对象。源码模式不充当运行数据 |

## Rust 开发工具

| 上游条款 | 待办 | 已完成或现有证据 | 我的决策 |
| --- | --- | --- | --- |
| 32 [Rust Analyzer 工作区配置](https://github.com/jcfangc/agents-md/blob/a289ac7ecb2547da888214bc70af915d7ef2ced2/AGENTS.md#L269) | 核对指定工作区配置及实际编辑器行为 | **已发布** `check-rust-analyzer` 核对显式 JSONC 文件的规定键和类型。[回归用例](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_analyzer.rs) | 继续检查声明值。配置优先级和最终生效状态由编辑器运行证据验证 |

## 已发布检查的回归入口

以下测试文件固定到 v0.1.29 对应的提交。每个 `Fixture::new` 的名字描述小项目的测试目的。检出该版本后，例如用 `cargo test --locked --test check_staged` 运行暂存回归。真实 pytest、Hypothesis、Ruff 和 Pyright 用例由发布流水线单独运行。

| 条款 | 回归用例 | 可以复核的边界 |
| --- | --- | --- |
| 03 · 暂存源码 | [`check_staged.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_staged.rs), [`git_worktree.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/git_worktree.rs), [`review_snapshot.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/review_snapshot.rs) | 部分暂存、替代索引、文件选择及提交与指纹对照 |
| 04 · Commit 正文 | [`check_commit.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_commit.rs) | 标题前缀、正文顺序、空维度、独占标记与 trailer |
| 05 · 字符串与枚举 | [`check_rust_strings.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_strings.rs), [`check_python_strings.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_python_strings.rs) | 字面值去重、守卫、阈值 |
| 06 · 嵌套与长度 | [`check.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check.rs), [`check_nesting.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_nesting.rs) | 长度门槛、例外说明及分语言深度 |
| 08 · 具名结果 | [`check_rust_results.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_results.rs), [`check_python_results.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_python_results.rs) | 位置载荷、错误通道、变长元组、Rust trait 声明和 Python 类方法 |
| 09 · 强类型 | [`check_python_types.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_python_types.rs), [`check_rust_types.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_types.rs) | Python 真实注释、字符串对照及 Ruff Any，Rust 显式标准 Any 路径；Ruff 跨批合并与后批失败 |
| 10 · 通用目录职责 | [`check_rust_workspace_roles.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_workspace_roles.rs) | 依赖方向、重命名依赖及仅测试依赖 |
| 11 · Python 测试 | [`check_python_tests.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_python_tests.rs) | 真实收集、提前退出、零测试及 Hypothesis |
| 12 · 工程脚本 | [`check_python_scripts.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_python_scripts.rs) | 格式、标注、子进程、文件管理、Pyright 及 Ruff 跨批路径去重 |
| 14 · Rust owner 布局 | [`check_rust_layout.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_layout.rs) | 类型、实现、附属类型与测试模块 |
| 15 · crate 顶层 | [`check_rust_single_domain.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_single_domain.rs) | 常规入口、自定义入口与符号链接成员路径 |
| 16 · Rust 性质测试 | [`check_rust_property_tests.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_property_tests.rs) | Cargo proptest 依赖声明、重命名、符号链接继承和 FIFO 拒绝 |
| 18、23 · 数据库操作与镜像 | [`check_db.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_db.rs) | 操作路径、测试镜像及 SQL 配对 |
| 19、20 · SQLx | [`check_sqlx_queries.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_sqlx_queries.rs), [`check_sqlx_metadata.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_sqlx_metadata.rs) | 字面量查询、元数据、离线构建和临时 SQLite 迁移 |
| 21 · 已应用迁移 | [`check_migrations.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_migrations.rs) | 暂存改写、字节变化、索引标志、顺序与同方向版本冲突 |
| 23、24 · 验证步骤和发布 | [`check_github_release_needs.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_github_release_needs.rs) | 必要步骤的唯一性和启用条件、大小写不敏感的依赖链、状态条件及失败容忍 |
| 32 · Rust Analyzer | [`check_rust_analyzer.rs`](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_analyzer.rs) | 约定值、JSONC 及语法边界 |

## 其他已发布检查与待决配置

- **意图注释**。**已发布** [PR #33](https://github.com/jcfangc/boring-linter/pull/33) 从已关闭的草稿 #12 拆出显式可选的 `check-intent-comments`。开关选择布局信号，Rust/Python 各有独立关键字默认值。语法树定位候选点，意图质量由 reviewer 判断。单语句守卫分支的默认降噪待定。规则来源为本地上游草案 blob `4395cf021e79abe69db7a0ac131cbce92e020a84`。[项目用例](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_intent_comments.rs)。
- **Rust 文档 lint**。**已发布** [PR #32](https://github.com/jcfangc/boring-linter/pull/32) 拆出了 `check-rust-docs`。Cargo metadata 决定工作区成员，manifest 必须显式使用规范拼写 `missing_docs` 并启用 lint，实际缺失文档由 rustc 报告。[项目用例](https://github.com/jcfangc/boring-linter/blob/2fe5c9141b97ad2f1146c84ef4d5efd8083760f8/tests/check_rust_docs.rs) 覆盖包配置、警告抑制、弃用拼写冲突与工作区符号链接。
- **用户目录选择**。当前 `check --config` 的用户配置只支持 `files`。每个回归场景独立创建临时 Git 小项目。建议先确认用户是否需要目录配置，以及默认 Git 扫描是否已满足日常需求。`directories` 当前仍是提议。
