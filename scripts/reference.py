#!/usr/bin/env python3
"""Make src/query/builder/reference.rs of tests/data/reference.json."""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def text(value):
    escaped = value.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
    return f'"{escaped}"'


def pairs(items):
    return "&[" + ", ".join("(" + ", ".join(text(v) for v in i) + ")" for i in items) + "]"


def main():
    data = json.loads((ROOT / "tests/data/reference.json").read_text(encoding="utf8"))
    nodes = {k: v for k, v in data["nodes"].items() if not v["isLeaf"]}
    out = [
        "//! The doc comments of the query builder's nodes, which",
        "//! `doctrine:phpcr:qb:dump-reference` prints. PHP reads them by reflection.",
        "//!",
        "//! Made by scripts/reference.py from tests/data/reference.json. Do not edit.",
        "//!",
        "//! Upstream: none",
        "",
        "/// A factory method.",
        "#[derive(Debug, Clone, Copy)]",
        '#[cfg_attr(not(feature = "console"), expect(dead_code, reason = "only the command reads all"))]',
        "pub(crate) struct Method {",
        "    pub(crate) name: &'static str,",
        "    pub(crate) doc: &'static str,",
        "    /// The class of the child that the method adds, and its type.",
        "    pub(crate) adds: (&'static str, &'static str),",
        "    pub(crate) returns: &'static str,",
        "    /// The name, the type and the text of each argument.",
        "    pub(crate) arguments: &'static [(&'static str, &'static str, &'static str)],",
        "}",
        "",
        "/// A node class that can have children.",
        "#[derive(Debug, Clone, Copy)]",
        '#[cfg_attr(not(feature = "console"), expect(dead_code, reason = "only the command reads all"))]',
        "pub(crate) struct Node {",
        "    pub(crate) name: &'static str,",
        "    pub(crate) node_type: &'static str,",
        "    pub(crate) doc: &'static str,",
        "    pub(crate) parent: Option<&'static str>,",
        "    /// The inherited factory methods, with the classes that declare them.",
        "    pub(crate) inherited: &'static [(&'static str, &'static str)],",
        "    /// The types of the children, with the numbers of each.",
        "    pub(crate) cardinality: &'static [(&'static str, &'static str)],",
        "    pub(crate) methods: &'static [Method],",
        "    /// `getFactoryMethods()`: also those of an abstract parent.",
        "    pub(crate) factory_methods: &'static [&'static str],",
        "}",
        "",
        "/// `getFactoryMethods()` of a class.",
        "pub(crate) fn factory_methods(class: &str) -> &'static [&'static str] {",
        "    NODES",
        "        .iter()",
        "        .find(|node| node.name == class)",
        "        .map_or(&[], |node| node.factory_methods)",
        "}",
        "",
        "/// The nodes, by name.",
        "#[rustfmt::skip]",
        "pub(crate) const NODES: &[Node] = &[",
    ]
    for name, node in nodes.items():
        methods = dict(node["fMeths"] or {})
        inherited = list(dict(node["inheritedMethods"] or {}).items())
        limits = [
            (kind, f"{low}..{high or '*'}") for kind, (low, high) in dict(node["cardMap"] or {}).items()
        ]
        parent = f"Some({text(node['parent'])})" if node["parent"] else "None"
        out += [
            "    Node {",
            f"        name: {text(name)},",
            f"        node_type: {text(node['nodeType'])},",
            f"        doc: {text(node['doc'])},",
            f"        parent: {parent},",
            f"        inherited: {pairs(inherited)},",
            f"        cardinality: {pairs(limits)},",
            "        methods: &[",
        ]
        for method, info in methods.items():
            arguments = [(k, v["type"], v["doc"]) for k, v in dict(info["args"] or {}).items()]
            out += [
                "            Method {",
                f"                name: {text(method)},",
                f"                doc: {text(info['doc'])},",
                f"                adds: ({text(info['fType'])}, {text(info['rNodeType'])}),",
                f"                returns: {text(info['rType'])},",
                f"                arguments: {pairs(arguments)},",
                "            },",
            ]
        factory = ", ".join(text(m) for m in data["factory_methods"][name])
        out += ["        ],", f"        factory_methods: &[{factory}],", "    },"]
    out += ["];", ""]
    target = ROOT / "src/query/builder/reference.rs"
    target.write_text("\n".join(out), encoding="utf8", newline="\n")


if __name__ == "__main__":
    main()
