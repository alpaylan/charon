//@ no-default-options
//@ revisions=ullbc,llbc
//@ charon-args=--deallocate-all-locals
//@[ullbc] charon-args=--ullbc --print-ullbc
//! MIR omits the storage markers for some locals; by default we only add the missing
//! `StorageLive`s, but `--deallocate-all-locals` also adds a `StorageDead` for each of them before
//! every function exit.

fn sum(x: u32, y: u32) -> u32 {
    let z = x + y;
    z + 1
}

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {}
}

/// The call to `sum` unwinds through a cleanup path that drops `_g`, and that drop aborts if it
/// unwinds in turn.
fn with_guard(x: u32) -> u32 {
    let _g = Guard;
    sum(x, 1)
}

fn main() {
    let _ = sum(1, 2);
    let _ = with_guard(3);
}
