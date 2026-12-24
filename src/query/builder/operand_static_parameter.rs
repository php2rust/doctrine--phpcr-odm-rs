//! The name of a bound parameter.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandStaticParameter.php

/// `Doctrine\ODM\PHPCR\Query\Builder\OperandStaticParameter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandStaticParameter {
    variable_name: String,
}

impl OperandStaticParameter {
    /// `new OperandStaticParameter()`.
    pub fn new(variable_name: &str) -> Self {
        Self {
            variable_name: variable_name.to_owned(),
        }
    }

    /// The name of the parameter.
    pub fn get_variable_name(&self) -> &str {
        &self.variable_name
    }
}
