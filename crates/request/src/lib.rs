// Copyright 2026 Pex project contributors.
// SPDX-License-Identifier: Apache-2.0

#![deny(clippy::all)]

use reqwest::IntoUrl;
use reqwest::blocking::Response;

pub fn get(url: impl IntoUrl) -> anyhow::Result<Response> {
    Ok(reqwest::blocking::get(url)?)
}
