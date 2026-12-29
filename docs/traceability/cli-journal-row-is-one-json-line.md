# cli-journal-row-is-one-json-line

**Promise.** `json_row` writes named text fields as one line of JSON, in the order handed in, with every value escaped so it reads back unchanged. It lives in the one module allowed to write JSON, so the command's journal does not carry a second JSON writer.

**Verifier.** `karma proof-filter json_row`

| Fixture | Fires | Spares |
|---|---|---|
| `json_row_is_one_line_that_reads_back` | a line break or quote in a value left unescaped | a plain value in the same row |
| `json_row_keeps_the_order_given` | fields written in another order | a row of one field |

**Red.** Stamped against a stand-in that answered the first value alone: `test result: FAILED. 0 passed; 2 failed` (exec-1798553892515-86330-129).

**Mutations.** `data/mutations/cli-journal-row-is-one-json-line.json`: the escaped line break turned back into a real one; the fields reversed.

**Bound.** A row holds text values only: no numbers, lists or nesting. A field named twice keeps its last value. The step was added to the plan because the journal step would otherwise have written JSON outside the module that owns it.
