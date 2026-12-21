//! Game actions, triggered from touch buttons (planned).
//!
//! The SDK licence allows only actions that the player deliberately starts, for example with a
//! button press. Never call [`trigger`] from telemetry alone.

use sc_telemetry_client::{ClientError, Link};
use sc_telemetry_proto::v1::TriggerGameActionStatus;

/// Triggers one game action that the player pressed. `hold_ms` holds holdable actions.
pub async fn trigger(
    link: &Link,
    action: &str,
    hold_ms: Option<u32>,
) -> Result<TriggerGameActionStatus, ClientError> {
    sc_telemetry_client::trigger_game_action(link, action, hold_ms).await
}
