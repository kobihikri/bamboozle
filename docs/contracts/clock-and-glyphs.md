# Contract: the clock and the glyphs

**Facades.** Two small ports. `bamboozle_run::Clock` is the only source of
time, so a test can hold a record's duration. `bamboozle_run::Glyphs` is the
only source of marks, so no screen writes one itself.

- **CLK-1** (run-records-every-call) `now` answers microseconds that never go backwards; the system strategy reads a monotonic clock.
- **CLK-2** (run-records-every-call) Nothing else in the run reads the time: with a clock that steps by a known amount, every record's duration is that amount.
- **GLY-1** (screen-needs-no-colour, a-box-can-be-partly-ticked) Each of the fourteen marks has one Unicode form of width one and one ASCII form.
- **GLY-2** (screen-needs-no-colour) The ASCII set is chosen when `BAMBOOZLE_ASCII` is set or the terminal is `dumb` or `linux`; otherwise the Unicode set.
