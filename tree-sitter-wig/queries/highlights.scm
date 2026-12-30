(identifier) @variable

(type_identifier) @type

(type_variable) @type.parameter

(signature
  name: (identifier) @function)

(equation
  name: (identifier) @function)

(equation
  parameters: (identifier) @variable.parameter)

(field_pattern
  (identifier) @variable.parameter)

(type_field
  name: (identifier) @property)

(application
  function: (identifier) @function.call)

(path
  module: (identifier) @module)

(path
  name: (identifier) @variable)

(application
  function: (path
    name: (identifier) @function.call))

(class_declaration
  name: (type_identifier) @type.definition)

(type_declaration
  name: (type_identifier) @type.definition)

(type_path
  module: (identifier) @module)

(class_path
  module: (identifier) @module)

(visibility) @keyword.modifier

(field
  name: (identifier) @property)

(field_access
  name: (identifier) @property)

(string) @string

(number) @number

(colour) @constant

(comment) @comment @spell

(block_comment) @comment @spell

[
  "let"
  "class"
  "type"
  "impl"
  "for"
  "where"
  "end"
] @keyword

[
  "if"
  "then"
  "else"
] @keyword.conditional

(boolean) @boolean

[
  "="
  ":"
  "->"
  "=>"
  "::"
  "|"
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "&&"
  "||"
  "!"
  "."
  "+"
  "-"
  "*"
  "/"
] @operator

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

"," @punctuation.delimiter
