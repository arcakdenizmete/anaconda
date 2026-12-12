pub mod modules;
pub mod pointers;
pub mod stdlib;

use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    I8, I16, I32, I64,
    U8, U16, U32, U64,
    F32, F64, Bool, Str, Unit,
    Ptr(Box<Type>),
    Ref(Box<Type>),
    Array(Box<Type>, usize),
    Generic(String, Vec<Type>),
    Named(String),
}

impl Type {
    pub fn llvm(&self) -> String {
        match self {
            Self::I8 | Self::U8 => "i8".into(),
            Self::I16 | Self::U16 => "i16".into(),
            Self::I32 | Self::U32 => "i32".into(),
            Self::I64 | Self::U64 => "i64".into(),
            Self::F32 => "float".into(),
            Self::F64 => "double".into(),
            Self::Bool => "i1".into(),
            Self::Str | Self::Ptr(_) | Self::Ref(_) => "ptr".into(),
            Self::Unit => "void".into(),
            Self::Array(t, n) => format!("[{} x {}]", n, t.llvm()),
            Self::Generic(name, args) => format!(
                "{}<{}>",
                name,
                args.iter().map(Type::llvm).collect::<Vec<_>>().join(", ")
            ),
            Self::Named(name) => format!("%{}", name),
        }
    }

    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Self::I8 | Self::I16 | Self::I32 | Self::I64 |
            Self::U8 | Self::U16 | Self::U32 | Self::U64 |
            Self::F32 | Self::F64
        )
    }

    pub fn is_pointer(&self) -> bool {
        matches!(self, Self::Ptr(_) | Self::Ref(_))
    }

    pub fn pointee(&self) -> Option<&Type> {
        match self {
            Self::Ptr(t) | Self::Ref(t) => Some(t),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct StructInfo {
    pub name: String,
    pub generic_params: Vec<String>,
    pub fields: Vec<(String, Type)>,
}

#[derive(Clone, Debug)]
pub struct EnumInfo {
    pub name: String,
    pub generic_params: Vec<String>,
    pub variants: Vec<(String, Vec<Type>)>,
}

#[derive(Default)]
pub struct TypeRegistry {
    pub structs: HashMap<String, StructInfo>,
    pub enums: HashMap<String, EnumInfo>,
    pub aliases: HashMap<String, Type>,
    pub generic_instances: HashMap<String, Type>,
}

impl TypeRegistry {
    pub fn add_struct(
        &mut self,
        name: String,
        generic_params: Vec<String>,
        fields: Vec<(String, Type)>,
    ) -> Result<(), String> {
        self.check_new_name(&name)?;
        validate_generic_parameters(&generic_params)?;

        let mut names = HashSet::new();
        for (field, _) in &fields {
            if !names.insert(field.clone()) {
                return Err(format!("Duplicate field: {field}"));
            }
        }

        self.structs.insert(name.clone(), StructInfo {
            name,
            generic_params,
            fields,
        });
        Ok(())
    }

    pub fn add_enum(
        &mut self,
        name: String,
        generic_params: Vec<String>,
        variants: Vec<(String, Vec<Type>)>,
    ) -> Result<(), String> {
        self.check_new_name(&name)?;
        validate_generic_parameters(&generic_params)?;

        let mut names = HashSet::new();
        for (variant, _) in &variants {
            if !names.insert(variant.clone()) {
                return Err(format!("Duplicate enum variant: {variant}"));
            }
        }

        self.enums.insert(name.clone(), EnumInfo {
            name,
            generic_params,
            variants,
        });
        Ok(())
    }

    pub fn add_alias(&mut self, name: String, ty: Type) -> Result<(), String> {
        self.check_new_name(&name)?;
        self.aliases.insert(name, ty);
        Ok(())
    }

    fn check_new_name(&self, name: &str) -> Result<(), String> {
        if self.structs.contains_key(name)
            || self.enums.contains_key(name)
            || self.aliases.contains_key(name)
        {
            return Err(format!("Type already declared: {name}"));
        }
        Ok(())
    }

    pub fn resolve(&self, ty: &Type) -> Result<Type, String> {
        match ty {
            Type::Named(name) => {
                if let Some(alias) = self.aliases.get(name) {
                    self.resolve(alias)
                } else if self.structs.contains_key(name) || self.enums.contains_key(name) {
                    Ok(ty.clone())
                } else {
                    Err(format!("Unknown type: {name}"))
                }
            }
            Type::Ptr(inner) => Ok(Type::Ptr(Box::new(self.resolve(inner)?))),
            Type::Ref(inner) => Ok(Type::Ref(Box::new(self.resolve(inner)?))),
            Type::Array(inner, count) => {
                Ok(Type::Array(Box::new(self.resolve(inner)?), *count))
            }
            Type::Generic(name, args) => {
                let args = args.iter()
                    .map(|arg| self.resolve(arg))
                    .collect::<Result<Vec<_>, _>>()?;

                if let Some(info) = self.structs.get(name) {
                    if info.generic_params.len() != args.len() {
                        return Err(format!(
                            "{} expects {} generic arguments, got {}",
                            name, info.generic_params.len(), args.len()
                        ));
                    }
                } else if let Some(info) = self.enums.get(name) {
                    if info.generic_params.len() != args.len() {
                        return Err(format!(
                            "{} expects {} generic arguments, got {}",
                            name, info.generic_params.len(), args.len()
                        ));
                    }
                } else {
                    return Err(format!("Unknown generic type: {name}"));
                }

                let key = format!(
                    "{}<{}>",
                    name,
                    args.iter().map(Type::llvm).collect::<Vec<_>>().join(",")
                );

                Ok(self.generic_instances.get(&key).cloned()
                    .unwrap_or(Type::Generic(name.clone(), args)))
            }
            _ => Ok(ty.clone()),
        }
    }

    pub fn struct_fields(&self, name: &str) -> Result<&[(String, Type)], String> {
        self.structs.get(name)
            .map(|info| info.fields.as_slice())
            .ok_or_else(|| format!("Unknown struct: {name}"))
    }

    pub fn enum_variants(&self, name: &str) -> Result<&[(String, Vec<Type>)], String> {
        self.enums.get(name)
            .map(|info| info.variants.as_slice())
            .ok_or_else(|| format!("Unknown enum: {name}"))
    }

    pub fn instantiate_generic(
        &mut self,
        name: &str,
        args: Vec<Type>,
    ) -> Result<Type, String> {
        let params = if let Some(info) = self.structs.get(name) {
            info.generic_params.clone()
        } else if let Some(info) = self.enums.get(name) {
            info.generic_params.clone()
        } else {
            return Err(format!("Unknown generic declaration: {name}"));
        };

        if params.len() != args.len() {
            return Err(format!(
                "{} expects {} generic arguments, got {}",
                name, params.len(), args.len()
            ));
        }

        let key = format!(
            "{}<{}>",
            name,
            args.iter().map(Type::llvm).collect::<Vec<_>>().join(",")
        );

        let instance = Type::Named(key.clone());
        self.generic_instances.insert(key, instance.clone());
        Ok(instance)
    }
}

pub fn validate_generic_parameters(params: &[String]) -> Result<(), String> {
    let mut seen = HashSet::new();

    for param in params {
        if param.is_empty()
            || !param.chars().next().unwrap().is_ascii_alphabetic()
                && !param.starts_with('_')
            || !param.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("Invalid generic parameter: {param}"));
        }

        if !seen.insert(param) {
            return Err(format!("Duplicate generic parameter: {param}"));
        }
    }

    Ok(())
}

pub fn mangle(name: &str, types: &[Type]) -> String {
    if types.is_empty() {
        return name.to_string();
    }

    format!(
        "{}${}",
        name,
        types.iter().map(Type::llvm).collect::<Vec<_>>().join("$")
    )
}

#[derive(Default)]
pub struct TypeChecker {
    pub variables: HashMap<String, Type>,
}

impl TypeChecker {
    pub fn define(&mut self, name: String, ty: Type) -> Result<(), String> {
        if self.variables.contains_key(&name) {
            return Err(format!("Variable already defined: {name}"));
        }
        self.variables.insert(name, ty);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Result<&Type, String> {
        self.variables.get(name)
            .ok_or_else(|| format!("Undefined variable: {name}"))
    }

    pub fn check_assignment(expected: &Type, actual: &Type) -> Result<(), String> {
        if expected == actual {
            Ok(())
        } else {
            Err(format!(
                "Type mismatch: expected {:?}, got {:?}",
                expected, actual
            ))
        }
    }

    pub fn check_binary(left: &Type, right: &Type) -> Result<Type, String> {
        if left != right {
            return Err(format!(
                "Binary operation type mismatch: {:?} and {:?}",
                left, right
            ));
        }

        if left.is_numeric() {
            Ok(left.clone())
        } else {
            Err(format!("Unsupported arithmetic type: {:?}", left))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llvm_integer_types() {
        assert_eq!(Type::U16.llvm(), "i16");
        assert_eq!(Type::I64.llvm(), "i64");
    }

    #[test]
    fn pointer_types() {
        let ty = Type::Ptr(Box::new(Type::I64));
        assert_eq!(ty.llvm(), "ptr");
        assert_eq!(ty.pointee(), Some(&Type::I64));
    }

    #[test]
    fn struct_registration() {
        let mut registry = TypeRegistry::default();
        registry.add_struct(
            "Point".into(),
            vec![],
            vec![
                ("x".into(), Type::F64),
                ("y".into(), Type::F64),
            ],
        ).unwrap();

        assert_eq!(registry.struct_fields("Point").unwrap().len(), 2);
    }

    #[test]
    fn generic_registration() {
        let mut registry = TypeRegistry::default();
        registry.add_struct(
            "Box".into(),
            vec!["T".into()],
            vec![("value".into(), Type::Named("T".into()))],
        ).unwrap();

        let instance = registry.instantiate_generic("Box", vec![Type::I64]).unwrap();
        assert!(matches!(instance, Type::Named(_)));
    }

    #[test]
    fn duplicate_field_rejected() {
        let mut registry = TypeRegistry::default();
        let result = registry.add_struct(
            "Bad".into(),
            vec![],
            vec![
                ("x".into(), Type::I64),
                ("x".into(), Type::I32),
            ],
        );
        assert!(result.is_err());
    }
}
