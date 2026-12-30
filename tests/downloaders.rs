#[path = "downloaders/common.rs"]
mod common;
#[cfg(unix)]
#[path = "downloaders/execution.rs"]
mod execution;
#[path = "downloaders/registration.rs"]
mod registration;
#[path = "downloaders/routing.rs"]
mod routing;

#[cfg(unix)]
#[path = "downloaders/failures.rs"]
mod failures;
