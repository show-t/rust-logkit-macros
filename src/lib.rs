use proc_macro::TokenStream;

mod macros_impl {
    mod try_with_log;
    pub use try_with_log::try_with_log_impl;
}

mod utils;

#[proc_macro_attribute]
pub fn try_with_log(attr: TokenStream, item: TokenStream) -> TokenStream {
    macros_impl::try_with_log_impl(attr, item)
}


