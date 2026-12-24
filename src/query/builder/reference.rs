//! The doc comments of the query builder's nodes, which
//! `doctrine:phpcr:qb:dump-reference` prints. PHP reads them by reflection.
//!
//! Made by scripts/reference.py from tests/data/reference.json. Do not edit.
//!
//! Upstream: none

/// A factory method.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(
    not(feature = "console"),
    expect(dead_code, reason = "only the command reads all")
)]
pub struct Method {
    pub(crate) name: &'static str,
    pub(crate) doc: &'static str,
    /// The class of the child that the method adds, and its type.
    pub(crate) adds: (&'static str, &'static str),
    pub(crate) returns: &'static str,
    /// The name, the type and the text of each argument.
    pub(crate) arguments: &'static [(&'static str, &'static str, &'static str)],
}

/// A node class that can have children.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(
    not(feature = "console"),
    expect(dead_code, reason = "only the command reads all")
)]
#[expect(clippy::struct_field_names, reason = "the name in PHP")]
pub struct Node {
    pub(crate) name: &'static str,
    pub(crate) node_type: &'static str,
    pub(crate) doc: &'static str,
    pub(crate) parent: Option<&'static str>,
    /// The inherited factory methods, with the classes that declare them.
    pub(crate) inherited: &'static [(&'static str, &'static str)],
    /// The types of the children, with the numbers of each.
    pub(crate) cardinality: &'static [(&'static str, &'static str)],
    pub(crate) methods: &'static [Method],
    /// `getFactoryMethods()`: also those of an abstract parent.
    pub(crate) factory_methods: &'static [&'static str],
}

/// `getFactoryMethods()` of a class.
pub fn factory_methods(class: &str) -> &'static [&'static str] {
    NODES
        .iter()
        .find(|node| node.name == class)
        .map_or(&[], |node| node.factory_methods)
}

/// The nodes, by name.
#[rustfmt::skip]
pub const NODES: &[Node] = &[
    Node {
        name: "ConstraintAndx",
        node_type: "constraint",
        doc: "Contraint which evaluates to true when\nall its child constraints evaluate to true.\n\nIf only a single constraint is appended, the appended\nconstraint will behave as if it were not preceded by\nthe ConstraintAndX.",
        parent: Some("ConstraintFactory"),
        inherited: &[("andX", "ConstraintFactory"), ("orX", "ConstraintFactory"), ("fieldIsset", "ConstraintFactory"), ("fullTextSearch", "ConstraintFactory"), ("same", "ConstraintFactory"), ("descendant", "ConstraintFactory"), ("child", "ConstraintFactory"), ("not", "ConstraintFactory"), ("eq", "ConstraintFactory"), ("neq", "ConstraintFactory"), ("lt", "ConstraintFactory"), ("lte", "ConstraintFactory"), ("gt", "ConstraintFactory"), ("gte", "ConstraintFactory"), ("like", "ConstraintFactory")],
        cardinality: &[("constraint", "1..*")],
        methods: &[
        ],
        factory_methods: &["andX", "orX", "fieldIsset", "fullTextSearch", "same", "descendant", "child", "not", "eq", "neq", "lt", "lte", "gt", "gte", "like"],
    },
    Node {
        name: "ConstraintComparison",
        node_type: "constraint",
        doc: "Constraint which evaluates to true if the dynamic child\noperand and the static child operand evaluate to true when operated\nupon by the given operator.\n\nThe ConstraintFactory will specify the corresponding operator\nfor each of \"eq\", \"gte\", \"gt\", \"lte\", \"lt\", \"like\", etc.\n\nA dynamic operand is an operand whose value is derived from the\npersisted object set.\n\nA static operand is a non-changing value, either a literal or a bound\nproperty.\n\nComparisons can only be made one dynamic and one static operand. When\ncomparing the values between joined tables you will need to use\nthe JoinConditionFactory.",
        parent: Some("OperandFactory"),
        inherited: &[("parameter", "OperandFactory"), ("literal", "OperandFactory"), ("fullTextSearchScore", "OperandDynamicFactory"), ("length", "OperandDynamicFactory"), ("lowerCase", "OperandDynamicFactory"), ("upperCase", "OperandDynamicFactory"), ("localName", "OperandDynamicFactory"), ("name", "OperandDynamicFactory"), ("field", "OperandDynamicFactory")],
        cardinality: &[("operand_dynamic", "1..1"), ("operand_static", "1..1")],
        methods: &[
        ],
        factory_methods: &["parameter", "literal", "fullTextSearchScore", "length", "lowerCase", "upperCase", "localName", "name", "field"],
    },
    Node {
        name: "ConstraintFactory",
        node_type: "constraint_factory",
        doc: "This factory node provides both leaf and factory nodes all of which\nreturn nodes of type \"constraint\".",
        parent: None,
        inherited: &[],
        cardinality: &[("constraint", "1..1")],
        methods: &[
            Method {
                name: "andX",
                doc: "And composite constraint::.\n\n<code>\n$qb->where()\n  ->andX()\n    ->fieldIsset('f.foo')\n    ->gt()->field('f.max')->literal(40)->end()\n  ->end()\n->end();\n</code>\n\nThe andX node allows you to add 1, 2 or many operand nodes. When\none operand is added the \"and\" is removed, when more than one\nis added the \"and\" operands are nested::\n\n<code>\n// when adding only a single operand,\n$qb->where()->andX()->eq()->field('f.foo')->literal('bar');\n// is equivilent to:\n$qb->where()->eq()->field('f.foo')->literal('bar');\n\n\n// when adding more than one,\n$qb->where()\n  ->andX()\n    ->fieldIsset('f.foo')\n    ->gt()->field('f.max')->literal(40)->end()\n    ->eq()->field('f.zar')->literal('bar')->end()\n  ->end()\n->end();\n\n// is equivilent to:\n$qb->where()\n  ->andX()\n    ->fieldIsset('f.foo')\n    ->andX()\n      ->gt()->field('f.max')->literal(40)->end()\n      ->eq()->field('f.zar')->litreal('bar')->end()\n    ->end()\n  ->end()\n->end();\n</code>",
                adds: ("ConstraintAndx", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintAndx",
                arguments: &[],
            },
            Method {
                name: "orX",
                doc: "Or composite constraint::.\n\n<code>\n$qb->where()\n  ->orX()\n    ->fieldIsset('sel_1.prop_1')\n    ->fieldIsset('sel_1.prop_2')\n  ->end()\n->end();\n</code>\n\nAs with \"andX\", \"orX\" allows one to many operands.",
                adds: ("ConstraintOrx", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintOrx",
                arguments: &[],
            },
            Method {
                name: "fieldIsset",
                doc: "Field existance constraint::.\n\n<code>\n$qb->where()->fieldIsset('sel_1.prop_1')->end();\n</code>",
                adds: ("ConstraintFieldIsset", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintFactory",
                arguments: &[("field", "string", "- Field to check")],
            },
            Method {
                name: "fullTextSearch",
                doc: "Full text search constraint::.\n\n<code>\n$qb->where()->fullTextSearch('sel_1.prop_1', 'search_expression')->end();\n</code>",
                adds: ("ConstraintFullTextSearch", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintFactory",
                arguments: &[("field", "string", "- Name of field to check, including alias name"), ("fullTextSearchExpression", "string", "- Search expression")],
            },
            Method {
                name: "same",
                doc: "Same document constraint::.\n\n<code>\n$qb->where()->same('/path/to/doc', 'sel_1')->end();\n</code>\n\nRelates to PHPCR QOM SameNodeInterface.",
                adds: ("ConstraintSame", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintFactory",
                arguments: &[("path", "string", "- Path to reference document"), ("alias", "string", "- Name of alias to use")],
            },
            Method {
                name: "descendant",
                doc: "Descendant document constraint::.\n\n<code>\n  $qb->where()->descendant('/ancestor/path', 'sel_1')->end();\n</code>\n\nRelates to PHPCR QOM DescendantNodeInterface",
                adds: ("ConstraintDescendant", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintFactory",
                arguments: &[("ancestorPath", "string", "- Select descendants of this path"), ("alias", "string", "- Name of alias to use")],
            },
            Method {
                name: "child",
                doc: "Select children of the aliased document at the given path::.\n\n<code>\n$qb->where()->child('/parent/path', 'sel_1')->end();\n</code>\n\nRelates to PHPCR QOM ChildNodeInterface.",
                adds: ("ConstraintChild", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintFactory",
                arguments: &[("parentPath", "string", "- Select children of this path"), ("alias", "string", "- Name of alias to use")],
            },
            Method {
                name: "not",
                doc: "Inverts the truth of the given appended constraint.",
                adds: ("ConstraintNot", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintFactory",
                arguments: &[],
            },
            Method {
                name: "eq",
                doc: "Equality comparison constraint::.\n\n<code>\n$qb->where()\n  ->eq()\n    ->field('sel_1.foobar')\n    ->literal('var_1')\n  ->end();\n</code>",
                adds: ("ConstraintComparison", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintComparison",
                arguments: &[],
            },
            Method {
                name: "neq",
                doc: "Inequality comparison constraint::.\n\n<code>\n$qb->where()\n  ->neq()\n    ->field('sel_1.foobar')\n    ->literal('var_1')\n  ->end();\n</code>",
                adds: ("ConstraintComparison", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintComparison",
                arguments: &[],
            },
            Method {
                name: "lt",
                doc: "Less than comparison constraint::.\n\n<code>\n$qb->where()\n  ->lt()\n    ->field('sel_1.foobar')\n    ->literal(5)\n  ->end();\n</code>",
                adds: ("ConstraintComparison", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintComparison",
                arguments: &[],
            },
            Method {
                name: "lte",
                doc: "Less than or equal to comparison constraint::.\n\n<code>\n$qb->where()\n  ->lte()\n    ->field('sel_1.foobar')\n    ->literal(5)\n  ->end();\n</code>",
                adds: ("ConstraintComparison", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintComparison",
                arguments: &[],
            },
            Method {
                name: "gt",
                doc: "Greater than comparison constraint::.\n\n<code>\n$qb->where()\n  ->gt()\n    ->field('sel_1.foobar')\n    ->literal(5)\n  ->end();\n</code>",
                adds: ("ConstraintComparison", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintComparison",
                arguments: &[],
            },
            Method {
                name: "gte",
                doc: "Greater than or equal to comparison constraint::.\n\n<code>\n$qb->where()\n  ->gte()\n    ->field('sel_1.foobar')\n    ->literal(5)\n  ->end();\n</code>",
                adds: ("ConstraintComparison", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintComparison",
                arguments: &[],
            },
            Method {
                name: "like",
                doc: "Like comparison constraint.\n\nUse \"%\" as wildcards::\n\n<code>\n$qb->where()\n  ->like()\n    ->field('sel_1.foobar')\n    ->literal('foo%')\n  ->end();\n</code>\n\nThe above example will match \"foo\" and \"foobar\" but not \"barfoo\".",
                adds: ("ConstraintComparison", "constraint"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\ConstraintComparison",
                arguments: &[],
            },
        ],
        factory_methods: &["andX", "orX", "fieldIsset", "fullTextSearch", "same", "descendant", "child", "not", "eq", "neq", "lt", "lte", "gt", "gte", "like"],
    },
    Node {
        name: "ConstraintNot",
        node_type: "constraint",
        doc: "Constraint which evaluates to the opposite truth of its child\noperand.",
        parent: Some("ConstraintFactory"),
        inherited: &[("andX", "ConstraintFactory"), ("orX", "ConstraintFactory"), ("fieldIsset", "ConstraintFactory"), ("fullTextSearch", "ConstraintFactory"), ("same", "ConstraintFactory"), ("descendant", "ConstraintFactory"), ("child", "ConstraintFactory"), ("not", "ConstraintFactory"), ("eq", "ConstraintFactory"), ("neq", "ConstraintFactory"), ("lt", "ConstraintFactory"), ("lte", "ConstraintFactory"), ("gt", "ConstraintFactory"), ("gte", "ConstraintFactory"), ("like", "ConstraintFactory")],
        cardinality: &[("constraint", "1..1")],
        methods: &[
        ],
        factory_methods: &["andX", "orX", "fieldIsset", "fullTextSearch", "same", "descendant", "child", "not", "eq", "neq", "lt", "lte", "gt", "gte", "like"],
    },
    Node {
        name: "ConstraintOrx",
        node_type: "constraint",
        doc: "Constraint which evaluates to true if any one of its children\nevaluates to true.\n\nLike the ConstraintAndx constraint a single child will act as if\nit were not preceded with a ConstraintOrx.",
        parent: Some("ConstraintFactory"),
        inherited: &[("andX", "ConstraintFactory"), ("orX", "ConstraintFactory"), ("fieldIsset", "ConstraintFactory"), ("fullTextSearch", "ConstraintFactory"), ("same", "ConstraintFactory"), ("descendant", "ConstraintFactory"), ("child", "ConstraintFactory"), ("not", "ConstraintFactory"), ("eq", "ConstraintFactory"), ("neq", "ConstraintFactory"), ("lt", "ConstraintFactory"), ("lte", "ConstraintFactory"), ("gt", "ConstraintFactory"), ("gte", "ConstraintFactory"), ("like", "ConstraintFactory")],
        cardinality: &[("constraint", "1..*")],
        methods: &[
        ],
        factory_methods: &["andX", "orX", "fieldIsset", "fullTextSearch", "same", "descendant", "child", "not", "eq", "neq", "lt", "lte", "gt", "gte", "like"],
    },
    Node {
        name: "From",
        node_type: "from",
        doc: "The From node specifies the document source (or sources in the\ncase of a join).",
        parent: None,
        inherited: &[],
        cardinality: &[("source", "1..1")],
        methods: &[
        ],
        factory_methods: &["document", "joinInner", "joinLeftOuter", "joinRightOuter"],
    },
    Node {
        name: "OperandDynamicFactory",
        node_type: "operand_dynamic_factory",
        doc: "Factory node for dynamic operands.",
        parent: None,
        inherited: &[],
        cardinality: &[("operand_dynamic", "1..1")],
        methods: &[
            Method {
                name: "fullTextSearchScore",
                doc: "Represents the aliased documents rank by relevance to the full text\nsearch expression given by the \"fullTextSearch\" constraint::.\n\n<code>\n$qb->where()\n  ->gt()\n    ->fullTextSearchScore('sel_1')\n    ->literal(50)\n  ->end()\n->end();\n\n$qb->orderBy()\n  ->asc()->fullTextSearchScore('sel_1')\n->end();\n</code>\n\nSee also: http://www.day.com/specs/jcr/2.0/6_Query.html#FullTextSearchScore",
                adds: ("OperandDynamicFullTextSearchScore", "operand_dynamic"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OperandDynamicFactory",
                arguments: &[("alias", "string", "- Name of alias to use")],
            },
            Method {
                name: "length",
                doc: "Length operand resolves to length of aliased document::.\n\n<code>\n$qb->where()\n  ->gt()\n    ->length('alias_1.prop_1')\n    ->literal(50)\n  ->end()\n->end();\n\n$qb->orderBy()->asc()->fullTextSearchScore('sel_1')->end();\n</code>",
                adds: ("OperandDynamicLength", "operand_dynamic"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OperandDynamicFactory",
                arguments: &[("field", "string", "- Name of field to check")],
            },
            Method {
                name: "lowerCase",
                doc: "LowerCase operand evaluates to lower-cased string of child operand::.\n\n<code>\n$qb->where()\n  ->eq()\n    ->lowerCase()->field('sel_1.prop_1')->end()\n    ->literal('lower_case')\n  ->end()\n->end();\n</code>",
                adds: ("OperandDynamicLowerCase", "operand_dynamic"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OperandDynamicLowerCase",
                arguments: &[],
            },
            Method {
                name: "upperCase",
                doc: "UpperCase operand evaluates to upper-cased string of child operand::.\n\n<code>\n$qb->where()\n  ->eq()\n      ->upperCase()->field('sel_1.prop_1')->end()\n      ->literal('UPPER_CASE')\n  ->end()\n->end();\n</code>",
                adds: ("OperandDynamicUpperCase", "operand_dynamic"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OperandDynamicUpperCase",
                arguments: &[],
            },
            Method {
                name: "localName",
                doc: "Document local name evaluates to the local (non namespaced)\nname of the node being compared.\n\nFor example, if a node has the path \"/path/to/foobar\", then \"foobar\"\nis the local node name::\n\n<code>\n$qb->where()\n  ->eq()\n    ->localName('sel_1')\n    ->literal('my_node_name')\n  ->end()\n->end();\n</code>\n\nRelates to PHPCR NodeLocalNameInterface",
                adds: ("OperandDynamicLocalName", "operand_dynamic"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OperandDynamicFactory",
                arguments: &[("alias", "string", "- Name of alias to use")],
            },
            Method {
                name: "name",
                doc: "Evaluates to the namespaced name of the node being compared.\n\nFor example, if a node has the path \"/path/to/bar:foobar\", then\n\"bar:foobar\" is the namespaced node name::\n\n<code>\n$qb->where()\n  ->eq()\n    ->name('sel_1')\n    ->literal('namespace:my_node_name')\n  ->end()\n->end();\n</code>\n\nRelates to PHPCR NodeNameInterface.",
                adds: ("OperandDynamicName", "operand_dynamic"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OperandDynamicFactory",
                arguments: &[("alias", "string", "- Name of alias to use")],
            },
            Method {
                name: "field",
                doc: "Evaluates to the value of the specified field::.\n\n<code>\n$qb->where()\n  ->eq()\n    ->field('sel_1.prop_name')\n    ->literal('my_field_value')\n  ->end()\n->end();\n</code>",
                adds: ("OperandDynamicField", "operand_dynamic"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OperandDynamicFactory",
                arguments: &[("field", "string", "name of field to check, including alias name")],
            },
        ],
        factory_methods: &["fullTextSearchScore", "length", "lowerCase", "upperCase", "localName", "name", "field"],
    },
    Node {
        name: "OperandDynamicLowerCase",
        node_type: "operand_dynamic",
        doc: "Dynamic operand which evaluates to the lowercased value of the child operand.",
        parent: Some("OperandDynamicFactory"),
        inherited: &[("fullTextSearchScore", "OperandDynamicFactory"), ("length", "OperandDynamicFactory"), ("lowerCase", "OperandDynamicFactory"), ("upperCase", "OperandDynamicFactory"), ("localName", "OperandDynamicFactory"), ("name", "OperandDynamicFactory"), ("field", "OperandDynamicFactory")],
        cardinality: &[("operand_dynamic", "1..1")],
        methods: &[
        ],
        factory_methods: &["fullTextSearchScore", "length", "lowerCase", "upperCase", "localName", "name", "field"],
    },
    Node {
        name: "OperandDynamicUpperCase",
        node_type: "operand_dynamic",
        doc: "Operand which evaluates to the upper case version of its child operand.",
        parent: Some("OperandDynamicFactory"),
        inherited: &[("fullTextSearchScore", "OperandDynamicFactory"), ("length", "OperandDynamicFactory"), ("lowerCase", "OperandDynamicFactory"), ("upperCase", "OperandDynamicFactory"), ("localName", "OperandDynamicFactory"), ("name", "OperandDynamicFactory"), ("field", "OperandDynamicFactory")],
        cardinality: &[("operand_dynamic", "1..1")],
        methods: &[
        ],
        factory_methods: &["fullTextSearchScore", "length", "lowerCase", "upperCase", "localName", "name", "field"],
    },
    Node {
        name: "OperandFactory",
        node_type: "operand_dynamic_factory",
        doc: "Factory node for all operands, both dynamic and static.",
        parent: Some("OperandDynamicFactory"),
        inherited: &[("fullTextSearchScore", "OperandDynamicFactory"), ("length", "OperandDynamicFactory"), ("lowerCase", "OperandDynamicFactory"), ("upperCase", "OperandDynamicFactory"), ("localName", "OperandDynamicFactory"), ("name", "OperandDynamicFactory"), ("field", "OperandDynamicFactory")],
        cardinality: &[("operand_dynamic", "1..1")],
        methods: &[
            Method {
                name: "parameter",
                doc: "Evaluates to the value of the parameter bound to the given $name.\n\nRelates to PHPCR BindVariableValueInterface::\n\n<code>\n$qb->where()->eq()->field('f.foobar')->parameter('param_1')->end();\n$qb->setParameter('param_1', 'foo');\n</code>",
                adds: ("OperandStaticParameter", "operand_static"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\AbstractNode",
                arguments: &[("name", "string", "The parameter name to resolve")],
            },
            Method {
                name: "literal",
                doc: "Evaluates to the given literal value::.\n\n<code>\n$qb->where()->eq()->field('f.foobar')->literal('Literal Value')->end();\n</code>",
                adds: ("OperandStaticLiteral", "operand_static"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\AbstractNode",
                arguments: &[("value", "string", "Literal value")],
            },
        ],
        factory_methods: &["parameter", "literal", "fullTextSearchScore", "length", "lowerCase", "upperCase", "localName", "name", "field"],
    },
    Node {
        name: "OperandStaticFactory",
        node_type: "operand_static_factory",
        doc: "Factory node for static operands.\n\nNote that this class is not used by the query builder and\nis only featured here to help with tests.",
        parent: Some("OperandFactory"),
        inherited: &[("parameter", "OperandFactory"), ("literal", "OperandFactory"), ("fullTextSearchScore", "OperandDynamicFactory"), ("length", "OperandDynamicFactory"), ("lowerCase", "OperandDynamicFactory"), ("upperCase", "OperandDynamicFactory"), ("localName", "OperandDynamicFactory"), ("name", "OperandDynamicFactory"), ("field", "OperandDynamicFactory")],
        cardinality: &[("operand_static", "1..1")],
        methods: &[
        ],
        factory_methods: &["parameter", "literal", "fullTextSearchScore", "length", "lowerCase", "upperCase", "localName", "name", "field"],
    },
    Node {
        name: "OrderBy",
        node_type: "order_by",
        doc: "Factory node for order by.\n\nQuery results can be ordered by any dynamic operand\nin either ascending or descending order.",
        parent: None,
        inherited: &[],
        cardinality: &[("ordering", "0..*")],
        methods: &[
            Method {
                name: "asc",
                doc: "Add ascending ordering::.\n\n<code>\n$qb->orderBy()->asc()->field('sel_1.prop_1')->end();\n</code>",
                adds: ("Ordering", "ordering"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\Ordering",
                arguments: &[],
            },
            Method {
                name: "desc",
                doc: "Add descending ordering::.\n\n<code>\n$qb->orderBy()->desc()->field('sel_1.prop_1')->end();\n</code>",
                adds: ("Ordering", "ordering"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\Ordering",
                arguments: &[],
            },
        ],
        factory_methods: &["asc", "desc"],
    },
    Node {
        name: "OrderByAdd",
        node_type: "order_by",
        doc: "Node for adding an additional order by.",
        parent: Some("OrderBy"),
        inherited: &[("asc", "OrderBy"), ("desc", "OrderBy")],
        cardinality: &[("ordering", "0..*")],
        methods: &[
        ],
        factory_methods: &["asc", "desc"],
    },
    Node {
        name: "Ordering",
        node_type: "ordering",
        doc: "",
        parent: Some("OperandDynamicFactory"),
        inherited: &[("fullTextSearchScore", "OperandDynamicFactory"), ("length", "OperandDynamicFactory"), ("lowerCase", "OperandDynamicFactory"), ("upperCase", "OperandDynamicFactory"), ("localName", "OperandDynamicFactory"), ("name", "OperandDynamicFactory"), ("field", "OperandDynamicFactory")],
        cardinality: &[("operand_dynamic", "1..1")],
        methods: &[
        ],
        factory_methods: &["fullTextSearchScore", "length", "lowerCase", "upperCase", "localName", "name", "field"],
    },
    Node {
        name: "QueryBuilder",
        node_type: "builder",
        doc: "The Query Builder root node.\n\nThis is the node which is returned when a query builder is asked for::\n\n<code>\n$dm = // get document manager\n$qb = $dm->createQueryBuilder();\n$qb->fromDocument('Blog\\Post', 'p');\n$qb->where()->eq()->field('p.title')->literal('My Post');\n$docs = $qb->getQuery()->execute();\n</code>\n\nA converter is required to be set if the purpose of the query builder\nis to be fulfilled. The PHPCR converter walks over the query builder node\nhierarchy and converts the object graph the PHPCR QOM object graph.",
        parent: None,
        inherited: &[],
        cardinality: &[("select", "0..*"), ("from", "1..1"), ("where", "0..1"), ("order_by", "0..*")],
        methods: &[
            Method {
                name: "where",
                doc: "Where factory node is used to specify selection criteria::.\n\n<code>\n$qb->where()\n  ->eq()\n    ->field('a.foobar')->literal('bar')->end()\n  ->end()\n->end();\n</code>",
                adds: ("Where", "where"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\Where",
                arguments: &[],
            },
            Method {
                name: "andWhere",
                doc: "Add additional selection criteria using the AND operator.",
                adds: ("WhereAnd", "where"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\WhereAnd",
                arguments: &[],
            },
            Method {
                name: "orWhere",
                doc: "Add additional selection criteria using the OR operator.",
                adds: ("WhereOr", "where"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\WhereOr",
                arguments: &[],
            },
            Method {
                name: "from",
                doc: "Set the from source for the query::.\n\n<code>\n$qb->from()->document('Foobar', 'a');\n\n// or with a join ...\n\n$qb->from('a')->joinInner()\n  ->left()->document('Foobar', 'a')->end()\n  ->right()->document('Barfoo', 'b')->end()\n  ->condition()->equi('a.prop_1', 'b.prop_1')->end()\n->end();\n</code>",
                adds: ("From", "from"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\From",
                arguments: &[("primaryAlias", "string|null", "- Alias to use as primary source (optional for single sources)")],
            },
            Method {
                name: "fromDocument",
                doc: "Shortcut for::.\n\n<code>\n$qb->from()\n  ->document('Foobar', 'a')->end()\n->end();\n</code>\n\nWhich becomes::\n\n<code>\n$qb->fromDocument('Foobar', 'a')->end();\n</code>\n\nReplaces any existing from source.",
                adds: ("From", "from"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\QueryBuilder",
                arguments: &[("documentFqn", "string", "- Fully qualified class name for document"), ("primaryAlias", "string", "- Alias for document source and primary alias when using multiple sources")],
            },
            Method {
                name: "addJoinLeftOuter",
                doc: "Replace the existing source with a left outer join source using the existing\nsource as the left operand::.\n\n<code>\n$qb->fromDocument('Foobar', 'a')\n  ->addJoinLeftOuter()\n    ->right()->document('Barfoo', 'b')->end()\n    ->condition()->equi('a.prop_1', 'b.prop_2')->end()\n  ->end()\n->end();\n</code>\n\nNote that for outer joins to work correctly, documents being joined to must be mapped with\na node type that is unique to the repository workspace, and the ``uniqueNodeType`` property\nmust be set to ``true`` for the document (see :ref:`<_annref_document>`). Otherwise, the join\nwill behave as an inner join.",
                adds: ("Select", "select"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\SourceJoin",
                arguments: &[],
            },
            Method {
                name: "addJoinRightOuter",
                doc: "Replace the existing source with a right outer join source using the existing\nsource as the left operand::.\n\n<code>\n$qb->fromDocument('Foobar', 'a')\n  ->addJoinRightOuter()\n    ->right()->document('Barfoo', 'b')->end()->end()\n    ->condition()->equi('a.prop_1', 'b.prop_2')->end()\n  ->end()\n->end();\n</code>\n\nNote that for outer joins to work correctly, documents being joined to must be mapped with\na node type that is unique to the repository workspace, and the ``uniqueNodeType`` property\nmust be set to ``true`` for the document (see :ref:`<_annref_document>`). Otherwise, the join\nwill behave as an inner join.",
                adds: ("Select", "select"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\SourceJoin",
                arguments: &[],
            },
            Method {
                name: "addJoinInner",
                doc: "Replace the existing source with an inner join source using the existing\nsource as the left operand::.\n\n<code>\n$qb->fromDocument('Foobar', 'a')\n  ->addJoinInner()\n    ->right()->document('Barfoo', 'b')->end()\n    ->condition()->equi('a.prop_1', 'b.prop_2')->end()\n  ->end()\n->end();\n</code>\n\nNote that for outer joins to work correctly, documents being joined to must be mapped with\na node type that is unique to the repository workspace, and the ``uniqueNodeType`` property\nmust be set to ``true`` for the document (see :ref:`<_annref_document>`). Otherwise, the join\nwill behave as an inner join.",
                adds: ("Select", "select"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\SourceJoin",
                arguments: &[],
            },
            Method {
                name: "select",
                doc: "Method to add properties for selection to builder tree, replaces any\nexisting select.\n\nNumber of property nodes is unbounded::\n\n<code>\n$qb->select()\n  ->field('a.prop_1')\n  ->field('a.prop_2')\n  ->field('a.prop_3')\n->end();\n</code>",
                adds: ("Select", "select"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\Select",
                arguments: &[],
            },
            Method {
                name: "addSelect",
                doc: "Add additional properties to selection::.\n\n<code>\n$qb->select()\n    ->field('a.prop_1')\n  ->end()\n  ->addSelect()\n    ->field('a.prop_2')\n    ->field('a.prop_3')\n    ->field('a.prop_4')\n  ->end();\n</code>",
                adds: ("SelectAdd", "select"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\SelectAdd",
                arguments: &[],
            },
            Method {
                name: "orderBy",
                doc: "Add orderings to the builder tree.\n\nNumber of orderings is unbounded::\n\n<code>\n$qb->orderBy()\n  ->asc()->field('a.prop_1')->end()\n  ->desc()->field('a.prop_2')->end()\n->end();\n</code>",
                adds: ("OrderBy", "order_by"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OrderBy",
                arguments: &[],
            },
            Method {
                name: "addOrderBy",
                doc: "Add additional orderings to the builder tree.",
                adds: ("OrderByAdd", "order_by"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\OrderByAdd",
                arguments: &[],
            },
        ],
        factory_methods: &["where", "andWhere", "orWhere", "from", "fromDocument", "addJoinLeftOuter", "addJoinRightOuter", "addJoinInner", "select", "addSelect", "orderBy", "addOrderBy"],
    },
    Node {
        name: "Select",
        node_type: "select",
        doc: "Factory node for adding selection fields.",
        parent: None,
        inherited: &[],
        cardinality: &[("property", "0..*")],
        methods: &[
        ],
        factory_methods: &["field"],
    },
    Node {
        name: "SelectAdd",
        node_type: "select",
        doc: "Factory node for adding additional selection fields.",
        parent: Some("Select"),
        inherited: &[],
        cardinality: &[("property", "0..*")],
        methods: &[
        ],
        factory_methods: &["field"],
    },
    Node {
        name: "SourceJoin",
        node_type: "source",
        doc: "",
        parent: None,
        inherited: &[],
        cardinality: &[("source_join_condition_factory", "1..1"), ("source_join_left", "1..1"), ("source_join_right", "1..1")],
        methods: &[
        ],
        factory_methods: &["left", "right", "condition"],
    },
    Node {
        name: "SourceJoinConditionFactory",
        node_type: "source_join_condition_factory",
        doc: "Factory node for join conditions.",
        parent: None,
        inherited: &[],
        cardinality: &[("source_join_condition", "1..1")],
        methods: &[
            Method {
                name: "descendant",
                doc: "Descendant join condition::.\n\n<code>\n  $qb->from('alias_1')\n    ->joinInner()\n      ->left()->document('Foo/Bar/One', 'alias_1')->end()\n      ->right()->document('Foo/Bar/Two', 'alias_2')->end()\n      ->condition()\n        ->descendant('alias_1', 'alias_2')\n      ->end()\n  ->end();\n</code>",
                adds: ("SourceJoinConditionDescendant", "source_join_condition"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\SourceJoinConditionFactory",
                arguments: &[("descendantAlias", "string", "- Name of alias for descendant documents"), ("ancestorAlias", "string", "- Name of alias to match for ancestor documents")],
            },
            Method {
                name: "equi",
                doc: "Equi (equality) join condition::.\n\n<code>\n  $qb->from('alias_1')\n    ->joinInner()\n      ->left()->document('Foo/Bar/One', 'alias_1')->end()\n      ->right()->document('Foo/Bar/Two', 'alias_2')->end()\n      ->condition()->equi('alias_1.prop_1', 'alias_2.prop_2')\n    ->end()\n ->end();\n</code>\n\nSee: http://en.wikipedia.org/wiki/Join_%28SQL%29#Equi-join",
                adds: ("SourceJoinConditionEqui", "source_join_condition"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\SourceJoinConditionFactory",
                arguments: &[("field1", "string", "- Field name for first field"), ("field2", "string", "- Field name for second field")],
            },
            Method {
                name: "child",
                doc: "Child document join condition::.\n\n<code>\n  $qb->from('alias_1')\n    ->joinInner()\n      ->left()->document('Foo/Bar/One', 'alias_1')->end()\n      ->right()->document('Foo/Bar/Two', 'alias_2')->end()\n      ->condition()->child('alias_1', 'alias_2')->end()\n    ->end()\n ->end();\n</code>",
                adds: ("SourceJoinConditionChildDocument", "source_join_condition"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\SourceJoinConditionFactory",
                arguments: &[("childAlias", "string", "- Name of alias for child documents"), ("parentAlias", "string", "- Name of alias to match for parent documents")],
            },
            Method {
                name: "same",
                doc: "Same document join condition::.\n\n<code>\n  $qb->from('alias_1')\n    ->joinInner()\n      ->left()->document('Foo/Bar/One', 'alias_1')->end()\n      ->right()->document('Foo/Bar/Two', 'alias_2')->end()\n      ->condition()\n        ->same('alias_1', 'alias_2', '/path_to/alias_2/document')\n      ->end()\n    ->end()\n  ->end();\n</code>",
                adds: ("SourceJoinConditionSameDocument", "source_join_condition"),
                returns: "Doctrine\\ODM\\PHPCR\\Query\\Builder\\SourceJoinConditionFactory",
                arguments: &[("alias1", "string", "- Name of first alias"), ("alias2", "string", "- Name of first alias"), ("alias2Path", "string", "- Path for documents of second alias")],
            },
        ],
        factory_methods: &["descendant", "equi", "child", "same"],
    },
    Node {
        name: "SourceJoinLeft",
        node_type: "source_join_left",
        doc: "Factory node for \"left\" source in join.",
        parent: Some("From"),
        inherited: &[("document", "SourceFactory"), ("joinInner", "SourceFactory"), ("joinLeftOuter", "SourceFactory"), ("joinRightOuter", "SourceFactory")],
        cardinality: &[("source", "1..1")],
        methods: &[
        ],
        factory_methods: &["document", "joinInner", "joinLeftOuter", "joinRightOuter"],
    },
    Node {
        name: "SourceJoinRight",
        node_type: "source_join_right",
        doc: "Factory node for \"right\" source in join.",
        parent: Some("From"),
        inherited: &[("document", "SourceFactory"), ("joinInner", "SourceFactory"), ("joinLeftOuter", "SourceFactory"), ("joinRightOuter", "SourceFactory")],
        cardinality: &[("source", "1..1")],
        methods: &[
        ],
        factory_methods: &["document", "joinInner", "joinLeftOuter", "joinRightOuter"],
    },
    Node {
        name: "Where",
        node_type: "where",
        doc: "Factory node for where.",
        parent: Some("ConstraintFactory"),
        inherited: &[("andX", "ConstraintFactory"), ("orX", "ConstraintFactory"), ("fieldIsset", "ConstraintFactory"), ("fullTextSearch", "ConstraintFactory"), ("same", "ConstraintFactory"), ("descendant", "ConstraintFactory"), ("child", "ConstraintFactory"), ("not", "ConstraintFactory"), ("eq", "ConstraintFactory"), ("neq", "ConstraintFactory"), ("lt", "ConstraintFactory"), ("lte", "ConstraintFactory"), ("gt", "ConstraintFactory"), ("gte", "ConstraintFactory"), ("like", "ConstraintFactory")],
        cardinality: &[("constraint", "1..1")],
        methods: &[
        ],
        factory_methods: &["andX", "orX", "fieldIsset", "fullTextSearch", "same", "descendant", "child", "not", "eq", "neq", "lt", "lte", "gt", "gte", "like"],
    },
    Node {
        name: "WhereAnd",
        node_type: "where",
        doc: "Factory node for appending additional \"wheres\" with an AND.",
        parent: Some("Where"),
        inherited: &[("andX", "ConstraintFactory"), ("orX", "ConstraintFactory"), ("fieldIsset", "ConstraintFactory"), ("fullTextSearch", "ConstraintFactory"), ("same", "ConstraintFactory"), ("descendant", "ConstraintFactory"), ("child", "ConstraintFactory"), ("not", "ConstraintFactory"), ("eq", "ConstraintFactory"), ("neq", "ConstraintFactory"), ("lt", "ConstraintFactory"), ("lte", "ConstraintFactory"), ("gt", "ConstraintFactory"), ("gte", "ConstraintFactory"), ("like", "ConstraintFactory")],
        cardinality: &[("constraint", "1..1")],
        methods: &[
        ],
        factory_methods: &["andX", "orX", "fieldIsset", "fullTextSearch", "same", "descendant", "child", "not", "eq", "neq", "lt", "lte", "gt", "gte", "like"],
    },
    Node {
        name: "WhereOr",
        node_type: "where",
        doc: "Factory node for appending additional \"wheres\" with an OR.",
        parent: Some("Where"),
        inherited: &[("andX", "ConstraintFactory"), ("orX", "ConstraintFactory"), ("fieldIsset", "ConstraintFactory"), ("fullTextSearch", "ConstraintFactory"), ("same", "ConstraintFactory"), ("descendant", "ConstraintFactory"), ("child", "ConstraintFactory"), ("not", "ConstraintFactory"), ("eq", "ConstraintFactory"), ("neq", "ConstraintFactory"), ("lt", "ConstraintFactory"), ("lte", "ConstraintFactory"), ("gt", "ConstraintFactory"), ("gte", "ConstraintFactory"), ("like", "ConstraintFactory")],
        cardinality: &[("constraint", "1..1")],
        methods: &[
        ],
        factory_methods: &["andX", "orX", "fieldIsset", "fullTextSearch", "same", "descendant", "child", "not", "eq", "neq", "lt", "lte", "gt", "gte", "like"],
    },
];
