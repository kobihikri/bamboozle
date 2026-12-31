//! The run contract suite: `docs/contracts/run.md`, held through `run` alone,
//! with one stand-in playing every port.

mod support;

#[path = "run_contract/asks.rs"]
mod asks;
#[path = "run_contract/edges.rs"]
mod edges;
#[path = "run_contract/gone.rs"]
mod gone;
#[path = "run_contract/records.rs"]
mod records;
#[path = "run_contract/result.rs"]
mod result;
#[path = "run_contract/retries.rs"]
mod retries;
#[path = "run_contract/states.rs"]
mod states;
#[path = "run_contract/waits.rs"]
mod waits;
#[path = "run_contract/writes.rs"]
mod writes;
