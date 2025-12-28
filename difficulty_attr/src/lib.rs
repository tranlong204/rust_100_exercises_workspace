    //! Tiny proc-macro crate providing real difficulty attributes for exercises.
    //!
    //! Usage:
    //! ```
    //! use difficulty_attr::{easy, medium, hard};
    //!
    //! #[easy]
    //! fn metadata() {}
    //! ```

    use proc_macro::TokenStream;

    #[proc_macro_attribute]
    pub fn easy(_attr: TokenStream, item: TokenStream) -> TokenStream {
        item
    }

    #[proc_macro_attribute]
    pub fn medium(_attr: TokenStream, item: TokenStream) -> TokenStream {
        item
    }

    #[proc_macro_attribute]
    pub fn hard(_attr: TokenStream, item: TokenStream) -> TokenStream {
        item
    }
