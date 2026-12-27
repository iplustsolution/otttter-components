use super::scan::{Quote, Tongue, AT, CASELESS, COLON, DOLLAR, HASH, KEYS, PREFIX, RAW, RUST as OXIDE, SCRIPT as JS, TAGS, TAIL};

const fn quote(open: &'static str, hole: &'static str) -> Quote {
    Quote { open, close: open, escape: true, lines: false, hole }
}

const fn long(open: &'static str, close: &'static str, escape: bool, hole: &'static str) -> Quote {
    Quote { open, close, escape, lines: true, hole }
}

const DOUBLE: Quote = quote("\"", "");
const SINGLE: Quote = quote("'", "");
const PLAIN: Tongue = Tongue { line: &["//"], block: Some(("/*", "*/")), nested: false, quotes: &[DOUBLE, SINGLE], words: &[], types: &[], fixed: &["false", "null", "true"], ways: 0 };

pub static RUST: Tongue = Tongue {
    nested: true,
    quotes: &[long("\"", "\"", true, "")],
    words: &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait",
        "type", "union", "unsafe", "use", "where", "while", "yield",
    ],
    types: &["bool", "char", "f32", "f64", "i128", "i16", "i32", "i64", "i8", "isize", "str", "u128", "u16", "u32", "u64", "u8", "usize"],
    fixed: &["false", "true"],
    ways: OXIDE | RAW | KEYS,
    ..PLAIN
};

const SCRIPT_WORDS: &[&str] = &[
    "as", "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do", "else", "export", "extends", "finally", "for", "from", "function", "get", "if", "import", "in", "instanceof", "let", "new", "of",
    "return", "set", "static", "super", "switch", "this", "throw", "try", "typeof", "var", "void", "while", "with", "yield",
];
const SCRIPT_QUOTES: &[Quote] = &[DOUBLE, SINGLE, long("`", "`", true, "${")];
const SCRIPT_FIXED: &[&str] = &["Infinity", "NaN", "false", "null", "true", "undefined"];

pub static SCRIPT: Tongue = Tongue { quotes: SCRIPT_QUOTES, words: SCRIPT_WORDS, fixed: SCRIPT_FIXED, ways: JS | TAGS | AT | KEYS, ..PLAIN };

const TYPED_WORDS: &[&str] = &[
    "abstract", "as", "asserts", "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "declare", "default", "delete", "do", "else", "enum", "export", "extends", "finally", "for", "from", "function", "get", "if", "implements",
    "import", "in", "infer", "instanceof", "interface", "is", "keyof", "let", "namespace", "new", "of", "override", "private", "protected", "public", "readonly", "return", "satisfies", "set", "static", "super", "switch", "this", "throw", "try", "type",
    "typeof", "var", "void", "while", "with", "yield",
];
const TYPED_TYPES: &[&str] = &["any", "bigint", "boolean", "never", "number", "object", "string", "symbol", "unknown"];

pub static TYPED: Tongue = Tongue { words: TYPED_WORDS, types: TYPED_TYPES, quotes: SCRIPT_QUOTES, fixed: SCRIPT_FIXED, ways: JS | AT | KEYS, ..PLAIN };
pub static TYPED_TAGS: Tongue = Tongue { words: TYPED_WORDS, types: TYPED_TYPES, quotes: SCRIPT_QUOTES, fixed: SCRIPT_FIXED, ways: JS | TAGS | AT | KEYS, ..PLAIN };

pub static PYTHON: Tongue = Tongue {
    line: &["#"],
    block: None,
    quotes: &[long("\"\"\"", "\"\"\"", true, ""), long("'''", "'''", true, ""), DOUBLE, SINGLE],
    words: &[
        "and", "as", "assert", "async", "await", "break", "case", "class", "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "match", "nonlocal", "not", "or", "pass", "raise", "return",
        "self", "try", "while", "with", "yield",
    ],
    types: &["bool", "bytes", "dict", "float", "int", "list", "object", "set", "str", "tuple", "type"],
    fixed: &["False", "None", "True"],
    ways: AT | PREFIX | KEYS,
    ..PLAIN
};

pub static GO: Tongue = Tongue {
    quotes: &[DOUBLE, SINGLE, long("`", "`", false, "")],
    words: &["break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough", "for", "func", "go", "goto", "if", "import", "interface", "map", "package", "range", "return", "select", "struct", "switch", "type", "var"],
    types: &[
        "any", "bool", "byte", "complex128", "complex64", "error", "float32", "float64", "int", "int16", "int32", "int64", "int8", "rune", "string", "uint", "uint16", "uint32", "uint64", "uint8", "uintptr",
    ],
    fixed: &["false", "iota", "nil", "true"],
    ways: KEYS,
    ..PLAIN
};

pub static JAVA: Tongue = Tongue {
    quotes: &[long("\"\"\"", "\"\"\"", true, ""), DOUBLE, SINGLE],
    words: &[
        "abstract", "assert", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "enum", "extends", "final", "finally", "for", "goto", "if", "implements", "import", "instanceof", "interface", "native", "new", "package", "permits",
        "private", "protected", "public", "record", "return", "sealed", "static", "strictfp", "super", "switch", "synchronized", "this", "throw", "throws", "transient", "try", "var", "volatile", "while", "yield",
    ],
    types: &["boolean", "byte", "char", "double", "float", "int", "long", "short", "void"],
    ways: AT,
    ..PLAIN
};

pub static KOTLIN: Tongue = Tongue {
    nested: true,
    quotes: &[long("\"\"\"", "\"\"\"", false, "${"), quote("\"", "${"), SINGLE],
    words: &[
        "abstract", "actual", "annotation", "as", "break", "by", "catch", "class", "companion", "const", "constructor", "continue", "crossinline", "data", "do", "else", "enum", "expect", "final", "finally", "for", "fun", "get", "if", "import", "in", "infix",
        "init", "inline", "inner", "interface", "internal", "is", "lateinit", "noinline", "object", "open", "operator", "out", "override", "package", "private", "protected", "public", "reified", "return", "sealed", "set", "super", "suspend", "this", "throw", "try",
        "typealias", "val", "var", "vararg", "when", "where", "while",
    ],
    ways: AT,
    ..PLAIN
};

pub static SWIFT: Tongue = Tongue {
    nested: true,
    quotes: &[long("\"\"\"", "\"\"\"", true, "\\("), quote("\"", "\\(")],
    words: &[
        "actor", "any", "as", "associatedtype", "async", "await", "break", "case", "catch", "class", "continue", "default", "defer", "deinit", "do", "else", "enum", "extension", "fallthrough", "fileprivate", "final", "for", "func", "guard", "if", "import", "in",
        "init", "inout", "internal", "is", "lazy", "let", "mutating", "nonisolated", "open", "operator", "override", "private", "protocol", "public", "repeat", "required", "rethrows", "return", "self", "some", "static", "struct", "subscript", "super", "switch",
        "throw", "throws", "try", "typealias", "unowned", "var", "weak", "where", "while",
    ],
    fixed: &["false", "nil", "true"],
    ways: AT | HASH | KEYS,
    ..PLAIN
};

const C_TYPES: &[&str] = &[
    "bool", "char", "double", "float", "int", "int16_t", "int32_t", "int64_t", "int8_t", "long", "short", "signed", "size_t", "ssize_t", "uint16_t", "uint32_t", "uint64_t", "uint8_t", "unsigned", "void", "wchar_t",
];

pub static C: Tongue = Tongue {
    words: &[
        "auto", "break", "case", "const", "continue", "default", "do", "else", "enum", "extern", "for", "goto", "if", "inline", "register", "restrict", "return", "sizeof", "static", "struct", "switch", "typedef", "union", "volatile", "while",
    ],
    types: C_TYPES,
    fixed: &["NULL", "false", "nullptr", "true"],
    ways: HASH,
    ..PLAIN
};

pub static CPP: Tongue = Tongue {
    words: &[
        "alignas", "alignof", "auto", "break", "case", "catch", "class", "co_await", "co_return", "co_yield", "concept", "const", "const_cast", "consteval", "constexpr", "constinit", "continue", "decltype", "default", "delete", "do", "dynamic_cast", "else",
        "enum", "explicit", "export", "extern", "final", "for", "friend", "goto", "if", "inline", "mutable", "namespace", "new", "noexcept", "operator", "override", "private", "protected", "public", "reinterpret_cast", "requires", "return", "sizeof", "static",
        "static_assert", "static_cast", "struct", "switch", "template", "this", "thread_local", "throw", "try", "typedef", "typeid", "typename", "union", "using", "virtual", "volatile", "while",
    ],
    types: C_TYPES,
    fixed: &["NULL", "false", "nullptr", "true"],
    ways: HASH | RAW,
    ..PLAIN
};

pub static SHARP: Tongue = Tongue {
    quotes: &[long("\"\"\"", "\"\"\"", false, ""), long("$@\"", "\"", false, "{"), quote_dollar(), long("@\"", "\"", false, ""), DOUBLE, SINGLE],
    words: &[
        "abstract", "as", "async", "await", "base", "break", "case", "catch", "checked", "class", "const", "continue", "default", "delegate", "do", "else", "enum", "event", "explicit", "extern", "finally", "fixed", "for", "foreach", "get", "goto", "if",
        "implicit", "in", "init", "interface", "internal", "is", "lock", "nameof", "namespace", "new", "operator", "out", "override", "params", "partial", "private", "protected", "public", "readonly", "record", "ref", "required", "return", "sealed", "set",
        "sizeof", "static", "struct", "switch", "this", "throw", "try", "typeof", "unchecked", "unsafe", "using", "var", "virtual", "volatile", "when", "where", "while", "with", "yield",
    ],
    types: &["bool", "byte", "char", "decimal", "double", "dynamic", "float", "int", "long", "nint", "object", "sbyte", "short", "string", "uint", "ulong", "ushort", "void"],
    ways: HASH,
    ..PLAIN
};

const fn quote_dollar() -> Quote {
    Quote { open: "$\"", close: "\"", escape: true, lines: false, hole: "{" }
}

pub static PHP: Tongue = Tongue {
    line: &["//", "#"],
    quotes: &[long("\"", "\"", true, "{$"), long("'", "'", true, "")],
    words: &[
        "abstract", "and", "array", "as", "break", "callable", "case", "catch", "class", "clone", "const", "continue", "declare", "default", "do", "echo", "else", "elseif", "empty", "endif", "enum", "extends", "final", "finally", "fn", "for", "foreach",
        "function", "global", "if", "implements", "include", "instanceof", "interface", "isset", "match", "namespace", "new", "or", "print", "private", "protected", "public", "readonly", "require", "require_once", "return", "static", "switch", "throw", "trait", "try",
        "unset", "use", "var", "while", "yield",
    ],
    types: &["bool", "float", "int", "iterable", "mixed", "never", "object", "self", "string", "void"],
    ways: DOLLAR,
    ..PLAIN
};

pub static RUBY: Tongue = Tongue {
    line: &["#"],
    block: Some(("=begin", "=end")),
    quotes: &[long("\"", "\"", true, "#{"), long("'", "'", true, ""), quote("`", "#{")],
    words: &[
        "alias", "and", "attr_accessor", "attr_reader", "attr_writer", "begin", "break", "case", "class", "def", "do", "else", "elsif", "end", "ensure", "extend", "for", "if", "in", "include", "loop", "module", "next", "not", "or", "private", "protected",
        "raise", "redo", "require", "require_relative", "rescue", "retry", "return", "self", "super", "then", "undef", "unless", "until", "when", "while", "yield",
    ],
    fixed: &["false", "nil", "true"],
    ways: COLON | TAIL | AT | JS,
    ..PLAIN
};

pub static ELIXIR: Tongue = Tongue {
    line: &["#"],
    block: None,
    quotes: &[long("\"\"\"", "\"\"\"", true, "#{"), long("\"", "\"", true, "#{"), SINGLE],
    words: &[
        "after", "alias", "and", "case", "catch", "cond", "def", "defdelegate", "defguard", "defimpl", "defmacro", "defmodule", "defp", "defprotocol", "defstruct", "do", "else", "end", "fn", "for", "if", "import", "in", "not", "or", "quote", "raise", "receive",
        "require", "rescue", "try", "unless", "unquote", "use", "when", "with",
    ],
    fixed: &["false", "nil", "true"],
    ways: COLON | TAIL | AT,
    ..PLAIN
};

pub static SQL: Tongue = Tongue {
    line: &["--"],
    nested: true,
    quotes: &[long("'", "'", false, ""), DOUBLE, quote("`", "")],
    words: &[
        "add", "all", "alter", "analyze", "and", "as", "asc", "begin", "between", "by", "cascade", "case", "check", "column", "commit", "conflict", "constraint", "create", "cross", "database", "declare", "default", "delete", "desc", "distinct", "do", "drop", "else",
        "end", "except", "exists", "explain", "extension", "fetch", "filter", "first", "following", "for", "foreign", "from", "full", "function", "grant", "group", "having", "if", "ilike", "in", "index", "inner", "insert", "intersect", "into", "is", "join", "key",
        "last", "lateral", "left", "like", "limit", "materialized", "not", "nothing", "nulls", "offset", "on", "only", "or", "order", "outer", "over", "partition", "policy", "preceding", "primary", "procedure", "recursive", "references", "rename", "replace", "returning",
        "returns", "revoke", "right", "rollback", "row", "rows", "schema", "select", "set", "table", "temporary", "then", "to", "transaction", "trigger", "truncate", "unbounded", "union", "unique", "update", "using", "values", "view", "when", "where", "window", "with",
    ],
    types: &[
        "bigint", "bigserial", "blob", "boolean", "bytea", "char", "date", "decimal", "double", "float", "inet", "int", "integer", "interval", "json", "jsonb", "numeric", "real", "serial", "smallint", "text", "time", "timestamp", "timestamptz", "uuid", "varchar",
    ],
    ways: CASELESS,
    ..PLAIN
};

pub static GRAPH: Tongue = Tongue {
    line: &["#"],
    block: None,
    quotes: &[long("\"\"\"", "\"\"\"", true, ""), DOUBLE],
    words: &["directive", "enum", "extend", "fragment", "implements", "input", "interface", "mutation", "on", "query", "scalar", "schema", "subscription", "type", "union"],
    types: &["Boolean", "Float", "ID", "Int", "String"],
    ways: DOLLAR | AT | KEYS,
    ..PLAIN
};

pub static DART: Tongue = Tongue {
    quotes: &[long("'''", "'''", true, "${"), long("\"\"\"", "\"\"\"", true, "${"), quote("\"", "${"), quote("'", "${")],
    words: &[
        "abstract", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "enum", "export", "extends", "extension", "external", "factory", "final", "finally", "for", "get", "if", "implements", "import", "in",
        "is", "late", "library", "mixin", "new", "on", "operator", "part", "required", "rethrow", "return", "sealed", "set", "static", "super", "switch", "sync", "this", "throw", "try", "typedef", "var", "while", "with", "yield",
    ],
    types: &["bool", "double", "dynamic", "int", "num", "void"],
    ways: AT | KEYS,
    ..PLAIN
};

pub static SCALA: Tongue = Tongue {
    nested: true,
    quotes: &[long("\"\"\"", "\"\"\"", false, "${"), quote("\"", "${"), SINGLE],
    words: &[
        "abstract", "case", "catch", "class", "def", "do", "else", "enum", "export", "extends", "final", "finally", "for", "given", "if", "implicit", "import", "lazy", "match", "new", "object", "override", "package", "private", "protected", "return", "sealed", "super",
        "then", "this", "throw", "trait", "try", "type", "using", "val", "var", "while", "with", "yield",
    ],
    ways: AT,
    ..PLAIN
};

pub static ZIG: Tongue = Tongue {
    block: None,
    words: &[
        "align", "and", "anytype", "asm", "async", "await", "break", "catch", "comptime", "const", "continue", "defer", "else", "enum", "errdefer", "error", "export", "extern", "fn", "for", "if", "inline", "noalias", "nosuspend", "or", "orelse", "packed", "pub",
        "resume", "return", "struct", "suspend", "switch", "test", "threadlocal", "try", "union", "unreachable", "usingnamespace", "var", "volatile", "while",
    ],
    types: &["anyerror", "bool", "comptime_int", "f32", "f64", "i32", "i64", "i8", "isize", "noreturn", "type", "u16", "u32", "u64", "u8", "usize", "void"],
    fixed: &["false", "null", "true", "undefined"],
    ways: AT,
    ..PLAIN
};

pub static LUA: Tongue = Tongue {
    line: &["--"],
    block: Some(("--[[", "]]")),
    quotes: &[DOUBLE, SINGLE, long("[[", "]]", false, "")],
    words: &["and", "break", "do", "else", "elseif", "end", "for", "function", "goto", "if", "in", "local", "not", "or", "repeat", "return", "self", "then", "until", "while"],
    fixed: &["false", "nil", "true"],
    ..PLAIN
};

pub static PROTO: Tongue = Tongue {
    words: &["enum", "extend", "import", "map", "message", "oneof", "option", "optional", "package", "public", "repeated", "required", "reserved", "returns", "rpc", "service", "stream", "syntax"],
    types: &["bool", "bytes", "double", "fixed32", "fixed64", "float", "int32", "int64", "sint32", "sint64", "string", "uint32", "uint64"],
    fixed: &["false", "true"],
    ..PLAIN
};

pub static SOLID: Tongue = Tongue {
    words: &[
        "abstract", "as", "assembly", "break", "calldata", "constant", "constructor", "continue", "contract", "delete", "do", "else", "emit", "enum", "error", "event", "external", "fallback", "for", "function", "if", "immutable", "import", "indexed", "interface",
        "internal", "is", "library", "mapping", "memory", "modifier", "new", "override", "payable", "pragma", "private", "public", "pure", "receive", "require", "return", "returns", "revert", "storage", "struct", "this", "try", "unchecked", "using", "view", "virtual",
        "while",
    ],
    types: &["address", "bool", "bytes", "bytes32", "int", "int256", "string", "uint", "uint256", "uint8"],
    fixed: &["false", "true"],
    ..PLAIN
};

pub static CLOUD: Tongue = Tongue {
    line: &["#", "//"],
    quotes: &[quote("\"", "${")],
    words: &["data", "for", "for_each", "if", "in", "locals", "module", "output", "provider", "resource", "terraform", "variable"],
    types: &["any", "bool", "list", "map", "number", "object", "set", "string"],
    ..PLAIN
};

pub fn every() -> [&'static Tongue; 24] {
    [
        &RUST, &SCRIPT, &TYPED, &TYPED_TAGS, &PYTHON, &GO, &JAVA, &KOTLIN, &SWIFT, &C, &CPP, &SHARP, &PHP, &RUBY, &ELIXIR, &SQL, &GRAPH, &DART, &SCALA, &ZIG, &LUA, &PROTO, &SOLID, &CLOUD,
    ]
}
