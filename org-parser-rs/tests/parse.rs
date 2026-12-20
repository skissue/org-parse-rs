// SPDX-License-Identifier: MIT

mod cases;
pub mod support;

use support::{Config, Document};

fn inline_task_config() -> Config {
    Config {
        inline_task_min_level: Some(15),
        ..Config::default()
    }
}

fn parse_with_translation(source: &str) -> Document<'_> {
    Config {
        link_translation: Some(|kind, _| Some((kind.into(), "127.0.0.1".into()))),
        ..Config::default()
    }
    .parse(source)
}
