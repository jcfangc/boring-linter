use super::test_support_for_check_result_tuples::*;
const SOURCE: &str = "def outer():\n    def inside() -> tuple[int,str]: ...";

#[test]
fn local_functions_excluded() {
    clean(SOURCE);
}
proptest::proptest! {
    #[test]
    fn nested_class_method_owner(name in "Nested[a-z]{1,7}") {
        let source = format!("class C:\n    class {name}:\n        async def run(self) -> tuple[int,str]: ...");
        verify(&source, &format!("C.{name}.run"), 3, 2);
    }
}
