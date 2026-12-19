// SPDX-License-Identifier: GPL-3.0-or-later

mod observations;
pub use observations::{Inline, Kind, Parsed};

/// Buffer-local settings used by the upstream examples.
pub enum Setup {
    Default,
    /// Add the user entity `test`, with `test` as its expansion.
    UserEntity,
    /// Replace the built-in entities with a single entry for `foo`.
    CaptionEntity,
    /// Set the minimum inline task level to three or four stars.
    InlineTask3,
    InlineTask4,
    /// Expand `Org:` to `https://orgmode.org/`.
    Abbreviation,
    /// Keep the link type but translate its path to `127.0.0.1`.
    Translation,
    /// Discover radio targets before parsing links.
    Radio,
    /// As above, with `org-target-link-regexp-limit` set to 9.
    RadioLimit9,
}

#[track_caller]
pub fn parse(input: &str) -> Parsed {
    parse_with(input, Setup::Default)
}

#[track_caller]
pub fn parse_with(_input: &str, _setup: Setup) -> Parsed {
    todo!("connect org-parser-rs when the parser is implemented")
}

/// The binding pattern determines the exact number of expected nodes.
#[track_caller]
pub fn exactly<T, const N: usize>(nodes: &[T]) -> &[T; N] {
    nodes
        .try_into()
        .unwrap_or_else(|_| panic!("expected {N} nodes, found {}", nodes.len()))
}
