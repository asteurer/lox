use crate::lox::interpreter::Value;
use anyhow::{Result, bail};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[macro_export]
macro_rules! new_env {
    ($env:expr) => {
        Rc::new(RefCell::new(Environment::new($env)))
    };
}

#[derive(Debug)]
pub struct Environment {
    values: HashMap<String, Value>,
    enclosing: Option<Rc<RefCell<Environment>>>,
}

impl Environment {
    pub fn new(enclosing: Option<Rc<RefCell<Environment>>>) -> Environment {
        Environment {
            values: HashMap::new(),
            enclosing,
        }
    }

    pub fn define(&mut self, name: String, value: Value) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &str) -> Result<Value> {
        if let Some(v) = self.values.get(name).cloned() {
            // If the value is contained in the immediate scope...
            Ok(v)
        } else if let Some(env) = self.enclosing.as_deref() {
            // If the value is contained in a parent/ancestor's scope...
            env.borrow().get(name)
        } else {
            bail!("Undefined variable '{name}'")
        }
    }

    pub fn get_at(&self, distance: usize, name: String) -> Result<Value> {
        if distance == 0 {
            return self.get(&name);
        }

        if let Some(env) = self.ancestor(distance) {
            return env.borrow().get(&name);
        }
        bail!("Undefined variable '{name}'")
    }

    fn ancestor(&self, distance: usize) -> Option<Rc<RefCell<Environment>>> {
        // '0' is handled in `self.get_at`
        debug_assert!(distance > 0);

        let mut env = self.enclosing.clone();
        for _ in 1..distance {
            if let Some(v) = env {
                env = v.borrow().enclosing.clone()
            }
        }

        env
    }

    pub fn assign(&mut self, name: &str, value: Value) -> Result<()> {
        match (self.values.get_mut(name), self.enclosing.as_ref()) {
            (Some(v), _) => *v = value,
            (None, Some(enclosing)) => enclosing.borrow_mut().assign(name, value)?,
            _ => bail!("Undefined variable '{name}'"),
        }
        Ok(())
    }

    pub fn assign_at(&self, distance: usize, name: &str, value: Value) -> Result<()> {
        if let Some(env) = self.ancestor(distance) {
            env.borrow_mut().assign(&name, value)
        } else {
            bail!("Undefined variable '{name}'")
        }
    }

    /// TODO: This is here for debugging
    #[allow(dead_code)]
    pub fn dump(&self) -> String {
        self.values
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<String>>()
            .join(", ")
    }
}
