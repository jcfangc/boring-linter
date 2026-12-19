#![allow(dead_code)]
/// Example: "ready" and 42.
const LIMIT: i32 = 42;
static LABEL: &str = "ready";
enum Priority { High = 8 }
struct Job;
impl Job { const CODE: i32 = 11; }
fn handle(label: &str, count: i32) {
    if label == "ready" { retry(count); }
    while count < -12 { break; }
    match label { "hold" if count > 9 => retry(count), _ => {} };
    retry(0xff);
    send(r"raw", b"binary", 'x');
    some_macro!("unparsed", 903);
    retry(LIMIT);
}
