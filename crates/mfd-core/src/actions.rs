//! Game actions, triggered from touch buttons (planned).
//!
//! The SDK licence allows only actions that the player deliberately starts, for example with a
//! button press. Never call [`trigger`] from telemetry alone.

use sc_telemetry_client::{ClientError, Link, Passphrase};
use sc_telemetry_proto::v1::{TriggerGameActionStatus, TriggerableAction};

/// Connects to the game and asks which actions it lets clients trigger. Triggers nothing.
pub async fn list(
    addr: &str,
    passphrase: Option<&Passphrase>,
) -> Result<Vec<TriggerableAction>, ClientError> {
    let link = sc_telemetry_client::connect(addr, passphrase).await?;
    sc_telemetry_client::list_triggerable_actions(&link).await
}

/// Triggers one game action that the player pressed. `hold_ms` holds holdable actions.
pub async fn trigger(
    link: &Link,
    action: &str,
    hold_ms: Option<u32>,
) -> Result<TriggerGameActionStatus, ClientError> {
    sc_telemetry_client::trigger_game_action(link, action, hold_ms).await
}
