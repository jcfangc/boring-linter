fn combine(left: u32, right: u32) -> u32 {
    left + right
}
fn plain(left: u32, right: u32) -> u32 {
    combine(left, right)
}
fn swapped(left: u32, right: u32) -> u32 {
    return combine(right, left);
}
fn parenthesized(r#left: u32, right: u32) -> u32 {
    (combine)((r#left), right)
}
fn duplicated(left: u32, right: u32) -> u32 {
    combine(left, left)
}
fn transformed(left: u32, right: u32) -> u32 {
    combine(left + 1, right)
}
fn discarded(left: u32, right: u32) {
    combine(left, right);
}
fn local(left: u32, right: u32) -> u32 {
    let value = combine(left, right);
    value
}
fn destructured((left, right): (u32, u32)) -> u32 {
    combine(left, right)
}
fn computed_receiver(left: u32, right: u32) -> u32 {
    combine(left, right).count_ones()
}

struct Backend;
impl Backend {
    fn lookup(&self, id: u32) -> u32 {
        id + 1
    }
}
struct Adapter { backend: Backend, version: u32 }
impl Adapter {
    fn lookup(&self, id: u32) -> u32 {
        self.backend.lookup(id)
    }
    fn mutate(&self, id: u32) -> u32 {
        self.backend.lookup(id + self.version)
    }
}
fn with_receiver(id: u32, backend: &Backend) -> u32 {
    backend.lookup(id)
}
fn unused_receiver(id: u32, backend: &Backend) -> u32 {
    combine(id, id)
}
trait Lookup {
    fn backend(&self) -> &Backend;
    fn lookup(&self, id: u32) -> u32 {
        combine(id, id)
    }
}
trait Identity {
    fn lookup(&self, id: u32) -> u32;
    fn bridge(&self, id: u32) -> u32 {
        self.lookup(id)
    }
}
impl Identity for Adapter {
    fn lookup(&self, id: u32) -> u32 {
        self.backend.lookup(id)
    }
}
async fn compute(id: u32) -> u32 {
    id + 1
}
async fn bridge(id: u32) -> u32 {
    compute(id).await
}
fn fallible(id: u32) -> Option<u32> {
    Some(id + 1)
}
fn apply_question_mark(id: u32) -> Option<u32> {
    Some(fallible(id)?)
}
fn literal_argument(left: u32) -> u32 {
    combine(left, 1)
}
fn repeated_calls(left: u32, right: u32) -> u32 {
    combine(combine(left, right), right)
}
fn initialize() -> u32 {
    42
}
fn default_value() -> u32 {
    initialize()
}
fn qualified(backend: &Backend, id: u32) -> u32 {
    Backend::lookup(backend, id)
}
fn transformed_receiver(backend: &[Backend], id: u32) -> u32 {
    backend[0].lookup(id)
}
