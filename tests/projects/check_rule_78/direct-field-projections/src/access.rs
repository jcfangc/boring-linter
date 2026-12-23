#[derive(Clone, Copy)]
struct Value {
    leaf: i32,
}

impl Value {
    fn amount(&self) -> i32 {
        self.leaf
    }
}

#[derive(Clone, Copy)]
struct Child {
    value: Value,
}

impl Child {
    fn calculate(&self) -> Value {
        self.value
    }
}

struct Cursor {
    index: usize,
}

struct Model {
    child: Child,
    children: Vec<Child>,
    optional: Option<Child>,
    pointer: *const Child,
    cursor: Cursor,
    tuple: ((i32, i32), i32),
}

impl Model {
    fn inspect(&mut self) -> Option<()> {
        let _ = self.child;
        let _ = self.child.value.leaf;
        self.child.value.leaf += 1;
        let _ = &(self.child).value.leaf;
        let _ = (&self.child).value;
        let _ = self.children[0].value.leaf;
        let _ = self.optional?.value.leaf;
        let _ = self.tuple.0.1;
        let _ = unsafe { (*self.pointer).value };
        let _ = unsafe { (*(&raw const self.child)).value };
        let _ = { self.child }.value.leaf;
        let _ = self.child.calculate().leaf;
        let _ = self.child.value.amount();
        let _ = calculate(self.child).leaf;
        let _ = self.children[self.cursor.index].value;
        let owner = &self.child;
        let _ = owner.value;
        let _ = self
            .child
            .value
            .leaf;
        let _ = "self.child.value";
        let _ = stringify!(self.child.value);
        // self.child.value;
        Some(())
    }
}

fn calculate(child: Child) -> Value {
    child.value
}

fn inspect_tuple(pair: ((i32, i32), i32)) -> i32 {
    pair.0.1
}

fn inspect_child(child: Child) -> i32 {
    child.value.leaf
}
