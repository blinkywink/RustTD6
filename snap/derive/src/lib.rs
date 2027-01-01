//! `#[derive(Snap)]`: writes and reads every field of a type, in order. It is made from the fields
//! the type really has, so a new field is included by itself, and one whose type has no `Snap` is
//! a compile error ("the trait bound `X: Snap` is not satisfied": give X the derive too).
//!
//! `#[snap(skip = "why")]` on a field leaves it out: a load gets its `Default`. Only for caches that
//! rebuild the same and for things that are drawn, never for what a step reads.
//! `#[snap(local = "why")]` leaves out what is this player's own (their hero in the shop, their start of
//! the match): `x.keep_local(own)` puts it back after a load.
//! `#[snap(id)]` on a field: its words are ids a step goes by, not names of looks, so `rrbtd6_snap::renamed`
//! leaves them.
//! `#[snap(marks)]` on a type notes where each field begins (`Writer::marks`), for a test's
//! "which field differs".
use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Field, Fields, LitStr, parse_macro_input};

#[derive(Clone, Copy, PartialEq)]
enum How {
    Saved,
    Skipped,
    Local,
    Id,
}

fn how(f: &Field) -> syn::Result<How> {
    let mut how = How::Saved;
    for a in f.attrs.iter().filter(|a| a.path().is_ident("snap")) {
        a.parse_nested_meta(|m| {
            if m.path.is_ident("id") {
                how = How::Id;
                return Ok(());
            }
            how = if m.path.is_ident("skip") {
                How::Skipped
            } else if m.path.is_ident("local") {
                How::Local
            } else {
                return Err(m.error("expected `id`, `skip = \"why\"` or `local = \"why\"`"));
            };
            let why: LitStr = m.value()?.parse()?;
            if why.value().trim().is_empty() {
                return Err(syn::Error::new(why.span(), "say why this field may be left out"));
            }
            Ok(())
        })?;
    }
    Ok(how)
}

/// (names to bind, the writes, the constructor's body)
fn fields(fs: &Fields, marks: bool) -> syn::Result<(Tokens, Tokens, Tokens)> {
    let (mut binds, mut puts, mut gets) = (Tokens::new(), Tokens::new(), Tokens::new());
    for (i, f) in fs.iter().enumerate() {
        let var = format_ident!("f{}", i);
        let how = how(f)?;
        let skip = matches!(how, How::Skipped | How::Local);
        let name = f.ident.as_ref().map(|n| n.to_string()).unwrap_or_else(|| i.to_string());
        let bind = if skip { quote!(_) } else { quote!(#var) };
        let get = if skip { quote!(::core::default::Default::default()) } else { quote!(::rrbtd6_snap::Snap::get(r)?) };
        match &f.ident {
            Some(n) => {
                binds.extend(quote!(#n: #bind,));
                gets.extend(quote!(#n: #get,));
            }
            None => {
                binds.extend(quote!(#bind,));
                gets.extend(quote!(#get,));
            }
        }
        if !skip {
            if marks {
                puts.extend(quote!(w.mark(#name);));
            }
            puts.extend(match how {
                How::Id => quote!(w.unrenamed(|w| ::rrbtd6_snap::Snap::put(#var, w));),
                _ => quote!(::rrbtd6_snap::Snap::put(#var, w);),
            });
        }
    }
    Ok(match fs {
        Fields::Named(_) => (quote!({#binds}), puts, quote!({#gets})),
        Fields::Unnamed(_) => (quote!((#binds)), puts, quote!((#gets))),
        Fields::Unit => (quote!(), puts, quote!()),
    })
}

/// How many fields one function reads.
const GROUP: usize = 8;

/// A large struct's reader: a function per `GROUP` fields, then the whole from their tuples. A failed read drops
/// every field before it, and written out for each field that is quadratic: `Game`'s reader was one 3 MB
/// function that took the compiler minutes and over 8 GB (2026-12-23). The order and the bytes are the same.
fn grouped(fs: &Fields) -> syn::Result<Tokens> {
    let (mut reads, mut gets) = (Tokens::new(), Tokens::new());
    let all: Vec<&Field> = fs.iter().collect();
    for (g, part) in all.chunks(GROUP).enumerate() {
        let (group, read) = (format_ident!("g{}", g), format_ident!("read{}", g));
        let (mut types, mut values) = (Tokens::new(), Tokens::new());
        for (i, f) in part.iter().enumerate() {
            let ty = &f.ty;
            types.extend(quote!(#ty,));
            values.extend(if matches!(how(f)?, How::Saved | How::Id) { quote!(::rrbtd6_snap::Snap::get(r)?,) } else { quote!(::core::default::Default::default(),) });
            let at = syn::Index::from(i);
            match &f.ident {
                Some(n) => gets.extend(quote!(#n: #group.#at,)),
                None => gets.extend(quote!(#group.#at,)),
            }
        }
        reads.extend(quote! {
            #[inline(never)]
            #[allow(unused_variables, clippy::all)]
            fn #read(r: &mut ::rrbtd6_snap::Reader) -> ::core::result::Result<(#types), ::rrbtd6_snap::Error> { Ok((#values)) }
            let #group = #read(r)?;
        });
    }
    Ok(match fs {
        Fields::Named(_) => quote!(#reads Ok(Self { #gets })),
        _ => quote!(#reads Ok(Self(#gets))),
    })
}

#[proc_macro_derive(Snap, attributes(snap))]
pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input).unwrap_or_else(|e| e.to_compile_error()).into()
}

fn expand(input: &DeriveInput) -> syn::Result<Tokens> {
    let name = &input.ident;
    let mut marks = false;
    for a in input.attrs.iter().filter(|a| a.path().is_ident("snap")) {
        a.parse_nested_meta(|m| if m.path.is_ident("marks") { marks = true; Ok(()) } else { Err(m.error("expected `marks`")) })?;
    }
    let mut generics = input.generics.clone();
    for p in generics.type_params_mut() {
        p.bounds.push(syn::parse_quote!(::rrbtd6_snap::Snap));
    }
    let (params, args, bounds) = generics.split_for_impl();
    let mut local = Tokens::new();
    if let Data::Struct(s) = &input.data {
        for f in &s.fields {
            if let (How::Local, Some(n)) = (how(f)?, &f.ident) {
                local.extend(quote!(::core::mem::swap(&mut self.#n, &mut own.#n);));
            }
        }
    }
    if !local.is_empty() {
        local = quote! {
            impl #params #name #args #bounds {
                /// Puts this player's own fields back (`#[snap(local)]`), from the game they had.
                pub fn keep_local(&mut self, own: &mut Self) { #local }
            }
        };
    }
    let (put, get) = match &input.data {
        Data::Struct(s) => {
            let (binds, puts, gets) = fields(&s.fields, marks)?;
            let get = if s.fields.len() > GROUP && generics.params.is_empty() { grouped(&s.fields)? } else { quote!(Ok(Self #gets)) };
            (quote!(let Self #binds = self; #puts), get)
        }
        Data::Enum(e) => {
            let (mut puts, mut gets) = (Tokens::new(), Tokens::new());
            if e.variants.len() > 256 {
                return Err(syn::Error::new_spanned(name, "Snap: more than 256 variants"));
            }
            for (i, v) in e.variants.iter().enumerate() {
                let (tag, id) = (i as u8, &v.ident);
                let (binds, put, get) = fields(&v.fields, false)?;
                puts.extend(quote!(Self::#id #binds => { w.tag(#tag); #put }));
                gets.extend(quote!(#tag => Ok(Self::#id #get),));
            }
            let put = if e.variants.is_empty() { quote!(match *self {}) } else { quote!(match self { #puts }) };
            (put, quote!(match r.tag()? { #gets t => Err(r.bad_tag(stringify!(#name), t)) }))
        }
        Data::Union(_) => return Err(syn::Error::new_spanned(name, "Snap: a union can't be saved")),
    };
    Ok(quote! {
        #local
        #[automatically_derived]
        impl #params ::rrbtd6_snap::Snap for #name #args #bounds {
            #[allow(unused_variables, clippy::all)]
            fn put(&self, w: &mut ::rrbtd6_snap::Writer) { #put }
            #[allow(unused_variables, clippy::all)]
            fn get(r: &mut ::rrbtd6_snap::Reader) -> ::core::result::Result<Self, ::rrbtd6_snap::Error> { #get }
        }
    })
}
