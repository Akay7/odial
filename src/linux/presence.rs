//! Asks the login manager who is at the screen.

use std::time::Duration;

use anyhow::Context;
use nix::unistd::getuid;
use tokio::time::timeout;

use super::session::{self, ActiveUser};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Whether the user of this program is at the screen.
pub async fn connect() -> anyhow::Result<ActiveUser> {
    let user = getuid().as_raw();
    let presence = async {
        let login_manager = session::connect(session::system_bus()).await?;
        ActiveUser::new(&login_manager, user).await
    };
    timeout(CONNECT_TIMEOUT, presence)
        .await
        .context("the login manager does not answer")?
        .context("cannot ask the login manager who is at the screen")
}
