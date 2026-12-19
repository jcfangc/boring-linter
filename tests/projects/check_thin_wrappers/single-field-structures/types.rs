struct Marker;
struct Empty {}
struct TupleEmpty();
struct Pair(u32, u32);
struct NamedPair { x: u32, y: u32 }
enum SingleVariant { Value(u32) }
type Alias = u32;
struct Identifier(u64);
struct Wrapper<T> { value: T }
#[repr(transparent)]
struct Transparent(u32);
struct Conditional { #[cfg(feature = "extra")] extra: u32, value: u32 }
mod inner {
    pub struct Local(pub u32);
}
