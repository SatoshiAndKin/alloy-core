#[cfg(any(feature = "json", feature = "sonic-rs"))]
macro_rules! if_json {
    ($($t:tt)*) => { $($t)* };
}

#[cfg(not(any(feature = "json", feature = "sonic-rs")))]
macro_rules! if_json {
    ($($t:tt)*) => {
        crate::expand::emit_json_error();
        TokenStream::new()
    };
}
