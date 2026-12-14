mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_sync_and_async_fixed_tuple_annotations() {
    let fixture = Fixture::new("review-python-fixed-tuple-return-annotations");
    fixture.write(
        "results.py",
        concat!(
            "import typing\r\n",
            "def direct() -> tuple[int, str]: ...\r\n",
            "async def fetch() -> (\r\n",
            "    typing.Tuple[int, bool]\r\n",
            "): ...\r\n",
        ),
    );
    let output = fixture.run("check-python-results", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["line"], 2);
    assert_eq!(findings[1]["line"], 4);
    assert!(
        findings
            .iter()
            .all(|item| item["rule"] == "PYTHON_RESULT_TUPLE" && item["severity"] == "review")
    );
}

#[test]
fn accepts_variadic_tuples_and_named_types() {
    let fixture = Fixture::new("accept-variable-length-and-named-python-results");
    fixture.write(
        "results.py",
        concat!(
            "import typing\n",
            "class Result(typing.NamedTuple):\n",
            "    count: int\n",
            "    label: str\n",
            "def named() -> Result: ...\n",
            "def variadic() -> tuple[int, ...]: ...\n",
            "def unpacked() -> tuple[int, typing.Unpack[tuple[str, ...]]]: ...\n",
            "def one() -> tuple[int]: ...\n",
            "def quoted() -> 'tuple[int, str]': ...\n",
        ),
    );
    let output = fixture.run("check-python-results", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn reviews_class_methods_without_treating_nested_functions_as_api() {
    let fixture = Fixture::new("review-python-class-method-result-signatures");
    fixture.write(
        "results.py",
        concat!(
            "import typing\n",
            "class Report:\n",
            "    @classmethod\n",
            "    def fetch(cls) -> tuple[int, str]: ...\n",
            "    @staticmethod\n",
            "    async def load() -> typing.Tuple[int, bool]: ...\n",
            "    def variadic(self) -> tuple[int, ...]: ...\n",
            "    class Nested:\n",
            "        def read(self) -> tuple[int, bool]: ...\n",
            "    def wrapper(self) -> None:\n",
            "        def local() -> tuple[int, str]: ...\n",
        ),
    );
    let output = fixture.run("check-python-results", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [4, 6, 9]);
    assert!(
        findings[2]["cause"]
            .as_str()
            .unwrap()
            .contains("Report.Nested.read")
    );
}
