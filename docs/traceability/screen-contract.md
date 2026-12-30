# The screen holds its contract

The suite is `crates/bamboozle-tui/tests/screen_contract.rs`. It reaches the
screen through `bamboozle_tui::draw` alone, onto a frame kept in memory.

| Step | Clauses | Tests | Red | Mutations |
|---|---|---|---|---|
| `screen-asks-one-question` | SCR-1, SCR-2 | `every_state_shows_the_wordmark_its_step_and_one_sentence`, `no_state_shows_more_than_four_hints_or_a_second_rule` | `0 passed; 2 failed` while the screen drew one word | the sentence no longer bold; a second rule drawn: each test fails |
| `screen-looks-and-names-hosts` | SCR-3, SCR-4, SCR-5 | `looking_names_the_hosts_and_whose_files_they_are`, `a_long_call_shows_elapsed_time_and_a_short_one_only_its_sentence`, `a_fetch_shows_bytes_so_far_and_the_total_when_known` | `2 passed; 1 failed` while Looking drew nothing of its own | the sentence of whose files dropped; a short running call shown; a total invented when unknown: each test fails |
