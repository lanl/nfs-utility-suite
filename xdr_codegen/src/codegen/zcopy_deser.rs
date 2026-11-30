use super::*;

impl ValidatedDefinition {
    pub(super) fn definition_zcopy(&self, buf: &mut CodeBuf, tab: &ValidatedSymbolTable) {
        match self {
            ValidatedDefinition::Const(_) => {}
            ValidatedDefinition::Enum(_) => {}
            ValidatedDefinition::Struct(s) => {
                s.definition_zcopy(buf, tab);
            }
            ValidatedDefinition::TypeDef(_) => {}
            ValidatedDefinition::Union(u) => {
                u.definition_zcopy(buf, tab);
            }
        }
    }

    fn as_zcopy_deser_type_name(&self, tab: &ValidatedSymbolTable) -> String {
        match self {
            ValidatedDefinition::Struct(s) => format!("{}Reader<'a>", s.name),
            ValidatedDefinition::Enum(e) => e.name.to_string(),
            ValidatedDefinition::Union(u) => format!("{}Reader<'a>", u.name),
            ValidatedDefinition::Const(_) => panic!("A constant cannot be a type name."),
            ValidatedDefinition::TypeDef(t) => match &t.decl.kind {
                DeclarationKind::Scalar(ty) => ty.as_zcopy_deser_type_name(tab),
                DeclarationKind::Optional(o) => o.optional_type_name_zcopy(tab),
                DeclarationKind::Array(arr) => arr.as_zcopy_deser_type_name(tab),
            },
        }
    }
}

impl NamedDeclaration {
    pub(super) fn as_zcopy_dser_type_name(&self, tab: &ValidatedSymbolTable) -> String {
        match &self.kind {
            DeclarationKind::Scalar(s) => s.as_zcopy_deser_type_name(tab),
            DeclarationKind::Array(arr) => arr.as_zcopy_deser_type_name(tab),
            DeclarationKind::Optional(o) => o.optional_type_name_zcopy(tab),
        }
    }

    pub(super) fn get_size_inline_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,

        fallible_parent: bool,
        member_name: Option<String>,
        eof_tail: bool,
    ) {
        match &self.kind {
            DeclarationKind::Scalar(ty) => {
                ty.get_size_inline_zcopy(buf, tab, fallible_parent, member_name, eof_tail);
            }
            DeclarationKind::Array(a) => {
                a.get_size_inline_zcopy(buf, tab);
            }
            DeclarationKind::Optional(ty) => {
                ty.get_optional_size_inline_zcopy(
                    buf,
                    tab,
                    fallible_parent,
                    member_name.clone(),
                    member_name.map(|v| v.to_string()).as_deref(),
                    eof_tail,
                );
            }
        }
    }

    pub(super) fn deserialize_inline_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
        fallible_parent: bool,
        member_name: Option<String>,
        eof_tail: bool,
    ) {
        match &self.kind {
            DeclarationKind::Scalar(ty) => {
                ty.deserialize_inline_zcopy(
                    buf,
                    tab,
                    fallible_parent,
                    Some(self.name.clone()),
                    eof_tail,
                );
            }
            DeclarationKind::Array(a) => {
                a.deserialize_inline_zcopy(buf, tab, fallible_parent);
            }
            DeclarationKind::Optional(o) => {
                o.deserialize_optional_inline_zcopy(
                    buf,
                    tab,
                    fallible_parent,
                    member_name.map(|v| v.to_string()).as_deref(),
                    eof_tail,
                );
            }
        }
    }

    /// Emit a `Result<usize>` expression for the width of the deserialized value `name`.
    pub(super) fn get_width_zcopy(
        &self,
        buf: &mut CodeBuf,
        name: &str,
        tab: &ValidatedSymbolTable,
    ) {
        if let Some(size) = self.size(tab) {
            buf.add_line(&format!("Ok({size}usize)"));
            return;
        }

        match &self.kind {
            DeclarationKind::Scalar(ty) => ty.get_width_zcopy(buf, name, tab),
            DeclarationKind::Array(a) => a.get_width_zcopy(buf, name, tab),
            DeclarationKind::Optional(ty) => ty.get_optional_width_zcopy(buf, name, tab),
        }
    }

    fn maybe_enum(&self, tab: &ValidatedSymbolTable) -> Option<ValidatedEnum> {
        match &self.kind {
            DeclarationKind::Scalar(XdrType::Name(n)) => {
                let val = tab.lookup_definition(n);
                match val {
                    ValidatedDefinition::TypeDef(xdr_type_def) => xdr_type_def.decl.maybe_enum(tab),
                    ValidatedDefinition::Enum(validated_enum) => Some(validated_enum.clone()),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

impl XdrType {
    pub(super) fn as_zcopy_deser_type_name(&self, tab: &ValidatedSymbolTable) -> String {
        match self {
            XdrType::Int => "i32".to_string(),
            XdrType::UInt => "u32".to_string(),
            XdrType::Hyper => "i64".to_string(),
            XdrType::UHyper => "u64".to_string(),
            XdrType::Float => todo!(),
            XdrType::Double => todo!(),
            XdrType::Quadruple => todo!(),
            XdrType::Bool => "bool".to_string(),
            XdrType::Name(s) => tab.lookup_definition(s).as_zcopy_deser_type_name(tab),
        }
    }

    fn optional_type_name_zcopy(&self, tab: &ValidatedSymbolTable) -> String {
        let inner_type = self.as_zcopy_deser_type_name(tab);

        if self.self_referential_optional(tab) {
            format!("xdr_lib::LinkedListIter::<'a, {inner_type}>")
        } else {
            format!("Option<{inner_type}>")
        }
    }

    pub(super) fn get_size_inline_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,

        fallible_parent: bool,
        member_name: Option<String>,
        eof_tail: bool,
    ) {
        // Handle typedefs specially by finding their underlying type:
        if let XdrType::Name(name) = self {
            let definition = tab.lookup_definition(name);
            if let ValidatedDefinition::TypeDef(ref tdef) = *definition {
                tdef.decl
                    .get_size_inline_zcopy(buf, tab, fallible_parent, member_name, eof_tail);
                return;
            };
        };

        let unwrap_method = if fallible_parent { "?" } else { ".unwrap()" };

        if let Some(found_size) = self.size(tab) {
            buf.add_line(&format!("Ok({found_size})"));
        } else {
            // typedef case already handled, non-typedefs follow:
            let (method, fallible) = self.deserialize_method_zcopy(tab);

            if let Some(cache_name) = member_name {
                buf.block_statement(
                    &format!("if let Some(cached) = {cache_name}.get()"),
                    |buf| {
                        buf.add_line("return cached.get_width();");
                    },
                );
                buf.add_line(&format!(
                    "let val = {method}(_input){};",
                    if fallible { unwrap_method } else { "" }
                ));
                buf.add_line(&format!("{cache_name}.get_or_init(|| val).get_width()"));
            } else {
                buf.add_line(&format!(
                    "{method}(_input){}.get_width()",
                    if fallible { unwrap_method } else { "" }
                ));
            }
        }
    }

    /// See `NamedDeclaration::get_width_zcopy()`.
    fn get_width_zcopy(&self, buf: &mut CodeBuf, name: &str, tab: &ValidatedSymbolTable) {
        if let Some(size) = self.size(tab) {
            buf.add_line(&format!("Ok({size}usize)"));
            return;
        }

        match self {
            XdrType::Name(n) => match tab.lookup_definition(n) {
                // The value of a typedef is the value of its underlying declaration:
                ValidatedDefinition::TypeDef(tdef) => tdef.decl.get_width_zcopy(buf, name, tab),
                ValidatedDefinition::Struct(_) | ValidatedDefinition::Union(_) => {
                    buf.add_line(&format!("{name}.get_width()"));
                }
                ValidatedDefinition::Enum(_) | ValidatedDefinition::Const(_) => {
                    unreachable!("enums and constants have a fixed size")
                }
            },
            _ => unreachable!("builtin types have a fixed size"),
        }
    }

    /// See `NamedDeclaration::get_width_zcopy()`.
    fn get_optional_width_zcopy(&self, buf: &mut CodeBuf, name: &str, tab: &ValidatedSymbolTable) {
        if self.self_referential_optional(tab) {
            // Walk a fresh iterator rather than `name` itself, which the user may have advanced.
            // The iterator's offset ends up past the terminating discriminant.
            buf.add_line(&format!(
                "let mut it = xdr_lib::LinkedListIter::<'a, {}>::new({name}.buf, {}, None, false);",
                self.as_zcopy_deser_type_name(tab),
                self.size(tab)
                    .map(|v| format!("Some({v})"))
                    .unwrap_or("None".to_string()),
            ));
            buf.code_block("for item in it.by_ref()", |buf| {
                buf.add_line("item?;");
            });
            buf.add_line("Ok(it.off)");
        } else {
            buf.block_with_trailer(
                &format!("match {name}"),
                ".map(|width| width + 4usize)",
                |buf| {
                    buf.add_line("None => Ok(0usize),");
                    buf.code_block("Some(_val) =>", |buf| {
                        self.get_width_zcopy(buf, "_val", tab);
                    });
                },
            );
        }
    }

    pub(super) fn get_optional_size_inline_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
        fallible_parent: bool,
        reader_name: Option<String>,
        cache_name: Option<&str>,
        eof_tail: bool,
    ) {
        // Handle typedefs specially by finding their underlying type:
        if let XdrType::Name(name) = self {
            let definition = tab.lookup_definition(name);
            if let ValidatedDefinition::TypeDef(ref tdef) = *definition {
                tdef.decl
                    .get_size_inline_zcopy(buf, tab, fallible_parent, reader_name, eof_tail);
                return;
            };
        };

        buf.add_line("let has_optional = xdr_lib::get_i32_infallible(_input);");
        buf.code_block("match has_optional", |buf| {
            buf.add_line("0 => Ok(4),");
            buf.code_block("_ =>", |buf| {
                if self.self_referential_optional(tab) {
                    buf.add_line(&format!(
                        "let mut it = xdr_lib::LinkedListIter::<'a, {}>::new(_input, {}, {}, {});",
                        self.as_zcopy_deser_type_name(tab),
                        self.size(tab)
                            .map(|v| format!("Some({v})"))
                            .unwrap_or("None".to_string()),
                        if let Some(cache_name) = cache_name {
                            format!("Some(&self.{cache_name}_width)")
                        } else {
                            "None".to_string()
                        },
                        eof_tail,
                    ));

                    buf.add_line("it.by_ref().for_each(drop);");
                    buf.add_line("");
                    buf.add_line("Ok(it.off)");
                } else if let Some(opt_size) = self.size(tab) {
                    buf.add_line(&format!("Ok({})", opt_size + 4));
                } else {
                    buf.add_line("let off = off + 4;");
                    buf.add_line("let _input = unsafe { self.buf.get_unchecked(off..) };");
                    self.get_size_inline_zcopy(
                        buf,
                        tab,
                        fallible_parent,
                        reader_name.clone(),
                        eof_tail,
                    );
                    buf.add_line("\t.map(|val| val + 4usize)");
                }
            });
        });
    }

    pub(super) fn deserialize_inline_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
        fallible_parent: bool,
        member_name: Option<String>,
        eof_tail: bool,
    ) {
        // Handle typedefs specially by finding their underlying type:
        if let XdrType::Name(name) = self {
            let definition = tab.lookup_definition(name);
            if let ValidatedDefinition::TypeDef(ref tdef) = *definition {
                tdef.decl.deserialize_inline_zcopy(
                    buf,
                    tab,
                    fallible_parent,
                    member_name,
                    eof_tail,
                );
                return;
            };
        };

        let unwrap_method = if fallible_parent { "?" } else { ".unwrap()" };

        // typedef case already handled, non-typedefs follow:
        let (method, fallible) = self.deserialize_method_zcopy(tab);
        if !fallible {
            buf.add_line(&format!("{method}(_input)"));
        } else {
            buf.add_line(&format!("{method}(_input){unwrap_method}"));
        }
    }

    pub(super) fn deserialize_optional_inline_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
        fallible_parent: bool,
        cache_name: Option<&str>,
        eof_tail: bool,
    ) {
        if self.self_referential_optional(tab) {
            buf.add_line(&format!(
                "xdr_lib::LinkedListIter::<'a, {}>::new(_input, {}, {}, {})",
                self.as_zcopy_deser_type_name(tab),
                self.size(tab)
                    .map(|v| format!("Some({v})"))
                    .unwrap_or("None".to_string()),
                if let Some(cache_name) = cache_name {
                    format!("Some(&self.{cache_name}_width)")
                } else {
                    "None".to_string()
                },
                eof_tail
            ));
        } else {
            buf.add_line("let has_val = xdr_lib::get_i32_infallible(_input);");
            buf.code_block("match has_val", |buf| {
                buf.add_line("0 => None,");
                buf.code_block("_ =>", |buf| {
                    buf.block_statement("let val = ", |buf| {
                        buf.add_line("#[allow(unused_variables)]");
                        buf.add_line("let off = off + 4;");
                        buf.add_line("let _input = &_input[4..];");
                        self.deserialize_inline_zcopy(
                            buf,
                            tab,
                            fallible_parent,
                            cache_name.map(|v| v.to_string()),
                            eof_tail,
                        );
                    });
                    buf.add_line("Some(val)");
                    // buf.add_line("val.map(|v| Some(v))");
                })
            });
        }
    }

    // returns (name, fallible)
    fn deserialize_method_zcopy(&self, tab: &ValidatedSymbolTable) -> (String, bool) {
        match self {
            XdrType::Int => ("xdr_lib::get_i32_infallible".to_string(), false),
            XdrType::UInt => ("xdr_lib::get_u32_infallible".to_string(), false),
            XdrType::Hyper => ("xdr_lib::get_i64_infallible".to_string(), false),
            XdrType::UHyper => ("xdr_lib::get_u64_infallible".to_string(), false),
            XdrType::Float => todo!(),
            XdrType::Double => todo!(),
            XdrType::Quadruple => todo!(),
            XdrType::Bool => ("xdr_lib::get_bool_infallible".to_string(), false),
            XdrType::Name(n) => {
                if let ValidatedDefinition::Enum(_) = tab.lookup_definition(n) {
                    (format!("{n}::deserialize"), true)
                } else {
                    (format!("{n}Reader::from_buf"), true)
                }
            }
        }
    }
}

impl ValidatedStruct {
    fn definition_zcopy(&self, buf: &mut CodeBuf, tab: &ValidatedSymbolTable) {
        let self_ref_last = if self.contains_self_ref_opt && !self.eof_tail {
            self.members.last()
        } else if self.contains_self_ref_opt && self.eof_tail {
            self.members.get(self.members.len() - 2)
        } else {
            None
        };

        let (deps, self_ref_last) = if let Some(last) = self_ref_last {
            (self.get_variable_width_last_deps(), Some(&last.0))
        } else {
            (self.get_variable_width_members(tab), None)
        };

        buf.add_line("#[derive(Debug, PartialEq, Clone)]");
        buf.code_block(&format!("pub struct {}Reader <'a>", self.name), |buf| {
            buf.add_line("buf: &'a [u8],");
            for dep in deps.iter() {
                let (member, _) = self.members.iter().find(|v| v.0.name == **dep).unwrap();
                if member.is_varlen_reader(tab) {
                    let typename = member.as_zcopy_dser_type_name(tab);

                    buf.add_line(&format!("{dep}: {typename},"));
                } else if !self.member_is_self_referential(member, tab) {
                    buf.add_line(&format!("{dep}_width: usize,"));
                }
            }

            if let Some(last) = self_ref_last {
                buf.add_line(&format!("{}_width: std::cell::OnceCell<usize>,", last.name));
            }
        });

        buf.add_line("");
        buf.code_block(
            &format!("impl<'a> xdr_lib::Reader<'a> for {}Reader <'a>", self.name),
            |buf| {
                buf.code_block(
                    "fn from_buf(buf: &'a [u8]) -> xdr_lib::Result<Self>",
                    |buf| {
                        let deps_in_order = self.get_variable_width_members_ordered(tab);
                        for (i,(nd, off)) in deps_in_order.iter().enumerate() {
                            if self.member_is_self_referential(nd, tab) {
                                buf.add_line(&format!("let {}_width = std::cell::OnceCell::<usize>::new();", nd.name));
                                continue;
                            }

                            buf.add_line(&format!(
                                "let off = {};",
                                Self::offset_to_string_localvars(off)
                            ));
                            buf.add_line("let _input = &buf.get(off..).ok_or(xdr_lib::DeserializeError)?;");
                            if nd.is_varlen_reader(tab) {
                                    let typename = nd.as_zcopy_dser_type_name(tab);
                                    let typename = typename.strip_suffix("<'a>").map(|rest| format!("{rest}::<'a>")).unwrap_or(typename.to_string());
                                    let typename = typename.strip_prefix("Option").map(|rest| format!("Option::{rest}")).unwrap_or(typename.to_string());

                                    buf.add_line(&format!("let {} = {}::from_buf(unsafe {{ buf.get_unchecked(off..) }})?;", nd.name, typename));

                                    if i + 1 != deps.len() {
                                        buf.add_line(&format!(
                                            "let {}_width = {}.get_width()?;",
                                            nd.name, nd.name
                                        ));
                                    }
                            } else {
                                buf.block_with_trailer(
                                    &format!("let {}_width = ", nd.name),
                                    "?;",
                                    |buf| {
                                        match &nd.kind {
                                            DeclarationKind::Scalar(xdr_type) => match xdr_type {
                                                XdrType::Name(_) => {
                                                    xdr_type.get_size_inline_zcopy(
                                                        buf, tab, true, None, self.eof_tail,
                                                    );
                                                }
                                                _ => unreachable!("we should only have indeterminate named types here"),
                                            },
                                            DeclarationKind::Array(array) => {

                                                array.get_size_inline_zcopy(buf, tab);
                                            }
                                            DeclarationKind::Optional(xdr_type) => {
                                                xdr_type.get_optional_size_inline_zcopy(
                                                    buf,
                                                    tab,
                                                    true,
                                                    None,
                                                    None,
                                                    self.eof_tail,
                                                );
                                            }
                                        };
                                    },
                                );
                            }

                            buf.add_line("");
                        }

                        buf.block_statement("let me = Self", |buf| {
                            buf.add_line("buf,");
                            for (nd, _) in deps_in_order.iter() {
                                if self.member_is_self_referential(nd, tab) {
                                    buf.add_line(&format!("{}_width,", nd.name));
                                    continue;
                                }

                                if nd.is_varlen_reader(tab) {
                                    buf.add_line(&format!("{},", nd.name));
                                } else {
                                    buf.add_line(&format!("{}_width,", nd.name));
                                }
                            }
                        });

                        buf.add_line("me.validate()");
                    },
                );

                buf.code_block("fn get_width(&self) -> xdr_lib::Result<usize>", |buf| {
                    if let Some((last, last_off)) = self.members.last() {
                        let last_size = last.size(tab);
                        let mut overall_definition_size = DefinitionSize {
                            known: last_off.known + last_size.unwrap_or(0),
                            deps: last_off.deps.clone(),
                        };

                        if last_size.is_none() {
                            overall_definition_size.deps.push(last.name.clone());
                        }

                        buf.add_line(&format!(
                            "Ok({})",
                            Self::offset_to_string(&overall_definition_size)
                        ));
                    } else {
                        buf.add_line("Ok(0)");
                    }
                });
            },
        );
    }

    pub(super) fn deserialize_definition_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
    ) {
        buf.code_block("fn validate(self) -> xdr_lib::Result<Self>", |buf| {
            let mut self_ref_last = false;
            let last = if self.contains_self_ref_opt && !self.eof_tail {
                self_ref_last = true;
                self.members.last()
            } else if self.contains_self_ref_opt && self.eof_tail {
                self_ref_last = true;
                self.members.get(self.members.len() - 2)
            } else {
                self.members.last()
            };
            if let Some((last, last_off)) = last {
                let last_size = if self_ref_last {
                    // We skip last members who evaluate to iterators, which could be a
                    // large performance sink
                    Some(0)
                } else {
                    last.size(tab)
                };

                let mut overall_definition_size = DefinitionSize {
                    known: last_off.known + last_size.unwrap_or(0),
                    deps: last_off.deps.clone(),
                };

                if last_size.is_none() {
                    overall_definition_size.deps.push(last.name.clone());
                }

                buf.add_line(&format!(
                    "let required = {};",
                    Self::offset_to_string(&overall_definition_size)
                ));
                buf.code_block("if required > self.buf.len()", |buf| {
                    buf.add_line("return Err(xdr_lib::DeserializeError);");
                });
            }

            // Validate enums on struct creation
            for ((nd, off), _) in self
                .members
                .iter()
                .filter_map(|v| v.0.maybe_enum(tab).map(|en| (v, en)))
            {
                buf.add_line(&format!("let off = {};", Self::offset_to_string(off)));
                buf.add_line("let _input = unsafe { self.buf.get_unchecked(off..) };");
                match &nd.kind {
                    DeclarationKind::Scalar(xdr_type) => buf.add_line(&format!(
                        "{}(_input)?;",
                        xdr_type.deserialize_method_zcopy(tab).0
                    )),
                    _ => unreachable!(),
                }
            }

            buf.add_line("Ok(self)");
        });

        let deps = self.get_variable_width_members(tab);

        for dep in deps.iter() {
            buf.code_block(
                &format!(
                    "pub fn get_{}_width(&'a self) -> xdr_lib::Result<usize>",
                    dep.replace("r#", "")
                ),
                |buf| {
                    let (member, member_off) = self
                        .members
                        .iter()
                        .find(|(nd, _)| nd.name == **dep)
                        .unwrap();

                    if self.member_is_self_referential(member, tab) {
                        match &member.kind {
                            DeclarationKind::Optional(xdr_type)
                            | DeclarationKind::Scalar(xdr_type) => {
                                buf.add_line(&format!(
                                    "let off = {};",
                                    Self::offset_to_string(member_off)
                                ));
                                buf.add_line(
                                    "let _input = unsafe { self.buf.get_unchecked(off..) };",
                                );
                                xdr_type.get_optional_size_inline_zcopy(
                                    buf,
                                    tab,
                                    true,
                                    None,
                                    Some(&member.name),
                                    self.eof_tail,
                                );
                            }
                            _ => unreachable!(),
                        };
                    } else if member.is_varlen_reader(tab) {
                        buf.add_line(&format!("self.{}.get_width()", member.name));
                    } else {
                        buf.add_line(&format!("Ok(self.{}_width)", member.name));
                    }
                },
            );
        }

        for (member, member_off) in self.members.iter() {
            buf.code_block(
                &format!(
                    "pub fn get_{}(&'a self) -> {}",
                    member.name.replace("r#", ""),
                    member.as_zcopy_dser_type_name(tab)
                ),
                |buf| {
                    if member.size(tab).is_none() && member.is_varlen_reader(tab) {
                        buf.add_line(&format!("return self.{}.clone()", member.name));
                        return;
                    }

                    if member_off.is_determinate() {
                        buf.add_line(&format!("let off = {};", member_off.known));
                    } else {
                        buf.add_line(&format!(
                            "let off = {};",
                            Self::offset_to_string_infallible(member_off)
                        ));
                    }

                    buf.add_line("let _input = unsafe { self.buf.get_unchecked(off..) };");

                    // Validation can be here
                    member.deserialize_inline_zcopy(
                        buf,
                        tab,
                        false,
                        Some(member.name.clone()),
                        self.eof_tail,
                    );
                },
            );
        }
    }
}

impl ValidatedEnum {
    pub(super) fn deserialize_definition_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
    ) {
        buf.code_block(
            "pub fn deserialize(_input: &[u8]) -> xdr_lib::Result<Self>",
            |buf| {
                buf.add_line("let val = xdr_lib::get_i32_infallible(_input);");
                buf.code_block("match val", |buf| {
                    for variant in self.variants.iter() {
                        let val = variant.1.as_const(tab);
                        buf.add_line(&format!("{} => Ok({}::{}),", val, self.name, variant.0));
                    }
                    buf.add_line("_ => Err(xdr_lib::DeserializeError),");
                });
            },
        );

        buf.add_line("pub fn get_width(&self) -> usize {4}");
    }
}

impl Array {
    pub(super) fn as_zcopy_deser_type_name(&self, tab: &ValidatedSymbolTable) -> String {
        match &self.kind {
            ArrayKind::Ascii => "&'a std::ffi::OsStr".to_string(),
            ArrayKind::Byte => "&'a [u8]".to_string(),
            ArrayKind::UserType(ty) => {
                format!(
                    "xdr_lib::ArrayIter<'a, {}>",
                    ty.as_zcopy_deser_type_name(tab)
                )
            }
        }
    }

    pub(super) fn zcopy_gen_inner_type(&self, tab: &ValidatedSymbolTable) -> String {
        match &self.kind {
            ArrayKind::Ascii | ArrayKind::Byte => "u8".to_string(),
            ArrayKind::UserType(ty) => ty.as_zcopy_deser_type_name(tab),
        }
    }

    /// See `NamedDeclaration::get_width_zcopy()`.
    fn get_width_zcopy(&self, buf: &mut CodeBuf, name: &str, tab: &ValidatedSymbolTable) {
        let count_size = match &self.size {
            ArraySize::Fixed(_) => 0,
            _ => 4,
        };

        match (&self.kind, self.elem_size(tab)) {
            (ArrayKind::Byte | ArrayKind::Ascii, _) => {
                buf.add_line(&format!(
                    "Ok(xdr_lib::padded({name}.len())? + {count_size}usize)"
                ));
            }
            (ArrayKind::UserType(_), Some(elem_width)) => {
                buf.add_line(&format!(
                    "Ok(xdr_lib::padded({name}.get_count() * {elem_width}usize)? + {count_size}usize)"
                ));
            }
            (ArrayKind::UserType(_), None) => {
                // Walk a fresh iterator rather than `name` itself, which the user may have
                // advanced.
                buf.add_line(&format!(
                    "let mut it = xdr_lib::ArrayIter::<'a, {}>::new({name}.buf, {name}.get_count(), None);",
                    self.zcopy_gen_inner_type(tab)
                ));
                buf.code_block("for item in it.by_ref()", |buf| {
                    buf.add_line("item?;");
                });
                buf.code_block("if it.get_index() != it.get_count()", |buf| {
                    buf.add_line("return Err(xdr_lib::DeserializeError);");
                });
                buf.add_line(&format!("Ok(it.off + {count_size}usize)"));
            }
        }
    }

    pub(super) fn get_size_inline_zcopy(&self, buf: &mut CodeBuf, tab: &ValidatedSymbolTable) {
        buf.add_line(&self.array_count_extractor(Some("length"), tab, true, true));

        if let Some(elem_width) = self.elem_size(tab) {
            buf.add_line(&format!(
                "let required = xdr_lib::padded(length * {elem_width}usize)? + _array_count_size;"
            ));

            buf.add_line("Ok(required)");
        } else {
            buf.add_line(&format!(
                "let mut it = xdr_lib::ArrayIter::<'a, {}>::new(_input, length, None);",
                self.zcopy_gen_inner_type(tab)
            ));

            buf.add_line("it.by_ref().for_each(drop);");
            buf.add_line("");
            buf.code_block("if it.i != length", |buf| {
                buf.add_line("return Err(xdr_lib::DeserializeError);");
            });
            buf.add_line("");
            buf.add_line("Ok(it.off + _array_count_size)");
        }
    }

    pub(super) fn deserialize_inline_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
        fallible_parent: bool,
    ) {
        buf.add_line(&self.array_count_extractor(Some("length"), tab, true, fallible_parent));

        match &self.kind {
            ArrayKind::Byte => buf.add_line("&_input[..length]"),
            ArrayKind::Ascii => buf.add_line("std::ffi::OsStr::from_bytes(&_input[..length])"),
            ArrayKind::UserType(_) => {
                buf.add_line(&format!(
                    "xdr_lib::ArrayIter::<'a, {}>::new(_input, length, None)",
                    self.zcopy_gen_inner_type(tab)
                ));
            }
        }
    }
}

impl ValidatedUnion {
    pub(super) fn deserialize_definition_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
    ) {
        buf.code_block(&format!("impl<'a> {}Reader<'a>", self.name), |buf| {
            buf.code_block(
                &format!(
                    "pub fn deserialize(&'a self) -> {}",
                    self.get_type_zcopy(tab)
                ),
                |buf| {
                    buf.add_line("self.inner.clone()");
                },
            );
        });
    }

    pub(super) fn get_type_zcopy(&self, tab: &ValidatedSymbolTable) -> String {
        match &self.body {
            ValidatedUnionBody::Bool(body) => format!(
                "Option<{}>",
                match &body.true_arm.kind {
                    DeclarationKind::Scalar(xdr_type) | DeclarationKind::Optional(xdr_type) => {
                        xdr_type.as_zcopy_deser_type_name(tab)
                    }
                    DeclarationKind::Array(array) => array.as_zcopy_deser_type_name(tab),
                }
            ),
            ValidatedUnionBody::Enum(body) => {
                format!("{}Ret{}", self.name, body.get_explicit_lifetime(tab))
            }
        }
    }

    pub(super) fn definition_zcopy(&self, buf: &mut CodeBuf, tab: &ValidatedSymbolTable) {
        buf.code_block(
            &format!("impl<'a> xdr_lib::Reader<'a> for {}Reader<'a>", self.name),
            |buf| {
                buf.code_block(
                    "fn from_buf(buf: &'a [u8]) -> xdr_lib::Result<Self>",
                    |buf| {
                        buf.add_line("let off = 0;");
                        buf.add_line("let _input = unsafe { buf.get_unchecked(off..) };");
                        match &self.body {
                            ValidatedUnionBody::Bool(b) => {
                                buf.block_statement("let inner = ", |buf| {
                                    b.deserialize_bool_zcopy(buf, tab);
                                });
                            }
                            ValidatedUnionBody::Enum(b) => {
                                buf.block_statement("let inner = ", |buf| {
                                    b.deserialize_enum_zcopy(&self.get_type_zcopy(tab), buf, tab);
                                });
                            }
                        }
                        buf.add_line("let me = Self{ buf,inner };");
                        buf.add_line("let required = me.get_width()?;");
                        buf.code_block("if required > me.buf.len()", |buf| {
                            buf.add_line("return Err(xdr_lib::DeserializeError)");
                        });
                        buf.add_line("Ok(me)");
                    },
                );

                buf.code_block("fn get_width(&self) -> xdr_lib::Result<usize>", |buf| {
                    match &self.body {
                        ValidatedUnionBody::Bool(b) => {
                            b.get_size_inline_bool_zcopy(buf, tab, true, None)
                        }
                        ValidatedUnionBody::Enum(e) => {
                            e.get_size_inline_enum_zcopy(&self.name, buf, tab);
                        }
                    };
                });
            },
        );

        buf.code_block(&format!("impl<'a> {}Reader<'a>", self.name), |buf| {
            buf.add_line("");
            buf.code_block(
                "pub fn new(buf: &'a [u8]) -> xdr_lib::Result<Self>",
                |buf| {
                    buf.add_line("Self::from_buf(buf)");
                },
            );
        });

        match &self.body {
            ValidatedUnionBody::Bool(b) => b.definition_bool_zcopy(&self.name, buf, tab),
            ValidatedUnionBody::Enum(e) => e.definition_enum_zcopy(&self.name, buf, tab),
        };
    }
}

impl ValidatedUnionBoolBody {
    pub(super) fn definition_bool_zcopy(
        &self,
        name: &str,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
    ) {
        // XXX: A Bool union nearly always has Void for the false arm.
        // Until I see an example where this is not the case, express it as an Option.
        let inner_type = self.true_arm.as_zcopy_dser_type_name(tab);
        buf.add_line("#[derive(Debug, PartialEq, Clone)]");
        buf.code_block(&format!("pub struct {name}Reader <'a>"), |buf| {
            buf.add_line("buf: &'a [u8],");
            buf.add_line(&format!("pub inner: Option<{inner_type}>,"));
        });
    }

    pub(super) fn deserialize_bool_zcopy(&self, buf: &mut CodeBuf, tab: &ValidatedSymbolTable) {
        buf.add_line("if _input.len() < 4 { return Err(xdr_lib::DeserializeError); }");
        buf.add_line("let has_val = xdr_lib::get_i32_infallible(_input);");
        buf.code_block("match has_val", |buf| {
            buf.add_line("0 => None,");
            buf.code_block("_ =>", |buf| {
                buf.block_statement("let val = ", |buf| {
                    buf.add_line("let off = off + 4;");
                    buf.add_line("let _input = unsafe { buf.get_unchecked(off..) };");

                    let size = self.true_arm.size(tab);
                    if let Some(size) = size {
                        buf.add_line(&format!(
                            "if _input.len() < {size} {{ return Err(xdr_lib::DeserializeError) }}",
                        ));
                    }

                    // TODO: suport recursive optionals in unions if the need arises
                    self.true_arm
                        .deserialize_inline_zcopy(buf, tab, true, None, false)
                });
                buf.add_line("Some(val)");
            });
        });
    }

    pub(super) fn get_size_inline_bool_zcopy(
        &self,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
        _fallible_parent: bool,
        _cache_name: Option<String>,
    ) {
        // buf.code_block("if _input.len() < 4", |buf| {
        //     buf.add_line("return Err(xdr_lib::DeserializeError);");
        // });
        //
        // buf.add_line("let has_val = xdr_lib::get_i32_infallible(_input);");
        buf.block_with_trailer("Ok(4usize + match &self.inner", "?)", |buf| {
            buf.add_line("None => Ok(0),");
            buf.code_block("Some(_inner) =>", |buf| {
                self.true_arm.get_width_zcopy(buf, "_inner", tab);
            });
        });
    }
}

impl ValidatedUnionEnumBody {
    pub(super) fn definition_enum_zcopy(
        &self,
        name: &str,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
    ) {
        // For the zcopy version of this, we still need the enum definition as a return type
        // in the Reader we generate.

        let mut arms_translated: Vec<String> = Vec::new();
        let mut explicit_lifetime: &str = "";
        for arm in self.arms.iter() {
            let name = ValidatedUnionEnumBody::arm_name(&arm.0);
            match &arm.1 {
                Declaration::Void => arms_translated.push(format!("{name},")),
                Declaration::Named(n) => {
                    let inner_type = n.as_zcopy_dser_type_name(tab);
                    arms_translated.push(format!("{name}({inner_type}),"));

                    if inner_type.contains("'a") {
                        explicit_lifetime = "<'a>";
                    }
                }
            };
        }
        match &self.default_arm {
            Some(Declaration::Void) => {
                arms_translated.push("Default,".to_string());
            }
            Some(Declaration::Named(n)) => {
                let inner_type = n.as_zcopy_dser_type_name(tab);
                arms_translated.push(format!("Default({inner_type}),"));
                if inner_type.contains("'a") {
                    explicit_lifetime = "<'a>";
                }
            }
            None => {} // Don't generate anything for absent default arm.
        }

        buf.add_line("#[derive(Debug, PartialEq, Clone)]");
        buf.code_block(&format!("pub enum {name}Ret {explicit_lifetime}"), |buf| {
            for line in arms_translated.iter() {
                buf.add_line(line);
            }
        });

        buf.add_line("#[derive(Debug, PartialEq, Clone)]");
        buf.code_block(&format!("pub struct {name}Reader <'a>"), |buf| {
            buf.add_line("buf: &'a [u8],");
            buf.add_line(&format!(
                "inner: {}Ret{},",
                name,
                self.get_explicit_lifetime(tab)
            ));
        });
    }

    pub(super) fn deserialize_enum_zcopy(
        &self,
        u_name: &str,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
    ) {
        buf.add_line("if _input.len() < 4 { return Err(xdr_lib::DeserializeError); }");
        buf.add_line("let discriminant = xdr_lib::get_i32_infallible(_input);");
        buf.code_block("match discriminant", |buf| {
            for arm in self.arms.iter() {
                let discriminant_value = self.get_discriminant_value(&arm.0, tab);
                buf.code_block(&format!("{discriminant_value} => "), |buf| {
                    let arm_name = ValidatedUnionEnumBody::arm_name(&arm.0);
                    match &arm.1 {
                        Declaration::Void => {
                            buf.add_line(&format!("{u_name}::{arm_name}"));
                        }
                        Declaration::Named(n) => {
                            buf.add_line("let off = off + 4;");
                            buf.add_line("let _input = unsafe { buf.get_unchecked(off..) };");

                            let size = n.size(tab);

                            if let Some(size) = size{
                                buf.add_line(&format!(
                                    "if _input.len() < {size} {{ return Err(xdr_lib::DeserializeError) }}",
                                ));
                            }

                            // buf.add_line(&format!("let mut inner = {};", n.default_value(tab)));
                            // n.deserialize_inline(Some("inner"), buf, tab);
                            buf.block_with_trailer("let inner =", ";", |buf| {
                                // TODO: suport recursive optionals in unions if the need arises
                                n.deserialize_inline_zcopy(buf, tab, true, None, false);
                            });

                            buf.add_line(&format!("{u_name}::{arm_name}(inner)"));
                        }
                    };
                });
            }
            if let Some(default_arm) = &self.default_arm {
                match default_arm {
                    Declaration::Void => {
                        buf.add_line(&format!("_ => {u_name}::Default,"));
                    }
                    Declaration::Named(n) => {
                        buf.code_block("_ => ", |buf| {
                            buf.add_line("let off = off + 4;");
                            buf.add_line("let _input = unsafe { buf.get_unchecked(off..) };");

                            let size = n.size(tab);

                            if let Some(size) = size{
                                buf.add_line(&format!(
                                    "if _input.len() < {size} {{ return Err(xdr_lib::DeserializeError) }}",
                                ));
                            }

                            buf.block_statement("let inner =", |buf| {
                                // TODO: suport recursive optionals in unions if the need arises
                                n.deserialize_inline_zcopy(buf, tab, true, None, false);
                            });
                            buf.add_line(&format!("{u_name}::Default(inner)"));
                        });
                    }
                };
            } else {
                buf.add_line("_ => return Err(xdr_lib::DeserializeError),");
            }
        });
    }

    pub(super) fn get_size_inline_enum_zcopy(
        &self,
        u_name: &str,
        buf: &mut CodeBuf,
        tab: &ValidatedSymbolTable,
    ) {
        buf.code_block("Ok(4usize + match &self.inner", |buf| {
            for arm in self.arms.iter() {
                // let discriminant_value = self.get_discriminant_value(&arm.0, tab);
                let arm_name = ValidatedUnionEnumBody::arm_name(&arm.0);
                match &arm.1 {
                    Declaration::Void => {
                        buf.code_block(&format!("{u_name}Ret::{arm_name} => "), |buf| {
                            buf.add_line("Ok(0)");
                        });
                    }
                    Declaration::Named(n) => {
                        buf.code_block(&format!("{u_name}Ret::{arm_name}(_val) => "), |buf| {
                            n.get_width_zcopy(buf, "_val", tab);
                        });
                    }
                };
            }
            if let Some(default_arm) = &self.default_arm {
                match default_arm {
                    Declaration::Void => {
                        buf.add_line("_ => Ok(0),");
                    }
                    Declaration::Named(n) => {
                        buf.code_block(&format!("{u_name}Ret::Default(_val) =>"), |buf| {
                            n.get_width_zcopy(buf, "_val", tab);
                        });
                    }
                };
            }
        });
        buf.add_line("?)");
    }
}
