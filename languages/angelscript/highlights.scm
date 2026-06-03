(comment) @comment

[
  (string_literal)
  (raw_string_literal)
  (char_literal)
] @string

(number_literal) @number

[
  (true)
  (false)
] @constant.builtin

(preproc_directive) @keyword
(preproc_call) @keyword
(preproc_include) @keyword
(preproc_def) @keyword
(preproc_function_def) @keyword
(preproc_if) @keyword
(preproc_ifdef) @keyword
(preproc_elif) @keyword
(preproc_elifdef) @keyword
(preproc_else) @keyword

[
  "break"
  "case"
  "continue"
  "default"
  "do"
  "else"
  "for"
  "if"
  "return"
  "switch"
  "while"
] @keyword.control

[
  "class"
  "enum"
  "namespace"
  "struct"
  "using"
] @keyword

[
  "const"
  "explicit"
  "extern"
  "friend"
  "inline"
  "mutable"
  "operator"
  "private"
  "protected"
  "public"
  "static"
  "template"
  "virtual"
] @keyword

[
  (primitive_type)
  (auto)
] @type.builtin

(type_identifier) @type
(template_type) @type
(namespace_identifier) @namespace
(field_identifier) @property

(call_expression
  function: (identifier) @function)

(call_expression
  function: (field_expression
    field: (field_identifier) @function.method))

(function_declarator
  declarator: (identifier) @function)

(function_declarator
  declarator: (field_identifier) @function.method)

((identifier) @keyword
  (#any-of? @keyword
    "asset"
    "delegate"
    "event"
    "fallthrough"
    "import"
    "local"
    "mixin"
    "namespace"
    "property"))

((identifier) @attribute
  (#any-of? @attribute
    "UCLASS"
    "UENUM"
    "UFUNCTION"
    "UMETA"
    "UPROPERTY"
    "USTRUCT"))

((identifier) @constant.builtin
  (#any-of? @constant.builtin
    "Cast"
    "NAME_None"
    "Super"
    "nullptr"))

((identifier) @type.builtin
  (#any-of? @type.builtin
    "bool"
    "double"
    "float"
    "float32"
    "float64"
    "int"
    "int8"
    "int16"
    "int32"
    "int64"
    "uint8"
    "uint16"
    "uint32"
    "uint64"
    "void"))
