use crate::lox::{
    Lox,
    function::{LoxCallable, LoxFunction},
    interpreter::{Callable, Value},
    token::Token,
};
use anyhow::{Result, bail};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Class {
    pub name: String,
    pub methods: HashMap<String, LoxFunction>,
}

impl Class {
    pub fn new(name: String, methods: HashMap<String, LoxFunction>) -> Self {
        Class { name, methods }
    }
}

impl std::fmt::Display for Class {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl LoxCallable for Class {
    fn arity(&self) -> u8 {
        if let Some(initializer) = self.methods.get("init") {
            return initializer.arity();
        }
        0
    }

    fn call(
        &self,
        args: &[Value],
        locals: &mut std::collections::HashMap<super::ast::ExprId, usize>,
    ) -> anyhow::Result<Value> {
        let instance = Instance {
            class: self.clone(),
            fields: HashMap::new(),
        };

        if let Some(initializer) = self.methods.get("init") {
            initializer.bind(instance.clone()).call(args, locals)?;
        };

        Ok(Value::ClassInstance(instance))
    }
}

#[derive(Clone, Debug)]
pub struct Instance {
    pub class: Class,
    pub fields: HashMap<String, Value>,
}

impl Instance {
    pub fn get(&self, name: &Token) -> Result<Value> {
        if let Some(v) = self.fields.get(&name.ty.lexeme()) {
            Ok(v.clone())
        } else if let Some(f) = self.class.methods.get(&name.ty.lexeme()).cloned() {
            let this = self.to_owned();
            let fun = f.bind(this);
            Ok(Value::Function(Callable::Lox(fun)))
        } else {
            bail!(Lox::error(
                name,
                &format!("Undefined property {}", name.ty.lexeme())
            ))
        }
    }

    pub fn set(&mut self, name: &Token, value: Value) {
        self.fields
            .insert(name.ty.lexeme(), value)
            .expect("failed to insert value into fields map");
    }
}
