use std::{cell::RefCell, collections::HashMap, fmt::Display, rc::Rc};

use crate::{
    lox::{
        ast::{ExprId, Stmt},
        class::Instance,
        environment::Environment,
        interpreter::{ControlFlow, Interpreter, Value},
    },
    new_env,
};
use anyhow::{Result, bail};

pub trait LoxCallable {
    fn call(&self, args: &[Value], locals: &mut HashMap<ExprId, usize>) -> Result<Value>;
    fn arity(&self) -> u8;
}

#[derive(Clone, Debug)]
pub struct LoxFunction {
    fun_decl: Stmt,
    enclosing: Rc<RefCell<Environment>>,
    is_initializer: bool,
}

impl LoxFunction {
    pub fn new(fun: &Stmt, enclosing: Rc<RefCell<Environment>>, is_initializer: bool) -> Self {
        LoxFunction {
            fun_decl: fun.clone(),
            enclosing,
            is_initializer,
        }
    }

    pub fn bind(&self, instance: Instance) -> LoxFunction {
        let enclosing = new_env!(Some(self.enclosing.clone()));
        enclosing
            .borrow_mut()
            .define("this".to_string(), Value::ClassInstance(instance));
        LoxFunction::new(&self.fun_decl, enclosing, self.is_initializer)
    }
}

impl LoxCallable for LoxFunction {
    fn arity(&self) -> u8 {
        match &self.fun_decl {
            Stmt::FunctionDef { params, .. } => params.len() as u8,
            _ => unreachable!(),
        }
    }

    fn call(&self, args: &[Value], locals: &mut HashMap<ExprId, usize>) -> Result<Value> {
        let env = new_env!(Some(self.enclosing.clone()));
        if self.is_initializer {
            return env.borrow_mut().get_at(0, "this".to_string());
        }

        if let Stmt::FunctionDef { params, body, .. } = &self.fun_decl {
            for i in 0..params.len() {
                env.borrow_mut().define(
                    params.get(i).unwrap().ty.lexeme(),
                    args.get(i).unwrap().clone(),
                );
            }

            match Interpreter::execute_statement(env, body, locals)? {
                ControlFlow::None => Ok(Value::Nil),
                ControlFlow::Return(v) => Ok(v),
            }
        } else {
            bail!("Expected LoxFunction.func_decl to be type Stmt::Function");
        }
    }
}

impl Display for LoxFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match &self.fun_decl {
            Stmt::FunctionDef { name, .. } => name.ty.lexeme(),
            _ => unreachable!(),
        };

        write!(f, "<fn {name}>",)?;
        Ok(())
    }
}

pub mod native {
    use std::time::Duration;

    use crate::lox::interpreter::Value;
    use anyhow::{Result, bail};

    pub fn clock(_args: &[Value]) -> Result<Value> {
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock is before the Unix epoch")
            .as_millis(); // u128

        Ok(Value::Number(millis as f64))
    }

    pub fn sleep(args: &[Value]) -> Result<Value> {
        let duration = match &args[0] {
            Value::Number(n) => n,
            other => bail!("Expected number, got {other}"),
        };
        std::thread::sleep(Duration::from_millis(*duration as u64));
        Ok(Value::Nil)
    }
}
