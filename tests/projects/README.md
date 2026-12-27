# 回归小项目

每个子目录对应一个 Rust 集成测试模块。下一层按场景命名，保留被检查项目的原始目录结构。
输入可以小到单个 SQL 文件，也可以是包含多个 crate 的 Cargo 工作区。

| 场景 | 输入文件 | 断言 |
| --- | --- | --- |
| 旧命令在读取前跳过指定目录，保留相邻目录 | [无效源码和相邻目录](check_source_selection/prune-before-reading) | [check_source_selection.rs](../check_source_selection.rs) |
| 给表的列改名后，旧声明失效 | [domain.SQL](check_database/sql-table-header-matches-current-column-set/domain.SQL) | [check_database.rs](../check_database.rs) |
| 多个查询文件重复推导同一表达式 | [三个 SQL 文件](check_database_adversarial/compare-derived-values-across-query-files) | [check_database_adversarial.rs](../check_database_adversarial.rs) |
| 每次迁移与全量升级分别配对 | [数据库测试项目](check_database_tests) | [check_database_tests.rs](../check_database_tests.rs) |
| 检查 crate 分组和包名前缀 | [Cargo 工作区](check_rust_crate_structure/workspace-crate-role-prefixes) | [check_rust_crate_structure.rs](../check_rust_crate_structure.rs) |
| 只报告声明文件，仍统计其他模块的引用 | [两个外部使用者](check_rule_46/unselected-consumers) | [check_rule_46.rs](../check_rule_46.rs) |
| 对照 CI 与提交钩子调用的脚本 | [工作流、钩子和脚本](check_engineering_scripts/engineering-reuse-directions) | [check_engineering_scripts.rs](../check_engineering_scripts.rs) |
| 同一项目连续运行两次，第二次仍需显式豁免 | [嵌套分支](check_scoped_exemptions/isolate-repeated-project-runs/src/nested.rs) | [check_scoped_exemptions.rs](../check_scoped_exemptions.rs) |

## 增加场景

1. 在 `tests/projects/<测试模块名>/<测试目的>/` 放入最小输入。测试模块名与 `tests/<测试模块名>.rs` 对应。
2. 在该模块里调用 `Fixture::from_project("测试目的")`。它会把文件复制进新的临时 Git 仓库。需要已跟踪文件时，在副本里执行 `git add`。
3. 在 Rust 测试中执行命令，核对退出码和诊断。测试涉及修改或删除时，先读原文件，再改副本。纯动态场景可用 `Fixture::empty` 构造，例如非法文件名、超长路径批次和旧版豁免记录。
4. 从仓库根目录执行 `cargo test --locked --test <测试模块名>`。使用外部工具的测试还需要相应工具和 `-- --include-ignored`。

[测试辅助代码](../cli/test_support_for_cli.rs) 在运行结束后清理临时目录。不要在样例中提交嵌套 Git 仓库、`boring.lock` 或工具生成的缓存。
