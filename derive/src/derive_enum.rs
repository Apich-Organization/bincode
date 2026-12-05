use crate::attribute::ContainerAttributes;
use crate::attribute::FieldAttributes;
use crate::stream_builder_ext::StreamBuilderExt;
use virtue::prelude::*;

const TUPLE_FIELD_PREFIX: &str = "field_";

const fn tag_varint_size(idx: usize) -> usize {
    if idx <= 250 {
        1
    } else if idx <= u16::MAX as usize {
        3
    } else {
        5
    }
}

fn variant_size_const_exprs(
    fields: &Fields,
    trait_path: &str,
    crate_name: &str,
    fixed_init: usize,
    varint_init: usize,
) -> Result<Option<(String, String)>> {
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
    let fixed_expr = format!(
        "{{ let mut sz: core::option::Option<usize> = core::option::Option::Some({fixed_init}); {} sz }}",
        fixed_parts.join(" ")
    );
    let varint_expr = format!(
        "{{ let mut sz: core::option::Option<usize> = core::option::Option::Some({varint_init}); {} sz }}",
        varint_parts.join(" ")
    );
    Ok(Some((fixed_expr, varint_expr)))
}

fn variant_varint_max_expr(
    fields: Option<&Fields>,
    crate_name: &str,
    tag_size: usize,
) -> Result<Option<String>> {
    let Some(fields) = fields else {
        return Ok(Some(format!("core::option::Option::Some({tag_size})")));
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
    Ok(Some(format!(
        "{{ let mut sz: core::option::Option<usize> = core::option::Option::Some({tag_size}); {} sz }}",
        parts.join(" ")
    )))
}

fn enum_varint_max_size_expr(
    variants: &[EnumVariant],
    crate_name: &str,
) -> Result<Option<String>> {
    if variants.is_empty() {
        return Ok(None);
    }
    let mut variant_exprs = Vec::with_capacity(variants.len());
    for (idx, variant) in variants.iter().enumerate() {
        let Some(expr) =
            variant_varint_max_expr(variant.fields.as_ref(), crate_name, tag_varint_size(idx))?
        else {
            return Ok(None);
        };
        variant_exprs.push(expr);
    }
    let mut body = String::from(
        "{ let mut max: core::option::Option<usize> = core::option::Option::Some(0); ",
    );
    for expr in variant_exprs {
        body.push_str(&format!(
            "max = match (max, {expr}) {{ (core::option::Option::Some(a), core::option::Option::Some(b)) => core::option::Option::Some(if a > b {{ a }} else {{ b }}), _ => core::option::Option::None }}; "
        ));
    }
    body.push_str("max }");
    Ok(Some(body))
}

fn push_decode_variant_ok(
    variant: &EnumVariant,
    fields: Option<&Fields>,
    crate_name: &str,
    borrow: bool,
    arm_body: &mut StreamBuilder,
) -> Result<()> {
    arm_body.push_parsed("core::result::Result::Ok")?;
    arm_body.group(Delimiter::Parenthesis, |variant_case_body| {
        variant_case_body.ident_str("Self");
        variant_case_body.puncts("::");
        variant_case_body.ident_ref(&variant.name);

        variant_case_body.group(Delimiter::Brace, |variant_body| {
            if let Some(fields) = fields {
                let names = fields.names();
                let is_tuple = matches!(fields, Fields::Tuple(_));
                for (idx, field) in names.into_iter().enumerate() {
                    if is_tuple {
                        variant_body.lit_usize(idx);
                    } else {
                        variant_body.ident_ref(&field.unwrap_ident());
                    }
                    variant_body.punct(':');
                    let attributes = field
                        .attributes()
                        .get_attribute::<FieldAttributes>()?
                        .unwrap_or_default();
                    if borrow {
                        if attributes.with_serde {
                            variant_body.push_parsed(format!(
                                "<{0}::serde::BorrowCompat<_> as {0}::BorrowDecode::<__D::Context>>::borrow_decode(decoder)?.0,",
                                crate_name
                            ))?;
                        } else {
                            variant_body.push_parsed(format!(
                                "{}::BorrowDecode::<__D::Context>::borrow_decode(decoder)?,",
                                crate_name
                            ))?;
                        }
                    } else if attributes.with_serde {
                        variant_body.push_parsed(format!(
                            "<{0}::serde::Compat<_> as {0}::Decode::<__D::Context>>::decode(decoder)?.0,",
                            crate_name
                        ))?;
                    } else {
                        variant_body.push_parsed(format!(
                            "{}::Decode::<__D::Context>::decode(decoder)?,",
                            crate_name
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

fn push_encode_variant_fields(
    fields: &Fields,
    crate_name: &str,
    body: &mut StreamBuilder,
) -> Result<()> {
    let names = fields.names();
    body.push_parsed(format!(
        "{crate_name}::enc::Encoder::encode_struct_header(encoder, {})?;",
        names.len()
    ))?;
    for field_name in names {
        let attributes = field_name
            .attributes()
            .get_attribute::<FieldAttributes>()?
            .unwrap_or_default();
        if attributes.with_serde {
            body.push_parsed(format!(
                "{0}::Encode::encode(&{0}::serde::Compat({1}), encoder)?;",
                crate_name,
                field_name.to_string_with_prefix(TUPLE_FIELD_PREFIX),
            ))?;
        } else {
            body.push_parsed(format!(
                "{0}::Encode::encode({1}, encoder)?;",
                crate_name,
                field_name.to_string_with_prefix(TUPLE_FIELD_PREFIX),
            ))?;
        }
    }
    Ok(())
}

pub(crate) struct DeriveEnum {
    pub variants: Vec<EnumVariant>,
    pub attributes: ContainerAttributes,
}

impl DeriveEnum {
    fn iter_fields(&self) -> EnumVariantIterator<'_> {
        EnumVariantIterator {
            idx: 0,
            variants: &self.variants,
        }
    }

    pub fn generate_encode(
        self,
        generator: &mut Generator,
    ) -> Result<()> {
        let crate_name = self.attributes.crate_name.as_str();
        let is_unit_enum =
            !self.variants.is_empty() && self.variants.iter().all(|v| v.fields.is_none());
        let has_custom_bounds =
            self.attributes.encode_bounds.is_some() || self.attributes.bounds.is_some();
        let encode_trait = format!("{}::Encode", crate_name);
        let mut has_lifetimes = false;
        let mut impl_for = generator.impl_for(&encode_trait);
        let impl_gen = impl_for.modify_generic_constraints(|generics, where_constraints| {
            has_lifetimes = generics.iter_lifetimes().next().is_some();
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
        if is_unit_enum {
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_FIXED", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed("core::option::Option::Some(4)")?;
                    Ok(())
                })?;
            if self.variants.len() <= 251 {
                impl_gen
                    .generate_const("__FIXED_SIZE_BINCODE_VARINT", "core::option::Option<usize>")
                    .with_value(|b| {
                        b.push_parsed("core::option::Option::Some(1)")?;
                        Ok(())
                    })?;
            }
        }
        if !has_lifetimes
            && !has_custom_bounds
            && let Some(varint_max_expr) = enum_varint_max_size_expr(&self.variants, crate_name)?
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
            .with_self_arg(FnSelfArg::RefSelf)
            .with_arg("encoder", "&mut __E")
            .with_return_type(format!(
                "core::result::Result<(), {}::error::EncodeError>",
                crate_name
            ))
            .body(|fn_body| {
                fn_body.ident_str("match");
                fn_body.ident_str("self");
                fn_body.group(Delimiter::Brace, |match_body| {
                    if self.variants.is_empty() {
                        self.encode_empty_enum_case(match_body)?;
                    }
                    for (idx, (variant_index, variant)) in self.iter_fields().enumerate() {
                        // Self::Variant
                        match_body.ident_str("Self");
                        match_body.puncts("::");
                        match_body.ident_ref(&variant.name);

                        // if we have any fields, declare them here
                        // Self::Variant { a, b, c }
                        if let Some(fields) = variant.fields.as_ref() {
                            let delimiter = fields.delimiter();
                            match_body.group(delimiter, |field_body| {
                                for (idx, field_name) in fields.names().into_iter().enumerate() {
                                    if idx != 0 {
                                        field_body.punct(',');
                                    }
                                    field_body.push(
                                        field_name.to_token_tree_with_prefix(TUPLE_FIELD_PREFIX),
                                    );
                                }
                                Ok(())
                            })?;
                        }

                        // Arrow
                        // Self::Variant { a, b, c } =>
                        match_body.puncts("=>");

                        // Body of this variant
                        match_body.group(Delimiter::Brace, |body| {
                            if let Some(fields) = variant.fields.as_ref()
                                && !fields.names().is_empty()
                                && !has_lifetimes
                                && !has_custom_bounds
                            {
                                let tag_varint = tag_varint_size(idx);
                                if let Some((v_fixed, v_varint)) = variant_size_const_exprs(
                                    fields,
                                    &encode_trait,
                                    crate_name,
                                    4,
                                    tag_varint,
                                )? {
                                    body.push_parsed(format!(
                                        "if let core::option::Option::Some(__res) = {0}::enc::try_encode_fixed",
                                        crate_name
                                    ))?;
                                    body.group(Delimiter::Parenthesis, |args| {
                                        args.push_parsed(format!(
                                            "encoder, {v_fixed}, {v_varint}, |encoder|"
                                        ))?;
                                        args.group(Delimiter::Brace, |closure_body| {
                                            closure_body.push_parsed(format!(
                                                "<u32 as {}::Encode>::encode",
                                                crate_name
                                            ))?;
                                            closure_body.group(Delimiter::Parenthesis, |idx_args| {
                                                idx_args.punct('&');
                                                idx_args.group(Delimiter::Parenthesis, |num| {
                                                    num.extend(variant_index.clone());
                                                    Ok(())
                                                })?;
                                                idx_args.punct(',');
                                                idx_args.push_parsed("encoder")?;
                                                Ok(())
                                            })?;
                                            closure_body.punct('?');
                                            closure_body.punct(';');
                                            push_encode_variant_fields(fields, crate_name, closure_body)?;
                                            closure_body.push_parsed("core::result::Result::Ok(())")?;
                                            Ok(())
                                        })?;
                                        Ok(())
                                    })?;
                                    body.group(Delimiter::Brace, |ret_body| {
                                        ret_body.push_parsed("return __res;")?;
                                        Ok(())
                                    })?;
                                }
                                if let Some(v_max) =
                                    variant_varint_max_expr(Some(fields), crate_name, tag_varint)?
                                {
                                    body.push_parsed(format!(
                                        "if let core::option::Option::Some(__res) = {0}::enc::try_encode_varint_bounded",
                                        crate_name
                                    ))?;
                                    body.group(Delimiter::Parenthesis, |args| {
                                        args.push_parsed(format!("encoder, {v_max}, |encoder|"))?;
                                        args.group(Delimiter::Brace, |closure_body| {
                                            closure_body.push_parsed(format!(
                                                "<u32 as {}::Encode>::encode",
                                                crate_name
                                            ))?;
                                            closure_body.group(Delimiter::Parenthesis, |idx_args| {
                                                idx_args.punct('&');
                                                idx_args.group(Delimiter::Parenthesis, |num| {
                                                    num.extend(variant_index.clone());
                                                    Ok(())
                                                })?;
                                                idx_args.punct(',');
                                                idx_args.push_parsed("encoder")?;
                                                Ok(())
                                            })?;
                                            closure_body.punct('?');
                                            closure_body.punct(';');
                                            push_encode_variant_fields(fields, crate_name, closure_body)?;
                                            closure_body.push_parsed("core::result::Result::Ok(())")?;
                                            Ok(())
                                        })?;
                                        Ok(())
                                    })?;
                                    body.group(Delimiter::Brace, |ret_body| {
                                        ret_body.push_parsed("return __res;")?;
                                        Ok(())
                                    })?;
                                }
                            }
                            // variant index
                            body.push_parsed(format!("<u32 as {}::Encode>::encode", crate_name))?;
                            body.group(Delimiter::Parenthesis, |args| {
                                args.punct('&');
                                args.group(Delimiter::Parenthesis, |num| {
                                    num.extend(variant_index);
                                    Ok(())
                                })?;
                                args.punct(',');
                                args.push_parsed("encoder")?;
                                Ok(())
                            })?;
                            body.punct('?');
                            body.punct(';');
                            // If we have any fields, encode them all one by one
                            if let Some(fields) = variant.fields.as_ref() {
                                push_encode_variant_fields(fields, crate_name, body)?;
                            }
                            body.push_parsed("core::result::Result::Ok(())")?;
                            Ok(())
                        })?;
                        match_body.punct(',');
                    }
                    Ok(())
                })?;
                Ok(())
            })?;
        Ok(())
    }

    /// If we're encoding an empty enum, we need to add an empty case in the form of:
    /// `_ => core::unreachable!(),`
    fn encode_empty_enum_case(
        &self,
        builder: &mut StreamBuilder,
    ) -> Result {
        builder.push_parsed("_ => core::unreachable!()").map(|_| ())
    }

    /// Build the catch-all case for an int-to-enum decode implementation
    fn invalid_variant_case(
        &self,
        enum_name: &str,
        result: &mut StreamBuilder,
    ) -> Result {
        let crate_name = self.attributes.crate_name.as_str();

        result.ident_str("variant");
        result.puncts("=>");
        result.push_parsed(format!(
            "{}::error::cold_decode_error_unexpected_variant",
            crate_name
        ))?;
        result.group(Delimiter::Parenthesis, |args| {
            args.lit_str(enum_name);
            args.punct(',');

            if self.variants.iter().any(|i| i.value.is_some()) {
                // we have fixed values, implement AllowedEnumVariants::Allowed
                args.push_parsed(format!(
                    "&{}::error::AllowedEnumVariants::Allowed",
                    crate_name
                ))?;
                args.group(Delimiter::Parenthesis, |allowed_inner| {
                    allowed_inner.punct('&');
                    allowed_inner.group(Delimiter::Bracket, |allowed_slice| {
                        for (idx, (ident, _)) in self.iter_fields().enumerate() {
                            if idx != 0 {
                                allowed_slice.punct(',');
                            }
                            allowed_slice.extend(ident);
                        }
                        Ok(())
                    })?;
                    Ok(())
                })?;
            } else {
                // no fixed values, implement a range
                args.push_parsed(format!(
                    "&{0}::error::AllowedEnumVariants::Range {{ min: 0, max: {1} }}",
                    crate_name,
                    self.variants.len() - 1
                ))?;
            }
            args.punct(',');
            args.ident_str("variant");
            Ok(())
        })?;
        Ok(())
    }

    pub fn generate_decode(
        self,
        generator: &mut Generator,
    ) -> Result<()> {
        let crate_name = self.attributes.crate_name.as_str();

        let decode_context = if let Some((decode_context, _)) = &self.attributes.decode_context {
            decode_context.as_str()
        } else {
            "__Context"
        };
        // Remember to keep this mostly in sync with generate_borrow_decode

        let enum_name = generator.target_name().to_string();

        let is_unit_enum =
            !self.variants.is_empty() && self.variants.iter().all(|v| v.fields.is_none());
        let has_custom_bounds =
            self.attributes.decode_bounds.is_some() || self.attributes.bounds.is_some();
        let decode_trait = format!("{}::Decode<{}>", crate_name, decode_context);

        let mut impl_for = generator.impl_for(format!("{}::Decode", crate_name));

        if self.attributes.decode_context.is_none() {
            impl_for = impl_for.with_impl_generics(["__Context"]);
        }

        let mut has_lifetimes = false;
        let mut impl_for = impl_for.with_trait_generics([decode_context]);
        let impl_gen = impl_for.modify_generic_constraints(|generics, where_constraints| {
            has_lifetimes = generics.iter_lifetimes().next().is_some();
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
                        .push_constraint(g, format!("{}::Decode<__Context>", crate_name))?;
                }
            }
            Ok(())
        })?;
        if is_unit_enum {
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_FIXED", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed("core::option::Option::Some(4)")?;
                    Ok(())
                })?;
            if self.variants.len() <= 251 {
                impl_gen
                    .generate_const("__FIXED_SIZE_BINCODE_VARINT", "core::option::Option<usize>")
                    .with_value(|b| {
                        b.push_parsed("core::option::Option::Some(1)")?;
                        Ok(())
                    })?;
            }
        }
        impl_gen
            .generate_fn("decode")
            .with_inline_always()
            .with_generic_deps("__D", [format!("{}::de::Decoder<Context = {}>", crate_name, decode_context)])
            .with_arg("decoder", "&mut __D")
            .with_return_type(format!("core::result::Result<Self, {}::error::DecodeError>", crate_name))
            .body(|fn_builder| {
                if self.variants.is_empty() {
                    fn_builder.push_parsed(format!(
                        "{}::error::cold_decode_error_empty_enum(core::any::type_name::<Self>())",
                        crate_name
                    ))?;
                } else {
                    fn_builder
                        .push_parsed(format!(
                            "let variant_index = <u32 as {}::Decode::<__D::Context>>::decode(decoder)?;",
                            crate_name
                        ))?;
                    fn_builder.push_parsed("match variant_index")?;
                    fn_builder.group(Delimiter::Brace, |variant_case| {
                        for (mut variant_index, variant) in self.iter_fields() {
                            // idx => Ok(..)
                            if variant_index.len() > 1 {
                                variant_case.push_parsed("x if x == ")?;
                                variant_case.extend(variant_index);
                            } else {
                                variant_case.push(variant_index.remove(0));
                            }
                            variant_case.puncts("=>");
                            variant_case.group(Delimiter::Brace, |arm_body| {
                                if let Some(fields) = variant.fields.as_ref() {
                                    let count = fields.names().len();
                                    if !has_lifetimes
                                        && !has_custom_bounds
                                        && count >= 2
                                        && let Some((f_fixed, f_varint)) = variant_size_const_exprs(
                                            fields,
                                            &decode_trait,
                                            crate_name,
                                            0,
                                            0,
                                        )?
                                    {
                                        arm_body.push_parsed(format!(
                                            "if let core::option::Option::Some(__res) = {0}::de::try_decode_fixed",
                                            crate_name
                                        ))?;
                                        arm_body.group(Delimiter::Parenthesis, |args| {
                                            args.push_parsed(format!(
                                                "decoder, {f_fixed}, {f_varint}, |decoder|"
                                            ))?;
                                            args.group(Delimiter::Brace, |closure_body| {
                                                push_decode_variant_ok(
                                                    variant,
                                                    Some(fields),
                                                    crate_name,
                                                    false,
                                                    closure_body,
                                                )
                                            })?;
                                            Ok(())
                                        })?;
                                        arm_body.group(Delimiter::Brace, |ret_body| {
                                            ret_body.push_parsed("return __res;")?;
                                            Ok(())
                                        })?;
                                    }
                                    arm_body.push_parsed(format!(
                                        "decoder.decode_struct_header({})?;",
                                        count
                                    ))?;
                                }
                                push_decode_variant_ok(
                                    variant,
                                    variant.fields.as_ref(),
                                    crate_name,
                                    false,
                                    arm_body,
                                )?;
                                Ok(())
                            })?;
                            variant_case.punct(',');
                        }

                        // invalid idx
                        self.invalid_variant_case(&enum_name, variant_case)
                    })?;
                }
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
        let crate_name = &self.attributes.crate_name;

        let decode_context = if let Some((decode_context, _)) = &self.attributes.decode_context {
            decode_context.as_str()
        } else {
            "__Context"
        };

        // Remember to keep this mostly in sync with generate_decode
        let enum_name = generator.target_name().to_string();

        let is_unit_enum =
            !self.variants.is_empty() && self.variants.iter().all(|v| v.fields.is_none());
        let has_custom_bounds =
            self.attributes.borrow_decode_bounds.is_some() || self.attributes.bounds.is_some();
        let borrow_trait = format!(
            "{}::de::BorrowDecode<'__de, {}>",
            crate_name, decode_context
        );

        let mut impl_for = generator
            .impl_for_with_lifetimes(format!("{}::BorrowDecode", crate_name), ["__de"])
            .with_trait_generics([decode_context]);
        if self.attributes.decode_context.is_none() {
            impl_for = impl_for.with_impl_generics(["__Context"]);
        }

        let mut has_lifetimes = false;
        let impl_gen = impl_for.modify_generic_constraints(|generics, where_constraints| {
            has_lifetimes = generics.iter_lifetimes().next().is_some();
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
        if is_unit_enum {
            impl_gen
                .generate_const("__FIXED_SIZE_BINCODE_FIXED", "core::option::Option<usize>")
                .with_value(|b| {
                    b.push_parsed("core::option::Option::Some(4)")?;
                    Ok(())
                })?;
            if self.variants.len() <= 251 {
                impl_gen
                    .generate_const("__FIXED_SIZE_BINCODE_VARINT", "core::option::Option<usize>")
                    .with_value(|b| {
                        b.push_parsed("core::option::Option::Some(1)")?;
                        Ok(())
                    })?;
            }
        }
        impl_gen
            .generate_fn("borrow_decode")
            .with_inline_always()
            .with_generic_deps("__D", [format!("{}::de::BorrowDecoder<'__de, Context = {}>", crate_name, decode_context)])
            .with_arg("decoder", "&mut __D")
            .with_return_type(format!("core::result::Result<Self, {}::error::DecodeError>", crate_name))
            .body(|fn_builder| {
                if self.variants.is_empty() {
                    fn_builder.push_parsed(format!(
                        "{}::error::cold_decode_error_empty_enum(core::any::type_name::<Self>())",
                        crate_name
                    ))?;
                } else {
                    fn_builder
                        .push_parsed(format!("let variant_index = <u32 as {}::Decode::<__D::Context>>::decode(decoder)?;", crate_name))?;
                    fn_builder.push_parsed("match variant_index")?;
                    fn_builder.group(Delimiter::Brace, |variant_case| {
                        for (mut variant_index, variant) in self.iter_fields() {
                            // idx => Ok(..)
                            if variant_index.len() > 1 {
                                variant_case.push_parsed("x if x == ")?;
                                variant_case.extend(variant_index);
                            } else {
                                variant_case.push(variant_index.remove(0));
                            }
                            variant_case.puncts("=>");
                            variant_case.group(Delimiter::Brace, |arm_body| {
                                if let Some(fields) = variant.fields.as_ref() {
                                    let count = fields.names().len();
                                    if !has_lifetimes
                                        && !has_custom_bounds
                                        && count >= 2
                                        && let Some((f_fixed, f_varint)) = variant_size_const_exprs(
                                            fields,
                                            &borrow_trait,
                                            crate_name,
                                            0,
                                            0,
                                        )?
                                    {
                                        arm_body.push_parsed(format!(
                                            "if let core::option::Option::Some(__res) = {0}::de::try_borrow_decode_fixed",
                                            crate_name
                                        ))?;
                                        arm_body.group(Delimiter::Parenthesis, |args| {
                                            args.push_parsed(format!(
                                                "decoder, {f_fixed}, {f_varint}, |decoder|"
                                            ))?;
                                            args.group(Delimiter::Brace, |closure_body| {
                                                push_decode_variant_ok(
                                                    variant,
                                                    Some(fields),
                                                    crate_name,
                                                    true,
                                                    closure_body,
                                                )
                                            })?;
                                            Ok(())
                                        })?;
                                        arm_body.group(Delimiter::Brace, |ret_body| {
                                            ret_body.push_parsed("return __res;")?;
                                            Ok(())
                                        })?;
                                    }
                                    arm_body.push_parsed(format!(
                                        "decoder.decode_struct_header({})?;",
                                        count
                                    ))?;
                                }
                                push_decode_variant_ok(
                                    variant,
                                    variant.fields.as_ref(),
                                    crate_name,
                                    true,
                                    arm_body,
                                )?;
                                Ok(())
                            })?;
                            variant_case.punct(',');
                        }

                        // invalid idx
                        self.invalid_variant_case(&enum_name, variant_case)
                    })?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

struct EnumVariantIterator<'a> {
    variants: &'a [EnumVariant],
    idx: usize,
}

impl<'a> Iterator for EnumVariantIterator<'a> {
    type Item = (Vec<TokenTree>, &'a EnumVariant);

    fn next(&mut self) -> Option<Self::Item> {
        let idx = self.idx;
        let variant = self.variants.get(self.idx)?;
        self.idx += 1;

        let tokens = vec![TokenTree::Literal(Literal::u32_suffixed(idx as u32))];

        Some((tokens, variant))
    }
}
