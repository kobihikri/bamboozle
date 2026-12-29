# install-refuses-a-running-studio

**Promise.** A write is not performed while Bambu Studio runs: it is refused naming Studio, unless a restart was asked for, in which case Studio is quit, the write is done, and Studio is reopened, in that order.

**Verifier.** `karma proof-filter install_running`

| Fixture | Fires | Spares |
|---|---|---|
| `install_running_is_refused` | anything done while the probe reports Studio running | a probe reporting no Studio, written to without a quit |
| `install_running_restart_orders_quit_write_open` | a write before the quit, or no reopen after it | a restart asked for while Studio runs |

**Red.** Stamped with the write always performed: `test result: FAILED. 0 passed; 2 failed` (exec-1798552813945-86330-110).

**Mutations.** `data/mutations/install-refuses-a-running-studio.json`: a restart assumed without being asked; Studio opened where it should be quit.

**Bound.** This step proves the rule against a stand-in for Studio, and nothing more: no code here yet finds, quits or opens the real program on any platform. That is three strategies behind the `StudioProcess` interface — macOS, Windows, Linux — and the plan has no step for them yet. Studio is reopened even when the write was refused, since it was running before; when both the write and the reopening fail, the write's refusal is the one reported. `quit` is taken to answer only once Studio has gone, which each platform's strategy will have to make true.
