//! Made from `oblio-shell.xml`, when this is built. There you can read what the words mean. It's the compositor's, so we always have the
//! same words.

#![allow(clippy::all, missing_docs, non_upper_case_globals, non_camel_case_types, unused)]

use smithay_client_toolkit::reexports::client as wayland_client;

pub mod __interfaces {
    use smithay_client_toolkit::reexports::client::{backend as wayland_backend, protocol::__interfaces::*};
    wayland_scanner::generate_interfaces!("../oblio-compositor/crates/oblio-compositor/src/shell/oblio-shell.xml");
}
use self::__interfaces::*;

// Only this tells cargo to build it again when a word changes.
const _: &str = include_str!("../../../oblio-compositor/crates/oblio-compositor/src/shell/oblio-shell.xml");

wayland_scanner::generate_client_code!("../oblio-compositor/crates/oblio-compositor/src/shell/oblio-shell.xml");
