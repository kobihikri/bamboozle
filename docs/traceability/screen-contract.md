# The screen holds its contract

The suite is `crates/bamboozle-tui/tests/screen_contract.rs`. It reaches the
screen through `bamboozle_tui::draw` alone, onto a frame kept in memory.

| Step | Clauses | Tests | Red | Mutations |
|---|---|---|---|---|
| `screen-asks-one-question` | SCR-1, SCR-2 | `every_state_shows_the_wordmark_its_step_and_one_sentence`, `no_state_shows_more_than_four_hints_or_a_second_rule` | `0 passed; 2 failed` while the screen drew one word | the sentence no longer bold; a second rule drawn: each test fails |
