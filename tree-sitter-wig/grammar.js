/// <reference types="tree-sitter-cli/dsl" />

const comma = (rule) => seq(rule, repeat(seq(",", rule)), optional(","));

module.exports = grammar({
  name: "wig",

  extras: ($) => [/\s/, $.comment, $.block_comment],

  word: ($) => $.identifier,

  conflicts: ($) => [
    [$._operand, $.application],
    [$.application],
    [$._class_name, $._type],
  ],

  rules: {
    source_file: ($) => repeat($._declaration),

    _declaration: ($) =>
      choice(
        $.signature,
        $.equation,
        $.type_declaration,
        $.class_declaration,
        $.impl_declaration,
      ),

    signature: ($) =>
      seq(
        field("name", $.identifier),
        ":",
        optional(field("context", $.context)),
        field("type", $._type),
      ),

    type_declaration: ($) =>
      seq(
        optional($.visibility),
        "type",
        field("name", $.type_identifier),
        "=",
        field("type", $._type),
      ),

    class_declaration: ($) =>
      seq(
        optional($.visibility),
        "class",
        field("name", $.type_identifier),
        field("var", $.type_variable),
        "where",
        repeat(choice($.signature, $.equation)),
        "end",
      ),

    impl_declaration: ($) =>
      seq(
        "impl",
        optional(field("context", $.context)),
        field("class", $._class_name),
        "for",
        field("type", $._type),
        "where",
        repeat($.equation),
        "end",
      ),

    context: ($) =>
      seq(choice($.constraint, seq("(", comma($.constraint), ")")), "=>"),

    constraint: ($) =>
      seq(field("class", $._class_name), field("var", $.type_variable)),

    _class_name: ($) => choice($.type_identifier, $.class_path),

    class_path: ($) =>
      seq(
        field("module", $.identifier),
        repeat(seq("::", field("module", $.identifier))),
        "::",
        field("name", $.type_identifier),
      ),

    equation: ($) =>
      seq(
        optional($.visibility),
        "let",
        field("name", $.identifier),
        field("parameters", repeat($._pattern)),
        "=",
        field("body", $._expression),
      ),

    visibility: ($) => "pub",

    _pattern: ($) => choice($.identifier, $.field_pattern),

    field_pattern: ($) => seq("{", comma($.identifier), "}"),

    _type: ($) =>
      choice(
        $.type_identifier,
        alias($.class_path, $.type_path),
        $.type_variable,
        $.function_type,
        $.list_type,
        $.record_type,
        $.parenthesized_type,
      ),

    function_type: ($) => prec.right(seq($._type, "->", $._type)),

    list_type: ($) => seq("[", $._type, "]"),

    record_type: ($) =>
      seq(
        "{",
        optional(comma($.type_field)),
        optional(seq("|", field("rest", $.type_variable))),
        "}",
      ),

    type_variable: ($) => $.identifier,

    parenthesized_type: ($) => seq("(", $._type, ")"),

    type_field: ($) =>
      seq(
        field("name", $.identifier),
        ":",
        field("type", $._type),
        optional(seq("=", field("default", $._expression))),
      ),

    _expression: ($) =>
      choice($._operand, $.binary_expression, $.if_expression),

    if_expression: ($) =>
      prec.right(
        seq(
          "if",
          field("condition", $._expression),
          "then",
          field("then", $._expression),
          "else",
          field("else", $._expression),
        ),
      ),

    _operand: ($) => choice($._atom, $.application, $.unary_expression),

    binary_expression: ($) =>
      choice(
        prec.left(1, seq($._expression, "||", $._expression)),
        prec.left(2, seq($._expression, "&&", $._expression)),
        prec.left(
          3,
          seq(
            $._expression,
            choice("==", "!=", "<", "<=", ">", ">="),
            $._expression,
          ),
        ),
        prec.left(4, seq($._expression, choice("+", "-"), $._expression)),
        prec.left(5, seq($._expression, choice("*", "/"), $._expression)),
      ),

    unary_expression: ($) => prec(6, seq(choice("-", "!"), $._operand)),

    application: ($) =>
      seq(field("function", $._atom), repeat1($._atom)),

    _atom: ($) =>
      choice(
        $.field_access,
        $.path,
        $.identifier,
        $.number,
        $.boolean,
        $.string,
        $.colour,
        $.record,
        $.list,
        $.parenthesized,
      ),

    field_access: ($) =>
      prec.left(seq(field("record", $._atom), ".", field("name", $.identifier))),

    path: ($) =>
      seq(
        field("module", $.identifier),
        repeat(seq("::", field("module", $.identifier))),
        "::",
        field("name", $.identifier),
      ),

    record: ($) => seq("{", optional(comma($.field)), "}"),

    field: ($) =>
      seq(
        field("name", $.identifier),
        optional(seq("=", field("value", $._expression))),
      ),

    list: ($) => seq("[", optional(comma($._expression)), "]"),

    parenthesized: ($) => seq("(", $._expression, ")"),

    identifier: ($) => /[a-z_][A-Za-z0-9_]*/,

    type_identifier: ($) => /[A-Z][A-Za-z0-9_]*/,

    number: ($) => /\d+(\.\d+)?/,

    boolean: ($) => choice("true", "false"),

    string: ($) => seq('"', repeat(choice(/[^"\\]+/, /\\./)), '"'),

    colour: ($) => /#([0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3})/,

    comment: ($) => token(seq("--", /.*/)),

    block_comment: ($) =>
      token(
        prec(
          1,
          seq(
            "--[[",
            repeat(choice(/[^\]]/, /\][^\]]/, /\]\][^-]/, /\]\]-[^-]/)),
            "]]--",
          ),
        ),
      ),
  },
});
