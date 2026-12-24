//! Finds nodes in the tree of a query builder.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Test/QueryBuilderTester.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::exception::BadMethodCallException;
use crate::query::builder::{AbstractNode, QueryBuilder};

/// `Doctrine\ODM\PHPCR\Tools\Test\QueryBuilderTester`.
#[derive(Debug, Clone)]
pub struct QueryBuilderTester {
    qb: QueryBuilder,
}

/// The node type and the index of `type[1]`.
fn parse(part: &str) -> (&str, usize) {
    let indexed = || {
        let (node_type, index) = part.strip_suffix(']')?.split_once('[')?;
        let is_type =
            !node_type.is_empty() && node_type.bytes().all(|byte| byte.is_ascii_lowercase());
        let is_index = index.bytes().all(|byte| byte.is_ascii_digit());
        (is_type && is_index).then_some((node_type, index.parse().ok()?))
    };
    indexed().unwrap_or((part, 0))
}

impl QueryBuilderTester {
    /// `new QueryBuilderTester($qb)`.
    pub const fn new(qb: QueryBuilder) -> Self {
        Self { qb }
    }

    /// `getNode()`: the node at a path such as
    /// `where.constraint.constraint[1]`.
    ///
    /// # Errors
    ///
    /// `BadMethodCallException` when there is no such node.
    pub fn get_node(&self, path: &str) -> Result<AbstractNode, Thrown> {
        let mut current_path = Vec::new();
        let mut current: AbstractNode = (*self.qb).clone();
        for part in path.split('.') {
            let (node_type, index) = parse(part);
            current_path.push(format!("{node_type}[{index}]"));
            let children = current.get_children_of_type(node_type);
            let what = if children.is_empty() {
                "No children"
            } else {
                "No node"
            };
            current = match children.into_iter().nth(index) {
                Some(child) => child,
                None => {
                    return Err(BadMethodCallException::thrown(format!(
                        "{what} at path \"{}\". Node has following paths: \n{}",
                        current_path.join("."),
                        self.dump_paths(None)?
                    )));
                }
            };
        }
        Ok(current)
    }

    /// `dumpPaths()`: the paths of all nodes below `node`, by default the
    /// builder, one on a line.
    pub fn dump_paths(&self, node: Option<&AbstractNode>) -> Result<String, Thrown> {
        let mut paths = Vec::new();
        for child in node.unwrap_or(&self.qb).get_children()? {
            paths.push(format!("{} ({})", self.get_path(&child), child.get_name()));
            if !child.is_leaf() {
                paths.push(self.dump_paths(Some(&child))?);
            }
        }
        Ok(paths.join("\n"))
    }

    /// `getPath()`: the types of the nodes from the builder to `node`.
    #[expect(clippy::unused_self, reason = "a method of upstream's class")]
    pub fn get_path(&self, node: &AbstractNode) -> String {
        let mut path = Vec::new();
        let mut current = Some(node.clone());
        while let Some(node) = current {
            path.push(node.get_node_type().to_owned());
            current = node.get_parent();
        }
        path.pop();
        path.reverse();
        path.join(".")
    }

    /// `getAllNodes()`: all nodes below `node`, by default the builder.
    pub fn get_all_nodes(&self, node: Option<&AbstractNode>) -> Result<Vec<AbstractNode>, Thrown> {
        let mut nodes = Vec::new();
        for child in node.unwrap_or(&self.qb).get_children()? {
            nodes.push(child.clone());
            if !child.is_leaf() {
                nodes.extend(self.get_all_nodes(Some(&child))?);
            }
        }
        Ok(nodes)
    }
}
