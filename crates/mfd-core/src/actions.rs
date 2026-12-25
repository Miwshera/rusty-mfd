//! Game actions, triggered from touch controls.
//!
//! The SDK licence allows only actions that the player deliberately starts, for example with a
//! button press. Never call [`trigger`] from telemetry alone.
//!
//! Only the actions in [`ALLOWED`] can be triggered, whatever the game offers: nothing that
//! destroys, ejects or dumps (self-destruct, eject, emergency exit, jettison), and no device
//! settings (VR, head tracking, FOIP). The server enforces this, not just the UI.

use sc_telemetry_client::{ClientError, Link, Passphrase};
pub use sc_telemetry_proto::v1::{TriggerGameActionStatus, TriggerableAction};

/// The longest hold the game accepts, in milliseconds.
pub const MAX_HOLD_MS: u32 = 10_000;

/// The actions RustyMFD offers. See `design/actions-plan.md` for where each one appears.
pub const ALLOWED: &[&str] = &[
    // Switches behind lamps and tags.
    "v_power_toggle",
    "v_power_toggle_shields",
    "v_power_toggle_thrusters",
    "v_power_toggle_weapons",
    "v_ifcs_vector_decoupling_toggle",
    "v_ifcs_toggle_gforce_safety",
    "v_ifcs_toggle_esp",
    "v_ifcs_speed_limiter_toggle",
    "v_ifcs_gravity_compensation_toggle",
    "v_lights",
    "v_toggle_all_doorlocks",
    "v_toggle_all_doors",
    "v_toggle_landing_system",
    "v_light_amplification_toggle",
    "v_master_mode_cycle",
    "v_operator_mode_cycle_forward",
    "v_toggle_qdrive_engagement",
    "v_ifcs_reset_gmeter_max",
    "v_vtol_toggle",
    "v_weapon_gimbals_state_toggle",
    "v_weapon_staggered_fire_toggle",
    "v_weapon_pip_prec_line_toggle",
    "v_weapon_pip_fade_toggle",
    "v_weapon_pip_combination_type_toggle",
    "v_weapon_pip_toggle_lead_lag",
    // Ship buttons.
    "v_flightready",
    "v_invoke_ping",
    "v_scanning_trigger_scan",
    "v_atc_request",
    "v_target_hail",
    "v_toggle_docking_request",
    // Character.
    "toggleEquipHelmet",
    "visor_wipe",
    "toggle_flashlight",
    "mobiglas",
    "v_starmap",
    // Seat modes.
    "v_set_flight_mode",
    "v_set_guns_mode",
    "v_set_scan_mode",
    "v_set_mining_mode",
    "v_set_salvage_mode",
    "v_set_quantum_mode",
    "v_set_refuel_mode",
    // Mining.
    "v_mining_use_consumable1",
    "v_mining_use_consumable2",
    "v_mining_use_consumable3",
    "v_toggle_mining_laser_type",
    // Salvage.
    "v_salvage_focus_all_heads",
    "v_salvage_focus_left",
    "v_salvage_focus_right",
    "v_salvage_focus_fracture",
    "v_salvage_focus_disintegrate",
    "v_salvage_decrease_beam_spacing",
    "v_salvage_increase_beam_spacing",
    "v_salvage_toggle_beam_spacing_axis",
    "v_salvage_cycle_modifiers_focused",
    "v_salvage_toggle_gimbal_mode",
    "v_salvage_reset_gimbal",
    "tractor_beam_vehicle_decrease_distance",
    "tractor_beam_vehicle_increase_distance",
    // Scanning.
    "v_dec_scan_focus_level",
    "v_inc_scan_focus_level",
    // Emotes.
    "emote_agree",
    "emote_angry",
    "emote_atease",
    "emote_attention",
    "emote_blah",
    "emote_bored",
    "emote_bow",
    "emote_burp",
    "emote_cheer",
    "emote_chicken",
    "emote_clap",
    "emote_come",
    "emote_cry",
    "emote_dance",
    "emote_disagree",
    "emote_failure",
    "emote_flex",
    "emote_flirt",
    "emote_gasp",
    "emote_gloat",
    "emote_greet",
    "emote_laugh",
    "emote_launch",
    "emote_point",
    "emote_rude",
    "emote_salute",
    "emote_sit",
    "emote_sleep",
    "emote_smell",
    "emote_taunt",
    "emote_threaten",
    "emote_wait",
    "emote_wave",
    "emote_whistle",
];

/// Whether RustyMFD may trigger `action` at all.
#[must_use]
pub fn allowed(action: &str) -> bool {
    ALLOWED.contains(&action)
}

/// How many favourite emotes the screens have room for.
pub const MAX_FAVOURITE_EMOTES: usize = 6;

/// Checks favourite emotes sent by a client: known ones (without `emote_`), each once, not too many.
///
/// # Errors
/// A message for the user when the choice is not acceptable.
pub fn validate_favourites(emotes: &[String]) -> Result<(), String> {
    if emotes.len() > MAX_FAVOURITE_EMOTES {
        return Err(format!("at most {MAX_FAVOURITE_EMOTES} favourite emotes"));
    }
    for (i, emote) in emotes.iter().enumerate() {
        if !allowed(&format!("emote_{emote}")) {
            return Err(format!("unknown emote `{emote}`"));
        }
        if emotes[..i].contains(emote) {
            return Err(format!("the emote `{emote}` appears twice"));
        }
    }
    Ok(())
}

/// The game's actions that RustyMFD offers, in the game's order.
#[must_use]
pub fn offered(game: &[TriggerableAction]) -> Vec<&TriggerableAction> {
    game.iter().filter(|a| allowed(&a.action_name)).collect()
}

/// The answer to a trigger as a short word for clients.
#[must_use]
pub fn status_word(status: TriggerGameActionStatus) -> &'static str {
    match status {
        TriggerGameActionStatus::Ok => "ok",
        TriggerGameActionStatus::Filtered => "filtered",
        TriggerGameActionStatus::RateLimited => "rate_limited",
        TriggerGameActionStatus::UnknownAction => "unknown",
        TriggerGameActionStatus::MapInactive => "inactive",
        TriggerGameActionStatus::HoldNotAllowed => "hold_not_allowed",
        TriggerGameActionStatus::Failed | TriggerGameActionStatus::Unspecified => "failed",
    }
}

/// The allowed actions as the mock server lists them (ping and scan holdable, like the game).
#[must_use]
pub fn mock_list() -> Vec<TriggerableAction> {
    ALLOWED
        .iter()
        .map(|name| TriggerableAction {
            action_name: (*name).to_owned(),
            category: "mock".to_owned(),
            holdable: matches!(*name, "v_invoke_ping" | "v_scanning_trigger_scan"),
        })
        .collect()
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dangerous_actions_are_never_allowed() {
        for name in [
            "v_self_destruct",
            "v_eject",
            "v_emergency_exit",
            "v_jettison_volatile_cargo",
            "hmd_toggle",
            "headtrack_enabled",
            "foip_cyclechannel",
            "pc_pit_inventory",
            "v_enter_remote_turret_1",
        ] {
            assert!(!allowed(name), "{name}");
        }
    }

    #[test]
    fn favourites_are_known_unique_and_few() {
        let check = |names: &[&str]| {
            validate_favourites(&names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>())
        };
        assert!(check(&[]).is_ok());
        assert!(check(&["wave", "salute", "point", "clap", "atease", "sit"]).is_ok());
        assert!(check(&["wave", "wave"]).is_err());
        assert!(check(&["self_destruct"]).is_err());
        assert!(check(&["agree", "angry", "blah", "bored", "bow", "burp", "cheer"]).is_err());
    }

    #[test]
    fn the_list_has_no_duplicates() {
        let unique: std::collections::BTreeSet<_> = ALLOWED.iter().collect();
        assert_eq!(unique.len(), ALLOWED.len());
    }
}
