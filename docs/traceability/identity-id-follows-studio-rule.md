# identity-id-follows-studio-rule

**Promise.** A custom filament's id is `P` and the first seven hex digits of the MD5 of its name, with `@<user id>` joined to the name when a user is logged in; an id already taken is retried with `#<attempt>` appended to the hashed text.

**Verifier.** `karma proof-filter identity_id`

| Fixture | Fires | Spares |
|---|---|---|
| `identity_id_matches_known_vectors` | an id that is not the MD5 prefix of the name, or of the name joined to the user id | `Polymaker HT-PLA Pro` alone and for user `3141592653`, against digests the system's `md5` tool computed |
| `identity_id_salts_a_collision` | a taken id handed out again | the first id taken, the second attempt's id expected |

**Red.** Stamped with an empty id: `test result: FAILED. 0 passed; 2 failed` (exec-1798551490136-86330-80).

**Mutations.** `data/mutations/identity-id-follows-studio-rule.json`: the `@` dropped between name and user id; a taken id accepted.

**Bound.** The expected ids come from the MD5 of the texts the design says Studio hashes, not from an id Studio generated in this session; the design records one such confirmation, and the live phase is where it is seen again. Where the attempt is appended when a user id is present — after the user id, as here — and that attempts count from 1 are this step's reading of the design's one line, unverified against Studio's source. Which name is hashed is the caller's choice: the next step passes the filament name, not the preset name. The step was taken ahead of the comparison against Studio's resolution, which it does not read.
