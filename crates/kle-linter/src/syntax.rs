use proc_macro2::TokenTree;

pub struct AttributeOps;

impl AttributeOps {
    pub fn has_cfg_test_attr(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(Self::is_test_attr)
    }

    pub fn is_allow_attr(attr: &syn::Attribute) -> bool {
        if attr.path().is_ident("allow") {
            return true;
        }

        let syn::Meta::List(list) = &attr.meta else {
            return false;
        };

        list.path.is_ident("cfg_attr") && list.tokens.to_string().contains("allow")
    }

    fn is_test_attr(attr: &syn::Attribute) -> bool {
        if attr.path().is_ident("test") {
            return true;
        }

        if !attr.path().is_ident("cfg") {
            return false;
        }

        let syn::Meta::List(list) = &attr.meta else {
            return false;
        };
        let mut args = list.tokens.clone().into_iter();
        matches!((args.next(), args.next()), (Some(TokenTree::Ident(name)), None) if name == "test")
    }
}
