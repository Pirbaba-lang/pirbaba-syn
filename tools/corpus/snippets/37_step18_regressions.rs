// Step 18 corpus round 2 regressions: member macro semi
// (darling_core / serde), gen ident in scrutinee position
// (async-trait), Token![&] type, parse_quote_spanned
// lifetime tokens.
impl S {
    add_child!(error, span_error, Error);
    add_child!(warning, span_warning, Warning);
    m![x, y];
    m! { z }
}

trait T {
    m!(x);
}

#[doc]
struct BareDoc;

#[derive(gen, Debug)]
struct DeriveGen;

fn visit_opt_lifetime(reference: &Token![&], lifetime: &mut Option<Lifetime>) {}

fn f() {
    let lifetime = parse_quote_spanned!(span=> 'async_trait);
    if let GenericArgument::Lifetime(lifetime) = gen {
        self.visit_lifetime(lifetime);
    }
    while let Some(x) = gen {
        break;
    }
    match gen {
        _ => {}
    }
    if let Some(punct) = ty.bounds.pairs_mut().next().unwrap().punct_mut() {
        punct.span = span;
    }
    *elem = Type::Paren(TypeParen {
        paren_token: Paren(paren_span),
        elem: Box::new(mem::replace(elem, placeholder)),
    });
}
