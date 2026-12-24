// SPDX-FileCopyrightText: GARDENA GmbH
//
// SPDX-License-Identifier: GPL-3.0-or-later

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    fwrolloutd::run().await
}