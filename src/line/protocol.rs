//! Made from `oblio-shell.xml`, when this is built. There you can read what the words mean.

#![allow(clippy::all, missing_docs, non_upper_case_globals, non_camel_case_types, unused)]

use smithay_client_toolkit::reexports::client as wayland_client;

pub mod __interfaces {
    use smithay_client_toolkit::reexports::client::{backend as wayland_backend, protocol::__interfaces::*};
    wayland_scanner::generate_interfaces!("src/line/oblio-shell.xml");
}
use self::__interfaces::*;

wayland_scanner::generate_client_code!("src/line/oblio-shell.xml");
