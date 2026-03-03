extern crate proc_macro;
use proc_macro::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token;
use syn::{Expr, parse_macro_input};

struct MatInput {
    rows: Punctuated<Row, token::Semi>,
    row_count: usize,
    col_count: usize,
}

struct Row {
    elements: Punctuated<Expr, token::Comma>,
}

impl Parse for MatInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let rows: Punctuated<Row, token::Semi> = Punctuated::parse_terminated(input)?;
        for row in &rows {
            if row.elements.is_empty() {
                return Err(syn::Error::new_spanned(
                    &row.elements,
                    "rows cannot be empty",
                ));
            }
        }

        let expected_len = rows[0].elements.len();
        let row_count = rows.len();
        let mut col_count = 0;
        for row in rows.iter() {
            if row.elements.len() != expected_len {
                return Err(syn::Error::new_spanned(
                    &row.elements,
                    format!(
                        "row has {} elements, expected {}",
                        row.elements.len(),
                        expected_len
                    ),
                ));
            }
            col_count = row.elements.len();
        }
        Ok(MatInput {
            rows,
            row_count,
            col_count,
        })
    }
}

impl Parse for Row {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let elements = Punctuated::parse_separated_nonempty(input)?;
        Ok(Row { elements })
    }
}

#[proc_macro]
pub fn mat(input: TokenStream) -> TokenStream {
    // Parse the input tokens into a syntax tree
    let MatInput {
        rows,
        row_count,
        col_count,
    } = parse_macro_input!(input as MatInput);

    let mut elems = Vec::new();
    for row in rows {
        elems.extend(row.elements);
    }

    let quote = quote! {
        Mat::from_vec(vec![
            #(#elems as f64),*
        ], #row_count, #col_count)
    };
    TokenStream::from(quote)
}
