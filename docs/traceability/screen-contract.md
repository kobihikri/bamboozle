# The screen holds its contract

The suite is `crates/bamboozle-tui/tests/screen_contract.rs`. It reaches the
screen through `bamboozle_tui::draw` alone, onto a frame kept in memory.

| Step | Clauses | Tests | Red | Mutations |
|---|---|---|---|---|
| `screen-asks-one-question` | SCR-1, SCR-2 | `every_state_shows_the_wordmark_its_step_and_one_sentence`, `no_state_shows_more_than_four_hints_or_a_second_rule` | `0 passed; 2 failed` while the screen drew one word | the sentence no longer bold; a second rule drawn: each test fails |
| `screen-looks-and-names-hosts` | SCR-3, SCR-4, SCR-5 | `looking_names_the_hosts_and_whose_files_they_are`, `a_long_call_shows_elapsed_time_and_a_short_one_only_its_sentence`, `a_fetch_shows_bytes_so_far_and_the_total_when_known` | `2 passed; 1 failed` while Looking drew nothing of its own | the sentence of whose files dropped; a short running call shown; a total invented when unknown: each test fails |
| `screen-chooses` | SCR-6, SCR-7, SCR-8, SCR-9 | `choosing_groups_filaments_under_families_with_counts`, `choosing_shows_ticks_and_nozzle_sizes_with_the_usual_one_on`, `choosing_narrows_the_list_as_the_person_types`, `choosing_keeps_the_cursor_in_view_and_counts_what_will_change` | `5 passed; 1 failed` while Choosing drew no list | a closed family left open; the usual nozzle size changed; every row kept while finding; the list never scrolled: each test fails |
| `screen-reviews` | SCR-10, SCR-11 | `reviewing_lists_each_change_and_the_folder`, `only_reviewing_offers_the_key_that_writes`, `an_empty_plan_says_nothing_will_change` | `9 passed; 1 failed` while Reviewing drew no plan | the promise that nothing else is touched dropped; the checking-again line dropped; an empty plan offered the key that writes: each test fails |
