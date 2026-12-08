/**
 * ferric-oxide's content format (`ferric_content::parse`): kind blocks of
 * `new`/`patch`/`delete` definitions, or bare statements (`mod.cfg`).
 */
module.exports = grammar({
  name: 'ferric_content',

  extras: $ => [/\s/, $.comment],

  word: $ => $.identifier,

  rules: {
    document: $ => repeat(choice($.kind_block, $._statement)),

    // An empty `name { }` at the top is a kind block.
    kind_block: $ => seq(field('name', $.identifier), field('body', $.kind_body)),

    kind_body: $ => prec(1, seq('{', repeat(choice($.definition, $.deletion)), '}')),

    definition: $ => seq(
      field('keyword', choice('new', 'patch')),
      field('name', $.identifier),
      optional(seq(':', field('parent', $.identifier))),
      field('body', $.body),
    ),

    deletion: $ => seq('delete', field('name', $.identifier), ';'),

    body: $ => seq('{', repeat($._statement), '}'),

    _statement: $ => choice($.field, $.block),

    block: $ => seq(field('name', $.identifier), field('body', $.body)),

    // Edit keywords are keywords only right after `:`.
    field: $ => seq(
      field('name', $.identifier),
      ':',
      choice(
        field('value', $._value),
        seq(field('edit', $.edit), field('value', $.list)),
        field('edit', alias('delete', $.edit)),
      ),
      ';',
    ),

    edit: _ => choice('add', 'remove', 'try_remove'),

    _value: $ => choice($.string, $.number, $.boolean, $.list),

    list: $ => seq('[', repeat(seq($._value, ',')), optional($._value), ']'),

    string: $ => seq(
      '"',
      repeat(choice($.string_content, $.escape_sequence)),
      token.immediate('"'),
    ),

    string_content: _ => token.immediate(prec(1, /[^"\\\n]+/)),

    escape_sequence: _ => token.immediate(/\\[nt"\\]/),

    number: _ => /-?\d+(\.\d+)?([eE][+-]?\d+)?/,

    boolean: _ => choice('true', 'false'),

    identifier: _ => /[A-Za-z_][A-Za-z0-9_]*/,

    comment: _ => token(choice(
      seq('//', /[^\n]*/),
      seq('/*', /[^*]*\*+([^/*][^*]*\*+)*/, '/'),
    )),
  },
});
