// Rewrite the factorial function using a `while` loop.
pub fn factorial(n: u32) -> u32 {
    // The `todo!()` macro is a placeholder that the compiler
    // interprets as "I'll get back to this later", thus
    // suppressing type errors.
    // It panics at runtime.
    let mut fac = 1;
    let mut i = 1;
    while i <= n {
        fac *= i;
        i += 1;
    }
    fac
}
