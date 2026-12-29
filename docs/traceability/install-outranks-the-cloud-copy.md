# install-outranks-the-cloud-copy

**Promise.** The `.info` written when a preset replaces one that already stands keeps the owner and the cloud ids, reads `sync_info = update` when a cloud record stands, and carries a time later than the one it replaces even when the local clock is behind that time.

**Verifier.** `karma proof-filter install_outranks`

| Fixture | Fires | Spares |
|---|---|---|
| `install_outranks_later_than_existing` | the local clock's time written while the standing stamp is ahead of it | a stamp eight hours ahead of the clock; a clock already past the stamp |
| `install_outranks_keeps_setting_id` | the cloud setting id dropped, or an update marked where no cloud record stands | a synced `.info`; one that was never synced |

**Red.** Stamped with the standing `.info` handed back unchanged: `test result: FAILED. 1 passed; 1 failed` (exec-1798552706753-86330-107). The setting-id fixture passed at the red because an unchanged `.info` keeps its id; its mutation row is what shows it can fail.

**Mutations.** `data/mutations/install-outranks-the-cloud-copy.json`: the clock's time written whatever stands; the setting id read from the wrong row.

**Bound.** The rule answers the design's observation that a preset stamped with the local clock was reverted because the cloud's stamps ran about eight hours ahead; that one second past the standing stamp is enough for the cloud to yield is inferred from that observation and is first tested against the real cloud in the live phase. The function is not yet called by the installer: the step that wires the command reads the standing `.info` and hands this one in. A standing `.info` with no readable time is treated as time zero.
