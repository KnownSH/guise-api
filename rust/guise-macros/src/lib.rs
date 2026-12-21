use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::{Ident, ItemFn, parse_macro_input};

#[proc_macro_attribute]
pub fn init(_attributes: TokenStream, item: TokenStream) -> TokenStream {
    let guise = guise_path();
    export("init", quote!(), quote!(), quote!(#guise::__private::on_init();), item)
}

#[proc_macro_attribute]
pub fn tick(_attributes: TokenStream, item: TokenStream) -> TokenStream {
    export("tick", quote!(), quote!(), quote!(), item)
}

#[proc_macro_attribute]
pub fn render(_attributes: TokenStream, item: TokenStream) -> TokenStream {
    export("render", quote!(partial_ticks: f32), quote!(partial_ticks), quote!(), item)
}

fn guise_path() -> TokenStream2 {
    match crate_name("guise-api") {
        Ok(FoundCrate::Itself) => quote!(crate),
        Ok(FoundCrate::Name(name)) => {
            let crate_ident = Ident::new(&name, Span::call_site());
            quote!(::#crate_ident)
        }
        Err(_) => quote!(::guise),
    }
}

fn export(
    export_name: &str,
    parameters: TokenStream2,
    arguments: TokenStream2,
    prelude: TokenStream2,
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
            #prelude
            #function_name(#arguments)
        }
    }
    .into()
}
