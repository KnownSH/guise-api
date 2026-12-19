#![no_std]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{ItemFn, parse_macro_input};

#[proc_macro_attribute]
pub fn init(_attributes: TokenStream, item: TokenStream) -> TokenStream {
    export("init", quote!(), quote!(), item)
}

#[proc_macro_attribute]
pub fn tick(_attributes: TokenStream, item: TokenStream) -> TokenStream {
    export("tick", quote!(), quote!(), item)
}

#[proc_macro_attribute]
pub fn render(_attributes: TokenStream, item: TokenStream) -> TokenStream {
    export("render", quote!(partial_ticks: f32), quote!(partial_ticks), item)
}

fn export(
    export_name: &str,
    parameters: TokenStream2,
    arguments: TokenStream2,
    item: TokenStream,
) -> TokenStream {
    let function = parse_macro_input!(item as ItemFn);
    let function_name = &function.sig.ident;
    let wrapper_name = format_ident!("__guise_export_{}", export_name);

    quote! {
        #function

        #[doc(hidden)]
        #[unsafe(export_name = #export_name)]
        extern "C" fn #wrapper_name(#parameters) {
            #function_name(#arguments)
        }
    }
    .into()
}
