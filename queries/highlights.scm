(comment) @comment

(string) @string
(escape_sequence) @string.escape
(number) @number
(boolean) @boolean

[
  "new"
  "patch"
  "delete"
] @keyword
(edit) @keyword

(kind_block name: (identifier) @module)
(definition name: (identifier) @type.definition)
(definition parent: (identifier) @type)
(deletion name: (identifier) @type)

(field name: (identifier) @attribute)
(block name: (identifier) @attribute)
