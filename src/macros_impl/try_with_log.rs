use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse_macro_input, ItemFn, Expr, ExprTry,
    visit_mut::{VisitMut, visit_expr_mut},
};

struct TryRewriter {
    fn_name: String,
}

impl VisitMut for TryRewriter {
    fn visit_expr_mut(&mut self, node: &mut Expr) {
        visit_expr_mut(self, node);
        
        if let Expr::Try(ExprTry { expr, .. }) = node {
            let inner = expr.as_ref();
            let _fn_name = &self.fn_name;

            *node = syn::parse_quote!{
                match #inner {
                    Ok(v) => v,
                    Err(e) => {
                        tracing::error!("Something went wrong: {:?}", e);
                        return Err(e.into());
                    }
                }
            };
        }
    }
}

pub fn try_with_log_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemFn);

    let fn_name = input.sig.ident.to_string();
    let mut rewriter = TryRewriter { fn_name };

    rewriter.visit_item_fn_mut(&mut input);

    TokenStream::from(quote!(#input))
}