//! A literal value.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandStaticLiteral.php

use php2rs_compatibility_tools::value::Value;

/// `Doctrine\ODM\PHPCR\Query\Builder\OperandStaticLiteral`.
#[derive(Debug, Clone)]
pub struct OperandStaticLiteral {
    value: Value,
}

impl OperandStaticLiteral {
    /// `new OperandStaticLiteral()`.
    pub fn new(value: impl Into<Value>) -> Self {
        Self {
            value: value.into(),
        }
    }

    /// The value.
    pub const fn get_value(&self) -> &Value {
        &self.value
    }
}
