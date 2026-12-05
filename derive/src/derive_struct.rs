use crate::attribute::ContainerAttributes;
use crate::attribute::FieldAttributes;
use virtue::prelude::*;

pub(crate) struct DeriveStruct {
    pub fields: Option<Fields>,
    pub attributes: ContainerAttributes,
}

fn fixed_size_const_exprs(
    fields: Option<&Fields>,
    trait_path: &str,
    crate_name: &str,
) -> Result<Option<(String, String)>> {
    let Some(fields) = fields else {
        return Ok(Some((
            "core::option::Option::Some(0)".to_string(),
            "core::option::Option::Some(0)".to_string(),
        )));
    };
    let mut fixed_parts = Vec::new();
    let mut varint_parts = Vec::new();
    match fields {
        | Fields::Struct(s) => {
            for (_ident, field) in s {
                let attrs = field
                    .attributes
                    .get_attribute::<FieldAttributes>()?
                    .unwrap_or_default();
                if attrs.with_serde {
                    return Ok(None);
                }
                let ty = field.type_string();
                if ty.contains('&') {
                    return Ok(None);
                }
                fixed_parts.push(format!(
                    "sz = {crate_name}::utils::add_fixed_size(sz, <{ty} as {trait_path}>::__FIXED_SIZE_BINCODE_FIXED);"
                ));
                varint_parts.push(format!(
                    "sz = {crate_name}::utils::add_fixed_size(sz, <{ty} as {trait_path}>::__FIXED_SIZE_BINCODE_VARINT);"
                ));
            }
        },
        | Fields::Tuple(t) => {
            for field in t {
                let attrs = field
                    .attributes
                    .get_attribute::<FieldAttributes>()?
                    .unwrap_or_default();
                if attrs.with_serde {
                    return Ok(None);
                }
                let ty = field.type_string();
                if ty.contains('&') {
                    return Ok(None);
                }
                fixed_parts.push(format!(
                    "sz = {crate_name}::utils::add_fixed_size(sz, <{ty} as {trait_path}>::__FIXED_SIZE_BINCODE_FIXED);"
                ));
                varint_parts.push(format!(
                    "sz = {crate_name}::utils::add_fixed_size(sz, <{ty} as {trait_path}>::__FIXED_SIZE_BINCODE_VARINT);"
                ));
            }
        },
    }
    if fixed_parts.is_empty() {
        return Ok(Some((
            "core::option::Option::Some(0)".to_string(),
            "core::option::Option::Some(0)".to_string(),
        )));
    }
    let fixed_expr = format!(
        "{{ let mut sz: core::option::Option<usize> = core::option::Option::Some(0); {} sz }}",
        fixed_parts.join(" ")
    );
    let varint_expr = format!(
        "{{ let mut sz: core::option::Option<usize> = core::option::Option::Some(0); {} sz }}",
        varint_parts.join(" ")
    );
    Ok(Some((fixed_expr, varint_expr)))
}

fn varint_max_size_const_expr(
    fields: Option<&Fields>,
    crate_name: &str,
) -> Result<Option<String>> {
    let Some(fields) = fields else {
        return Ok(Some("core::option::Option::Some(0)".to_string()));
    };
    let mut parts = Vec::new();
    match fields {
        | Fields::Struct(s) => {
            for (_ident, field) in s {
                let attrs = field
                    .attributes
                    .get_attribute::<FieldAttributes>()?
                    .unwrap_or_default();
                if attrs.with_serde {
                    return Ok(None);
                }
                let ty = field.type_string();
                if ty.contains('&') {
                    return Ok(None);
                }
                parts.push(format!(
                    "sz = {crate_name}::utils::add_fixed_size(sz, <{ty} as {crate_name}::Encode>::__VARINT_MAX_SIZE);"
                ));
            }
        },
        | Fields::Tuple(t) => {
            for field in t {
                let attrs = field
                    .attributes
                    .get_attribute::<FieldAttributes>()?
                    .unwrap_or_default();
                if attrs.with_serde {
                    return Ok(None);
                }
                let ty = field.type_string();
                if ty.contains('&') {
                    return Ok(None);
                }
                parts.push(format!(
                    "sz = {crate_name}::utils::add_fixed_size(sz, <{ty} as {crate_name}::Encode>::__VARINT_MAX_SIZE);"
                ));
            }
        },
    }
    if parts.is_empty() {
        return Ok(Some("core::option::Option::Some(0)".to_string()));
    }
    Ok(Some(format!(
        "{{ let mut sz: core::option::Option<usize> = core::option::Option::Some(0); {} sz }}",
        parts.join(" ")
    )))
}

fn pod_const_exprs(
    fields: Option<&Fields>,
    trait_path: &str,
) -> Result<Option<(String, String)>> {
    let Some(fields) = fields else {
        return Ok(None);
    };
    let mut fixed_checks = Vec::new();
    let mut varint_checks = Vec::new();
    match fields {
        | Fields::Struct(s) => {
            for (ident, field) in s {
                let attrs = field
                    .attributes
                    .get_attribute::<FieldAttributes>()?
                    .unwrap_or_default();
                if attrs.with_serde {
                    return Ok(None);
                }
                let ty = field.type_string();
                if ty.contains('&') {
                    return Ok(None);
                }
                let name = ident.to_string();
                fixed_checks.push(format!(
                    "if !<{ty} as {trait_path}>::__IS_POD_NATIVE_FIXED || core::mem::offset_of!(Self, {name}) != off {{ ok = false; }} off += core::mem::size_of::<{ty}>();"
                ));
                varint_checks.push(format!(
                    "if !<{ty} as {trait_path}>::__IS_POD_NATIVE_VARINT || core::mem::offset_of!(Self, {name}) != off {{ ok = false; }} off += core::mem::size_of::<{ty}>();"
                ));
            }
        },
        | Fields::Tuple(t) => {
            for (idx, field) in t.iter().enumerate() {
                let attrs = field
                    .attributes
                    .get_attribute::<FieldAttributes>()?
                    .unwrap_or_default();
                if attrs.with_serde {
                    return Ok(None);
                }
                let ty = field.type_string();
                if ty.contains('&') {
                    return Ok(None);
                }
                fixed_checks.push(format!(
                    "if !<{ty} as {trait_path}>::__IS_POD_NATIVE_FIXED || core::mem::offset_of!(Self, {idx}) != off {{ ok = false; }} off += core::mem::size_of::<{ty}>();"
                ));
                varint_checks.push(format!(
                    "if !<{ty} as {trait_path}>::__IS_POD_NATIVE_VARINT || core::mem::offset_of!(Self, {idx}) != off {{ ok = false; }} off += core::mem::size_of::<{ty}>();"
                ));
            }
        },
    }
    if fixed_checks.is_empty() {
        return Ok(None);
    }
    let fixed_expr = format!(
        "{{ let mut off: usize = 0; let mut ok: bool = true; {} ok && off == core::mem::size_of::<Self>() }}",
        fixed_checks.join(" ")
    );
    let varint_expr = format!(
        "{{ let mut off: usize = 0; let mut ok: bool = true; {} ok && off == core::mem::size_of::<Self>() }}",
        varint_checks.join(" ")
    );
    Ok(Some((fixed_expr, varint_expr)))
}

fn push_encode_fields(
    fields: &Fields,
    crate_name: &str,
    body: &mut StreamBuilder,
) -> Result<()> {
    for field in fields.names() {
        let attributes = field
            .attributes()
            .get_attribute::<FieldAttributes>()?
            .unwrap_or_default();
        if attributes.with_serde {
            body.push_parsed(format!(
                "{0}::Encode::encode(&{0}::serde::Compat(&self.{1}), encoder)?;",
                crate_name, field
            ))?;
        } else {
            body.push_parsed(format!(
                "{}::Encode::encode(&self.{}, encoder)?;",
                crate_name, field
            ))?;
        }
    }
    Ok(())
}

fn push_decode_struct_ok(
    fields: Option<&Fields>,
    crate_name: &str,
    decode_context: &str,
    is_borrow: bool,
    body: &mut StreamBuilder,
) -> Result<()> {
    body.push_parsed("core::result::Result::Ok")?;
    body.group(Delimiter::Parenthesis, |ok_group| {
        ok_group.ident_str("Self");
        ok_group.group(Delimiter::Brace, |struct_body| {
            if let Some(fields) = fields {
                for field in fields.names() {
                    let attributes = field
                        .attributes()
                        .get_attribute::<FieldAttributes>()?
                        .unwrap_or_default();
                    if is_borrow {
                        if attributes.with_serde {
                            struct_body.push_parsed(format!(
                                "{1}: (<{0}::serde::BorrowCompat<_> as {0}::BorrowDecode::<'_, {2}>>::borrow_decode(decoder)?).0,",
                                crate_name, field, decode_context,
                            ))?;
                        } else {
                            struct_body.push_parsed(format!(
                                "{1}: {0}::BorrowDecode::<'_, {2}>::borrow_decode(decoder)?,",
                                crate_name, field, decode_context,
                            ))?;
                        }
                    } else if attributes.with_serde {
                        struct_body.push_parsed(format!(
                            "{1}: (<{0}::serde::Compat<_> as {0}::Decode::<{2}>>::decode(decoder)?).0,",
                            crate_name, field, decode_context,
                        ))?;
                    } else {
                        struct_body.push_parsed(format!(
                            "{1}: {0}::Decode::decode(decoder)?,",
                            crate_name, field
                        ))?;
                    }
                }
            }
            Ok(())
        })?;
        Ok(())
    })?;
    Ok(())
}

impl DeriveStruct {
    pub fn generate_encode(
        self,
        generator: &mut Generator,
    ) -> Result<()> {
        let crate_name = &self.attributes.crate_name;
        let encode_trait = format!("{}::Encode", crate_name);
        let fixed_exprs =
            if self.attributes.encode_bounds.is_none() && self.attributes.bounds.is_none() {
                fixed_size_const_exprs(self.fields.as_ref(), &encode_trait, crate_name)?
            } else {
                None
            };

        let pod_exprs =
            if self.attributes.encode_bounds.is_none() && self.attributes.bounds.is_none() {
                pod_const_exprs(self.fields.as_ref(), &encode_trait)?
            } else {
                None
            };

        let mut has_lifetimes = false;
        let mut has_generics = false;
        let mut impl_for = generator.impl_for(encode_trait);
        let impl_gen = impl_for.modify_generic_constraints(|generics, where_constraints| {
            has_lifetimes = generics.iter_lifetimes().next().is_some();
            has_generics = generics.iter_generics().next().is_some();
            if let Some((bounds, lit)) =
                (self.attributes.encode_bounds.as_ref()).or(self.attributes.bounds.as_ref())
            {
                where_constraints.clear();
                where_constraints
                    .push_parsed_constraint(bounds)
                    .map_err(|e| e.with_span(lit.span()))?;
            } else {
                for g in generics.iter_generics() {
                    where_constraints
                        .push_constraint(g, format!("{}::Encode", crate_name))
                        .unwrap();
                }
            }
            Ok(())
        })?;

        if !has_lifetimes && let Some((fixed_expr, varint_expr)) = fixed_exprs {
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_FIXED", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed(&fixed_expr)?;
                    Ok(())
                })?;
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_VARINT", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed(&varint_expr)?;
                    Ok(())
                })?;
        }

        if !has_lifetimes
            && !has_generics
            && let Some((pod_fixed_expr, pod_varint_expr)) = pod_exprs
        {
            impl_gen
                .generate_const("__IS_POD_NATIVE_FIXED", "bool")
                .with_value(|b| {
                    b.push_parsed(&pod_fixed_expr)?;
                    Ok(())
                })?;
            impl_gen
                .generate_const("__IS_POD_NATIVE_VARINT", "bool")
                .with_value(|b| {
                    b.push_parsed(&pod_varint_expr)?;
                    Ok(())
                })?;
        }

        if !has_lifetimes
            && self.attributes.encode_bounds.is_none()
            && self.attributes.bounds.is_none()
            && let Some(varint_max_expr) =
                varint_max_size_const_expr(self.fields.as_ref(), crate_name)?
        {
            impl_gen
                .generate_const("__VARINT_MAX_SIZE", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed(&varint_max_expr)?;
                    Ok(())
                })?;
        }

        impl_gen
            .generate_fn("encode")
            .with_inline_always()
            .with_generic_deps("__E", [format!("{}::enc::Encoder", crate_name)])
            .with_self_arg(virtue::generate::FnSelfArg::RefSelf)
            .with_arg("encoder", "&mut __E")
            .with_return_type(format!(
                "core::result::Result<(), {}::error::EncodeError>",
                crate_name
            ))
            .body(|fn_body| {
                if let Some(fields) = self.fields.as_ref() {
                    let field_names = fields.names();
                    if !has_lifetimes && !has_generics && !field_names.is_empty() {
                        fn_body.push_parsed(format!(
                            "if let core::option::Option::Some(__res) = {0}::enc::try_encode_pod(encoder, self, <Self as {0}::Encode>::__IS_POD_NATIVE_FIXED, <Self as {0}::Encode>::__IS_POD_NATIVE_VARINT) {{ return __res; }}",
                            crate_name
                        ))?;
                    }
                    if !has_lifetimes && field_names.len() >= 2 {
                        fn_body.push_parsed(format!(
                            "if let core::option::Option::Some(__res) = {0}::enc::try_encode_fixed",
                            crate_name
                        ))?;
                        fn_body.group(Delimiter::Parenthesis, |args| {
                            args.push_parsed(format!(
                                "encoder, <Self as {0}::Encode>::__FIXED_SIZE_BINCODE_FIXED, <Self as {0}::Encode>::__FIXED_SIZE_BINCODE_VARINT, |encoder|",
                                crate_name
                            ))?;
                            args.group(Delimiter::Brace, |closure_body| {
                                push_encode_fields(fields, crate_name, closure_body)?;
                                closure_body.push_parsed("core::result::Result::Ok(())")?;
                                Ok(())
                            })?;
                            Ok(())
                        })?;
                        fn_body.group(Delimiter::Brace, |ret_body| {
                            ret_body.push_parsed("return __res;")?;
                            Ok(())
                        })?;
                        fn_body.push_parsed(format!(
                            "if let core::option::Option::Some(__res) = {0}::enc::try_encode_varint_bounded",
                            crate_name
                        ))?;
                        fn_body.group(Delimiter::Parenthesis, |args| {
                            args.push_parsed(format!(
                                "encoder, <Self as {0}::Encode>::__VARINT_MAX_SIZE, |encoder|",
                                crate_name
                            ))?;
                            args.group(Delimiter::Brace, |closure_body| {
                                push_encode_fields(fields, crate_name, closure_body)?;
                                closure_body.push_parsed("core::result::Result::Ok(())")?;
                                Ok(())
                            })?;
                            Ok(())
                        })?;
                        fn_body.group(Delimiter::Brace, |ret_body| {
                            ret_body.push_parsed("return __res;")?;
                            Ok(())
                        })?;
                    }
                    fn_body.push_parsed(format!(
                        "encoder.encode_struct_header({})?;",
                        field_names.len()
                    ))?;
                    push_encode_fields(fields, crate_name, fn_body)?;
                } else {
                    fn_body.push_parsed("encoder.encode_struct_header(0)?;")?;
                }
                fn_body.push_parsed("core::result::Result::Ok(())")?;
                Ok(())
            })?;
        Ok(())
    }

    pub fn generate_decode(
        self,
        generator: &mut Generator,
    ) -> Result<()> {
        // Remember to keep this mostly in sync with generate_borrow_decode
        let crate_name = &self.attributes.crate_name;
        let decode_context = if let Some((decode_context, _)) = &self.attributes.decode_context {
            decode_context.as_str()
        } else {
            "__Context"
        };
        let decode_trait = format!("{}::Decode<{}>", crate_name, decode_context);
        let fixed_exprs =
            if self.attributes.decode_bounds.is_none() && self.attributes.bounds.is_none() {
                fixed_size_const_exprs(self.fields.as_ref(), &decode_trait, crate_name)?
            } else {
                None
            };
        let pod_exprs =
            if self.attributes.decode_bounds.is_none() && self.attributes.bounds.is_none() {
                pod_const_exprs(self.fields.as_ref(), &decode_trait)?
            } else {
                None
            };

        let mut impl_for = generator.impl_for(format!("{}::Decode", crate_name));
        if self.attributes.decode_context.is_none() {
            impl_for = impl_for.with_impl_generics(["__Context"]);
        }

        let mut has_lifetimes = false;
        let mut has_generics = false;
        let mut impl_for = impl_for.with_trait_generics([decode_context]);
        let impl_gen = impl_for.modify_generic_constraints(|generics, where_constraints| {
            has_lifetimes = generics.iter_lifetimes().next().is_some();
            has_generics = generics.iter_generics().next().is_some();
            if let Some((bounds, lit)) =
                (self.attributes.decode_bounds.as_ref()).or(self.attributes.bounds.as_ref())
            {
                where_constraints.clear();
                where_constraints
                    .push_parsed_constraint(bounds)
                    .map_err(|e| e.with_span(lit.span()))?;
            } else {
                for g in generics.iter_generics() {
                    where_constraints
                        .push_constraint(g, format!("{}::Decode<{}>", crate_name, decode_context))
                        .unwrap();
                }
            }
            Ok(())
        })?;

        if !has_lifetimes && let Some((fixed_expr, varint_expr)) = fixed_exprs {
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_FIXED", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed(&fixed_expr)?;
                    Ok(())
                })?;
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_VARINT", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed(&varint_expr)?;
                    Ok(())
                })?;
        }

        if !has_lifetimes
            && !has_generics
            && let Some((pod_fixed_expr, pod_varint_expr)) = pod_exprs
        {
            impl_gen
                .generate_const("__IS_POD_NATIVE_FIXED", "bool")
                .with_value(|b| {
                    b.push_parsed(&pod_fixed_expr)?;
                    Ok(())
                })?;
            impl_gen
                .generate_const("__IS_POD_NATIVE_VARINT", "bool")
                .with_value(|b| {
                    b.push_parsed(&pod_varint_expr)?;
                    Ok(())
                })?;
        }

        impl_gen
            .generate_fn("decode")
            .with_inline_always()
            .with_generic_deps("__D", [format!("{}::de::Decoder<Context = {}>", crate_name, decode_context)])
            .with_arg("decoder", "&mut __D")
            .with_return_type(format!("core::result::Result<Self, {}::error::DecodeError>", crate_name))
            .body(|fn_body| {
                if let Some(fields) = self.fields.as_ref() {
                    let count = fields.names().len();
                    if !has_lifetimes && !has_generics && count > 0 {
                        fn_body.push_parsed(format!(
                            "if let core::option::Option::Some(__res) = {0}::de::try_decode_pod(decoder, <Self as {0}::Decode<{1}>>::__IS_POD_NATIVE_FIXED, <Self as {0}::Decode<{1}>>::__IS_POD_NATIVE_VARINT) {{ return __res; }}",
                            crate_name, decode_context
                        ))?;
                    }
                    if !has_lifetimes && count >= 2 {
                        fn_body.push_parsed(format!(
                            "if let core::option::Option::Some(__res) = {0}::de::try_decode_fixed",
                            crate_name
                        ))?;
                        fn_body.group(Delimiter::Parenthesis, |args| {
                            args.push_parsed(format!(
                                "decoder, <Self as {0}::Decode<{1}>>::__FIXED_SIZE_BINCODE_FIXED, <Self as {0}::Decode<{1}>>::__FIXED_SIZE_BINCODE_VARINT, |decoder|",
                                crate_name, decode_context
                            ))?;
                            args.group(Delimiter::Brace, |closure_body| {
                                push_decode_struct_ok(Some(fields), crate_name, decode_context, false, closure_body)
                            })?;
                            Ok(())
                        })?;
                        fn_body.group(Delimiter::Brace, |ret_body| {
                            ret_body.push_parsed("return __res;")?;
                            Ok(())
                        })?;
                    }
                    fn_body.push_parsed(format!(
                        "decoder.decode_struct_header({})?;",
                        count
                    ))?;
                } else {
                    fn_body.push_parsed("decoder.decode_struct_header(0)?;")?;
                }

                push_decode_struct_ok(self.fields.as_ref(), crate_name, decode_context, false, fn_body)?;
                Ok(())
            })?;
        drop(impl_for);
        self.generate_borrow_decode(generator)?;
        Ok(())
    }

    pub fn generate_borrow_decode(
        self,
        generator: &mut Generator,
    ) -> Result<()> {
        // Remember to keep this mostly in sync with generate_decode
        let crate_name = self.attributes.crate_name;

        let decode_context = if let Some((decode_context, _)) = &self.attributes.decode_context {
            decode_context.as_str()
        } else {
            "__Context"
        };
        let borrow_trait = format!(
            "{}::de::BorrowDecode<'__de, {}>",
            crate_name, decode_context
        );
        let fixed_exprs =
            if self.attributes.borrow_decode_bounds.is_none() && self.attributes.bounds.is_none() {
                fixed_size_const_exprs(self.fields.as_ref(), &borrow_trait, &crate_name)?
            } else {
                None
            };
        let pod_exprs =
            if self.attributes.borrow_decode_bounds.is_none() && self.attributes.bounds.is_none() {
                pod_const_exprs(self.fields.as_ref(), &borrow_trait)?
            } else {
                None
            };

        let mut impl_for = generator
            .impl_for_with_lifetimes(format!("{}::BorrowDecode", crate_name), ["__de"])
            .with_trait_generics([decode_context]);
        if self.attributes.decode_context.is_none() {
            impl_for = impl_for.with_impl_generics(["__Context"]);
        }

        let mut has_lifetimes = false;
        let mut has_generics = false;
        let impl_gen = impl_for.modify_generic_constraints(|generics, where_constraints| {
            has_lifetimes = generics.iter_lifetimes().next().is_some();
            has_generics = generics.iter_generics().next().is_some();
            if let Some((bounds, lit)) =
                (self.attributes.borrow_decode_bounds.as_ref()).or(self.attributes.bounds.as_ref())
            {
                where_constraints.clear();
                where_constraints
                    .push_parsed_constraint(bounds)
                    .map_err(|e| e.with_span(lit.span()))?;
            } else {
                for g in generics.iter_generics() {
                    where_constraints
                        .push_constraint(
                            g,
                            format!(
                                "{}::de::BorrowDecode<'__de, {}>",
                                crate_name, decode_context
                            ),
                        )
                        .unwrap();
                }
                for lt in generics.iter_lifetimes() {
                    where_constraints.push_parsed_constraint(format!("'__de: '{}", lt.ident))?;
                }
            }
            Ok(())
        })?;

        if !has_lifetimes && let Some((fixed_expr, varint_expr)) = fixed_exprs {
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_FIXED", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed(&fixed_expr)?;
                    Ok(())
                })?;
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_VARINT", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed(&varint_expr)?;
                    Ok(())
                })?;
        }

        if !has_lifetimes
            && !has_generics
            && let Some((pod_fixed_expr, pod_varint_expr)) = pod_exprs
        {
            impl_gen
                .generate_const("__IS_POD_NATIVE_FIXED", "bool")
                .with_value(|b| {
                    b.push_parsed(&pod_fixed_expr)?;
                    Ok(())
                })?;
            impl_gen
                .generate_const("__IS_POD_NATIVE_VARINT", "bool")
                .with_value(|b| {
                    b.push_parsed(&pod_varint_expr)?;
                    Ok(())
                })?;
        }

        impl_gen
            .generate_fn("borrow_decode")
            .with_inline_always()
            .with_generic_deps("__D", [format!("{}::de::BorrowDecoder<'__de, Context = {}>", crate_name, decode_context)])
            .with_arg("decoder", "&mut __D")
            .with_return_type(format!("core::result::Result<Self, {}::error::DecodeError>", crate_name))
            .body(|fn_body| {
                if let Some(fields) = self.fields.as_ref() {
                    let count = fields.names().len();
                    if !has_lifetimes && !has_generics && count > 0 {
                        fn_body.push_parsed(format!(
                            "if let core::option::Option::Some(__res) = {0}::de::try_decode_pod(decoder, <Self as {0}::BorrowDecode<'__de, {1}>>::__IS_POD_NATIVE_FIXED, <Self as {0}::BorrowDecode<'__de, {1}>>::__IS_POD_NATIVE_VARINT) {{ return __res; }}",
                            crate_name, decode_context
                        ))?;
                    }
                    if !has_lifetimes && count >= 2 {
                        fn_body.push_parsed(format!(
                            "if let core::option::Option::Some(__res) = {0}::de::try_borrow_decode_fixed",
                            crate_name
                        ))?;
                        fn_body.group(Delimiter::Parenthesis, |args| {
                            args.push_parsed(format!(
                                "decoder, <Self as {0}::BorrowDecode<'__de, {1}>>::__FIXED_SIZE_BINCODE_FIXED, <Self as {0}::BorrowDecode<'__de, {1}>>::__FIXED_SIZE_BINCODE_VARINT, |decoder|",
                                crate_name, decode_context
                            ))?;
                            args.group(Delimiter::Brace, |closure_body| {
                                push_decode_struct_ok(Some(fields), &crate_name, decode_context, true, closure_body)
                            })?;
                            Ok(())
                        })?;
                        fn_body.group(Delimiter::Brace, |ret_body| {
                            ret_body.push_parsed("return __res;")?;
                            Ok(())
                        })?;
                    }
                    fn_body.push_parsed(format!(
                        "decoder.decode_struct_header({})?;",
                        count
                    ))?;
                } else {
                    fn_body.push_parsed("decoder.decode_struct_header(0)?;")?;
                }

                push_decode_struct_ok(self.fields.as_ref(), &crate_name, decode_context, true, fn_body)?;
                Ok(())
            })?;
        Ok(())
    }
}
